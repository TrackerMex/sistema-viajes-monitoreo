//! Caso de uso: el detalle de un viaje por su id (specs/migracion-lectura-viajes,
//! R13).

use std::time::SystemTime;

use sqlx::PgPool;

use super::{ViajeLeido, armar};
use crate::db::formato::segundos;
use crate::db::sesion::transaccion_de_detalle;
use crate::db::viajes::{FilaEvento, eventos_de};
use crate::domain::paginacion::Paginacion;
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;

#[derive(Debug)]
pub struct DetalleLeido {
    pub viaje: ViajeLeido,
    pub monitoreo: Option<DatosMonitoreo>,
}

#[derive(Debug)]
pub struct DatosMonitoreo {
    pub version: String,
    pub total: i64,
    pub eventos: Vec<FilaEvento>,
}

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
    pagina: Paginacion,
) -> Result<Option<DetalleLeido>, sqlx::Error> {
    let clientes = FiltroDeCliente::para(usuario, None);
    let ahora = segundos(ahora);
    let mut tx = transaccion_de_detalle(pool, usuario).await?;
    let Some(viaje) = armar(&mut tx, ahora, &[id], false, true, true, &clientes)
        .await?
        .into_iter()
        .next()
    else {
        tx.commit().await?;
        return Ok(None);
    };
    // Las tres lecturas comparten la misma instantánea. Los clientes ni
    // siquiera consultan el contador de eventos internos.
    let monitoreo = if usuario.rol.es_monitoreo() {
        let version = crate::db::version::viaje(&mut tx, id)
            .await?
            .ok_or(sqlx::Error::RowNotFound)?;
        let (total, eventos) = eventos_de(&mut tx, id, viaje.viaje.cliente_id, pagina).await?;
        Some(DatosMonitoreo {
            version,
            total,
            eventos,
        })
    } else {
        None
    };
    tx.commit().await?;
    Ok(Some(DetalleLeido { viaje, monitoreo }))
}
