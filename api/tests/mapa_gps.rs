//! Receptor de ingesta GPS y retención (mapa-en-vivo, R2 y R3): secreto en
//! tiempo constante, límites, validación de dominio, idempotencia y purga
//! por lotes como `tracker_servicio`.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::sync::Arc;

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use tracker_api::clerk::http::ClienteHttp;
use tracker_api::clerk::verificador::{RelojDelSistema, Verificador};
use tracker_api::config::{ConfigClerk, ModoProveedorGps};
use tracker_api::gps::retencion;
use tracker_api::gps::{ConfigGpsRuntime, ProveedorGps, ProveedorGpsFalso};
use tracker_api::routes::{AppState, router};

const SECRETO: &str = "secreto-de-prueba-gps";

async fn sembrar(pool: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO clientes (id, nombre, slug, activo) OVERRIDING SYSTEM VALUE VALUES \
           (901,'Cliente Rev A','rev a',true),(902,'Cliente Rev B','rev b',true); \
         INSERT INTO unidades (id, cliente_id, economico, equipos, activo) OVERRIDING SYSTEM VALUE VALUES \
           (911,901,'REV-1','EQ-1, EQ-2',true),(912,902,'REV-1',NULL,true),\
           (913,902,'REV-3',NULL,true);",
    )
    .execute(pool)
    .await
    .unwrap();
}

fn estado(pool: PgPool, gps: ConfigGpsRuntime) -> AppState {
    let verificador = Verificador::nuevo(
        ConfigClerk {
            emisor: "http://127.0.0.1:9".to_owned(),
            partes_autorizadas: vec![],
        },
        ClienteHttp::nuevo().unwrap(),
        Arc::new(RelojDelSistema),
    );
    AppState {
        pool,
        verificador: Arc::new(verificador),
        reloj: Arc::new(RelojDelSistema),
        gps: Arc::new(gps),
    }
}

