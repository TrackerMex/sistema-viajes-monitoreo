//! Consulta mínima para saber si PostgreSQL responde.

use sqlx::PgPool;

/// `SELECT 1` con una conexión del pool. Sin macro de SQLx: no hay nada que
/// verificar contra el esquema.
pub async fn ping(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT 1").execute(pool).await.map(|_| ())
}
