use crate::{
    db::{fase, notificaciones},
    error::AppError,
};
use sqlx::PgPool;
use std::time::SystemTime;

/// Una transacción por pasada. Tanto una fase desconocida como la
/// convivencia omiten la detección. La guarda común ya traza la primera.
pub async fn detectar_planificaciones(pool: &PgPool, ahora: SystemTime) -> Result<i64, AppError> {
    let mut tx = pool.begin().await?;
    match fase::confirmar_escritura(&mut tx).await {
        Ok(()) => (),
        Err(AppError::SoloLectura) => return Ok(0),
        Err(error) => return Err(error),
    }
    let cantidad = notificaciones::detectar(&mut tx, ahora).await?;
    tx.commit().await?;
    Ok(cantidad)
}

pub async fn pasada_periodica(pool: &PgPool, ahora: SystemTime) {
    if let Err(error) = detectar_planificaciones(pool, ahora).await {
        tracing::warn!(
            codigo = error.codigo(),
            "falló la detección de planificaciones"
        );
    }
}
