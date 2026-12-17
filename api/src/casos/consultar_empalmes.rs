//! Caso de uso: los viajes activos que ocupan una unidad o un operador en un
//! intervalo (specs/migracion-portal-cliente, R28). Es orientativa: cada
//! escritura lo vuelve a comprobar con sus bloqueos tomados.

use sqlx::PgPool;

use crate::db;
use crate::db::programacion::{self, Empalme};
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::horarios::{Instante, Ocupacion};
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::{AppError, Recurso};

pub struct Consulta {
    pub unidad: i64,
    /// Si no viene, el asignado a la unidad.
    pub operador: Option<i64>,
    pub inicio: Instante,
    pub fin: Instante,
    pub excluir_viaje: Option<i64>,
}

/// 404 si la unidad o el operador no está activo o el usuario no puede verlo.
pub async fn consultar_empalmes(
    pool: &PgPool,
    usuario: &Usuario,
    consulta: &Consulta,
) -> Result<Vec<Empalme>, AppError> {
    let clientes = FiltroDeCliente::para(usuario, None);
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let unidad = db::unidades::leer(&mut tx, consulta.unidad, &clientes)
        .await?
        .filter(|unidad| unidad.activo)
        .ok_or(AppError::NoEncontradoDe(Recurso::Unidad))?;
    let operador = match consulta.operador {
        Some(id) => Some(
            db::operadores::leer(&mut tx, id, &clientes)
                .await?
                .filter(|operador| operador.activo && operador.cliente_id == unidad.cliente_id)
                .ok_or(AppError::NoEncontradoDe(Recurso::Operador))?
                .id,
        ),
        None => unidad.operador_id,
    };
    let intervalo = Ocupacion {
        desde: consulta.inicio,
        hasta: consulta.fin,
        completa: true,
    };
    let empalmes = programacion::empalmes(
        &mut tx,
        Some(unidad.id),
        operador,
        &intervalo,
        consulta.excluir_viaje,
    )
    .await?;
    tx.commit().await?;
    Ok(empalmes)
}
