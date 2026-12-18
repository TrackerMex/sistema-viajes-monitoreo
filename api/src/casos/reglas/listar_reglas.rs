//! Listado de reglas para `admin` (motor-reglas, R1).

use sqlx::PgPool;

use crate::db::{reglas, sesion::transaccion_de_lectura};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn listar_reglas(
    pool: &PgPool,
    usuario: &Usuario,
) -> Result<Vec<reglas::ReglaFila>, AppError> {
    if usuario.rol != crate::domain::roles::Rol::Admin {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let filas = reglas::listar(&mut *tx.conexion()).await?;
    tx.commit().await?;
    Ok(filas)
}
