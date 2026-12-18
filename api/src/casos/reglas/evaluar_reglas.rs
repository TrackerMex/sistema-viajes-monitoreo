//! El job del motor (R4–R8): cada 60 s, como `tracker_servicio` y sin
//! `SET LOCAL ROLE tracker_app`, toma el lado compartido del bloqueo de fase,
//! relee la capacidad y, si está encendida, evalúa las reglas activas y
//! aplica sus disparos (crear los nuevos, resolver los limpiados). Un
//! `pg_try_advisory_xact_lock` propio serializa las pasadas entre réplicas:
//! quien no lo obtiene omite sin error.

use std::time::SystemTime;

use sqlx::PgPool;

use crate::casos::reglas::emitir;
use crate::db::{alertas, fase, formato::segundos, reglas};
use crate::domain::reglas::{ConfigRegla, evaluar};
use crate::error::AppError;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResultadoPasada {
    pub creadas: i64,
    pub resueltas: i64,
}

const CLAVE_MOTOR: i64 = 0x006d_6f74_6f72; // «motor», sin colisión con trackfas

pub async fn evaluar_reglas(pool: &PgPool, ahora: SystemTime) -> Result<ResultadoPasada, AppError> {
    let mut tx = pool.begin().await?;
    match fase::confirmar_escritura(&mut tx).await {
        Ok(()) => (),
        // R8 (lado del job): con la capacidad apagada no corre nada.
        Err(AppError::SoloLectura) => return Ok(ResultadoPasada::default()),
        Err(error) => return Err(error),
    }
    let obtenido: bool = sqlx::query_scalar("SELECT pg_try_advisory_xact_lock($1)")
        .bind(CLAVE_MOTOR)
        .fetch_one(&mut *tx)
        .await?;
    if !obtenido {
        return Ok(ResultadoPasada::default());
    }

    let configs: Vec<ConfigRegla> = reglas::listar(&mut *tx)
        .await?
        .into_iter()
        .map(|r| ConfigRegla {
            clave: r.clave,
            umbral: r.umbral,
            activa: r.activa,
            severidad: r.severidad,
        })
        .collect();
    let entradas = alertas::entradas(&mut *tx).await?;
    let disparos = evaluar(&configs, &entradas, segundos(ahora) as i64);
    let creadas = alertas::aplicar_disparos(&mut tx, &disparos).await?;
    let activas = alertas::activas(&mut *tx).await?;
    let resueltas = alertas::resolver_limpias(&mut tx, &activas, &disparos).await?;
    alertas::limpiar_supresiones(&mut tx, &disparos).await?;
    let cantidad_creadas = creadas.len() as i64;
    let cantidad_resueltas = resueltas.len() as i64;
    tx.commit().await?;

    // SSE (R17): se emite tras confirmar, nunca dentro de la transacción.
    for (alerta_id, accion_id, disparo) in &creadas {
        emitir(
            pool,
            "alerta",
            Some(*alerta_id),
            *accion_id,
            disparo.viaje_id,
            None,
        )
        .await;
    }
    for alerta in &resueltas {
        emitir(pool, "alerta", Some(alerta.id), None, None, None).await;
    }
    Ok(ResultadoPasada {
        creadas: cantidad_creadas,
        resueltas: cantidad_resueltas,
    })
}

/// R4 (tolerancia): una pasada que falla por la base deja su traza y el
/// servidor sigue; la siguiente corrida es al minuto siguiente.
pub async fn pasada_periodica(pool: &PgPool, ahora: SystemTime) {
    if let Err(error) = evaluar_reglas(pool, ahora).await {
        tracing::warn!(
            codigo = error.codigo(),
            "falló la pasada del motor de reglas"
        );
    }
}
