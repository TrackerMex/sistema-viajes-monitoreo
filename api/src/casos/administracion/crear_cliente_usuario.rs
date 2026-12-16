//! Alta combinada (R10): un cliente nuevo o elegido y su cuenta, en una sola
//! transacción. Los eventos de las dos fichas comparten la operación.

use serde_json::json;
use sqlx::PgPool;

use super::{abrir, id_de, intento_previo};
use crate::db::administracion as db;
use crate::db::recibos::{self, Recibo};
use crate::domain::administracion::{ClienteDelAlta, CuentaNueva};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub struct AltaCombinada {
    pub cliente_id: i64,
    pub usuario_id: i64,
}

/// `cuenta.clientes` llega vacío: aquí se le asigna el cliente del alta.
pub async fn crear_cliente_usuario(
    pool: &PgPool,
    usuario: &Usuario,
    clave: String,
    cliente: &ClienteDelAlta,
    mut cuenta: CuentaNueva,
) -> Result<AltaCombinada, AppError> {
    let mut tx = abrir(pool, usuario).await?;
    let (id_elegido, nombre_nuevo) = match cliente {
        ClienteDelAlta::Existente(id) => (Some(*id), None),
        ClienteDelAlta::Nuevo(nombre) => (None, Some(nombre)),
    };
    let recibo = Recibo::nuevo(
        usuario.id,
        clave,
        "POST /admin/cliente-usuario",
        "",
        &json!({ "cliente_id": id_elegido, "cliente_nombre": nombre_nuevo,
                 "nombre": cuenta.nombre, "correo": cuenta.correo,
                 "rol": cuenta.rol.como_texto() }),
    )
    .solo_admin();
    if let Some(hecho) = intento_previo(&mut tx, &recibo).await? {
        return Ok(AltaCombinada {
            cliente_id: id_de(&hecho, "cliente_id")?,
            usuario_id: id_de(&hecho, "usuario_id")?,
        });
    }
    let operacion = recibos::nueva_operacion(&mut tx).await?;
    let cliente_id = match cliente {
        ClienteDelAlta::Nuevo(nombre) => db::crear_cliente(&mut tx, &operacion, nombre).await?,
        ClienteDelAlta::Existente(id) => {
            if db::clientes(&mut tx, Some(*id)).await?.is_empty() {
                return Err(AppError::datos(
                    "cliente_id",
                    "elige un cliente del catálogo",
                ));
            }
            *id
        }
    };
    cuenta.clientes = vec![cliente_id];
    let usuario_id = db::crear_usuario(&mut tx, &operacion, &cuenta).await?;
    recibo
        .confirmar(
            &mut tx,
            201,
            &json!({ "cliente_id": cliente_id, "usuario_id": usuario_id }).to_string(),
        )
        .await?;
    tx.commit().await?;
    Ok(AltaCombinada {
        cliente_id,
        usuario_id,
    })
}
