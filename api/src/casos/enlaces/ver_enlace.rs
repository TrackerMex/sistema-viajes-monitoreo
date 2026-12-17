//! El enlace activo de un viaje (R2). No escribe: funciona también con la
//! escritura apagada.

use sqlx::PgPool;

use super::exigir_viaje;
use crate::db::enlaces::{self as db, Enlace};
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn ver_enlace(pool: &PgPool, usuario: &Usuario, viaje: i64) -> Result<Enlace, AppError> {
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    exigir_viaje(&mut tx, usuario, viaje).await?;
    let enlace = db::activo(&mut tx, viaje).await?;
    tx.commit().await?;
    enlace.ok_or(AppError::NoEncontrado)
}
