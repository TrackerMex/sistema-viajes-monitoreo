//! `tracker-api accesos …` (specs/migracion-auth-roles, R9 y R10): los
//! argumentos, que se validan antes de leer el entorno y de conectarse, y el
//! texto de la salida. La salida lleva nombre y correo porque es para que una
//! persona decida; nunca el hash de la contraseña.

use sqlx::PgPool;

use crate::casos::accesos::asignar_rol::{Asignacion, ErrorAsignar, asignar_rol};
use crate::casos::accesos::listar_accesos::listar_accesos;
use crate::db::accesos::{EstadoDeAcceso, FilaAcceso};
use crate::domain::roles::Rol;

pub const USO: &str = "tracker-api accesos lista [--pendientes]
       tracker-api accesos asignar <usuario_id> <rol> --por <nombre> [--nota <texto>]
       (rol: admin, monitorista, cliente_editor o cliente_lector)";

/// Largo máximo de `--por` y de `--nota`, en caracteres (R10).
const MAXIMO_POR: usize = 100;
const MAXIMO_NOTA: usize = 500;

/// Lo que pidió el operador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Orden {
    Lista { solo_pendientes: bool },
    Asignar(Asignacion),
}

/// Lee los argumentos que siguen a `accesos`. No lee el entorno.
pub fn leer_argumentos(argumentos: &[String]) -> Result<Orden, String> {
    let Some((subcomando, resto)) = argumentos.split_first() else {
        return Err("falta el subcomando (lista o asignar)".to_owned());
    };
    match subcomando.as_str() {
        "lista" => match resto {
            [] => Ok(Orden::Lista {
                solo_pendientes: false,
            }),
            [opcion] if opcion == "--pendientes" => Ok(Orden::Lista {
                solo_pendientes: true,
            }),
            _ => Err("lista solo acepta --pendientes, una vez".to_owned()),
        },
        "asignar" => leer_asignacion(resto).map(Orden::Asignar),
        otro => Err(format!("subcomando desconocido: {otro}")),
    }
}

/// `<usuario_id> <rol> --por <nombre> [--nota <texto>]`, con las opciones en
/// cualquier orden y cada una una vez.
fn leer_asignacion(argumentos: &[String]) -> Result<Asignacion, String> {
    let [usuario, rol, opciones @ ..] = argumentos else {
        return Err("faltan el usuario y el rol".to_owned());
    };
    let usuario_id = usuario
        .parse::<i64>()
        .ok()
        .filter(|id| *id > 0)
        .ok_or_else(|| format!("«{}» no es un id de usuario", una_linea(usuario)))?;
    let rol: Rol = rol
        .parse()
        .map_err(|_| format!("«{}» no es un rol", una_linea(rol)))?;
    let mut por = None;
    let mut nota = None;
    let mut resto = opciones.iter();
    while let Some(opcion) = resto.next() {
        let destino = match opcion.as_str() {
            "--por" => &mut por,
            "--nota" => &mut nota,
            _ => return Err(format!("argumento de más: «{}»", una_linea(opcion))),
        };
        if destino.is_some() {
            return Err(format!("{opcion} va una sola vez"));
        }
        let valor = resto
            .next()
            .ok_or_else(|| format!("falta el valor de {opcion}"))?;
        *destino = Some(valor.trim().to_owned());
    }
    let por = por
        .filter(|por| !por.is_empty())
        .ok_or("falta --por <nombre>, quién decide")?;
    if por.chars().count() > MAXIMO_POR {
        return Err(format!("--por pasa de {MAXIMO_POR} caracteres"));
    }
    let nota = nota.filter(|nota| !nota.is_empty());
    if nota
        .as_ref()
        .is_some_and(|nota| nota.chars().count() > MAXIMO_NOTA)
    {
        return Err(format!("--nota pasa de {MAXIMO_NOTA} caracteres"));
    }
    Ok(Asignacion {
        usuario_id,
        rol,
        por,
        nota,
    })
}

/// Resultado de una orden: código de salida y texto para la salida estándar
/// (si terminó bien) o la de error.
pub struct Resultado {
    pub codigo: u8,
    pub salida: String,
    pub error: String,
}

