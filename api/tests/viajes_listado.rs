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

use std::collections::BTreeMap;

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

/// Todos los tramos de la respuesta, por id.
fn tramos(cuerpo: &Value) -> BTreeMap<i64, Value> {
    cuerpo["viajes"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|viaje| viaje["tramos"].as_array().unwrap().clone())
        .map(|tramo| (tramo["id"].as_i64().unwrap(), tramo))
        .collect()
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

// ── R10 ─────────────────────────────────────────────────────────────────

/// `con_retraso` de cada tramo y de cada viaje con `incluir_cancelados`.
async fn retrasos(api: &Api) -> (BTreeMap<i64, bool>, BTreeMap<i64, bool>) {
    let cuerpo = api
        .ok("/api/v2/viajes?limite=500&incluir_cancelados=true", ADMIN)
        .await;
    let de_tramos = tramos(&cuerpo)
        .into_iter()
        .map(|(id, tramo)| (id, tramo["con_retraso"].as_bool().unwrap()))
        .collect();
    let de_viajes = cuerpo["viajes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            (
                v["id"].as_i64().unwrap(),
                v["con_retraso"].as_bool().unwrap(),
            )
        })
        .collect();
    (de_tramos, de_viajes)
}

fn con_retraso(banderas: &BTreeMap<i64, bool>) -> Vec<i64> {
    banderas
        .iter()
        .filter(|(_, retraso)| **retraso)
        .map(|(id, _)| *id)
        .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_cada_condicion_del_retraso_con_el_reloj_de_la_api(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;

    // Con el reloj en la fecha ancla: el tramo 4 salió tarde (a), el 6 y el
    // 20 descargaron tarde (c), el 12 salió tarde (a). El 5 sale a las 19:00
    // y con el reloj del sistema (días después) ya estaría retrasado. El 3
    // salió tarde pero está completado (a no aplica). Los tramos 9 y 11 del
    // viaje 4 descargaron tarde, pero el viaje está cancelado.
    let (de_tramos, de_viajes) = retrasos(&api).await;
    assert_eq!(con_retraso(&de_tramos), [4, 6, 9, 11, 12, 20]);
    assert_eq!(con_retraso(&de_viajes), [2, 3, 5, 10]);
    assert!(!de_viajes[&4], "el viaje 4 está cancelado");

    sql(
        &pool,
        "-- (a) sin real: «ahora» ya pasó la salida a patio del tramo 5.
         UPDATE viaje_tramos SET salida_patio = '2026-12-11 11:00:00-06' WHERE id = 5;
         -- (a) falsa y (b) por su real: el tramo 12 salió antes, cargó tarde.
         UPDATE viaje_tramos SET salida_patio_real = '2026-12-11 07:55:00-06' WHERE id = 12;
         -- (a) y (b) falsas: el tramo 4 salió y cargó a tiempo.
         UPDATE viaje_tramos SET salida_patio_real = '2026-12-11 11:50:00-06',
           cita_carga_real = '2026-12-11 12:55:00-06' WHERE id = 4;
         -- (b) no aplica a un tramo pendiente, aunque su cita ya pasó.
         UPDATE viaje_tramos SET cita_carga = '2026-12-11 11:00:00-06' WHERE id = 13;
         -- (c) sin real: la descarga del tramo 1 ya pasó.
         UPDATE viaje_tramos SET descarga_programada = '2026-12-11 11:00:00-06' WHERE id = 1;
         -- (d) sin real: el regreso a origen del tramo 14 ya pasó.
         UPDATE viaje_tramos SET regreso_origen_programado = '2026-12-11 11:00:00-06'
          WHERE id = 14;
         -- (d) no aplica sin requiere_regreso_origen.
         UPDATE viaje_tramos SET requiere_regreso_origen = false,
           regreso_origen_programado = '2026-12-11 11:00:00-06' WHERE id = 2;
         -- Un tramo cancelado nunca está retrasado.
         UPDATE viaje_tramos SET descarga_programada = '2026-12-11 11:00:00-06' WHERE id = 15;",
    )
    .await;
    let (de_tramos, de_viajes) = retrasos(&api).await;
    assert_eq!(con_retraso(&de_tramos), [1, 5, 6, 9, 11, 12, 14, 20]);
    assert!(
        de_tramos.contains_key(&15),
        "el tramo 15 se lista con incluir_cancelados"
    );
    assert_eq!(con_retraso(&de_viajes), [1, 2, 3, 5, 6, 10]);

    // Filtro, orden y resumen usan la misma regla.
    assert_eq!(
        conjunto_de(&api, "/api/v2/viajes?con_retraso=true").await,
        [1, 2, 3, 5, 6, 10]
    );
    let resumen = &api.ok("/api/v2/viajes?incluir_resumen=true", ADMIN).await["resumen"];
    assert_eq!(resumen["en_curso_con_retraso"], 2);
    assert_eq!(resumen["completados_con_retraso"], 2);
    // Orden «incidencias»: con incidencias 2, 3 y 5 (todos con retraso);
    // sin ellas, con retraso primero (1, 6, 10) y luego 9 y 4.
    assert_eq!(
        ids_de(&api, "/api/v2/viajes?orden=incidencias").await,
        [5, 2, 3, 1, 6, 10, 9, 4]
    );
}

// ── R7 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_cada_filtro_por_separado_y_todos_a_la_vez(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let casos: &[(&str, &[i64])] = &[
        ("clientes=2", &[3, 5, 6]),
        ("clientes=1", &[1, 2, 4, 9, 10]),
        ("clientes=1,2", VISIBLES),
        ("unidad=1", &[1, 4, 9]),
        ("desde=2026-12-11", &[1, 2, 5, 6, 9]),
        ("hasta=2026-12-10", &[3, 4, 10]),
        ("desde=2026-12-11&hasta=2026-12-11", &[2, 5, 6]),
        ("estado=en_curso", &[2, 5]),
        ("estado=completado", &[3, 10]),
        ("estado=cancelado", &[4]),
        // Sin mayúsculas ni acentos: cliente, instrucciones de un tramo,
        // placas, operador de la unidad, folio y lugar de un tramo.
        ("q=bajio", &[3, 5, 6]),
        ("q=BAJ%C3%8DO", &[3, 5, 6]),
        ("q=anden", &[2, 5]),
        ("q=gto2015", &[3, 5]),
        ("q=CARLOS", &[3, 5]),
        ("q=tn-0102", &[2]),
        ("q=cedis", &[1]),
        // Los comodines de LIKE son caracteres.
        ("q=%25", &[]),
        ("q=_", &[]),
        ("q=%5C", &[]),
        ("monitorista=geo-01", &[2, 10]),
        ("monitorista=%20GEO-03%20", &[4]),
        ("solo_activos=true", &[1, 2, 5, 6, 9]),
        ("solo_activos=false", VISIBLES),
        ("con_incidencias=true", &[2, 3, 5]),
        ("con_retraso=true", &[2, 3, 5, 10]),
        ("incluir_cancelados=false", VISIBLES),
        (
            "clientes=1&unidad=2&desde=2026-12-10&hasta=2026-12-11&q=qro\
             &monitorista=geo-01&con_retraso=true&con_incidencias=false",
            &[2, 10],
        ),
        (
            "clientes=1&unidad=2&desde=2026-12-10&hasta=2026-12-11&q=qro\
             &monitorista=geo-01&con_retraso=true&estado=completado",
            &[10],
        ),
        ("estado=completado&solo_activos=true", &[]),
    ];
    for (filtros, esperados) in casos {
        assert_eq!(
            conjunto_de(&api, &format!("/api/v2/viajes?{filtros}")).await,
            *esperados,
            "{filtros}"
        );
    }

    sql(
        &pool,
        r"UPDATE viaje_tramos SET instrucciones = 'Cargar 100% _rápido_ \ sin escalas'
           WHERE id = 19;
          UPDATE viaje_tramos SET operador_monitoreo = ' geo-02 ' WHERE id = 12;
          UPDATE viajes SET fecha_fin = NULL WHERE id IN (9, 10);",
    )
    .await;
    let casos: &[(&str, &[i64])] = &[
        ("q=%25", &[9]),
        ("q=_", &[9]),
        ("q=%5C", &[9]),
        ("q=0%25%20_r", &[9]),
        ("monitorista=GEO-02", &[3, 5]),
        // Sin fecha_fin, `desde` mira fecha_inicio.
        ("desde=2026-12-11", &[1, 2, 5, 6, 9]),
        ("desde=2026-12-10", &[1, 2, 5, 6, 9, 10]),
    ];
    for (filtros, esperados) in casos {
        assert_eq!(
            conjunto_de(&api, &format!("/api/v2/viajes?{filtros}")).await,
            *esperados,
            "{filtros}"
        );
    }

    // Un viaje cancelado sin tramos visibles solo sale con
    // incluir_cancelados=true.
    sql(
        &pool,
        "UPDATE viajes SET estado = 'cancelado' WHERE id = 9;
         UPDATE viaje_tramos SET eliminado_at = '2026-12-11 10:00:00-06' WHERE id = 19;",
    )
    .await;
    assert_eq!(
        conjunto_de(&api, "/api/v2/viajes?estado=cancelado").await,
        [4]
    );
    assert_eq!(
        conjunto_de(
            &api,
            "/api/v2/viajes?estado=cancelado&incluir_cancelados=true"
        )
        .await,
        [4, 9]
    );
}

