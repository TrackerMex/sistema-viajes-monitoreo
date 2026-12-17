//! Caso de uso: el mapa de un viaje (specs/mapa-en-vivo, R4 y R5).

use std::time::SystemTime;

use sqlx::PgPool;

use super::exigir_acceso;
use crate::db::formato::{instantes, segundos};
use crate::db::mapa;
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::mapa::{LugaresDelTramo, Medidas, Recorrido};
use crate::domain::roles::Usuario;
use crate::domain::viajes::{EstadoViaje, FiltroDeCliente};
use crate::error::AppError;

#[derive(Debug, Clone, PartialEq)]
pub struct Mapa {
    pub viaje_id: i64,
    pub folio: String,
    pub economico: String,
    pub estado: String,
    pub con_retraso: bool,
    pub lugares: LugaresDelTramo,
    pub recorrido: Recorrido,
    pub eta: Option<String>,
    /// `[lng, lat]`, del más viejo al más nuevo.
    pub traza_real: Vec<[f64; 2]>,
    pub tramo_programado: Vec<[f64; 2]>,
}

/// Se ve lo mismo que en el detalle del viaje: si no existe, está en la
/// papelera o es de otro cliente, la respuesta es la misma.
pub async fn leer(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    ahora: SystemTime,
) -> Result<Mapa, AppError> {
    let clientes = FiltroDeCliente::para(usuario, None);
    let ahora = segundos(ahora);
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let Some(fila) = mapa::viaje(&mut tx, ahora, id, &clientes).await? else {
        exigir_acceso(&mut tx).await?;
        return Err(AppError::NoEncontrado);
    };
    let traza = mapa::traza(&mut tx, ahora, id, &clientes).await?;
    let lugares = LugaresDelTramo::from(fila.lugares);
    let recorrido = Medidas::from(fila.medidas).calcular(ahora);
    let eta = instantes(tx.conexion(), &[recorrido.eta_segundos])
        .await?
        .pop()
        .flatten();
    tx.commit().await?;
    let falta_recorrer = fila
        .estado
        .parse::<EstadoViaje>()
        .is_ok_and(|estado| matches!(estado, EstadoViaje::Planificado | EstadoViaje::EnCurso));
    Ok(Mapa {
        viaje_id: fila.id,
        folio: fila.folio,
        economico: fila.economico,
        estado: fila.estado,
        con_retraso: fila.con_retraso,
        tramo_programado: if falta_recorrer {
            lugares.por_recorrer(&recorrido)
        } else {
            Vec::new()
        },
        traza_real: traza.into_iter().map(|(lng, lat)| [lng, lat]).collect(),
        lugares,
        recorrido,
        eta,
    })
}
