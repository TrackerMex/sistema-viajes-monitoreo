//! Alta de un cliente (R5). Repetir la clave devuelve la ficha ya creada.

use serde_json::json;
use sqlx::PgPool;

use super::{abrir, cliente, id_de, intento_previo};
use crate::db::administracion::{self as db, Cliente};
use crate::db::recibos::{self, Recibo};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn crear_cliente(
    pool: &PgPool,
    usuario: &Usuario,
    clave: String,
    nombre: &str,
) -> Result<Cliente, AppError> {
    let mut tx = abrir(pool, usuario).await?;
    let recibo = Recibo::nuevo(
        usuario.id,
        clave,
        "POST /admin/clientes",
        "",
        &json!({ "nombre": nombre }),
    )
    .solo_admin();
    let id = match intento_previo(&mut tx, &recibo).await? {
        Some(hecho) => id_de(&hecho, "cliente_id")?,
        None => {
            let operacion = recibos::nueva_operacion(&mut tx).await?;
            let id = db::crear_cliente(&mut tx, &operacion, nombre).await?;
            recibo
                .confirmar(&mut tx, 201, &json!({ "cliente_id": id }).to_string())
                .await?;
            id
        }
    };
    let ficha = cliente(&mut tx, id).await?;
    tx.commit().await?;
    Ok(ficha)
}
