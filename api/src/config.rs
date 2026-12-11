//! INFRASTRUCTURE: configuración tipada desde variables de entorno.
//!
//! Se lee una sola vez al arrancar. Si falta una variable obligatoria o su
//! valor no sirve, la API no arranca y el error nombra la variable (R11).
//! Las variables están documentadas en docs/conventions.md.

use std::fmt;
use std::net::{Ipv4Addr, SocketAddr};
use std::str::FromStr;

use sqlx::postgres::PgConnectOptions;

/// Sin `API_ADDR`, la API escucha solo en local. En un contenedor se usa
/// `API_ADDR=0.0.0.0:8080`.
const DIRECCION_POR_DEFECTO: SocketAddr =
    SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 8080);

pub struct Config {
    /// Conexión a PostgreSQL, de `DATABASE_URL` (obligatoria).
    pub base: PgConnectOptions,
    /// Dónde escucha el servidor HTTP, de `API_ADDR` (opcional).
    pub direccion: SocketAddr,
}

// A mano para que la contraseña de DATABASE_URL nunca llegue a un log.
impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("direccion", &self.direccion)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErrorConfig {
    /// Falta una variable obligatoria o está vacía.
    Falta(&'static str),
    /// La variable existe, pero su valor no sirve.
    Invalida {
        variable: &'static str,
        motivo: String,
    },
}

impl fmt::Display for ErrorConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Falta(variable) => {
                write!(f, "falta la variable de entorno obligatoria {variable}")
            }
            Self::Invalida { variable, motivo } => {
                write!(
                    f,
                    "la variable de entorno {variable} no es válida: {motivo}"
                )
            }
        }
    }
}

impl std::error::Error for ErrorConfig {}

impl Config {
    /// Lee la configuración de las variables de entorno del proceso.
    pub fn desde_entorno() -> Result<Self, ErrorConfig> {
        Self::desde(|variable| std::env::var(variable).ok())
    }

    /// Lee la configuración con `leer`, que devuelve el valor de una variable.
    pub fn desde(leer: impl Fn(&str) -> Option<String>) -> Result<Self, ErrorConfig> {
        let database_url =
            valor(&leer, "DATABASE_URL").ok_or(ErrorConfig::Falta("DATABASE_URL"))?;
        let base = conexion_postgres(&database_url)?;

        let direccion = match valor(&leer, "API_ADDR") {
            None => DIRECCION_POR_DEFECTO,
            Some(texto) => texto.parse().map_err(|_| ErrorConfig::Invalida {
                variable: "API_ADDR",
                motivo: format!(
                    "«{texto}» no es una dirección IP:puerto (por ejemplo, 0.0.0.0:8080)"
                ),
            })?,
        };

        Ok(Self { base, direccion })
    }
}

/// Valor de la variable sin espacios alrededor; vacía cuenta como ausente.
fn valor(leer: &impl Fn(&str) -> Option<String>, variable: &str) -> Option<String> {
    leer(variable)
        .map(|texto| texto.trim().to_owned())
        .filter(|texto| !texto.is_empty())
}

/// El motivo nunca repite la URL: puede llevar la contraseña.
fn conexion_postgres(url: &str) -> Result<PgConnectOptions, ErrorConfig> {
    let invalida = |motivo: &str| ErrorConfig::Invalida {
        variable: "DATABASE_URL",
        motivo: motivo.to_owned(),
    };
    if !(url.starts_with("postgres://") || url.starts_with("postgresql://")) {
        return Err(invalida("debe empezar con postgres:// o postgresql://"));
    }
    PgConnectOptions::from_str(url).map_err(|_| invalida("no es una URL de conexión válida"))
}
