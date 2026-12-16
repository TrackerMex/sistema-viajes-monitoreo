//! migracion-lectura-viajes, R19–R21: aislamiento por cliente de las rutas
//! de lectura, con el filtro explícito de la consulta y con RLS.
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::lectura::{
    ADMIN, Api, BAJIO, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_DOS_CLIENTES, LECTOR_NORTE, NORTE,
    escenario,
};
use serde_json::Value;
use sqlx::PgPool;
use tracker_api::db::despachos::FiltrosDeDespachos;
use tracker_api::db::seguimiento::FiltrosDeSeguimiento;
use tracker_api::db::sesion::{transaccion_de_lectura, transaccion_de_usuario};
use tracker_api::db::{despachos, origen_destino, seguimiento, unidades, viajes};
use tracker_api::domain::paginacion::Paginacion;
use tracker_api::domain::roles::{Rol, Usuario};
use tracker_api::domain::viajes::{ConsultaDeViajes, FiltroDeCliente, FiltrosDeViajes};

fn lector(id: i64, clientes: &[i64]) -> Usuario {
    Usuario {
        id,
        rol: Rol::ClienteLector,
        clientes: clientes.to_vec(),
    }
}

async fn sql(pool: &PgPool, texto: &'static str) {
    sqlx::raw_sql(texto)
        .execute(pool)
        .await
        .unwrap_or_else(|e| panic!("{texto}: {e}"));
}

/// Ids que `usuario` ve de `tabla` sin ningún filtro: solo RLS.
async fn ids_por_rls(pool: &PgPool, usuario: &Usuario, tabla: &str) -> Vec<i64> {
    let mut tx = transaccion_de_usuario(pool, usuario).await.unwrap();
    let consulta = match tabla {
        "seguimiento_despacho" => "SELECT id FROM seguimiento_despacho ORDER BY id",
        "despacho_origen_destino" => "SELECT id FROM despacho_origen_destino ORDER BY id",
        "seguimiento_incidencias" => {
            "SELECT seguimiento_id FROM seguimiento_incidencias ORDER BY 1"
        }
        otra => panic!("tabla sin consulta: {otra}"),
    };
    let ids = sqlx::query_scalar(consulta)
        .fetch_all(tx.conexion())
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    ids
}

// ── R21 ─────────────────────────────────────────────────────────────────

/// En el escenario, seguimiento: 1 (cliente 1), 2 (cliente 2), 3 (sin
/// cliente, despacho 12 del cliente 2) y 4 (sin cliente ni despacho).
/// Origen-destino, todos sin cliente: 1 (TN-0102 de hoy, despacho 3 del
/// cliente 1), 2 (LB-0201 de hace 2 días, despacho 6 del cliente 2) y 3
/// (ZZ-0001, sin despacho).
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_un_cliente_ve_seguimiento_y_origen_destino_por_su_despacho(pool: PgPool) {
    escenario(&pool).await;

    let bajio = lector(LECTOR_BAJIO, &[2]);
    assert_eq!(
        ids_por_rls(&pool, &bajio, "seguimiento_despacho").await,
        vec![2, 3],
        "seguimiento de Bajío: el suyo y el que no tiene cliente pero sí su despacho"
    );
    assert_eq!(
        ids_por_rls(&pool, &bajio, "despacho_origen_destino").await,
        vec![2],
        "origen-destino de Bajío: el que tiene un despacho suyo"
    );
    assert_eq!(
        ids_por_rls(&pool, &bajio, "seguimiento_incidencias").await,
        vec![2]
    );

    let dos = lector(LECTOR_DOS_CLIENTES, &[1, 2]);
    assert_eq!(
        ids_por_rls(&pool, &dos, "seguimiento_despacho").await,
        vec![1, 2, 3]
    );
    assert_eq!(
        ids_por_rls(&pool, &dos, "despacho_origen_destino").await,
        vec![1, 2]
    );
}

