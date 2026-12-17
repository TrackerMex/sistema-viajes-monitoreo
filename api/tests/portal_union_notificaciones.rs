//! Unión 15+12: un viaje creado por el portal (`cliente_editor`) lo detecta
//! la tarea de planificaciones y la campana de monitoreo lo lista una sola
//! vez (migracion-portal-cliente + migracion-notificaciones).
#![allow(clippy::unwrap_used)]

mod comun;

use std::time::{Duration, UNIX_EPOCH};

use comun::lectura::MONITORISTA;
use comun::portal::{Envio, esperar};
use comun::programar::{HOY, JUAN, UNIDAD, jornada, montar, viaje};
use sqlx::PgPool;
use tracker_api::casos::notificaciones::detectar_planificaciones;
use tracker_api::domain::horarios::segundos_de;

async fn detectar(pool: &PgPool) -> i64 {
    // El «ahora» fijo con el que monta `comun::programar` (2026-12-16 12:00 CDMX).
    let segundos = segundos_de("2026-12-16T12:00:00-06:00").unwrap();
    detectar_planificaciones(pool, UNIX_EPOCH + Duration::from_secs(segundos as u64))
        .await
        .unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn union_un_viaje_del_portal_aparece_una_sola_vez_en_la_campana(pool: PgPool) {
    let api = montar(&pool).await;
    // Primera pasada: fija la referencia histórica como hace la tarea real.
    assert_eq!(detectar(&pool).await, 0);

    // El editor crea el viaje por la ruta real del portal (15).
    let creado = esperar(
        &api,
        Envio::alta("viajes", viaje("TN-1", UNIDAD, JUAN, vec![jornada(HOY)])),
        201,
    )
    .await;
    assert_eq!(creado["viaje"]["folio"], "TN-1");

    // El detector lo toma como candidato y la campana lo lista una vez.
    assert_eq!(detectar(&pool).await, 1);
    let lista = api
        .ok("/api/v2/notificaciones/planificaciones", MONITORISTA)
        .await;
    let lotes = lista["notificaciones"].as_array().unwrap();
    assert_eq!(lotes.len(), 1, "{lista}");
    assert_eq!(lotes[0]["viajes_nuevos"], 1, "{lista}");
    assert!(!lotes[0]["cliente"].as_str().unwrap().is_empty(), "{lista}");

    // Otra pasada no lo duplica: sigue habiendo un solo lote y un viaje.
    assert_eq!(detectar(&pool).await, 0);
    let lista = api
        .ok("/api/v2/notificaciones/planificaciones", MONITORISTA)
        .await;
    let lotes = lista["notificaciones"].as_array().unwrap();
    assert_eq!(lotes.len(), 1, "{lista}");
    assert_eq!(lotes[0]["total_viajes"], 1, "{lista}");
    assert_eq!(lotes[0]["creador"], "Eva Editora", "{lista}");
}
