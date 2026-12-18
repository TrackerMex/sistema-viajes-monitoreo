//! `tracker-api clerk …` (specs/migracion-auth-roles, R19–R25, y los trámites
//! de operador de specs/migracion-administracion, R8, R9 y R12): los argumentos, que se validan antes de leer el entorno y de conectarse, y el
//! texto de la salida. La salida lleva ids y resultados: nunca correos,
//! hashes, la clave ni respuestas de Clerk (R23).

use std::collections::BTreeMap;

use sqlx::{Connection, PgConnection};

use crate::casos::clerk::cambiar_correo::cambiar_correo;
use crate::casos::clerk::invitar_ficha::invitar_ficha;
use crate::casos::clerk::reconciliar_baneo::reconciliar_baneo;
use crate::casos::clerk::tramite::{Falla, Tramite, normalizar_correo};
use crate::casos::clerk::vincular_ficha::vincular_ficha;
use crate::casos::clerk::{Detencion, Linea};
use crate::clerk::backend::{ClienteClerk, es_id_de_usuario};
use crate::config::ConfigClerkCli;
use crate::db;

pub const USO: &str = "tracker-api clerk invitar --usuario <id> --control <id> --por <nombre>
       tracker-api clerk vincular --usuario <id> --clerk <user_…> --control <id> --por <nombre>
       tracker-api clerk reconciliar --usuario <id> --control <id> --por <nombre>
       tracker-api clerk correo --usuario <id> --correo <nuevo> --control <id> --por <nombre>
       (control: otra cuenta ya vinculada que ya entró en este entorno)";

/// Largo máximo de `--por`, en caracteres, como en `tracker-api accesos`.
const MAXIMO_POR: usize = 100;

/// Lo que pidió el operador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Orden {
    /// Un trámite de la app nueva: solo con la escritura nativa encendida.
    Tramitar { tramite: Tramite, accion: Accion },
}

/// Qué trámite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Accion {
    Invitar,
    Vincular { clerk_id: String },
    Reconciliar,
    Correo { correo: String },
}

/// Lee los argumentos que siguen a `clerk`. No lee el entorno.
pub fn leer_argumentos(argumentos: &[String]) -> Result<Orden, String> {
    let Some((subcomando, resto)) = argumentos.split_first() else {
        return Err("falta el subcomando (invitar, vincular, reconciliar o correo)".to_owned());
    };
    if matches!(
        subcomando.as_str(),
        "invitar" | "vincular" | "reconciliar" | "correo"
    ) {
        return leer_tramite(subcomando, resto);
    }
    Err("subcomando desconocido".to_owned())
}

