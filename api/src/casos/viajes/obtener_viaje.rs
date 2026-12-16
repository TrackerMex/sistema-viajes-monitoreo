//! Caso de uso: el detalle de un viaje por su id (specs/migracion-lectura-viajes,
//! R13).

use std::time::SystemTime;

use sqlx::PgPool;

use super::{ViajeLeido, armar};
use crate::db;
use crate::db::formato::segundos;
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;

/// `None` si no existe, está en la papelera, no es visible (con
/// `incluir_cancelados`) o es de un cliente que el usuario no puede ver: la
/// ruta responde lo mismo en todos los casos. Los tramos son todos los que
/// están fuera de la papelera, también los `cancelado`; los agregados cuentan
/// solo los no cancelados.
pub async fn obtener_viaje(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    ahora: SystemTime,
) -> Result<Option<ViajeLeido>, sqlx::Error> {
    let clientes = FiltroDeCliente::para(usuario, None);
    let ahora = segundos(ahora);
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    if !db::viajes::visible(&mut tx, ahora, id, &clientes).await? {
        tx.commit().await?;
        return Ok(None);
    }
    let viaje = armar(&mut tx, ahora, &[id], false, true, true, &clientes)
        .await?
        .into_iter()
        .next();
    tx.commit().await?;
    Ok(viaje)
}
