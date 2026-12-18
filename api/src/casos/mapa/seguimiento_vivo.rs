//! Caso de uso: las unidades activas con su última posición
//! (specs/mapa-en-vivo, R4 y R5).

use std::time::SystemTime;

use sqlx::PgPool;

use super::exigir_acceso;
use crate::db::formato::{instantes, segundos};
use crate::db::mapa;
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::mapa::{Medidas, Recorrido};
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::AppError;

/// El viaje en curso de una unidad.
#[derive(Debug, Clone, PartialEq)]
pub struct ViajeEnCurso {
    pub id: i64,
    pub folio: String,
    pub con_retraso: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Unidad {
    pub id: i64,
    pub economico: String,
    pub cliente_id: i64,
    pub cliente: String,
    pub operador: Option<String>,
    pub viaje: Option<ViajeEnCurso>,
    pub recorrido: Recorrido,
    pub eta: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnVivo {
    pub unidades: Vec<Unidad>,
    pub actualizado_at: String,
}

/// Todas las unidades activas que puede ver `usuario`, con o sin viaje y con o
/// sin GPS.
pub async fn leer(pool: &PgPool, usuario: &Usuario, ahora: SystemTime) -> Result<EnVivo, AppError> {
    let clientes = FiltroDeCliente::para(usuario, None);
    let ahora = segundos(ahora);
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let filas = mapa::unidades(&mut tx, ahora, &clientes).await?;
    if filas.is_empty() {
        exigir_acceso(&mut tx).await?;
    }
    let mut unidades: Vec<Unidad> = filas
        .into_iter()
        .map(|fila| {
            let viaje = fila
                .viaje_id
                .zip(fila.folio)
                .map(|(id, folio)| ViajeEnCurso {
                    id,
                    folio,
                    con_retraso: fila.con_retraso,
                });
            Unidad {
                id: fila.id,
                economico: fila.economico,
                cliente_id: fila.cliente_id,
                cliente: fila.cliente,
                operador: fila.operador,
                viaje,
                recorrido: Medidas::from(fila.medidas).calcular(ahora),
                eta: None,
            }
        })
        .collect();

    // Una sola consulta da formato a todas las ETA y a «ahora», que va al final.
    let mut por_formatear: Vec<Option<i64>> = unidades
        .iter()
        .map(|unidad| unidad.recorrido.eta_segundos)
        .collect();
    por_formatear.push(Some(ahora.floor() as i64));
    let mut instantes = instantes(tx.conexion(), &por_formatear).await?;
    tx.commit().await?;
    let actualizado_at = instantes.pop().flatten().ok_or(AppError::Interno)?;
    for (unidad, eta) in unidades.iter_mut().zip(instantes) {
        unidad.eta = eta;
    }
    Ok(EnVivo {
        unidades,
        actualizado_at,
    })
}
