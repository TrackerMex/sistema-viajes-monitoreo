//! Caso de uso: listar el acceso de cada usuario (R9).

use sqlx::PgPool;

use crate::db;
use crate::db::accesos::FilaAcceso;

/// Todos los usuarios ordenados por `id`, o solo los pendientes de revisión.
pub async fn listar_accesos(
    pool: &PgPool,
    solo_pendientes: bool,
) -> Result<Vec<FilaAcceso>, sqlx::Error> {
    let mut conn = pool.acquire().await?;
    db::accesos::listar(&mut conn, solo_pendientes).await
}
