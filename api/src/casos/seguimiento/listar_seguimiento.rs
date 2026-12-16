//! Caso de uso: el seguimiento legacy (specs/migracion-lectura-viajes, R17).

use std::collections::HashMap;

use sqlx::PgPool;

use crate::db;
use crate::db::seguimiento::{FilaIncidenciaDeSeguimiento, FilaSeguimiento, FiltrosDeSeguimiento};
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::fechas::Fecha;
use crate::domain::paginacion::Paginacion;
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeticionDeSeguimiento<'a> {
    pub clientes: Option<&'a [i64]>,
    pub despachos: Option<&'a [i64]>,
    pub desde: Option<Fecha>,
    pub hasta: Option<Fecha>,
    pub paginacion: Paginacion,
}

/// Una fila con sus incidencias.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeguimientoLeido {
    pub fila: FilaSeguimiento,
    pub incidencias: Vec<FilaIncidenciaDeSeguimiento>,
}

pub async fn listar_seguimiento(
    pool: &PgPool,
    usuario: &Usuario,
    peticion: &PeticionDeSeguimiento<'_>,
) -> Result<(Vec<SeguimientoLeido>, i64), sqlx::Error> {
    let filtros = FiltrosDeSeguimiento {
        clientes: FiltroDeCliente::para(usuario, peticion.clientes),
        despachos: peticion.despachos.map(<[i64]>::to_vec),
        desde: peticion.desde,
        hasta: peticion.hasta,
        solo_despachos_del_cliente: usuario.rol.es_cliente(),
    };
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let filas = db::seguimiento::pagina(&mut tx, &filtros, peticion.paginacion).await?;
    let total = db::seguimiento::total(&mut tx, &filtros).await?;
    let ids: Vec<i64> = filas.iter().map(|fila| fila.id).collect();
    let mut incidencias: HashMap<i64, Vec<FilaIncidenciaDeSeguimiento>> = HashMap::new();
    if !ids.is_empty() {
        for incidencia in db::seguimiento::incidencias_de(&mut tx, &ids, &filtros).await? {
            incidencias
                .entry(incidencia.seguimiento_id)
                .or_default()
                .push(incidencia);
        }
    }
    tx.commit().await?;
    let filas = filas
        .into_iter()
        .map(|fila| SeguimientoLeido {
            incidencias: incidencias.remove(&fila.id).unwrap_or_default(),
            fila,
        })
        .collect();
    Ok((filas, total))
}
