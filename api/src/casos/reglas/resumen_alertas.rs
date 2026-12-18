//! Resumen por viaje (motor-reglas, R11/R16): alertas activas y `en_riesgo`
//! (activa y sin retraso; con retraso ya producido manda «Con retraso»).
//! Solo viajes visibles y no cancelados (la RLS y el filtro lo acotan).

use std::time::SystemTime;

use sqlx::PgPool;

use crate::db::{alertas, formato::segundos, sesion::transaccion_de_lectura};
use crate::domain::roles::Usuario;
use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct ResumenViaje {
    pub viaje_id: i64,
    pub activas: i64,
    pub en_riesgo: bool,
}

pub async fn resumen_alertas(
    pool: &PgPool,
    usuario: &Usuario,
    ids: &[i64],
    ahora: SystemTime,
) -> Result<Vec<ResumenViaje>, AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    if ids.is_empty() || ids.len() > 100 {
        return Err(AppError::datos(
            "viajes",
            "indica entre 1 y 100 viajes separados por coma",
        ));
    }
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let filas = alertas::resumen(&mut tx, segundos(ahora), ids).await?;
    tx.commit().await?;
    Ok(filas
        .into_iter()
        .map(|(viaje_id, activas, con_retraso)| ResumenViaje {
            viaje_id,
            activas,
            en_riesgo: activas > 0 && !con_retraso,
        })
        .collect())
}
