//! Casos de uso de viajes: la lectura (specs/migracion-lectura-viajes,
//! R5–R13) y lo que programa el cliente (specs/migracion-portal-cliente,
//! R11–R27).

pub mod agregar_tramo;
pub mod corregir_programacion;
pub mod listar_viajes;
pub mod obtener_viaje;
pub(in crate::casos) mod programacion;
pub mod programar_viaje;

use std::collections::HashMap;

use crate::db;
use crate::db::sesion::TransaccionDeUsuario;
use crate::db::viajes::{FilaIncidencia, FilaTramo, FilaViaje};
use crate::domain::viajes::FiltroDeCliente;

/// Un viaje leído, con sus tramos si se pidieron.
#[derive(Debug, Clone, PartialEq)]
pub struct ViajeLeido {
    pub viaje: FilaViaje,
    /// `None` con `con_tramos=false` (R5).
    pub tramos: Option<Vec<TramoLeido>>,
}

/// Un tramo con sus incidencias (R12).
#[derive(Debug, Clone, PartialEq)]
pub struct TramoLeido {
    pub tramo: FilaTramo,
    pub incidencias: Vec<FilaIncidencia>,
    /// Solo en el detalle: su día de captura, si tiene despacho vinculado
    /// (migracion-portal-cliente, R43).
    pub dia_captura: Option<Option<String>>,
}

/// Fases 2 a 4 del listado (y del detalle): los viajes de `ids`, en ese
/// orden, con sus tramos e incidencias si `con_tramos`.
pub(crate) async fn armar(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    ids: &[i64],
    agregados_con_cancelados: bool,
    con_cancelados: bool,
    con_tramos: bool,
    clientes: &FiltroDeCliente,
) -> Result<Vec<ViajeLeido>, sqlx::Error> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut viajes: HashMap<i64, FilaViaje> = db::viajes::viajes_por_id(
        tx,
        ahora,
        ids,
        agregados_con_cancelados,
        con_cancelados,
        clientes,
    )
    .await?
    .into_iter()
    .map(|viaje| (viaje.id, viaje))
    .collect();

    if viajes.is_empty() {
        return Ok(Vec::new());
    }
    let mut tramos_por_viaje: HashMap<i64, Vec<TramoLeido>> = HashMap::new();
    if con_tramos {
        let tramos = db::viajes::tramos_de(tx, ahora, ids, con_cancelados, clientes).await?;
        let ids_de_tramos: Vec<i64> = tramos.iter().map(|tramo| tramo.id).collect();
        let mut incidencias: HashMap<i64, Vec<FilaIncidencia>> = HashMap::new();
        for incidencia in db::viajes::incidencias_de(tx, &ids_de_tramos, clientes).await? {
            incidencias
                .entry(incidencia.tramo_id)
                .or_default()
                .push(incidencia);
        }
        for tramo in tramos {
            let incidencias = incidencias.remove(&tramo.id).unwrap_or_default();
            tramos_por_viaje
                .entry(tramo.viaje_id)
                .or_default()
                .push(TramoLeido {
                    tramo,
                    incidencias,
                    dia_captura: None,
                });
        }
    }

    Ok(ids
        .iter()
        .filter_map(|id| viajes.remove(id))
        .map(|viaje| {
            let tramos = con_tramos.then(|| tramos_por_viaje.remove(&viaje.id).unwrap_or_default());
            ViajeLeido { viaje, tramos }
        })
        .collect())
}
