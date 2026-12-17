//! Caso de uso: el detalle de un viaje por su id (specs/migracion-lectura-viajes,
//! R13; specs/migracion-portal-cliente, R43).

use std::collections::HashMap;
use std::time::SystemTime;

use sqlx::PgPool;

use super::{ViajeLeido, armar};
use crate::db;
use crate::db::formato::segundos;
use crate::db::sesion::{TransaccionDeUsuario, transaccion_de_detalle};
use crate::db::viajes::FilaEvento;
use crate::domain::paginacion::Paginacion;
use crate::domain::roles::{Rol, Usuario};
use crate::domain::viajes::FiltroDeCliente;

#[derive(Debug)]
pub struct DetalleLeido {
    pub viaje: ViajeLeido,
    /// Para `If-Match`: solo los roles que escriben en el viaje.
    pub version: Option<String>,
    /// Solo monitoreo.
    pub bitacora: Option<Bitacora>,
}

#[derive(Debug)]
pub struct Bitacora {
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
    // Todas las lecturas comparten la misma instantánea.
    let mut tx = transaccion_de_detalle(pool, usuario).await?;
    let detalle = leer_detalle(&mut tx, usuario, id, ahora, pagina).await?;
    tx.commit().await?;
    Ok(detalle)
}

/// Lo mismo, dentro de una transacción que ya está abierta: las escrituras
/// del portal responden con él lo que acaban de guardar.
pub(super) async fn leer_detalle(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    id: i64,
    ahora: SystemTime,
    pagina: Paginacion,
) -> Result<Option<DetalleLeido>, sqlx::Error> {
    let clientes = FiltroDeCliente::para(usuario, None);
    let Some(mut viaje) = armar(tx, segundos(ahora), &[id], false, true, true, &clientes)
        .await?
        .into_iter()
        .next()
    else {
        return Ok(None);
    };
    let mut dias: HashMap<i64, String> = db::viajes::vinculados(tx, id, &clientes)
        .await?
        .into_iter()
        .map(|vinculado| (vinculado.tramo_id, vinculado.dia_captura))
        .collect();
    for tramo in viaje.tramos.iter_mut().flatten() {
        tramo.dia_captura = Some(dias.remove(&tramo.tramo.id));
    }
    let version = if usuario.rol == Rol::ClienteLector {
        None
    } else {
        Some(
            db::version::viaje(tx, id)
                .await?
                .ok_or(sqlx::Error::RowNotFound)?,
        )
    };
    // Los clientes ni siquiera consultan el contador de eventos internos.
    let bitacora = if usuario.rol.es_monitoreo() {
        let (total, eventos) =
            db::viajes::eventos_de(tx, id, viaje.viaje.cliente_id, pagina).await?;
        Some(Bitacora { total, eventos })
    } else {
        None
    };
    Ok(Some(DetalleLeido {
        viaje,
        version,
        bitacora,
    }))
}