/// Las opciones de un trámite, en cualquier orden y cada una una vez. Los
/// errores nunca repiten el valor recibido: puede ser un correo.
fn leer_tramite(subcomando: &str, opciones: &[String]) -> Result<Orden, String> {
    let mut valores: BTreeMap<&str, &str> = BTreeMap::new();
    let mut resto = opciones.iter();
    while let Some(opcion) = resto.next() {
        let propia = match opcion.as_str() {
            "--usuario" | "--control" | "--por" => true,
            "--clerk" => subcomando == "vincular",
            "--correo" => subcomando == "correo",
            _ => false,
        };
        if !propia || valores.contains_key(opcion.as_str()) {
            return Err("argumento no válido o repetido".to_owned());
        }
        let valor = resto
            .next()
            .ok_or_else(|| format!("falta el valor de {opcion}"))?;
        valores.insert(opcion, valor.trim());
    }
    let id = |opcion: &str| {
        valores
            .get(opcion)
            .and_then(|texto| texto.parse::<i64>().ok())
            .filter(|id| *id > 0)
            .ok_or_else(|| format!("{opcion} necesita un id de usuario"))
    };
    let usuario_id = id("--usuario")?;
    let control_id = id("--control")?;
    if usuario_id == control_id {
        return Err("--control es otra cuenta, no la que se tramita".to_owned());
    }
    let por = valores
        .get("--por")
        .filter(|por| !por.is_empty())
        .ok_or("falta --por <nombre>, quién hace el trámite")?;
    if por.chars().count() > MAXIMO_POR {
        return Err(format!("--por pasa de {MAXIMO_POR} caracteres"));
    }
    let accion = match subcomando {
        "invitar" => Accion::Invitar,
        "vincular" => Accion::Vincular {
            clerk_id: valores
                .get("--clerk")
                .filter(|texto| es_id_de_usuario(texto))
                .ok_or("--clerk necesita un id de usuario de Clerk (user_…)")?
                .to_string(),
        },
        "correo" => Accion::Correo {
            correo: valores
                .get("--correo")
                .and_then(|texto| normalizar_correo(texto))
                .ok_or("--correo necesita una dirección válida")?,
        },
        _ => Accion::Reconciliar,
    };
    Ok(Orden::Tramitar {
        tramite: Tramite {
            usuario_id,
            control_id,
            por: por.to_string(),
        },
        accion,
    })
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

/// Corre la orden con la guarda de fase que le toca.
pub async fn correr(orden: Orden, config: &ConfigClerkCli, clerk: &ClienteClerk) -> Resultado {
    match orden {
        Orden::Tramitar { tramite, accion } => tramitar(&tramite, &accion, config, clerk).await,
    }
}

/// `None` si tomó el bloqueo de las corridas de `clerk`; si no, por qué.
async fn sin_bloqueo(conn: &mut PgConnection) -> Option<Resultado> {
    match db::vinculos::tomar_bloqueo(conn).await {
        Ok(true) => None,
        Ok(false) => Some(Resultado {
            codigo: 4,
            error: "ya hay otra corrida de tracker-api clerk contra esta base".to_owned(),
        }),
        Err(error) => Some(detencion(&Detencion::Base(error))),
    }
}

/// Un trámite de operador: exige la escritura nativa encendida y conserva el
/// lado compartido del bloqueo de fase hasta el final (R17).
async fn tramitar(
    tramite: &Tramite,
    accion: &Accion,
    config: &ConfigClerkCli,
    clerk: &ClienteClerk,
) -> Resultado {
    let mut conn = match db::operador::tomar_para_tramite(&config.base).await {
        Ok(guarda) => guarda.conexion,
        Err(salida) => {
            return Resultado {
                codigo: salida.codigo(),
                error: salida.to_string(),
            };
        }
    };
    if let Some(salida) = sin_bloqueo(&mut conn).await {
        return salida;
    }
    let hecho = match accion {
        Accion::Invitar => invitar_ficha(clerk, &mut conn, tramite).await,
        Accion::Vincular { clerk_id } => vincular_ficha(clerk, &mut conn, tramite, clerk_id).await,
        Accion::Reconciliar => reconciliar_baneo(clerk, &mut conn, tramite).await,
        Accion::Correo { correo } => cambiar_correo(clerk, &mut conn, tramite, correo).await,
    };
    let resultado = match hecho {
        Ok(hecha) => {
            println!("{}", linea(&hecha));
            Resultado {
                codigo: 0,
                error: String::new(),
            }
        }
        Err(falla) => no_tramitado(tramite.usuario_id, accion, &falla),
    };
    let _ = conn.close().await;
    resultado
}

fn no_tramitado(usuario_id: i64, accion: &Accion, falla: &Falla) -> Resultado {
    // Reconciliar es el único trámite que pudo cambiar algo antes de fallar.
    let cierre = match accion {
        Accion::Reconciliar => "Tracker conserva su estado; el comando se puede repetir.",
        _ => "No se cambió nada en Tracker.",
    };
    match falla {
        Falla::Rechazo(rechazo) => Resultado {
            codigo: 2,
            error: format!("usuario {usuario_id}: {rechazo}. {cierre}"),
        },
        Falla::Detencion(Detencion::ClerkNoResponde(detalle)) => Resultado {
            codigo: 1,
            error: format!(
                "usuario {usuario_id}: Clerk no respondió ({detalle}). {}",
                match accion {
                    Accion::Invitar =>
                        "La invitación pudo salir: repite el comando, no manda otra si ya hay \
                         una pendiente.",
                    _ => cierre,
                }
            ),
        },
        Falla::Detencion(otra) => detencion(otra),
    }
}
