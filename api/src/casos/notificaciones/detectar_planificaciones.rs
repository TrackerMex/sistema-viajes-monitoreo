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
    let antes = concursos(pool).await.unwrap_or_default();
    match detectar_planificaciones(pool, ahora).await {
        Ok(0) => {}
        Ok(_) => {
            // R19: tras el commit, un evento por lote creado o ampliado.
            if let Ok(despues) = concursos(pool).await {
                for (id, total_viajes) in despues {
                    if antes.get(&id) != Some(&total_viajes) {
                        let carga = serde_json::json!({
                            "tipo": "planificacion",
                            "alerta_id": null,
                            "accion_id": null,
                            "viaje_id": null,
                            "lote_id": id,
                        })
                        .to_string();
                        if let Err(error) = crate::db::eventos::notificar(pool, &carga).await {
                            tracing::warn!(%error, "no se pudo publicar el evento de planificación");
                        }
                    }
                }
            }
        }
        Err(error) => {
            tracing::warn!(
                codigo = error.codigo(),
                "falló la detección de planificaciones"
            );
        }
    }
}

async fn concursos(pool: &PgPool) -> Result<std::collections::BTreeMap<i64, i64>, AppError> {
    let filas: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT id, total_viajes FROM notificaciones WHERE tipo = 'planificacion_registrada'",
    )
    .fetch_all(pool)
    .await?;
    Ok(filas.into_iter().collect())
}
