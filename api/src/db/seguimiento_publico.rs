//! INFRASTRUCTURE: lectura pública de un enlace por su huella
//! (specs/enlace-publico-seguimiento, R7–R9).
//!
//! La ruta no tiene sesión: entra con el rol de servicio y llama a la función
//! acotada `tracker_enlace_publico` de la migración `0016` (parte 1), que
//! recibe la huella sha256 del token y devuelve el viaje ya recortado, o
//! ninguna fila si el token no tiene formato válido en la ruta, no existe,
//! está revocado o venció, o el viaje está en la papelera. El contrato de la
//! función (columnas de vuelta) es el que fija este módulo al llamarla:
//! `folio`, `economico`, `estado`, `con_retraso`, `mostrar_operador`,
//! `mostrar_horarios`, `mostrar_mapa`, `operador_nombre` y `tramos` (jsonb,
//! con los horarios
//! ya como texto RFC 3339 en la zona de la transacción). Ningún rol de la API
//! lee `token_hash` fuera de la función.

use serde_json::Value;
use sqlx::{FromRow, PgPool};

use crate::error::AppError;

/// El viaje recortado que devuelve la función, con sus tramos en JSON.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct FilaPublica {
    pub folio: String,
    pub economico: String,
    pub estado: String,
    pub con_retraso: bool,
    pub mostrar_operador: bool,
    pub mostrar_horarios: bool,
    pub mostrar_mapa: bool,
    pub operador_nombre: Option<String>,
    pub tramos: Value,
}

/// Busca el enlace por la huella sha256 (hex) de su token, como servicio.
pub async fn por_huella(pool: &PgPool, huella: &str) -> Result<Option<FilaPublica>, AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET LOCAL ROLE tracker_servicio")
        .execute(&mut *tx)
        .await?;
    sqlx::query("SET LOCAL TIME ZONE 'America/Mexico_City'")
        .execute(&mut *tx)
        .await?;
    let fila = sqlx::query_as::<_, FilaPublica>(
        "SELECT folio, economico, estado, con_retraso, mostrar_operador, \
                mostrar_horarios, mostrar_mapa, operador_nombre, tramos \
         FROM tracker_enlace_publico($1)",
    )
    .bind(huella)
    .fetch_optional(&mut *tx)
    .await?;
    tx.rollback().await?;
    Ok(fila)
}
