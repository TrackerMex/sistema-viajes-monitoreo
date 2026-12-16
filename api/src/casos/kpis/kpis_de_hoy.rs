//! Caso de uso: los KPI del día (specs/migracion-lectura-viajes, R15). Son el
//! resumen del listado con `desde = hasta = hoy`, más los tramos en curso y
//! las incidencias por severidad de esos viajes.

use std::time::SystemTime;

use sqlx::PgPool;

use crate::db;
use crate::db::formato::segundos;
use crate::db::sesion::transaccion_de_lectura;
use crate::db::viajes::{ConteosDelDia, Resumen};
use crate::domain::fechas::Fecha;
use crate::domain::roles::Usuario;
use crate::domain::viajes::{FiltroDeCliente, FiltrosDeViajes};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KpisDeHoy {
    /// Hoy en `America/Mexico_City` según el reloj de la API.
    pub fecha: Fecha,
    pub viajes: Resumen,
    pub conteos: ConteosDelDia,
}

pub async fn kpis_de_hoy(
    pool: &PgPool,
    usuario: &Usuario,
    clientes: Option<&[i64]>,
    ahora: SystemTime,
) -> Result<KpisDeHoy, sqlx::Error> {
    let clientes = FiltroDeCliente::para(usuario, clientes);
    let ahora = segundos(ahora);
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let hoy = db::viajes::hoy(&mut tx, ahora).await?;
    let fecha = Fecha::desde_texto(&hoy)
        .ok_or_else(|| sqlx::Error::Protocol(format!("fecha de hoy inesperada: {hoy}")))?;
    let filtros = FiltrosDeViajes {
        desde: Some(fecha),
        hasta: Some(fecha),
        ..FiltrosDeViajes::default()
    };
    let viajes = db::viajes::resumen(&mut tx, ahora, &filtros, &clientes).await?;
    let conteos = db::viajes::conteos_del_dia(&mut tx, ahora, &filtros, &clientes).await?;
    tx.commit().await?;
    Ok(KpisDeHoy {
        fecha,
        viajes,
        conteos,
    })
}