async fn ahora_bd(pool: &PgPool) -> String {
    // Hora de pared de Ciudad de México: al sufijo `-06:00` de cada llamada
    // le corresponde este reloj.
    sqlx::query_scalar(
        "SELECT to_char(now() AT TIME ZONE 'America/Mexico_City', 'YYYY-MM-DD\"T\"HH24:MI:SS')",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn post_gps(
    app: &axum::Router,
    cuerpo: Value,
    secreto: Option<&str>,
) -> (StatusCode, axum::http::HeaderMap, Value) {
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri("/api/v2/gps/ingesta")
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(secreto) = secreto {
        builder = builder.header("X-Tracker-Gps-Token", secreto);
    }
    let peticion = builder.body(Body::from(cuerpo.to_string())).unwrap();
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let cabeceras = respuesta.headers().clone();
    let bytes = to_bytes(respuesta.into_body(), usize::MAX).await.unwrap();
    (
        estado,
        cabeceras,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn reporte(identificador: &str, ts: &str) -> Value {
    json!({
        "economico_o_equipo": identificador,
        "lat": 21.1167,
        "lng": -101.6833,
        "velocidad": 50.0,
        "rumbo": 90.0,
        "ts": ts,
    })
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_ingesta_acepta_repetida_y_guarda_una_sola_vez(pool: PgPool) {
    sembrar(&pool).await;
    let app = router(estado(
        pool.clone(),
        ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some(SECRETO), 600),
    ));
    let ts = format!("{}-06:00", ahora_bd(&pool).await);

    let (estado1, _, cuerpo1) = post_gps(&app, reporte("EQ-1", &ts), Some(SECRETO)).await;
    assert_eq!(estado1, StatusCode::ACCEPTED, "{cuerpo1}");
    assert_eq!(cuerpo1["aceptado"], true);

    // Repetido tal cual: 202 otra vez y una sola fila.
    let (estado2, _, _) = post_gps(&app, reporte("EQ-1", &ts), Some(SECRETO)).await;
    assert_eq!(estado2, StatusCode::ACCEPTED);
    let filas: i64 =
        sqlx::query_scalar("SELECT count(*) FROM posiciones_gps WHERE unidad_id = 911")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(filas, 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_ingesta_sin_secreto_o_apagado_es_401(pool: PgPool) {
    sembrar(&pool).await;
    let ts = format!("{}-06:00", ahora_bd(&pool).await);
    for (gps, secreto, caso) in [
        (
            ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some(SECRETO), 600),
            None,
            "sin cabecera",
        ),
        (
            ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some(SECRETO), 600),
            Some("incorrecto"),
            "secreto incorrecto",
        ),
        (
            ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Apagado, Some(SECRETO), 600),
            Some(SECRETO),
            "proveedor apagado",
        ),
        (
            ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, None, 600),
            Some(SECRETO),
            "sin secreto configurado",
        ),
    ] {
        let app = router(estado(pool.clone(), gps));
        let (estado, _, cuerpo) = post_gps(&app, reporte("EQ-1", &ts), secreto).await;
        assert_eq!(estado, StatusCode::UNAUTHORIZED, "{caso}: {cuerpo}");
        assert_eq!(cuerpo["error"]["code"], "gps_no_autorizado", "{caso}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_ingesta_fuera_de_rango_es_400_nunca_500(pool: PgPool) {
    sembrar(&pool).await;
    let app = router(estado(
        pool.clone(),
        ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some(SECRETO), 600),
    ));
    let ts = format!("{}-06:00", ahora_bd(&pool).await);
    let futuro_lejano: String = sqlx::query_scalar(
        "SELECT to_char(now() + interval '30 days', 'YYYY-MM-DD\"T\"HH24:MI:SS\"-06:00\"')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let pasado_lejano: String = sqlx::query_scalar(
        "SELECT to_char(now() - interval '31 days', 'YYYY-MM-DD\"T\"HH24:MI:SS\"-06:00\"')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let mut casos: Vec<Value> = vec![
        json!({"economico_o_equipo":"EQ-1","lat":91.0,"lng":-101.6,"velocidad":50.0,"rumbo":90.0,"ts":ts}),
        json!({"economico_o_equipo":"EQ-1","lat":21.1,"lng":-101.6,"velocidad":-1.0,"rumbo":90.0,"ts":ts}),
        json!({"economico_o_equipo":"EQ-1","lat":21.1,"lng":-101.6,"velocidad":50.0,"rumbo":361.0,"ts":ts}),
        json!({"economico_o_equipo":"EQ-1","lat":21.1,"lng":-101.6,"velocidad":50.0,"rumbo":90.0,"ts":"no-es-fecha"}),
        reporte("EQ-1", &futuro_lejano),
        reporte("EQ-1", &pasado_lejano),
    ];
    casos[0] = casos.remove(0);
    for cuerpo in casos {
        let (estado, _, respuesta) = post_gps(&app, cuerpo.clone(), Some(SECRETO)).await;
        assert_eq!(estado, StatusCode::BAD_REQUEST, "{cuerpo}: {respuesta}");
        assert_eq!(respuesta["error"]["code"], "datos_invalidos", "{cuerpo}");
    }
    let filas: i64 = sqlx::query_scalar("SELECT count(*) FROM posiciones_gps")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(filas, 0);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_ingesta_ambigua_y_desconocida_dan_la_misma_respuesta(pool: PgPool) {
    sembrar(&pool).await;
    let app = router(estado(
        pool.clone(),
        ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some(SECRETO), 600),
    ));
    let ts = format!("{}-06:00", ahora_bd(&pool).await);
    let (estado_ambigua, _, cuerpo_ambigua) =
        post_gps(&app, reporte("REV-1", &ts), Some(SECRETO)).await;
    let (estado_nada, _, cuerpo_nada) = post_gps(&app, reporte("REV-9", &ts), Some(SECRETO)).await;
    assert_eq!(estado_ambigua, StatusCode::BAD_REQUEST, "{cuerpo_ambigua}");
    assert_eq!(estado_ambigua, estado_nada);
    assert_eq!(
        cuerpo_ambigua, cuerpo_nada,
        "ambigua y desconocida no se distinguen"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_ingesta_cuerpo_grande_413_y_tipo_no_json_415(pool: PgPool) {
    sembrar(&pool).await;
    let app = router(estado(
        pool.clone(),
        ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some(SECRETO), 600),
    ));
    let grande = "x".repeat(70 * 1024);
    let peticion = Request::builder()
        .method(Method::POST)
        .uri("/api/v2/gps/ingesta")
        .header(header::CONTENT_TYPE, "application/json")
        .header("X-Tracker-Gps-Token", SECRETO)
        .body(Body::from(grande))
        .unwrap();
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    assert_eq!(respuesta.status(), StatusCode::PAYLOAD_TOO_LARGE);

    let peticion = Request::builder()
        .method(Method::POST)
        .uri("/api/v2/gps/ingesta")
        .header(header::CONTENT_TYPE, "text/plain")
        .header("X-Tracker-Gps-Token", SECRETO)
        .body(Body::from("{}"))
        .unwrap();
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    assert_eq!(respuesta.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_ingesta_pasado_el_limite_es_429(pool: PgPool) {
    sembrar(&pool).await;
    let app = router(estado(
        pool.clone(),
        ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some(SECRETO), 2),
    ));
    let ts = format!("{}-06:00", ahora_bd(&pool).await);
    for i in 0..2 {
        let (estado, _, _) = post_gps(&app, reporte("EQ-1", &ts), Some(SECRETO)).await;
        assert_eq!(estado, StatusCode::ACCEPTED, "intento {i}");
    }
    let (estado, cabeceras, cuerpo) = post_gps(&app, reporte("EQ-1", &ts), Some(SECRETO)).await;
    assert_eq!(estado, StatusCode::TOO_MANY_REQUESTS, "{cuerpo}");
    assert_eq!(cuerpo["error"]["code"], "limite_excedido");
    assert!(cabeceras.contains_key(header::RETRY_AFTER));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_proveedor_falso_publica_y_el_servicio_registra(pool: PgPool) {
    sembrar(&pool).await;
    let falso = ProveedorGpsFalso::nuevo();
    let ts: i64 = sqlx::query_scalar("SELECT extract(epoch FROM now())::bigint")
        .fetch_one(&pool)
        .await
        .unwrap();
    falso.publicar(tracker_api::domain::gps::ReporteGps {
        identificador: "REV-3".to_owned(),
        lat: 21.1,
        lng: -101.6,
        velocidad: 50.0,
        rumbo: 90.0,
        ts_segundos: ts - 60,
    });
    let reporte = falso.siguiente().expect("el falso tenía un reporte");
    assert_eq!(reporte.identificador, "REV-3");
    let resultado = tracker_api::gps::ingesta::registrar(&pool, &reporte)
        .await
        .unwrap();
    assert!(matches!(
        resultado,
        tracker_api::gps::ingesta::ResultadoIngesta::Aceptado
    ));
    assert!(falso.siguiente().is_none(), "la cola se consumió");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_retencion_purga_por_lotes_y_no_dos_a_la_vez(pool: PgPool) {
    sembrar(&pool).await;
    // Referencia fija: 2026-12-16 12:00 -06 (90 días antes: 2026-09-17 12:00).
    sqlx::raw_sql(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) VALUES \
           (913,902,'2026-09-16 12:00:00-06',ST_SetSRID(ST_MakePoint(-101.6,21.1),4326)::geography,50,90),\
           (913,902,'2026-09-17 11:59:59-06',ST_SetSRID(ST_MakePoint(-101.6,21.1),4326)::geography,50,90),\
           (913,902,'2026-09-17 12:00:00-06',ST_SetSRID(ST_MakePoint(-101.6,21.1),4326)::geography,50,90),\
           (913,902,'2026-09-18 12:00:00-06',ST_SetSRID(ST_MakePoint(-101.6,21.1),4326)::geography,50,90);",
    )
    .execute(&pool)
    .await
    .unwrap();
    let ahora: i64 = sqlx::query_scalar(
        "SELECT extract(epoch FROM '2026-12-16 12:00:00-06'::timestamptz)::bigint",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    // Lote de 1: la pasada purga lo vencido lote a lote (las dos filas de
    // más de 90 días) y deja el borde exacto y la de 89 días.
    let borradas = retencion::pasada(&pool, ahora, 1).await.unwrap();
    assert_eq!(borradas, 2);
    let quedan_viejas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM posiciones_gps WHERE unidad_id = 913 AND ts < '2026-09-17 12:00:00-06'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(quedan_viejas, 0);

    // Con la llave tomada por otra sesión, la pasada no corre a la vez.
    let mut conn = pool.acquire().await.unwrap();
    let tomada: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock($1)")
        .bind(retencion::LLAVE_ADVISORY)
        .fetch_one(&mut *conn)
        .await
        .unwrap();
    assert!(tomada);
    // Una fila vieja más: con la llave tomada no se borra.
    sqlx::raw_sql(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) VALUES \
           (913,902,'2026-09-16 12:00:00-06',ST_SetSRID(ST_MakePoint(-101.6,21.1),4326)::geography,50,90);",
    )
    .execute(&pool)
    .await
    .unwrap();
    let en_espera = retencion::pasada(&pool, ahora, 100).await.unwrap();
    assert_eq!(en_espera, 0, "con otra pasada en curso, esta no borra");
    sqlx::query("SELECT pg_advisory_unlock($1)")
        .bind(retencion::LLAVE_ADVISORY)
        .execute(&mut *conn)
        .await
        .unwrap();
    drop(conn);

    let resto = retencion::pasada(&pool, ahora, 100).await.unwrap();
    assert_eq!(resto, 1);
    let vivas: i64 =
        sqlx::query_scalar("SELECT count(*) FROM posiciones_gps WHERE unidad_id = 913")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(vivas, 2, "quedan el borde exacto de 90 días y la de 89");
}
