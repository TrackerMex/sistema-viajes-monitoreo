//! Protección compartida para los comandos previos al corte.
//! La conexión es propia. Nunca se devuelve al pool con el bloqueo de sesión.
use sqlx::{Connection, PgConnection, postgres::PgConnectOptions};
use std::fmt;
#[must_use]
pub struct GuardaComando {
    pub(crate) conexion: PgConnection,
}

#[derive(Debug)]
pub enum SalidaFase {
    Cambio,
    Desconocida,
    Corte,
    Conexion,
}
impl SalidaFase {
    pub fn codigo(&self) -> u8 {
        match self {
            Self::Cambio => 4,
            Self::Corte => 5,
            Self::Desconocida | Self::Conexion => 1,
        }
    }
}
impl fmt::Display for SalidaFase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mensaje = match self {
            Self::Cambio => "Hay un cambio de fase en curso: no se corre.",
            Self::Desconocida => "No se pudo leer la fase de escritura: no se corre.",
            Self::Corte => {
                "La aplicación nueva ya registra los cambios: este comando no corre después del corte."
            }
            Self::Conexion => concat!(
                "No se pudo leer la fase de escritura: no se corre. ",
                "No se pudo conectar al PostgreSQL de destino."
            ),
        };
        f.write_str(mensaje)
    }
}

pub async fn tomar_para_comando(opciones: &PgConnectOptions) -> Result<GuardaComando, SalidaFase> {
    let mut pg = PgConnection::connect_with(opciones)
        .await
        .map_err(|_| SalidaFase::Conexion)?;
    // Detectar la desconexión por SIGTERM incluso durante una consulta
    // bloqueada. La sesión termina y se revierte su transacción (R18).
    sqlx::query("SET client_connection_check_interval = '250ms'")
        .execute(&mut pg)
        .await
        .map_err(|_| SalidaFase::Conexion)?;
    let tomado: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock_shared($1)")
        .bind(crate::db::fase::CLAVE_FASE)
        .fetch_one(&mut pg)
        .await
        .map_err(|_| SalidaFase::Desconocida)?;
    if !tomado {
        return Err(SalidaFase::Cambio);
    }
    let encendida: bool =
        sqlx::query_scalar("SELECT encendida FROM capacidad_escritura WHERE unica")
            .fetch_one(&mut pg)
            .await
            .map_err(|_| SalidaFase::Desconocida)?;
    if encendida {
        return Err(SalidaFase::Corte);
    }
    Ok(GuardaComando { conexion: pg })
}
