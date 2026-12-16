//! migracion-lectura-viajes, R5–R12: el listado de viajes sobre el escenario
//! de las fotografías, con el reloj de la API en la fecha ancla
//! (2026-12-11 12:00 -06:00).
//!
//! Viajes visibles para monitoreo en el escenario: 1, 2, 3, 4, 5, 6, 9 y 10
//! (7 y 8 están en la papelera y 11 es de una unidad inactiva).
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::lectura::{ADMIN, Api, escenario};
use serde_json::Value;
use sqlx::PgPool;

/// Los viajes visibles para monitoreo, por id.
const VISIBLES: &[i64] = &[1, 2, 3, 4, 5, 6, 9, 10];

async fn sql(pool: &PgPool, texto: &'static str) {
    sqlx::raw_sql(texto)
        .execute(pool)
        .await
        .unwrap_or_else(|e| panic!("{texto}: {e}"));
}

/// Los ids de `viajes`, en el orden de la respuesta.
fn ids(cuerpo: &Value) -> Vec<i64> {
    cuerpo["viajes"]
        .as_array()
        .unwrap_or_else(|| panic!("sin viajes: {cuerpo}"))
        .iter()
        .map(|viaje| viaje["id"].as_i64().unwrap())
        .collect()
}

/// Los ids de los viajes de `ruta` como admin, en orden.
async fn ids_de(api: &Api, ruta: &str) -> Vec<i64> {
    ids(&api.ok(ruta, ADMIN).await)
}

/// Los ids de los viajes de `ruta` como admin, ordenados por id.
async fn conjunto_de(api: &Api, ruta: &str) -> Vec<i64> {
    let mut ids = ids_de(api, ruta).await;
    ids.sort_unstable();
    ids
}

/// El viaje `id` de la respuesta.
fn viaje(cuerpo: &Value, id: i64) -> &Value {
    cuerpo["viajes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|viaje| viaje["id"].as_i64() == Some(id))
        .unwrap_or_else(|| panic!("falta el viaje {id}: {cuerpo}"))
}

// ── R6 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_solo_viajes_y_tramos_visibles_en_listado_conteos_filtros_y_orden(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;

    // Papelera (7, 8) y unidad inactiva (11) fuera; tramos cancelados (15)
    // y en la papelera (16) fuera.
    let cuerpo = api
        .ok("/api/v2/viajes?limite=500&incluir_resumen=true", ADMIN)
        .await;
    let mut vistos = ids(&cuerpo);
    vistos.sort_unstable();
    assert_eq!(vistos, VISIBLES);
    assert_eq!(cuerpo["total"], 8);
    assert_eq!(cuerpo["resumen"]["total"], 8);
    let seis = viaje(&cuerpo, 6);
    assert_eq!(seis["total_tramos"], 1);
    let tramos_del_seis: Vec<i64> = seis["tramos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_i64().unwrap())
        .collect();
    assert_eq!(tramos_del_seis, [14]);
    let facetas: Vec<(String, i64)> = cuerpo["facetas"]["unidades"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["economico"].as_str().unwrap().to_owned(),
                f["viajes"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        facetas,
        [
            ("LB-201".to_owned(), 2),
            ("LB-202".to_owned(), 1),
            ("TN-101".to_owned(), 3),
            ("TN-102".to_owned(), 2),
        ]
    );

    // Un texto que solo está en tramos que no son visibles no encuentra su
    // viaje: «Zacatecas» está en los tramos 15 (cancelado) y 16 (papelera)
    // del viaje 6 y en los tramos 9 y 10 del viaje 4.
    assert_eq!(conjunto_de(&api, "/api/v2/viajes?q=zacatecas").await, [4]);
    assert_eq!(
        conjunto_de(&api, "/api/v2/viajes?q=zacatecas&incluir_cancelados=true").await,
        [4, 6]
    );

    // El tramo en la papelera no adelanta el orden de salida del viaje 6.
    sql(
        &pool,
        "UPDATE viaje_tramos SET salida_patio = '2026-12-01 00:00:00-06' WHERE id = 16",
    )
    .await;
    assert_eq!(
        ids_de(&api, "/api/v2/viajes?orden=salida_asc").await,
        [4, 3, 10, 2, 5, 6, 1, 9]
    );

    // Un cliente inactivo se va con sus viajes; un viaje sin tramos
    // visibles, también.
    sql(
        &pool,
        "UPDATE clientes SET activo = false WHERE id = 1; \
         UPDATE viaje_tramos SET estado = 'cancelado' WHERE id = 14;",
    )
    .await;
    let cuerpo = api.ok("/api/v2/viajes?incluir_resumen=true", ADMIN).await;
    assert_eq!(ids(&cuerpo), [5, 3]);
    assert_eq!(cuerpo["total"], 2);
    assert_eq!(cuerpo["resumen"]["total"], 2);
    assert_eq!(cuerpo["facetas"]["unidades"].as_array().unwrap().len(), 1);
}
