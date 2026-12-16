//! `tracker-api clerk …` (specs/migracion-auth-roles, R19–R25): los
//! argumentos, que se validan antes de leer el entorno y de conectarse, y el
//! texto de la salida. La salida lleva ids y resultados: nunca correos,
//! hashes, la clave ni respuestas de Clerk (R23).

use std::collections::BTreeMap;

use sqlx::{Connection, PgConnection};

use crate::casos::clerk::importar_usuario::{Importacion, NoImportable, importar_usuario};
use crate::casos::clerk::sincronizar_usuarios::{Sincronizacion, sincronizar_usuarios};
use crate::casos::clerk::{Detencion, Linea};
use crate::clerk::backend::ClienteClerk;
use crate::config::ConfigClerkCli;
use crate::db;

pub const USO: &str = "tracker-api clerk importar --usuario <id> [--simular]
       tracker-api clerk sincronizar [--simular]";

/// Lo que pidió el operador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Orden {
    Importar { usuario_id: i64, simular: bool },
    Sincronizar { simular: bool },
}

/// Lee los argumentos que siguen a `clerk`. No lee el entorno.
pub fn leer_argumentos(argumentos: &[String]) -> Result<Orden, String> {
    let Some((subcomando, resto)) = argumentos.split_first() else {
        return Err("falta el subcomando (importar o sincronizar)".to_owned());
    };
    let mut simular = false;
    let mut usuario: Option<i64> = None;
    let mut opciones = resto.iter();
    while let Some(opcion) = opciones.next() {
        match (subcomando.as_str(), opcion.as_str()) {
            (_, "--simular") if !simular => simular = true,
            ("importar", "--usuario") if usuario.is_none() => {
                let id = opciones
                    .next()
                    .and_then(|texto| texto.parse::<i64>().ok())
                    .filter(|id| *id > 0)
                    .ok_or("--usuario necesita un id de usuario")?;
                usuario = Some(id);
            }
            _ => return Err("argumento no válido o repetido".to_owned()),
        }
    }
    match subcomando.as_str() {
        "importar" => Ok(Orden::Importar {
            usuario_id: usuario.ok_or("falta --usuario <id>")?,
            simular,
        }),
        "sincronizar" => Ok(Orden::Sincronizar { simular }),
        _ => Err("subcomando desconocido".to_owned()),
    }
}

/// Código de salida y textos de una corrida.
pub struct Resultado {
    pub codigo: u8,
    pub error: String,
}

fn linea(linea: &Linea) -> String {
    let resultados: Vec<String> = linea.resultados.iter().map(ToString::to_string).collect();
    format!(
        "usuario {} {}: {}",
        linea.usuario_id,
        linea.clerk_id.as_deref().unwrap_or("-"),
        resultados.join(", ")
    )
}

fn resumen(lineas: &[Linea]) -> String {
    let mut conteos: BTreeMap<&str, usize> = BTreeMap::new();
    for linea in lineas {
        for resultado in &linea.resultados {
            *conteos.entry(resultado.clave()).or_default() += 1;
        }
    }
    let partes: Vec<String> = conteos
        .iter()
        .map(|(clave, cuantos)| format!("{clave} {cuantos}"))
        .collect();
    format!("resumen: {}", partes.join(", "))
}

fn detencion(detencion: &Detencion) -> Resultado {
    let error = match detencion {
        Detencion::ClerkNoResponde(detalle) => format!(
            "Clerk no respondió ({detalle}). Se detuvo la corrida; los usuarios terminados \
             quedaron guardados."
        ),
        Detencion::Base(error) => format!("no se pudo consultar PostgreSQL: {error}"),
    };
    Resultado { codigo: 1, error }
}

/// Corre la orden: se conecta, toma el bloqueo (R24) y recorre los
/// usuarios. Cada línea se imprime en cuanto su usuario termina.
pub async fn correr(orden: Orden, config: &ConfigClerkCli, clerk: &ClienteClerk) -> Resultado {
    let _fase = match db::comando::tomar_para_comando(&config.base).await {
        Ok(fase) => fase,
        Err(salida) => {
            return Resultado {
                codigo: salida.codigo(),
                error: salida.to_string(),
            };
        }
    };
    let mut conn = match PgConnection::connect_with(&config.base).await {
        Ok(conn) => conn,
        Err(error) => {
            return Resultado {
                codigo: 1,
                error: format!("no se pudo conectar a PostgreSQL: {error}"),
            };
        }
    };
    match db::vinculos::tomar_bloqueo(&mut conn).await {
        Ok(true) => {}
        Ok(false) => {
            return Resultado {
                codigo: 4,
                error: "ya hay otra corrida de tracker-api clerk contra esta base".to_owned(),
            };
        }
        Err(error) => return detencion(&Detencion::Base(error)),
    }
    let simular = matches!(
        orden,
        Orden::Importar { simular: true, .. } | Orden::Sincronizar { simular: true }
    );
    if simular {
        println!("simulación: no se cambia nada en Clerk ni en la base");
    }
    let resultado = match orden {
        Orden::Importar {
            usuario_id,
            simular,
        } => match importar_usuario(clerk, &mut conn, usuario_id, simular).await {
            Ok(Importacion::Hecha(hecha)) => {
                println!("{}", linea(&hecha));
                Resultado {
                    codigo: if hecha.tiene_error() { 2 } else { 0 },
                    error: String::new(),
                }
            }
            Ok(Importacion::NoImportable(motivo)) => {
                let motivo = match motivo {
                    NoImportable::NoExiste => "no existe",
                    NoImportable::Inactivo => "está inactivo",
                    NoImportable::YaVinculado => {
                        "ya tiene vínculo con Clerk; usa tracker-api clerk sincronizar"
                    }
                };
                Resultado {
                    codigo: 2,
                    error: format!("el usuario {usuario_id} {motivo}. No se cambió nada."),
                }
            }
            Err(error) => detencion(&error),
        },
        Orden::Sincronizar { simular } => {
            let al_terminar = |hecha: &Linea| println!("{}", linea(hecha));
            match sincronizar_usuarios(clerk, &mut conn, simular, al_terminar).await {
                Ok(Sincronizacion::Hecha(lineas)) => {
                    println!("{}", resumen(&lineas));
                    Resultado {
                        codigo: if lineas.iter().any(Linea::tiene_error) {
                            2
                        } else {
                            0
                        },
                        error: String::new(),
                    }
                }
                Ok(Sincronizacion::SinVinculos) => Resultado {
                    codigo: 1,
                    error: "Primero importa y prueba un usuario con `tracker-api clerk importar \
                            --usuario <id>`"
                        .to_owned(),
                },
                Ok(Sincronizacion::Detenida(lineas, error)) => {
                    println!("{}", resumen(&lineas));
                    detencion(&error)
                }
                Err(error) => detencion(&Detencion::Base(error)),
            }
        }
    };
    let _ = conn.close().await;
    resultado
}
