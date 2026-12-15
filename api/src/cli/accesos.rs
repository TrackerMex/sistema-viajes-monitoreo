//! `tracker-api accesos …` (specs/migracion-auth-roles, R9 y R10): los
//! argumentos, que se validan antes de leer el entorno y de conectarse, y el
//! texto de la salida. La salida lleva nombre y correo porque es para que una
//! persona decida; nunca el hash de la contraseña.

use sqlx::PgPool;

use crate::casos::accesos::listar_accesos::listar_accesos;
use crate::db::accesos::FilaAcceso;

pub const USO: &str = "tracker-api accesos lista [--pendientes]";

/// Lo que pidió el operador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Orden {
    Lista { solo_pendientes: bool },
}

/// Lee los argumentos que siguen a `accesos`. No lee el entorno.
pub fn leer_argumentos(argumentos: &[String]) -> Result<Orden, String> {
    let Some((subcomando, resto)) = argumentos.split_first() else {
        return Err("falta el subcomando (lista)".to_owned());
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
        otro => Err(format!("subcomando desconocido: {otro}")),
    }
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
