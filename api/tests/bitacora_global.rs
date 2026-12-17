//! pantalla-bitacora — contrato y lectura global de eventos.
#![allow(clippy::unwrap_used)]

mod comun;

use std::sync::Arc;

use axum::{
    body::{Body, to_bytes},
    extract::{RawQuery, State},
    http::{Method, Request, StatusCode, header},
    response::IntoResponse,
};
use comun::clerk::{RelojDePrueba, estado, pool_sin_base};
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, escenario};
use serde_json::{Value, json};
use sqlx::{Executor, PgPool};
use tower::ServiceExt;
use tracker_api::{
    casos::bitacora::listar_bitacora::listar_bitacora,
    clerk::{
        http::ClienteHttp,
        verificador::{SesionClerk, Verificador},
    },
    config::ConfigClerk,
    db::{
        eventos::{FiltrosBitacora, plan_pagina_global},
        sesion::transaccion_de_lectura,
    },
    domain::{
        fechas::Fecha,
        paginacion::Paginacion,
        roles::{Rol, Usuario},
    },
    error::AppError,
    routes::{AppState, bitacora::listar, openapi::documento_en_json, router},
};

const RUTA: &str = "/api/v2/bitacora";

#[test]
fn r1_r2_r3_r4_contrato_de_lectura() {
    let doc: Value = serde_json::from_str(&documento_en_json().unwrap()).unwrap();
    let get = &doc["paths"][RUTA]["get"];
    assert_eq!(get["operationId"], "listar_bitacora");
    let parametros = get["parameters"].as_array().unwrap();
    assert_eq!(parametros.len(), 9);
    for (nombre, maximo) in [("folio", 100), ("tipo", 80)] {
        let p = parametros.iter().find(|p| p["name"] == nombre).unwrap();
        assert_eq!(p["schema"]["maxLength"], maximo);
    }
    for estado in ["200", "400", "401", "403", "405", "500", "503"] {
        assert!(get["responses"][estado]["content"]["application/json"]["schema"].is_object());
    }
    let esquemas = &doc["components"]["schemas"];
    assert_eq!(
        esquemas["EventoBitacora"]["properties"]["viaje_id"]["type"],
        json!(["integer", "null"])
    );
    assert_eq!(
        esquemas["EventoBitacora"]["properties"]["folio"]["type"],
        json!(["string", "null"])
    );
    assert_eq!(
        esquemas["FacetasBitacora"]["properties"]["tipos"]["items"]["type"],
        "string"
    );
}

// Sin servidor JWKS ni base, para verificar el orden de los rechazos.
fn sin_base() -> AppState {
    let config = ConfigClerk {
        emisor: "http://127.0.0.1:9".to_owned(),
        partes_autorizadas: vec![],
    };
    let verificador = Verificador::nuevo(
        config,
        ClienteHttp::nuevo().unwrap(),
        RelojDePrueba::nuevo(),
    );
    estado(pool_sin_base(), Arc::new(verificador))
}