// ── Enmienda E1–E2: aislamiento por encima de la equivalencia con el PHP ──

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_e1_seguimiento_con_cliente_ajeno_no_se_ve_aunque_su_despacho_sea_propio(pool: PgPool) {
    escenario(&pool).await;
    // El seguimiento 3 pasa a ser del cliente 1, con el despacho 12 de Bajío.
    sql(
        &pool,
        "UPDATE seguimiento_despacho SET cliente_id = 1 WHERE id = 3;",
    )
    .await;
    let bajio = lector(LECTOR_BAJIO, &[BAJIO]);
    assert_eq!(
        ids_por_rls(&pool, &bajio, "seguimiento_despacho").await,
        vec![2]
    );
    let norte = lector(LECTOR_NORTE, &[NORTE]);
    assert_eq!(
        ids_por_rls(&pool, &norte, "seguimiento_despacho").await,
        vec![1, 3]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_e1_origen_destino_con_cliente_ajeno_no_se_ve_aunque_su_despacho_sea_propio(
    pool: PgPool,
) {
    escenario(&pool).await;
    // El 2 (con el despacho 6 de Bajío) pasa al cliente 1; el 3 (sin
    // despacho) pasa a Bajío.
    sql(
        &pool,
        "UPDATE despacho_origen_destino SET cliente_id = 1 WHERE id = 2; \
         UPDATE despacho_origen_destino SET cliente_id = 2 WHERE id = 3;",
    )
    .await;
    let bajio = lector(LECTOR_BAJIO, &[BAJIO]);
    assert_eq!(
        ids_por_rls(&pool, &bajio, "despacho_origen_destino").await,
        vec![3],
        "el 3 por su cliente_id; el 2 ya no, aunque su despacho sea de Bajío"
    );
    let norte = lector(LECTOR_NORTE, &[NORTE]);
    assert_eq!(
        ids_por_rls(&pool, &norte, "despacho_origen_destino").await,
        vec![1, 2]
    );
}

/// Un origen-destino sin cliente cuyo folio, fecha y económico coinciden con
/// despachos de los dos clientes (el económico es único por cliente, no
/// entre clientes).
const ORIGEN_DESTINO_CON_DOS_DUENOS: &str = "\
    INSERT INTO unidades (id, cliente_id, economico) VALUES (90, 1, 'AMB-01'), (91, 2, 'AMB-01'); \
    INSERT INTO despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero) \
    VALUES (90, 1, 90, 'AMB-1', '2026-12-11', 1), (91, 2, 91, 'AMB-1', '2026-12-11', 1); \
    INSERT INTO despacho_origen_destino (id, folio, unidad, fecha_programada, origen) \
    VALUES (90, 'AMB-1', 'AMB-01', '2026-12-11', 'Origen ambiguo');";

/// Un despacho de Bajío con una unidad del cliente 1 (un vínculo
/// inconsistente) y su origen-destino sin cliente.
const ORIGEN_DESTINO_POR_UNIDAD_AJENA: &str = "\
    INSERT INTO despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero) \
    VALUES (92, 2, 1, 'MIX-1', '2026-12-11', 1); \
    INSERT INTO despacho_origen_destino (id, folio, unidad, fecha_programada, origen) \
    VALUES (92, 'MIX-1', 'TN-101', '2026-12-11', 'Origen por unidad ajena');";

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_e1_e2_origen_ambiguo_exige_todos_los_clientes_y_excluye_unidad_ajena(pool: PgPool) {
    escenario(&pool).await;
    sql(&pool, ORIGEN_DESTINO_CON_DOS_DUENOS).await;
    sql(&pool, ORIGEN_DESTINO_POR_UNIDAD_AJENA).await;
    for (usuario, clientes, esperados) in [
        (LECTOR_BAJIO, vec![BAJIO], vec![2]),
        (LECTOR_NORTE, vec![NORTE], vec![1]),
        // Con los dos clientes, el ambiguo es suyo de cualquier modo; el de
        // la unidad ajena no se asocia a ningún despacho.
        (LECTOR_DOS_CLIENTES, vec![NORTE, BAJIO], vec![1, 2, 90]),
    ] {
        let usuario = lector(usuario, &clientes);
        assert_eq!(
            ids_por_rls(&pool, &usuario, "despacho_origen_destino").await,
            esperados,
            "{usuario:?}"
        );
    }
}

/// Los ids de `registros` (u otra lista) de una respuesta.
fn ids_de(cuerpo: &Value, lista: &str) -> Vec<i64> {
    let mut ids: Vec<i64> = cuerpo[lista]
        .as_array()
        .unwrap_or_else(|| panic!("sin {lista}: {cuerpo}"))
        .iter()
        .map(|fila| fila["id"].as_i64().unwrap())
        .collect();
    ids.sort_unstable();
    ids
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_e1_e2_origen_destino_por_http_solo_con_despacho_y_unidad_del_mismo_cliente(
    pool: PgPool,
) {
    escenario(&pool).await;
    sql(
        &pool,
        "UPDATE despacho_origen_destino SET cliente_id = 1 WHERE id = 2;",
    )
    .await;
    sql(&pool, ORIGEN_DESTINO_CON_DOS_DUENOS).await;
    sql(&pool, ORIGEN_DESTINO_POR_UNIDAD_AJENA).await;
    let api = Api::nueva(pool).await;
    for (usuario, esperados) in [
        // El 2 es del cliente 1 pero su despacho es de Bajío: no lo ve nadie
        // de los clientes (al cliente 1 le falta el despacho, R18).
        (LECTOR_BAJIO, vec![]),
        (LECTOR_NORTE, vec![1]),
        (LECTOR_DOS_CLIENTES, vec![1, 90]),
        (ADMIN, vec![1, 2, 3, 90, 92]),
    ] {
        let cuerpo = api.ok("/api/v2/origen-destino", usuario).await;
        assert_eq!(ids_de(&cuerpo, "registros"), esperados, "usuario {usuario}");
        assert_eq!(cuerpo["total"], esperados.len(), "usuario {usuario}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_e2_seguimiento_no_entrega_el_id_de_un_despacho_invisible_o_de_otro_cliente(
    pool: PgPool,
) {
    escenario(&pool).await;
    // El seguimiento 3 queda del cliente 1 con el despacho 12 de Bajío.
    sql(
        &pool,
        "UPDATE seguimiento_despacho SET cliente_id = 1 WHERE id = 3;",
    )
    .await;
    let api = Api::nueva(pool).await;
    let fila = |cuerpo: &Value, id: i64| -> Value {
        cuerpo["seguimientos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|fila| fila["id"] == id)
            .cloned()
            .unwrap_or_else(|| panic!("falta el seguimiento {id}: {cuerpo}"))
    };

    // El lector del cliente 1 no ve el despacho 12: ni su id ni su tramo.
    let norte = api.ok("/api/v2/seguimiento", LECTOR_NORTE).await;
    assert_eq!(ids_de(&norte, "seguimientos"), [1, 3]);
    let tres = fila(&norte, 3);
    assert_eq!(tres["cliente_id"], 1);
    assert_eq!(tres.get("despacho_id"), Some(&Value::Null));
    assert_eq!(tres.get("tramo_numero"), Some(&Value::Null));
    assert_eq!(fila(&norte, 1)["despacho_id"], 3);
    let por_id = api
        .ok("/api/v2/seguimiento?despachos=12", LECTOR_NORTE)
        .await;
    assert_eq!(ids_de(&por_id, "seguimientos"), Vec::<i64>::new());
    assert_eq!(por_id["total"], 0);

    // Con los dos clientes, el despacho 12 es visible pero de otro cliente
    // que la fila: tampoco se asocia, ni pidiendo solo el cliente 1.
    for ruta in ["/api/v2/seguimiento", "/api/v2/seguimiento?clientes=1"] {
        let dos = api.ok(ruta, LECTOR_DOS_CLIENTES).await;
        let tres = fila(&dos, 3);
        assert_eq!(tres.get("despacho_id"), Some(&Value::Null), "{ruta}");
        assert_eq!(tres.get("tramo_numero"), Some(&Value::Null), "{ruta}");
    }
    let por_id = api
        .ok("/api/v2/seguimiento?despachos=12", LECTOR_DOS_CLIENTES)
        .await;
    assert_eq!(por_id["total"], 0);

    // Monitoreo ve el vínculo tal cual.
    let admin = api.ok("/api/v2/seguimiento", ADMIN).await;
    let tres = fila(&admin, 3);
    assert_eq!(tres["cliente_id"], 1);
    assert_eq!(tres["despacho_id"], 12);
    assert_eq!(tres["tramo_numero"], 1);

    // Sin cliente propio, hereda el de un despacho visible.
    let bajio = api.ok("/api/v2/seguimiento", LECTOR_BAJIO).await;
    assert_eq!(ids_de(&bajio, "seguimientos"), [2]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_e2_una_unidad_de_otro_cliente_no_se_asocia_al_viaje_ni_al_despacho(pool: PgPool) {
    escenario(&pool).await;
    // El viaje 9 (cliente 1) y su despacho 19 quedan con la unidad LB-201
    // de Bajío: un vínculo inconsistente.
    sql(
        &pool,
        "UPDATE viajes SET unidad_id = 3 WHERE id = 9; \
         UPDATE despachos SET unidad_id = 3 WHERE id = 19;",
    )
    .await;
    let api = Api::nueva(pool).await;
    for usuario in [LECTOR_DOS_CLIENTES, ADMIN] {
        let viajes = api
            .ok(
                "/api/v2/viajes?clientes=1&incluir_resumen=true&limite=500",
                usuario,
            )
            .await;
        assert_eq!(
            ids_de(&viajes, "viajes"),
            [1, 2, 4, 10],
            "usuario {usuario}"
        );
        assert!(
            !viajes.to_string().contains("LB-201"),
            "usuario {usuario}: {viajes}"
        );
        assert_eq!(viajes["resumen"]["total"], 4);
        let detalle = api.get("/api/v2/viajes/9", usuario).await;
        assert_eq!(detalle.estado, 404, "usuario {usuario}");
        let despachos = api
            .ok("/api/v2/despachos?clientes=1&limite=500", usuario)
            .await;
        assert!(
            !ids_de(&despachos, "despachos").contains(&19),
            "usuario {usuario}"
        );
        assert!(
            !despachos.to_string().contains("LB-201"),
            "usuario {usuario}"
        );
    }
}

// ── R19–R20: cada función de db/ con su barrera de cliente ──────────────

/// La fecha ancla del escenario, como la recibe `db/viajes.rs`.
const AHORA: f64 = 1_797_012_000.0;

/// Ids 1 a 30: más que los viajes y tramos del escenario, de los dos
/// clientes.
fn ids_mezclados() -> Vec<i64> {
    (1..=30).collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_r20_las_cargas_por_id_respetan_el_filtro_de_cliente(pool: PgPool) {
    escenario(&pool).await;
    // Una sesión que ve los dos clientes, con el filtro de uno: la barrera
    // es la consulta, no RLS.
    let dos = lector(LECTOR_DOS_CLIENTES, &[NORTE, BAJIO]);
    let solo_bajio = FiltroDeCliente::Clientes(vec![BAJIO]);
    let mut tx = transaccion_de_lectura(&pool, &dos).await.unwrap();
    let ids = ids_mezclados();

    let de_viajes = viajes::viajes_por_id(&mut tx, AHORA, &ids, false, true, &solo_bajio)
        .await
        .unwrap();
    assert!(!de_viajes.is_empty());
    assert!(
        de_viajes.iter().all(|viaje| viaje.cliente_id == BAJIO),
        "viajes_por_id: {de_viajes:?}"
    );
    let de_tramos = viajes::tramos_de(&mut tx, AHORA, &ids, true, &solo_bajio)
        .await
        .unwrap();
    let mut viajes_de_los_tramos: Vec<i64> = de_tramos.iter().map(|t| t.viaje_id).collect();
    viajes_de_los_tramos.dedup();
    // Los viajes de Bajío (7 en la papelera y 11 con la unidad inactiva:
    // la visibilidad del viaje la decide la fase 1, no esta carga).
    assert_eq!(viajes_de_los_tramos, [3, 5, 6, 7, 11], "tramos_de");
    let de_incidencias = viajes::incidencias_de(&mut tx, &ids, &solo_bajio)
        .await
        .unwrap();
    let tramos: Vec<i64> = de_incidencias.iter().map(|i| i.tramo_id).collect();
    assert_eq!(
        tramos,
        [7, 12],
        "incidencias_de: el tramo 4 es del cliente 1"
    );
    let filtros = FiltrosDeSeguimiento {
        clientes: solo_bajio.clone(),
        despachos: None,
        desde: None,
        hasta: None,
        solo_despachos_del_cliente: true,
    };
    let de_seguimiento = seguimiento::incidencias_de(&mut tx, &ids, &filtros)
        .await
        .unwrap();
    let filas: Vec<i64> = de_seguimiento.iter().map(|i| i.seguimiento_id).collect();
    assert_eq!(
        filas,
        [2],
        "seguimiento::incidencias_de: la 1 es del cliente 1"
    );
    tx.rollback().await.unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r20_cada_funcion_de_db_con_todos_bajo_un_lector_solo_da_sus_filas(pool: PgPool) {
    escenario(&pool).await;
    let bajio = lector(LECTOR_BAJIO, &[BAJIO]);
    let todos = FiltroDeCliente::Todos;
    let mut tx = transaccion_de_lectura(&pool, &bajio).await.unwrap();
    let ids = ids_mezclados();

    // viajes
    let consulta = ConsultaDeViajes {
        con_tramos: true,
        ..ConsultaDeViajes::default()
    };
    let filtros = FiltrosDeViajes::default();
    let mut pagina = viajes::ids_de_pagina(&mut tx, AHORA, &consulta, &todos)
        .await
        .unwrap();
    pagina.sort_unstable();
    assert_eq!(pagina, [3, 5, 6], "ids_de_pagina");
    assert_eq!(
        viajes::total(&mut tx, AHORA, &filtros, &todos)
            .await
            .unwrap(),
        3
    );
    assert_eq!(
        viajes::resumen(&mut tx, AHORA, &filtros, &todos)
            .await
            .unwrap()
            .total,
        3
    );
    let facetas = viajes::facetas_de_unidades(&mut tx, AHORA, &filtros, &todos)
        .await
        .unwrap();
    assert!(
        facetas
            .iter()
            .all(|f| f.cliente_nombre == "Logística Bajío"),
        "facetas: {facetas:?}"
    );
    let de_viajes = viajes::viajes_por_id(&mut tx, AHORA, &ids, false, true, &todos)
        .await
        .unwrap();
    assert!(
        !de_viajes.is_empty() && de_viajes.iter().all(|v| v.cliente_id == BAJIO),
        "viajes_por_id: {de_viajes:?}"
    );
    let de_tramos = viajes::tramos_de(&mut tx, AHORA, &ids, true, &todos)
        .await
        .unwrap();
    // La carga directa de tramos recibe todos los ids, incluso el de un
    // viaje eliminado y el de la unidad inactiva. La carga del detalle ya
    // filtra la visibilidad del viaje en la propia consulta (R13).
    let mut viajes_de_tramos: Vec<i64> = de_tramos.iter().map(|t| t.viaje_id).collect();
    viajes_de_tramos.dedup();
    assert_eq!(viajes_de_tramos, [3, 5, 6, 7, 11]);
    let mut visibles: Vec<i64> = de_viajes.iter().map(|v| v.id).collect();
    visibles.sort_unstable();
    assert_eq!(visibles, [3, 5, 6]);
    let tramos: Vec<i64> = viajes::incidencias_de(&mut tx, &ids, &todos)
        .await
        .unwrap()
        .iter()
        .map(|i| i.tramo_id)
        .collect();
    assert_eq!(tramos, [7, 12], "incidencias_de");
    assert!(
        viajes::viajes_por_id(&mut tx, AHORA, &[2], false, true, &todos)
            .await
            .unwrap()
            .is_empty(),
        "viajes_por_id: el viaje 2 es del cliente 1"
    );
    let hoy = FiltrosDeViajes {
        desde: tracker_api::domain::fechas::Fecha::desde_texto("2026-12-11"),
        hasta: tracker_api::domain::fechas::Fecha::desde_texto("2026-12-11"),
        ..FiltrosDeViajes::default()
    };
    let conteos = viajes::conteos_del_dia(&mut tx, AHORA, &hoy, &todos)
        .await
        .unwrap();
    assert_eq!(
        (conteos.tramos_en_curso, conteos.incidencias, conteos.media),
        (1, 1, 0),
        "conteos_del_dia: el tramo 4 y su incidencia media son del cliente 1"
    );

    // unidades
    assert!(
        unidades::activas_del_cliente(&mut tx, NORTE, &todos)
            .await
            .unwrap()
            .is_empty(),
        "activas_del_cliente"
    );

    // despachos
    let filtros = FiltrosDeDespachos {
        clientes: todos.clone(),
        desde: None,
        hasta: None,
        lector: None,
    };
    let pagina = despachos::pagina(&mut tx, &filtros, None, Paginacion::default())
        .await
        .unwrap();
    let mut de_despachos: Vec<i64> = pagina.iter().map(|d| d.id).collect();
    de_despachos.sort_unstable();
    assert_eq!(de_despachos, [6, 7, 12, 14, 15], "despachos::pagina");
    assert_eq!(despachos::total(&mut tx, &filtros).await.unwrap(), 5);

    // seguimiento
    let filtros = FiltrosDeSeguimiento {
        clientes: todos.clone(),
        despachos: None,
        desde: None,
        hasta: None,
        solo_despachos_del_cliente: true,
    };
    let filas: Vec<i64> = seguimiento::pagina(&mut tx, &filtros, Paginacion::default())
        .await
        .unwrap()
        .iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(filas, [3, 2], "seguimiento::pagina");
    assert_eq!(seguimiento::total(&mut tx, &filtros).await.unwrap(), 2);
    let filas: Vec<i64> = seguimiento::incidencias_de(&mut tx, &ids, &filtros)
        .await
        .unwrap()
        .iter()
        .map(|i| i.seguimiento_id)
        .collect();
    assert_eq!(filas, [2], "seguimiento::incidencias_de");

    // origen-destino
    let registros: Vec<i64> = origen_destino::pagina(&mut tx, &todos, Paginacion::default())
        .await
        .unwrap()
        .iter()
        .map(|o| o.id)
        .collect();
    assert_eq!(registros, [2], "origen_destino::pagina");
    assert_eq!(origen_destino::total(&mut tx, &todos).await.unwrap(), 1);
    tx.rollback().await.unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_r21_e1_un_vinculo_explicito_prevalece_sobre_el_texto(pool: PgPool) {
    escenario(&pool).await;
    sql(&pool, ORIGEN_DESTINO_CON_DOS_DUENOS).await;
    // El despacho 90 es de Norte, aunque Bajío tenga la misma combinación.
    // La fila 2 dice Bajío por texto, pero apunta a otro folio de Norte.
    sql(
        &pool,
        "UPDATE despacho_origen_destino SET despacho_id = 90 WHERE id = 90;
                UPDATE despacho_origen_destino SET despacho_id = 3 WHERE id = 2;",
    )
    .await;
    let api = Api::nueva(pool.clone()).await;
    for (usuario, clientes, esperados) in [
        (LECTOR_BAJIO, vec![BAJIO], vec![]),
        (EDITOR_BAJIO, vec![BAJIO], vec![]),
        (LECTOR_NORTE, vec![NORTE], vec![1, 90]),
        (LECTOR_DOS_CLIENTES, vec![NORTE, BAJIO], vec![1, 90]),
    ] {
        let cuerpo = api.ok("/api/v2/origen-destino", usuario).await;
        assert_eq!(ids_de(&cuerpo, "registros"), esperados, "HTTP {usuario}");
        assert_eq!(cuerpo["total"], esperados.len());
        let actor = lector(usuario, &clientes);
        assert_eq!(
            ids_por_rls(&pool, &actor, "despacho_origen_destino").await,
            esperados,
            "RLS {usuario}"
        );
    }
    let monitoreo = api.ok("/api/v2/origen-destino", ADMIN).await;
    assert_eq!(ids_de(&monitoreo, "registros"), [1, 2, 3, 90]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_e1_la_funcion_de_origen_no_expone_ids_ajenos(pool: PgPool) {
    escenario(&pool).await;
    let usuario = lector(LECTOR_BAJIO, &[BAJIO]);
    let mut tx = transaccion_de_lectura(&pool, &usuario).await.unwrap();
    let anterior: bool = sqlx::query_scalar(
        "SELECT to_regprocedure('tracker_clientes_de_origen_destino(text,text,date)') IS NOT NULL",
    )
    .fetch_one(tx.conexion())
    .await
    .unwrap();
    assert!(
        !anterior,
        "una función privilegiada devuelve ids de terceros"
    );
    let visibles: Vec<bool> = sqlx::query_scalar(
        "SELECT tracker_origen_visible(id, ARRAY[1,2]::bigint[]) FROM generate_series(1,4) id ORDER BY id"
    ).fetch_all(tx.conexion()).await.unwrap();
    assert_eq!(visibles, [false, true, false, false]);
    tx.rollback().await.unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_ambos_roles_solo_reciben_filas_conteos_y_facetas_propios(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    for usuario in [LECTOR_BAJIO, EDITOR_BAJIO] {
        for (recurso, campo, esperados) in [
            ("viajes", "viajes", vec![3, 5, 6]),
            ("despachos", "despachos", vec![6, 7, 12, 14, 15]),
            ("seguimiento", "seguimientos", vec![2, 3]),
        ] {
            for filtro in ["", "clientes=1,2", "clientes=1"] {
                let ruta = format!("/api/v2/{recurso}?{filtro}");
                let cuerpo = api.ok(&ruta, usuario).await;
                let ids = if filtro == "clientes=1" {
                    &[][..]
                } else {
                    &esperados[..]
                };
                assert_eq!(ids_de(&cuerpo, campo), ids, "{ruta}");
                assert_eq!(cuerpo["total"], ids.len(), "{ruta}");
            }
        }
        let viajes = api
            .ok("/api/v2/viajes?incluir_resumen=true&limite=1", usuario)
            .await;
        assert_eq!(viajes["resumen"]["total"], 3);
        let facetas = viajes["facetas"]["unidades"].as_array().unwrap();
        assert_eq!(facetas.len(), 2);
        assert!(
            facetas
                .iter()
                .all(|u| u["cliente_nombre"] == "Logística Bajío")
        );
        let ajeno = api
            .ok("/api/v2/viajes?clientes=1&incluir_resumen=true", usuario)
            .await;
        assert_eq!(ajeno["facetas"]["unidades"], serde_json::json!([]));
        assert!(
            ajeno["resumen"]
                .as_object()
                .unwrap()
                .values()
                .all(|v| v == 0)
        );
        let por_id = api.get("/api/v2/viajes/2", usuario).await;
        assert_eq!(por_id.estado, axum::http::StatusCode::NOT_FOUND);
        assert_eq!(
            por_id.texto,
            api.get("/api/v2/viajes/99999", usuario).await.texto
        );
        let unidades = api.ok("/api/v2/unidades?cliente=1", usuario).await;
        assert_eq!(unidades["unidades"], serde_json::json!([]));
        let kpis = api.ok("/api/v2/kpis/hoy?clientes=1", usuario).await;
        assert_eq!(kpis["tramos_en_curso"], 0);
        for grupo in ["viajes", "incidencias"] {
            assert!(kpis[grupo].as_object().unwrap().values().all(|v| v == 0));
        }
        let seguimiento = api.ok("/api/v2/seguimiento?despachos=3", usuario).await;
        assert_eq!(seguimiento["total"], 0);
        assert_eq!(seguimiento["seguimientos"], serde_json::json!([]));
        let origen = api.ok("/api/v2/origen-destino", usuario).await;
        assert_eq!(ids_de(&origen, "registros"), [2]);
        assert_eq!(origen["total"], 1);
    }
}
