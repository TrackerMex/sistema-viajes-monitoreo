//! APPLICATION: retención de posiciones GPS (mapa-en-vivo, R3): purga por
//! lotes lo anterior a 90 días como `tracker_servicio`, sin bloquear las
//! lecturas en vivo y sin dos pasadas a la vez (llave advisory de sesión).
//! Corre siempre, también en convivencia: no usa la capacidad de escritura.

use std::time::{Duration, SystemTime};

use sqlx::{Acquire, PgPool};

use crate::error::AppError;

/// Llave de la pasada: una sola purga a la vez aunque haya dos procesos.
pub const LLAVE_ADVISORY: i64 = 742_001;

/// Filas por lote en la tarea periódica.
pub const LOTE_POR_DEFECTO: i64 = 1_000;

/// Una pasada: purga lote a lote lo anterior a 90 días y devuelve el total
/// borrado. La llave advisory se toma y se suelta con la transacción de cada
/// lote (`pg_try_advisory_xact_lock`): una cancelación o un error nunca dejan
/// al pool una conexión con la llave tomada. Si otra pasada la tiene, esta
/// termina sin borrar.
pub async fn pasada(pool: &PgPool, ahora_seg: i64, lote: i64) -> Result<i64, AppError> {
    let mut conn = pool.acquire().await?;
    purgar_lotes(&mut conn, ahora_seg, lote).await
}

async fn purgar_lotes(
    conn: &mut sqlx::pool::PoolConnection<sqlx::Postgres>,
    ahora_seg: i64,
    lote: i64,
) -> Result<i64, AppError> {
    let lote = lote.max(1);
    let mut total: i64 = 0;
    loop {
        let mut tx = conn.begin().await?;
        sqlx::query("SET LOCAL ROLE tracker_servicio")
            .execute(&mut *tx)
            .await?;
        let tomada: bool = sqlx::query_scalar("SELECT pg_try_advisory_xact_lock($1)")
            .bind(LLAVE_ADVISORY)
            .fetch_one(&mut *tx)
            .await?;
        if !tomada {
            tx.rollback().await?;
            return Ok(total);
        }
        let borradas: i64 =
            sqlx::query_scalar("SELECT tracker_purgar_posiciones(to_timestamp($1), $2)")
                .bind(ahora_seg)
                .bind(i32::try_from(lote).unwrap_or(i32::MAX))
                .fetch_one(&mut *tx)
                .await?;
        tx.commit().await?;
        total += borradas;
        if borradas < lote {
            return Ok(total);
        }
    }
}

/// La tarea periódica que arranca el servidor: una pasada por hora, sin
/// ejecutar dos a la vez (el intervalo salta las marcas perdidas).
pub fn lanzar(pool: PgPool) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut intervalo = tokio::time::interval(Duration::from_secs(3_600));
        intervalo.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            intervalo.tick().await;
            let ahora = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            match pasada(&pool, ahora, LOTE_POR_DEFECTO).await {
                Ok(borradas) if borradas > 0 => {
                    tracing::info!(borradas, "retención de posiciones GPS");
                }
                Ok(_) => {}
                Err(error) => {
                    tracing::warn!(
                        codigo = error.codigo(),
                        "falló la retención de posiciones GPS"
                    );
                }
            }
        }
    })
}
