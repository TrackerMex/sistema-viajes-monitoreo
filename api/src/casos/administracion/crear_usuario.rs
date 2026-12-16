//! Alta de una cuenta pendiente de vinculación (R7). El operador la invita y
//! la vincula después (R8). Repetir la clave devuelve la ficha ya creada.

use serde_json::json;
use sqlx::PgPool;

use super::{abrir, cuenta, id_de, intento_previo};
use crate::db::administracion::{self as db, Cuenta};
use crate::db::recibos::{self, Recibo};
use crate::domain::administracion::CuentaNueva;
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn crear_usuario(
    pool: &PgPool,
    usuario: &Usuario,
    clave: String,
    nueva: &CuentaNueva,
) -> Result<Cuenta, AppError> {
    let mut tx = abrir(pool, usuario).await?;
    let recibo = Recibo::nuevo(
        usuario.id,
        clave,
        "POST /admin/usuarios",
        "",
        &json!({ "nombre": nueva.nombre, "correo": nueva.correo,
                 "rol": nueva.rol.como_texto(), "cliente_ids": nueva.clientes }),
    )
    .solo_admin();
    let id = match intento_previo(&mut tx, &recibo).await? {
        Some(hecho) => id_de(&hecho, "usuario_id")?,
        None => {
            let operacion = recibos::nueva_operacion(&mut tx).await?;
            let id = db::crear_usuario(&mut tx, &operacion, nueva).await?;
            recibo
                .confirmar(&mut tx, 201, &json!({ "usuario_id": id }).to_string())
                .await?;
            id
        }
    };
    let ficha = cuenta(&mut tx, id).await?;
    tx.commit().await?;
    Ok(ficha)
}
