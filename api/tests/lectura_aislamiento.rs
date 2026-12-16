//! migracion-lectura-viajes, R19–R21: aislamiento por cliente de las rutas
//! de lectura, con el filtro explícito de la consulta y con RLS.
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::lectura::{
    ADMIN, Api, BAJIO, LECTOR_BAJIO, LECTOR_DOS_CLIENTES, LECTOR_NORTE, NORTE, escenario,
};
use serde_json::Value;
use sqlx::PgPool;
use tracker_api::db::sesion::transaccion_de_usuario;
use tracker_api::domain::roles::{Rol, Usuario};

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
async fn r21_e1_e2_origen_destino_ambiguo_o_por_unidad_ajena_solo_lo_ve_monitoreo(pool: PgPool) {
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
    assert_eq!(tres["despacho_id"], Value::Null);
    assert_eq!(tres["tramo_numero"], Value::Null);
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
        assert_eq!(tres["despacho_id"], Value::Null, "{ruta}");
        assert_eq!(tres["tramo_numero"], Value::Null, "{ruta}");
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
