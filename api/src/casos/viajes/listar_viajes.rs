//! Caso de uso: el listado de viajes (specs/migracion-lectura-viajes,
//! R5–R12), en fases dentro de una sola transacción de lectura.

use std::time::SystemTime;

use sqlx::PgPool;

use super::{ViajeLeido, armar};
use crate::db;
use crate::db::formato::segundos;
use crate::db::sesion::transaccion_de_lectura;
use crate::db::viajes::{FacetaUnidad, Resumen};
use crate::domain::roles::Usuario;
use crate::domain::viajes::{ConsultaDeViajes, FiltroDeCliente};

/// Una página del listado.
#[derive(Debug, Clone, PartialEq)]
pub struct ListaDeViajes {
    pub viajes: Vec<ViajeLeido>,
    /// Viajes que cumplen los filtros, en todas las páginas.
    pub total: i64,
    /// Con `incluir_resumen` (R11).
    pub resumen: Option<Resumen>,
    pub facetas: Option<Vec<FacetaUnidad>>,
}

/// `clientes` son los que pidió la petición; para un rol cliente se cruzan
/// con los suyos (R19).
pub async fn listar_viajes(
    pool: &PgPool,
    usuario: &Usuario,
    consulta: &ConsultaDeViajes,
    clientes: Option<&[i64]>,
    ahora: SystemTime,
) -> Result<ListaDeViajes, sqlx::Error> {
    let clientes = FiltroDeCliente::para(usuario, clientes);
    let ahora = segundos(ahora);
    let filtros = &consulta.filtros;
    let cancelados = filtros.con_tramos_cancelados();
    let mut tx = transaccion_de_lectura(pool, usuario).await?;

    let ids = db::viajes::ids_de_pagina(&mut tx, ahora, consulta, &clientes).await?;
    let (total, resumen, facetas) = if consulta.incluir_resumen {
        let resumen = db::viajes::resumen(&mut tx, ahora, filtros, &clientes).await?;
        let facetas = db::viajes::facetas_de_unidades(&mut tx, ahora, filtros, &clientes).await?;
        (resumen.total, Some(resumen), Some(facetas))
    } else {
        let total = db::viajes::total(&mut tx, ahora, filtros, &clientes).await?;
        (total, None, None)
    };
    let viajes = armar(
        &mut tx,
        ahora,
        &ids,
        cancelados,
        cancelados,
        consulta.con_tramos,
        &clientes,
    )
    .await?;
    tx.commit().await?;
    Ok(ListaDeViajes {
        viajes,
        total,
        resumen,
        facetas,
    })
}
