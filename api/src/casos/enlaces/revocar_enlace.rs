//! Desactivar el enlace activo (R4). Sin clave de envío: repetirlo da 404,
//! porque ya no hay nada que apagar.

use sqlx::PgPool;

use super::{apagar, exigir_viaje, fase, recibos};
use crate::db::enlaces as db;
use crate::db::sesion::transaccion_de_usuario;
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn revocar_enlace(pool: &PgPool, usuario: &Usuario, viaje: i64) -> Result<(), AppError> {
    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    db::bloquear_viaje(&mut tx, viaje).await?;
    exigir_viaje(&mut tx, usuario, viaje).await?;
    let operacion = recibos::nueva_operacion(&mut tx).await?;
    if !apagar(&mut tx, &operacion, viaje).await? {
        return Err(AppError::NoEncontrado);
    }
    tx.commit().await?;
    Ok(())
}