#[tokio::test]
async fn r1_metodos_y_cabeceras() {
    let app = router(sin_base());
    for metodo in [
        Method::POST,
        Method::PUT,
        Method::DELETE,
        Method::HEAD,
        Method::OPTIONS,
        Method::PATCH,
    ] {
        let peticion = Request::builder()
            .method(&metodo)
            .uri(RUTA)
            .body(Body::empty())
            .unwrap();
        let r = app.clone().oneshot(peticion).await.unwrap();
        assert_eq!(r.headers()[header::CACHE_CONTROL], "no-store");
        assert_eq!(r.headers()[header::CONTENT_TYPE], "application/json");
        assert_eq!(r.status(), StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(r.headers()[header::ALLOW], "GET");
    }
}

async fn con_sesion(estado: &AppState, consulta: &str) -> (StatusCode, Value) {
    let sesion = SesionClerk {
        usuario_clerk: "user_escenario1".into(),
        sesion: "sesion".into(),
        segundo_factor: true,
    };
    let r = listar(
        State(estado.clone()),
        sesion,
        RawQuery(Some(consulta.into())),
    )
    .await
    .into_response();
    (
        r.status(),
        serde_json::from_slice(&to_bytes(r.into_body(), 2048).await.unwrap()).unwrap(),
    )
}

#[tokio::test]
async fn r2_parametros_invalidos_antes_de_la_base() {
    let app = sin_base();
    app.pool.close().await;
    for consulta in [
        "otro=1",
        "folio=x&folio=y",
        "folio=%20",
        "folio=a%00b",
        "desde=2026-02-29",
        "hasta=2026-12-01&desde=2026-12-02",
        "cliente=0",
        "cliente=+3",
        "usuario=9223372036854775808",
        "tipo=",
        "incluir_facetas=1",
        "limite=0",
        "limite=501",
        "pagina=0",
        "pagina=10001",
        &format!("tipo={}", "a".repeat(81)),
        &format!("folio={}", "a".repeat(101)),
    ] {
        let (estado, cuerpo) = con_sesion(&app, consulta).await;
        assert_eq!(estado, StatusCode::BAD_REQUEST, "{consulta}");
        assert_eq!(cuerpo["error"]["code"], "datos_invalidos");
        assert!(
            cuerpo["error"]["message"]
                .as_str()
                .unwrap()
                .starts_with("Revisa «")
        );
    }
}

#[tokio::test]
async fn r2_tipo_rechaza_mas_de_80_caracteres_antes_que_otros_parametros() {
    let app = sin_base();
    app.pool.close().await;
    let tipo_101 = "a".repeat(101);
    let (estado, cuerpo) = con_sesion(&app, &format!("tipo={tipo_101}")).await;
    assert_eq!(estado, StatusCode::BAD_REQUEST);
    assert_eq!(cuerpo["error"]["code"], "datos_invalidos");
    assert!(
        cuerpo["error"]["message"]
            .as_str()
            .unwrap()
            .contains("de 1 a 80"),
        "{cuerpo}"
    );

    let tipo_81 = "a".repeat(81);
    let (estado, cuerpo) = con_sesion(&app, &format!("tipo={tipo_81}&limite=0")).await;
    assert_eq!(estado, StatusCode::BAD_REQUEST);
    assert_eq!(cuerpo["error"]["code"], "datos_invalidos");
    assert!(
        cuerpo["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with("Revisa «tipo»:"),
        "{cuerpo}"
    );
}

#[tokio::test]
async fn r2_r3_limites_validos_y_base_cerrada() {
    let app = sin_base();
    app.pool.close().await;
    let consulta = format!(
        "desde=2024-02-29&hasta=2024-02-29&cliente=1&usuario=9223372036854775807&limite=500&pagina=10000&incluir_facetas=false&tipo={}&folio=+{}+",
        "a".repeat(80),
        "b".repeat(100)
    );
    let (estado, cuerpo) = con_sesion(&app, &consulta).await;
    assert_eq!(estado, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(cuerpo["error"]["code"], "base_no_disponible");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_r3_roles_rls_y_fallo_de_consulta(pool: PgPool) {
    escenario(&pool).await;
    pool.execute(
        "INSERT INTO bitacora_eventos (operacion_id, actor_nombre, accion, entidad, entidad_id)
                  VALUES (gen_random_uuid(), 'Ana', 'usuario_creado', 'usuario', 9)",
    )
    .await
    .unwrap();
    let api = Api::nueva(pool.clone()).await;
    for (id, rol) in [
        (EDITOR_BAJIO, Rol::ClienteEditor),
        (LECTOR_BAJIO, Rol::ClienteLector),
    ] {
        let usuario = Usuario {
            id,
            rol,
            clientes: vec![2],
        };
        let mut tx = transaccion_de_lectura(&pool, &usuario).await.unwrap();
        let total: i64 = sqlx::query_scalar("SELECT count(*) FROM bitacora_eventos")
            .fetch_one(tx.conexion())
            .await
            .unwrap();
        assert_eq!(total, 0);
        tx.commit().await.unwrap();
    }
    let sin_sesion = api.pedir(Method::GET, RUTA, None).await;
    assert_eq!(sin_sesion.estado, StatusCode::UNAUTHORIZED);
    assert_eq!(sin_sesion.error().0, "sin_sesion");
    let token = api.token_de(MONITORISTA, false);
    let r = api.pedir(Method::GET, RUTA, Some(&token)).await;
    assert_eq!(r.estado, StatusCode::FORBIDDEN);
    assert_eq!(r.error().0, "doble_factor_requerido");

    // Una consulta prematura a los eventos daría 500 también a los clientes.
    pool.execute("ALTER TABLE bitacora_eventos RENAME TO eventos_apartados")
        .await
        .unwrap();
    for cliente in [EDITOR_BAJIO, LECTOR_BAJIO] {
        let r = api
            .get("/api/v2/bitacora?incluir_facetas=true", cliente)
            .await;
        assert_eq!(r.estado, StatusCode::FORBIDDEN);
        assert_eq!(r.error().0, "sin_permiso");
    }
    let r = api.get(RUTA, MONITORISTA).await;
    assert_eq!(r.estado, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(r.error().0, "error_interno");
    for detalle in ["bitacora_eventos", "SELECT", "sqlx", "PostgreSQL"] {
        assert!(!r.texto.contains(detalle));
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_eventos_administrativos_filtros_facetas_y_paginas(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    assert_eq!(
        api.ok(RUTA, ADMIN).await,
        json!({"eventos":[], "pagina":1,"limite":50,"total":0})
    );
    pool.execute(
        r#"
        INSERT INTO bitacora_eventos
            (operacion_id, instante, actor_id, actor_nombre, accion, entidad, entidad_id,
             cliente_id, viaje_id, folio, tramo_numero, antes, despues, motivo, regla_proponente)
        VALUES
            (gen_random_uuid(),'2026-12-16 05:59:59+00',2,'Bea','gps','tramo',30,
             2,9,'ÁB%_\X',3,NULL,NULL,NULL,NULL),
            (gen_random_uuid(),'2026-12-16 06:00:00+00',2,'Bea','gps','tramo',30,
             2,9,'ÁB%_\X',3,'{"gps":"a"}','{"gps":"b"}','Control','r1'),
            (gen_random_uuid(),'2026-12-16 06:00:00+00',1,'Ana','rol_cambiado','usuario',8,
             NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL),
            (gen_random_uuid(),'2026-12-17 05:59:59.999+00',2,'Bea','gps','tramo',31,
             1,10,'AB123X',1,NULL,NULL,NULL,NULL),
            (gen_random_uuid(),'2026-12-17 06:00:00+00',2,'Bea','gps','tramo',30,
             2,9,'ÁB%_\X',3,NULL,NULL,NULL,NULL)"#,
    )
    .await
    .unwrap();

    let ruta = "/api/v2/bitacora?desde=2026-12-16&hasta=2026-12-16&limite=2";
    let r = api.get(ruta, ADMIN).await;
    assert_eq!(r.estado, StatusCode::OK);
    assert_eq!(r.cabecera(header::CONTENT_TYPE), "application/json");
    assert_eq!(r.cabecera(header::CACHE_CONTROL), "no-store");
    let primera = r.json();
    assert_eq!(primera, api.ok(ruta, MONITORISTA).await);
    assert_eq!(primera["total"], 3);
    assert_eq!(primera["eventos"][0]["id"], 4);
    let administrativo = &primera["eventos"][1];
    assert_eq!(administrativo["id"], 3);
    assert_eq!(administrativo["accion"], "rol_cambiado");
    for campo in ["viaje_id", "folio", "cliente_id", "cliente_nombre"] {
        assert_eq!(administrativo.get(campo), Some(&Value::Null));
    }
    let segunda = api.ok(&format!("{ruta}&pagina=2"), MONITORISTA).await;
    assert_eq!(
        segunda["eventos"],
        json!([{
            "id":2, "instante":"2026-12-16T00:00:00-06:00", "actor_id":2, "actor_nombre":"Bea",
            "accion":"gps", "entidad":"tramo", "entidad_id":30, "cliente_id":2,
            "cliente_nombre":"Logística Bajío", "viaje_id":9, "folio":r"ÁB%_\X", "tramo_numero":3,
            "antes":{"gps":"a"}, "despues":{"gps":"b"}, "motivo":"Control", "regla_proponente":"r1"
        }])
    );
    assert_eq!(
        api.ok(&format!("{ruta}&pagina=3"), ADMIN).await,
        json!({"eventos":[], "pagina":3,"limite":2,"total":3})
    );

    for (filtro, total) in [
        ("folio=%25", 1),
        ("folio=_", 1),
        ("folio=%5C", 1),
        ("folio=+ab%25_%5Cx+", 1),
        ("cliente=1", 1),
        ("usuario=1", 1),
        ("tipo=gps", 2),
        ("tipo=otro", 0),
        ("cliente=1&usuario=1", 0),
        ("cliente=2&tipo=rol_cambiado", 0),
    ] {
        let pagina = api.ok(&format!("{ruta}&{filtro}"), ADMIN).await;
        assert_eq!(pagina["total"], total, "{filtro}");
    }
    let filtrada = api
        .ok(
            &format!("{ruta}&folio=ab&cliente=2&usuario=2&tipo=gps&incluir_facetas=true"),
            MONITORISTA,
        )
        .await;
    assert_eq!(filtrada["eventos"], segunda["eventos"]);
    assert_eq!(
        filtrada["facetas"],
        json!({
            "clientes":[{"id":2,"nombre":"Logística Bajío"},{"id":1,"nombre":"Transportes del Norte"}],
            "usuarios":[{"id":1,"nombre":"Ana"},{"id":2,"nombre":"Bea"}],
            "tipos":["gps","rol_cambiado"]
        })
    );
}

async fn insertar_eventos_de_borde_cdmx(pool: &PgPool) {
    pool.execute(
        "INSERT INTO bitacora_eventos
            (operacion_id, instante, actor_id, actor_nombre, accion, entidad, entidad_id)
         VALUES
            (gen_random_uuid(), '2026-12-16 05:59:59+00', 2, 'Bea', 'gps', 'tramo', 1),
            (gen_random_uuid(), '2026-12-16 06:00:00+00', 2, 'Bea', 'gps', 'tramo', 2),
            (gen_random_uuid(), '2026-12-17 05:59:59.999+00', 2, 'Bea', 'gps', 'tramo', 3),
            (gen_random_uuid(), '2026-12-17 06:00:00+00', 2, 'Bea', 'gps', 'tramo', 4)",
    )
    .await
    .unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_desde_solo(pool: PgPool) {
    escenario(&pool).await;
    insertar_eventos_de_borde_cdmx(&pool).await;
    let api = Api::nueva(pool).await;
    let r = api.ok("/api/v2/bitacora?desde=2026-12-16", ADMIN).await;
    assert_eq!(r["total"], 3);
    let ids: Vec<i64> = r["eventos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["entidad_id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![4, 3, 2]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_hasta_solo(pool: PgPool) {
    escenario(&pool).await;
    insertar_eventos_de_borde_cdmx(&pool).await;
    let api = Api::nueva(pool).await;
    let r = api.ok("/api/v2/bitacora?hasta=2026-12-16", ADMIN).await;
    assert_eq!(r["total"], 3);
    let ids: Vec<i64> = r["eventos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["entidad_id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![3, 2, 1]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_r14_filtro_de_fecha_en_index_cond_bajo_rls(pool: PgPool) {
    escenario(&pool).await;
    let monitoreo = Usuario {
        id: MONITORISTA,
        rol: Rol::Monitorista,
        clientes: vec![],
    };
    let mut tx = transaccion_de_lectura(&pool, &monitoreo).await.unwrap();
    sqlx::query("SET LOCAL enable_seqscan = off")
        .execute(tx.conexion())
        .await
        .unwrap();
    let filtros = FiltrosBitacora {
        desde: Fecha::desde_texto("2026-12-15"),
        hasta: Fecha::desde_texto("2026-12-16"),
        folio: None,
        cliente: None,
        usuario: None,
        tipo: None,
    };
    let lineas = plan_pagina_global(&mut tx, &filtros, Paginacion::default())
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let plan = lineas.join("\n");
    assert!(
        plan.contains("idx_bitacora_eventos_instante"),
        "se esperaba idx_bitacora_eventos_instante:\n{plan}"
    );
    let conds: Vec<&str> = lineas
        .iter()
        .map(String::as_str)
        .filter(|l| l.contains("Index Cond:"))
        .collect();
    assert!(
        conds
            .iter()
            .any(|l| l.contains("instante >=") && l.contains("instante <")),
        "ambos límites deben estar en Index Cond y no en Filter:\n{plan}"
    );
    assert!(
        !lineas
            .iter()
            .any(|l| l.contains("Filter:") && l.contains("instante")),
        "instante no debe quedar en Filter:\n{plan}"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_dia_23_horas_y_microsegundos_junto_a_medianoche(pool: PgPool) {
    escenario(&pool).await;
    // 2022-04-03 en America/Mexico_City tuvo 23 h (cambio de horario a las 02:00: -06 -> -05).
    pool.execute(
        "INSERT INTO bitacora_eventos
            (operacion_id, instante, actor_id, actor_nombre, accion, entidad, entidad_id)
         VALUES
            (gen_random_uuid(), '2022-04-03 05:59:59.999999+00', 2, 'Bea', 'gps', 'tramo', 1),
            (gen_random_uuid(), '2022-04-03 06:00:00+00',        2, 'Bea', 'gps', 'tramo', 2),
            (gen_random_uuid(), '2022-04-04 04:59:59.999999+00', 2, 'Bea', 'gps', 'tramo', 3),
            (gen_random_uuid(), '2022-04-04 05:00:00+00',        2, 'Bea', 'gps', 'tramo', 4)",
    )
    .await
    .unwrap();
    let api = Api::nueva(pool).await;
    let r = api
        .ok("/api/v2/bitacora?desde=2022-04-03&hasta=2022-04-03", ADMIN)
        .await;
    assert_eq!(r["total"], 2);
    let ids: Vec<i64> = r["eventos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["entidad_id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![3, 2]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_facetas_acotadas_y_ultimo_nombre_por_actor(pool: PgPool) {
    escenario(&pool).await;
    pool.execute("
        INSERT INTO clientes(id,nombre,slug)
        SELECT n, 'Cliente '||n, 'cliente-'||n FROM generate_series(100,600) n;
        INSERT INTO bitacora_eventos(operacion_id, instante, actor_id, actor_nombre, accion, entidad, entidad_id, cliente_id)
        SELECT gen_random_uuid(), '2026-01-01', n, 'Usuario '||n, 'tipo_'||n, 'tramo', n, n
        FROM generate_series(100,600) n;
        INSERT INTO bitacora_eventos(operacion_id, instante, actor_id, actor_nombre, accion, entidad, entidad_id)
        VALUES (gen_random_uuid(), '2026-01-02', 100, 'Ana', 'tipo_100', 'tramo', 100),
               (gen_random_uuid(), '2026-01-02', NULL, 'Sistema', 'tipo_100', 'tramo', 100)")
        .await.unwrap();
    let api = Api::nueva(pool).await;
    let r = api
        .ok("/api/v2/bitacora?incluir_facetas=true&limite=1", ADMIN)
        .await;
    for nombre in ["clientes", "usuarios", "tipos"] {
        assert_eq!(r["facetas"][nombre].as_array().unwrap().len(), 500);
    }
    let usuarios = r["facetas"]["usuarios"].as_array().unwrap();
    assert_eq!(usuarios[0], json!({"id":100, "nombre":"Ana"}));
    assert_eq!(usuarios.iter().filter(|u| u["id"] == 100).count(), 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_indices_de_orden_filtros_y_folio(pool: PgPool) {
    let indices: Vec<String> = sqlx::query_scalar(
        "SELECT indexdef FROM pg_indexes WHERE schemaname='public' AND tablename='bitacora_eventos'")
        .fetch_all(&pool).await.unwrap();
    for columnas in [
        "(instante DESC, id DESC)",
        "(cliente_id, instante DESC, id DESC)",
        "(actor_id, instante DESC, id DESC)",
        "(accion, instante DESC, id DESC)",
    ] {
        assert!(
            indices.iter().any(|i| i.ends_with(columnas)),
            "{columnas}: {indices:?}"
        );
    }
    assert!(
        indices
            .iter()
            .any(|i| i.contains("(instante DESC, id DESC) INCLUDE (folio)")
                && i.contains("folio IS NOT NULL"))
    );
}

#[tokio::test]
async fn r1_el_caso_rechaza_a_clientes_antes_de_abrir_la_transaccion() {
    let pool = pool_sin_base();
    pool.close().await;
    let filtros = FiltrosBitacora {
        desde: None,
        hasta: None,
        folio: None,
        cliente: Some(2),
        usuario: None,
        tipo: None,
    };
    for rol in [Rol::ClienteEditor, Rol::ClienteLector] {
        let usuario = Usuario {
            id: 4,
            rol,
            clientes: vec![2],
        };
        let resultado =
            listar_bitacora(&pool, &usuario, &filtros, Paginacion::default(), true).await;
        assert!(matches!(resultado, Err(AppError::SinPermiso)));
    }
}

#[test]
fn r14_migracion_incluida_solo_crea_indices_de_eventos() {
    let migracion = tracker_api::db::MIGRATOR
        .iter()
        .find(|m| m.version == 13)
        .unwrap();
    let sql = migracion
        .sql
        .as_str()
        .lines()
        .filter(|l| !l.trim().starts_with("--"))
        .collect::<Vec<_>>()
        .join(" ");
    let sentencias: Vec<_> = sql
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    assert_eq!(sentencias.len(), 5);
    for sentencia in sentencias {
        assert!(
            sentencia.starts_with("CREATE INDEX ") && sentencia.contains("ON bitacora_eventos ")
        );
    }
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r4_r8_nombre_de_cuenta_afectada_en_eventos_de_usuario(pool: PgPool) {
    escenario(&pool).await;
    pool.execute(
        r#"
        INSERT INTO usuarios (id, email, password_hash, nombre, role, activo)
        VALUES (88, 'juan.secreto@example.com', 'x', 'Juan Pérez', 'lector', false);
        INSERT INTO bitacora_eventos
            (operacion_id, instante, actor_id, actor_nombre, accion, entidad, entidad_id,
             cliente_id, viaje_id, folio, tramo_numero, antes, despues, motivo, regla_proponente)
        VALUES
            (gen_random_uuid(), '2026-12-16 12:00:00+00', 1, 'Ana', 'usuario_desactivado',
             'usuario', 88, NULL, NULL, NULL, NULL, '{"activo":true}', '{"activo":false}', NULL, NULL),
            (gen_random_uuid(), '2026-12-16 12:01:00+00', 1, 'Ana', 'usuario_desactivado',
             'usuario', 999, NULL, NULL, NULL, NULL, '{"activo":true}', '{"activo":false}', NULL, NULL),
            (gen_random_uuid(), '2026-12-16 12:02:00+00', 2, 'Bea', 'gps',
             'tramo', 88, 2, 9, 'F-08', 1, NULL, NULL, NULL, NULL);
        "#,
    )
    .await
    .unwrap();

    let api = Api::nueva(pool).await;
    let body = api.ok(RUTA, ADMIN).await;
    assert_eq!(body, api.ok(RUTA, MONITORISTA).await);
    let texto = body.to_string();
    assert!(!texto.contains("juan.secreto@example.com"));

    let eventos = body["eventos"].as_array().unwrap();
    assert_eq!(eventos.len(), 3);
    // Orden descendente: id 3 (tramo 8), id 2 (usuario 999), id 1 (usuario 8)
    assert!(eventos[0].get("entidad_nombre").is_none());
    assert!(eventos[1].get("entidad_nombre").is_none());
    assert_eq!(eventos[2]["entidad_nombre"], "Juan Pérez");
    assert_eq!(
        api.get(RUTA, EDITOR_BAJIO).await.estado,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        api.get(RUTA, LECTOR_BAJIO).await.estado,
        StatusCode::FORBIDDEN
    );
}

// Unión 15: `entidad_nombre` también nombra los eventos de catálogo del
// portal (unidad, operador, contacto y ruta), con el valor actual del
// registro. Un registro borrado deja el campo nulo; un teléfono o un correo
// nunca sale en la respuesta.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_union_entidad_nombre_en_eventos_de_catalogo(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    pool.execute(
        r#"
        INSERT INTO bitacora_eventos
            (operacion_id, instante, actor_id, actor_nombre, accion, entidad, entidad_id,
             cliente_id, antes, despues)
        VALUES
            (gen_random_uuid(), '2026-12-16 01:00:00+00', 2, 'Bea', 'operador_baja', 'operador', 3,
             2, '{"activo": true}', '{"activo": false}'),
            (gen_random_uuid(), '2026-12-16 02:00:00+00', 2, 'Bea', 'contacto_baja', 'contacto',
             (SELECT id FROM directorio_monitoreo WHERE nombre = 'Mariana Torres'),
             2, '{"activo": true}', '{"activo": false}'),
            (gen_random_uuid(), '2026-12-16 03:00:00+00', 2, 'Bea', 'unidad_reactivada', 'unidad', 5,
             2, '{"activo": false, "placas": "GTO2099"}', '{"activo": true, "placas": "NUEVA-1"}'),
            (gen_random_uuid(), '2026-12-16 04:00:00+00', 2, 'Bea', 'ruta_oculta', 'ruta',
             (SELECT id FROM tramos_catalogo WHERE etiqueta = 'LEO-QRO'),
             2, '{"etiqueta": "LEO-QRO", "activo": true}', '{"etiqueta": "LEO-QRO", "activo": false}'),
            (gen_random_uuid(), '2026-12-16 05:00:00+00', 2, 'Bea', 'uso_ruta', 'tramo_catalogo',
             (SELECT id FROM tramos_catalogo WHERE etiqueta = 'LEO-QRO'),
             2, NULL, '{"veces_usada": 6}'),
            (gen_random_uuid(), '2026-12-16 06:00:00+00', 2, 'Bea', 'operador_baja', 'operador', 999999,
             2, '{"activo": true}', '{"activo": false}'),
            (gen_random_uuid(), '2026-12-16 07:00:00+00', 2, 'Bea', 'unidad_cambiada', 'unidad', 4,
             2, '{"economico": "LB-202"}', '{"economico": "LB-212"}'),
            (gen_random_uuid(), '2026-12-16 08:00:00+00', 2, 'Bea', 'operador_cambiado', 'operador', 4,
             2, '{"nombre": "Operador Dado de Baja"}', '{"nombre": "Operador Renombrado"}')"#,
    )
    .await
    .unwrap();
    // Una ruta guardada con la etiqueta vacía: su nombre se omite.
    pool.execute(
        "INSERT INTO tramos_catalogo (cliente_id, etiqueta, ruta, origen, lugar_carga, destino, activo)
         VALUES (2, '', 'SIN-NOMBRE', 'Origen', 'Lugar', 'Destino', false)",
    )
    .await
    .unwrap();
    pool.execute(
        r#"INSERT INTO bitacora_eventos
            (operacion_id, instante, actor_id, actor_nombre, accion, entidad, entidad_id,
             cliente_id, antes, despues)
           VALUES (gen_random_uuid(), '2026-12-16 09:00:00+00', 2, 'Bea', 'ruta_oculta', 'ruta',
             (SELECT id FROM tramos_catalogo WHERE ruta = 'SIN-NOMBRE'),
             2, NULL, '{"activo": false}')"#,
    )
    .await
    .unwrap();

    let r = api.get("/api/v2/bitacora?limite=50", ADMIN).await;
    assert_eq!(r.estado, StatusCode::OK, "{}", r.texto);
    let eventos = r.json()["eventos"].as_array().unwrap().clone();
    let nombre_de = |accion: &str, entidad_id: i64| -> Value {
        eventos
            .iter()
            .find(|e| e["accion"] == accion && e["entidad_id"] == entidad_id)
            .unwrap_or_else(|| panic!("sin evento {accion} {entidad_id}: {eventos:?}"))[
            "entidad_nombre"
        ]
        .clone()
    };
    let id_ruta: i64 =
        sqlx::query_scalar("SELECT id FROM tramos_catalogo WHERE etiqueta = 'LEO-QRO'")
            .fetch_one(&pool)
            .await
            .unwrap();
    let id_contacto: i64 =
        sqlx::query_scalar("SELECT id FROM directorio_monitoreo WHERE nombre = 'Mariana Torres'")
            .fetch_one(&pool)
            .await
            .unwrap();
    let id_sin_nombre: i64 =
        sqlx::query_scalar("SELECT id FROM tramos_catalogo WHERE ruta = 'SIN-NOMBRE'")
            .fetch_one(&pool)
            .await
            .unwrap();

    assert_eq!(nombre_de("operador_baja", 3), json!("Alberto Nava Ruiz"));
    assert_eq!(
        nombre_de("contacto_baja", id_contacto),
        json!("Mariana Torres")
    );
    assert_eq!(nombre_de("unidad_reactivada", 5), json!("LB-209"));
    assert_eq!(nombre_de("ruta_oculta", id_ruta), json!("LEO-QRO"));
    assert_eq!(nombre_de("uso_ruta", id_ruta), json!("LEO-QRO"));
    assert_eq!(nombre_de("operador_baja", 999999), Value::Null);
    assert_eq!(nombre_de("ruta_oculta", id_sin_nombre), Value::Null);
    // El mismo número en dos tablas no se cruza: la 4 es unidad y operador.
    assert_eq!(nombre_de("unidad_cambiada", 4), json!("LB-202"));
    assert_eq!(
        nombre_de("operador_cambiado", 4),
        json!("Operador Dado de Baja")
    );
    // Nunca un teléfono ni un correo del registro.
    for dato in ["4775000010", "embarques@example.com", "4770000000"] {
        assert!(!r.texto.contains(dato), "{dato} en la respuesta");
    }
}
