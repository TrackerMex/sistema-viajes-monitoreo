//! Reemplazo del conjunto de clientes de una cuenta (R11).

use sqlx::PgPool;

use super::{abrir, cuenta};
use crate::db::administracion::{self as db, Cuenta};
use crate::db::recibos;
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn asignar_clientes(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    version: &str,
    clientes: &[i64],
) -> Result<Cuenta, AppError> {
    let mut tx = abrir(pool, usuario).await?;
    let operacion = recibos::nueva_operacion(&mut tx).await?;
    db::asignar_clientes(&mut tx, &operacion, id, version, clientes).await?;
    let ficha = cuenta(&mut tx, id).await?;
    tx.commit().await?;
    Ok(ficha)
}
