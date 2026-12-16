//! Cambio de nombre o de estado de un cliente (R6, R13).

use sqlx::PgPool;

use super::{abrir, cliente};
use crate::db::administracion::{self as db, Cliente};
use crate::db::recibos;
use crate::domain::administracion::CambioDeCliente;
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn editar_cliente(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    version: &str,
    cambio: &CambioDeCliente,
) -> Result<Cliente, AppError> {
    let (nombre, activo) = match cambio {
        CambioDeCliente::Nombre(nombre) => (Some(nombre.as_str()), None),
        CambioDeCliente::Activo(activo) => (None, Some(*activo)),
    };
    let mut tx = abrir(pool, usuario).await?;
    let operacion = recibos::nueva_operacion(&mut tx).await?;
    db::editar_cliente(&mut tx, &operacion, id, version, nombre, activo).await?;
    let ficha = cliente(&mut tx, id).await?;
    tx.commit().await?;
    Ok(ficha)
}
