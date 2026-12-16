//! Cambio de nombre, de rol o de estado de una cuenta (R9, R12, R14).

use sqlx::PgPool;

use super::{abrir, cuenta};
use crate::db::administracion::{self as db, Cuenta};
use crate::db::recibos;
use crate::domain::administracion::CambioDeCuenta;
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn editar_usuario(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    version: &str,
    cambio: &CambioDeCuenta,
) -> Result<Cuenta, AppError> {
    let mut tx = abrir(pool, usuario).await?;
    let operacion = recibos::nueva_operacion(&mut tx).await?;
    match cambio {
        CambioDeCuenta::Ficha { nombre, rol } => {
            db::editar_usuario(&mut tx, &operacion, id, version, nombre.as_deref(), *rol).await?;
        }
        CambioDeCuenta::Activo(activo) => {
            db::activar_usuario(&mut tx, &operacion, id, version, *activo).await?;
        }
    }
    let ficha = cuenta(&mut tx, id).await?;
    tx.commit().await?;
    Ok(ficha)
}