pub async fn correr(orden: Orden, pool: &PgPool) -> Resultado {
    match orden {
        Orden::Lista { solo_pendientes } => match listar_accesos(pool, solo_pendientes).await {
            Ok(filas) => Resultado {
                codigo: 0,
                salida: texto_de_lista(&filas),
                error: String::new(),
            },
            Err(error) => error_de_base(&error),
        },
        Orden::Asignar(asignacion) => match asignar_rol(pool, &asignacion).await {
            Ok(cambio) => Resultado {
                codigo: 0,
                salida: format!(
                    "usuario {} ({})\nantes: {}\ndespués: {}\n",
                    asignacion.usuario_id,
                    una_linea(&cambio.nombre),
                    describir(&cambio.antes),
                    describir(&cambio.despues)
                ),
                error: String::new(),
            },
            Err(ErrorAsignar::Base(error)) => error_de_base(&error),
            Err(error) => {
                let id = asignacion.usuario_id;
                let motivo = match error {
                    ErrorAsignar::NoExiste => format!("el usuario {id} no existe"),
                    ErrorAsignar::Inactivo => format!("el usuario {id} está inactivo"),
                    ErrorAsignar::SinClientes => format!(
                        "el usuario {id} no tiene clientes activos: no puede tener el rol {}",
                        asignacion.rol
                    ),
                    ErrorAsignar::Base(_) => String::new(),
                };
                Resultado {
                    codigo: 2,
                    salida: String::new(),
                    error: format!("{motivo}. No se cambió nada."),
                }
            }
        },
    }
}

/// `admin (decision)`, `cliente_lector (automatico)` o `pendiente (motivo)`.
fn describir(estado: &EstadoDeAcceso) -> String {
    match (&estado.rol_efectivo, &estado.origen) {
        (Some(rol), Some(origen)) => format!("{rol} ({origen})"),
        (Some(rol), None) => rol.clone(),
        (None, _) if !estado.activo => "inactivo".to_owned(),
        (None, _) => format!(
            "pendiente ({})",
            estado.motivo.as_deref().unwrap_or("sin motivo")
        ),
    }
}

fn error_de_base(error: &sqlx::Error) -> Resultado {
    // El error de SQLx no lleva la URL ni valores de columnas.
    Resultado {
        codigo: 1,
        salida: String::new(),
        error: format!("no se pudo consultar PostgreSQL: {error}"),
    }
}

/// Encabezado y una línea por usuario, separadas por tabuladores.
pub fn texto_de_lista(filas: &[FilaAcceso]) -> String {
    let mut texto = String::from("id\tnombre\tcorreo\trol_legacy\trol\torigen\tclientes\n");
    for fila in filas {
        let (rol, origen) = rol_y_origen(fila);
        let clientes = if fila.clientes.is_empty() {
            "-".to_owned()
        } else {
            fila.clientes.join(", ")
        };
        let columnas = [
            fila.id.to_string(),
            fila.nombre.clone(),
            fila.correo.clone(),
            fila.rol_legacy.clone(),
            rol,
            origen,
            clientes,
        ];
        let limpias: Vec<String> = columnas.iter().map(|c| una_linea(c)).collect();
        texto.push_str(&limpias.join("\t"));
        texto.push('\n');
    }
    texto
}

/// Rol efectivo (o `pendiente`, o `inactivo`) y su origen (R9).
fn rol_y_origen(fila: &FilaAcceso) -> (String, String) {
    if !fila.activo {
        return ("inactivo".to_owned(), "-".to_owned());
    }
    match (&fila.rol_efectivo, fila.origen.as_deref()) {
        (Some(rol), Some("decision")) => (
            rol.clone(),
            format!(
                "decision {} {}",
                fila.decidido_el.as_deref().unwrap_or("?"),
                fila.decidido_por.as_deref().unwrap_or("?")
            ),
        ),
        (Some(rol), Some(origen)) => (rol.clone(), origen.to_owned()),
        _ => (
            "pendiente".to_owned(),
            fila.motivo.clone().unwrap_or_else(|| "-".to_owned()),
        ),
    }
}

/// Sin tabuladores ni saltos de línea dentro de una columna.
fn una_linea(texto: &str) -> String {
    texto.replace(['\t', '\n', '\r'], " ")
}
