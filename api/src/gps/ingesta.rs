//! APPLICATION: registrar un reporte GPS ya validado (mapa-en-vivo, R2).
//! Corre siempre, también en convivencia: `posiciones_gps` es tabla nueva
//! sin contraparte en MariaDB y la función de la 0021 hace el registro
//! idempotente como `tracker_servicio`.

use sqlx::PgPool;

use crate::domain::gps::ReporteGps;
use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultadoIngesta {
    /// Guardada o repetida: el reporte quedó registrado una sola vez.
    Aceptado,
}

/// Registra el reporte en `posiciones_gps`. «Ambigua» y «sin unidad» salen
/// como el mismo 400 hacia afuera, sin decir cuál de las dos fue.
pub async fn registrar(pool: &PgPool, reporte: &ReporteGps) -> Result<ResultadoIngesta, AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET LOCAL ROLE tracker_servicio")
        .execute(&mut *tx)
        .await?;
    let resultado: String = sqlx::query_scalar(
        "SELECT tracker_registrar_posicion($1, to_timestamp($2), $3, $4, $5, $6)",
    )
    .bind(&reporte.identificador)
    .bind(reporte.ts_segundos)
    .bind(reporte.lat)
    .bind(reporte.lng)
    .bind(reporte.velocidad)
    .bind(reporte.rumbo)
    .fetch_one(&mut *tx)
    .await
    .map_err(mapear_error)?;
    tx.commit().await?;
    match resultado.as_str() {
        "guardada" | "repetida" => Ok(ResultadoIngesta::Aceptado),
        "sin_unidad" | "ambigua" => Err(AppError::invalido(
            "economico_o_equipo",
            "no se reconoce la unidad",
        )),
        _ => Err(AppError::Interno),
    }
}

/// El 22023 de la base (fuera de ventana) es un 400 del cliente, nunca 500.
fn mapear_error(error: sqlx::Error) -> AppError {
    if error
        .as_database_error()
        .and_then(|e| e.code())
        .is_some_and(|codigo| codigo == "22023")
    {
        AppError::invalido("reporte", "quedó fuera de la ventana válida")
    } else {
        AppError::from(error)
    }
}