// ── R8 ──────────────────────────────────────────────────────────────────

/// Cada orden con los ids que espera, y que la respuesta diga cuál aplicó.
async fn assert_ordenes(api: &Api, esperados: &[(&str, [i64; 8])]) {
    for (orden, ids_esperados) in esperados {
        let cuerpo = api
            .ok(&format!("/api/v2/viajes?orden={orden}"), ADMIN)
            .await;
        assert_eq!(ids(&cuerpo), ids_esperados, "orden={orden}");
        assert_eq!(cuerpo["orden"], *orden);
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_cinco_ordenes_con_sus_desempates_y_el_id_al_final(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;

    // Sin `orden`: reciente.
    let cuerpo = api.ok("/api/v2/viajes", ADMIN).await;
    assert_eq!(cuerpo["orden"], "reciente");
    assert_eq!(ids(&cuerpo), [9, 1, 2, 6, 5, 10, 3, 4]);
    assert_ordenes(
        &api,
        &[
            ("reciente", [9, 1, 2, 6, 5, 10, 3, 4]),
            ("salida_asc", [4, 3, 10, 2, 5, 6, 1, 9]),
            ("salida_desc", [9, 1, 6, 5, 2, 10, 3, 4]),
            ("estado", [5, 2, 9, 1, 6, 10, 3, 4]),
            ("incidencias", [5, 2, 3, 10, 9, 1, 6, 4]),
        ],
    )
    .await;

    // Empates: 6 y 2 con el mismo inicio y created_at; 3 (con retraso) y 4
    // con la misma salida; 2 (con una incidencia) y 10 con la misma salida
    // y retraso; 9 (creado antes) y 1 con la misma salida, sin retraso ni
    // incidencias. Las incidencias del tramo cancelado 15 no cuentan.
    sql(
        &pool,
        "UPDATE viajes SET created_at = '2026-12-11 12:00:00-06' WHERE id = 6;
         UPDATE viaje_tramos SET salida_patio = '2026-12-12 06:00:00-06' WHERE id = 19;
         UPDATE viaje_tramos SET salida_patio = '2026-12-09 06:00:00-06' WHERE id IN (8, 9);
         UPDATE viaje_tramos SET salida_patio = '2026-12-11 05:00:00-06' WHERE id = 20;
         INSERT INTO viaje_incidencias (viaje_id, tramo_id, tipo, severidad, fecha) VALUES
           (6, 15, 'Retén', 'alta', '2026-12-11 09:00:00-06'),
           (6, 15, 'Retén', 'alta', '2026-12-11 09:10:00-06');",
    )
    .await;
    assert_ordenes(
        &api,
        &[
            ("reciente", [9, 1, 6, 2, 5, 10, 3, 4]),
            ("salida_asc", [3, 4, 2, 10, 5, 6, 9, 1]),
            ("salida_desc", [9, 1, 6, 5, 2, 10, 3, 4]),
            ("estado", [5, 2, 9, 1, 6, 10, 3, 4]),
            ("incidencias", [5, 2, 3, 10, 9, 1, 6, 4]),
        ],
    )
    .await;

    // Con todo empatado entre 1 y 9, decide el id.
    sql(
        &pool,
        "UPDATE viajes SET created_at = '2026-12-11 12:00:00-06' WHERE id = 9;",
    )
    .await;
    assert_ordenes(&api, &[("salida_asc", [3, 4, 2, 10, 5, 6, 1, 9])]).await;
}

// ── R9 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_cada_viaje_una_sola_vez_en_las_paginas_de_los_cinco_ordenes(pool: PgPool) {
    escenario(&pool).await;
    // Con empates en cada orden (los de R8).
    sql(
        &pool,
        "UPDATE viajes SET created_at = '2026-12-11 12:00:00-06' WHERE id IN (6, 9);
         UPDATE viaje_tramos SET salida_patio = '2026-12-12 06:00:00-06' WHERE id = 19;
         UPDATE viaje_tramos SET salida_patio = '2026-12-09 06:00:00-06' WHERE id IN (8, 9);
         UPDATE viaje_tramos SET salida_patio = '2026-12-11 05:00:00-06' WHERE id = 20;",
    )
    .await;
    let api = Api::nueva(pool).await;

    let cuerpo = api.ok("/api/v2/viajes", ADMIN).await;
    assert_eq!(
        (&cuerpo["limite"], &cuerpo["pagina"]),
        (&50.into(), &1.into())
    );
    assert_eq!(cuerpo["total"], 8);

    for orden in [
        "reciente",
        "salida_asc",
        "salida_desc",
        "estado",
        "incidencias",
    ] {
        let todos = ids_de(&api, &format!("/api/v2/viajes?orden={orden}&limite=500")).await;
        assert_eq!(todos.len(), 8);
        for limite in 1..=3_usize {
            let mut recorridos = Vec::new();
            for pagina in 1.. {
                let cuerpo = api
                    .ok(
                        &format!("/api/v2/viajes?orden={orden}&limite={limite}&pagina={pagina}"),
                        ADMIN,
                    )
                    .await;
                assert_eq!(cuerpo["total"], 8, "{orden} {limite} {pagina}");
                assert_eq!(cuerpo["limite"], limite);
                assert_eq!(cuerpo["pagina"], pagina);
                let de_la_pagina = ids(&cuerpo);
                let inicio = ((pagina - 1) * limite).min(todos.len());
                let fin = (pagina * limite).min(todos.len());
                assert_eq!(
                    de_la_pagina,
                    todos[inicio..fin],
                    "{orden} {limite} {pagina}"
                );
                if de_la_pagina.is_empty() {
                    break;
                }
                recorridos.extend(de_la_pagina);
            }
            assert_eq!(recorridos, todos, "{orden} con limite {limite}");
        }
    }

    // Más allá del final: 200, sin viajes y el mismo total.
    let cuerpo = api.ok("/api/v2/viajes?pagina=10000", ADMIN).await;
    assert_eq!(ids(&cuerpo), Vec::<i64>::new());
    assert_eq!(cuerpo["total"], 8);
}

// ── R5 ──────────────────────────────────────────────────────────────────

fn llaves(valor: &Value) -> Vec<String> {
    let mut llaves: Vec<String> = valor.as_object().unwrap().keys().cloned().collect();
    llaves.sort_unstable();
    llaves
}

fn ordenadas(llaves: &[&str]) -> Vec<String> {
    let mut llaves: Vec<String> = llaves.iter().map(|llave| (*llave).to_owned()).collect();
    llaves.sort_unstable();
    llaves
}

const CAMPOS_DEL_VIAJE: &[&str] = &[
    "id",
    "folio",
    "cliente_id",
    "cliente_nombre",
    "unidad_id",
    "economico",
    "placas",
    "operador",
    "telefonos",
    "equipos",
    "fecha_inicio",
    "fecha_fin",
    "es_multi_dia",
    "estado",
    "notas",
    "total_tramos",
    "tramos_completados",
    "primera_salida",
    "ultima_descarga",
    "con_retraso",
    "con_incidencias",
    "created_at",
    "updated_at",
];

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_forma_del_listado_y_campos_de_cada_viaje(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;

    let cuerpo = api.ok("/api/v2/viajes", ADMIN).await;
    assert_eq!(
        llaves(&cuerpo),
        ordenadas(&["viajes", "total", "pagina", "limite", "orden"])
    );
    let mut con_tramos = CAMPOS_DEL_VIAJE.to_vec();
    con_tramos.push("tramos");
    for viaje in cuerpo["viajes"].as_array().unwrap() {
        assert_eq!(llaves(viaje), ordenadas(&con_tramos), "{viaje}");
    }

    // De la unidad y agregados de sus tramos visibles.
    let dos = viaje(&cuerpo, 2);
    assert_eq!(dos["folio"], "TN-0102");
    assert_eq!(dos["cliente_id"], 1);
    assert_eq!(dos["cliente_nombre"], "Transportes del Norte");
    assert_eq!(dos["unidad_id"], 2);
    assert_eq!(dos["economico"], "TN-102");
    assert_eq!(dos["placas"], "QRT1023");
    assert_eq!(dos["operador"], "Luis Hernández Soto");
    assert_eq!(dos["telefonos"], "4427654321, 4421112233");
    assert_eq!(dos["equipos"], "GPS-88911");
    assert_eq!(dos["estado"], "en_curso");
    assert_eq!(dos["notas"], "Reparto local en tres tramos");
    assert_eq!(dos["total_tramos"], 3);
    assert_eq!(dos["tramos_completados"], 1);
    assert_eq!(dos["primera_salida"], "2026-12-11T05:00:00-06:00");
    assert_eq!(dos["ultima_descarga"], "2026-12-11T23:00:00-06:00");
    assert_eq!(dos["con_retraso"], true);
    assert_eq!(dos["con_incidencias"], true);
    let tramos_del_dos: Vec<i64> = dos["tramos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["tramo_numero"].as_i64().unwrap())
        .collect();
    assert_eq!(tramos_del_dos, [1, 2, 3]);

    // Solo el tramo visible del 6 cuenta; multi día; unidad sin teléfonos.
    let seis = viaje(&cuerpo, 6);
    assert_eq!(seis["total_tramos"], 1);
    assert_eq!(seis["tramos_completados"], 0);
    assert_eq!(seis["primera_salida"], "2026-12-11T20:00:00-06:00");
    assert_eq!(seis["ultima_descarga"], "2026-12-12T02:00:00-06:00");
    assert_eq!(seis["es_multi_dia"], true);
    assert_eq!(seis["telefonos"], Value::Null);
    assert_eq!(seis["notas"], Value::Null);
    assert_eq!(seis["con_incidencias"], false);

    let cuatro = viaje(&cuerpo, 4);
    assert_eq!(cuatro["estado"], "cancelado");
    assert_eq!(
        (&cuatro["total_tramos"], &cuatro["tramos_completados"]),
        (&4.into(), &4.into())
    );
    assert_eq!(cuatro["fecha_inicio"], "2026-12-08");
    assert_eq!(cuatro["fecha_fin"], "2026-12-09");

    // created_at y updated_at tal como están guardados (el 10 se guardó
    // con la hora UTC en el PHP).
    let diez = viaje(&cuerpo, 10);
    assert_eq!(diez["created_at"], "2026-12-11T18:00:00-06:00");
    assert_eq!(diez["updated_at"], "2026-12-11T18:00:00-06:00");

    // con_tramos=false: sin el campo, lo demás igual.
    let sin_tramos = api.ok("/api/v2/viajes?con_tramos=false", ADMIN).await;
    assert_eq!(ids(&sin_tramos), ids(&cuerpo));
    for viaje in sin_tramos["viajes"].as_array().unwrap() {
        assert_eq!(llaves(viaje), ordenadas(CAMPOS_DEL_VIAJE), "{viaje}");
    }
    assert_eq!(viaje(&sin_tramos, 2)["total_tramos"], 3);
}
