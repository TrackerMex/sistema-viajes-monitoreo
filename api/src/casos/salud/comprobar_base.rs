//! Caso de uso: comprobar que PostgreSQL responde a tiempo (R9, R10).

use std::time::Duration;

use sqlx::PgPool;

use crate::db;
use crate::error::AppError;

/// Tiempo máximo que espera la salud antes de dar la base por caída.
pub const LIMITE: Duration = Duration::from_secs(2);

/// `Ok` si PostgreSQL contesta en menos de [`LIMITE`]. Si no contesta o
/// falla, el detalle va a las trazas y el cliente solo recibe
/// `AppError::BaseNoDisponible`.
pub async fn comprobar_base(pool: &PgPool) -> Result<(), AppError> {
    match tokio::time::timeout(LIMITE, db::salud::ping(pool)).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => {
            tracing::warn!(%error, "salud: PostgreSQL respondió con error");
            Err(AppError::BaseNoDisponible)
        }
        Err(_) => {
            tracing::warn!(limite = ?LIMITE, "salud: PostgreSQL no respondió a tiempo");
            Err(AppError::BaseNoDisponible)
        }
    }
}
