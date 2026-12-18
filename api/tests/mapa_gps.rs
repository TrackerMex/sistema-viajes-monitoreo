//! Receptor de ingesta GPS y retención (mapa-en-vivo, R2 y R3): secreto en
//! tiempo constante, límites, validación de dominio, idempotencia y purga
//! por lotes como `tracker_servicio`.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::sync::Arc;

use std::net::SocketAddr;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{Method, Request, StatusCode, header};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Acquire, PgPool};
use tower::ServiceExt;
use tracker_api::clerk::http::ClienteHttp;
use tracker_api::clerk::verificador::{RelojDelSistema, Verificador};
use tracker_api::config::{ConfigClerk, ConfigGps, ModoProveedorGps};
use tracker_api::gps::retencion;
use tracker_api::gps::{ConfigGpsRuntime, ProveedorGps, ProveedorGpsFalso};
use tracker_api::limite::Red;
use tracker_api::routes::{AppState, router};

const SECRETO: &str = "secreto-de-prueba-gps";

async fn sembrar(pool: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO clientes (id, nombre, slug, activo) OVERRIDING SYSTEM VALUE VALUES \
           (901,'Cliente Rev A','rev a',true),(902,'Cliente Rev B','rev b',true); \
         INSERT INTO unidades (id, cliente_id, economico, equipos, activo) OVERRIDING SYSTEM VALUE VALUES \
           (911,901,'REV-1','EQ-1, EQ-2',true),(912,902,'REV-1',NULL,true),\
           (913,902,'REV-3',NULL,true); \
         INSERT INTO gps_equipos (identificador, unidad_id, confirmado_por, confirmado_at) VALUES \
           ('eq-1',911,'prueba',now() - interval '1 day'),('eq-2',911,'prueba',now() - interval '1 day');",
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
        eventos: tokio::sync::broadcast::channel(16).0,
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

/// Envío con conexión (y cabecera de proxy) explícitas: el receptor detrás de Traefik.
async fn post_gps_con_conexion(
    app: &axum::Router,
    cuerpo: Value,
    secreto: Option<&str>,
    conexion: SocketAddr,
    xff: Option<&str>,
) -> (StatusCode, axum::http::HeaderMap, Value) {
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri("/api/v2/gps/ingesta")
        .header(header::CONTENT_TYPE, "application/json")
        .extension(ConnectInfo(conexion));
    if let Some(secreto) = secreto {
        builder = builder.header("X-Tracker-Gps-Token", secreto);
    }
    if let Some(xff) = xff {
        builder = builder.header("x-forwarded-for", xff);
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

/// Envío del cuerpo tal cual, sin pasar por `Value`.
async fn post_gps_crudo(
    app: &axum::Router,
    cuerpo: &str,
    secreto: Option<&str>,
) -> (StatusCode, axum::http::HeaderMap, Value) {
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri("/api/v2/gps/ingesta")
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(secreto) = secreto {
        builder = builder.header("X-Tracker-Gps-Token", secreto);
    }
    let peticion = builder.body(Body::from(cuerpo.to_owned())).unwrap();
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
    let espera: u64 = cabeceras[header::RETRY_AFTER]
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((1..=60).contains(&espera), "Retry-After {espera}");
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

// ── Correcciones de la revisión cruzada (encargo 8) ─────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_origen_detras_del_proxy_y_dos_origenes(pool: PgPool) {
    sembrar(&pool).await;
    let app = router(estado(
        pool.clone(),
        ConfigGpsRuntime::para_pruebas_con_proxies(
            ModoProveedorGps::Http,
            Some(SECRETO),
            1,
            vec![Red::leer("127.0.0.1").unwrap()],
        ),
    ));
    let ts = format!("{}-06:00", ahora_bd(&pool).await);
    let proxy = SocketAddr::from(([127, 0, 0, 1], 5000));
    let uno = "203.0.113.9";
    let otro = "198.51.100.8";
    assert_eq!(
        post_gps_con_conexion(&app, reporte("EQ-1", &ts), Some(SECRETO), proxy, Some(uno))
            .await
            .0,
        StatusCode::ACCEPTED
    );
    // El mismo origen detrás del proxy agota su ventana.
    assert_eq!(
        post_gps_con_conexion(&app, reporte("EQ-1", &ts), Some(SECRETO), proxy, Some(uno))
            .await
            .0,
        StatusCode::TOO_MANY_REQUESTS
    );
    // Otro origen detrás del mismo proxy no hereda la cuota.
    assert_eq!(
        post_gps_con_conexion(&app, reporte("EQ-1", &ts), Some(SECRETO), proxy, Some(otro))
            .await
            .0,
        StatusCode::ACCEPTED
    );
    // Una conexión que no es proxy de confianza no usa la cabecera: manda la conexión.
    let directo = SocketAddr::from(([10, 0, 0, 1], 5000));
    assert_eq!(
        post_gps_con_conexion(
            &app,
            reporte("EQ-1", &ts),
            Some(SECRETO),
            directo,
            Some(uno)
        )
        .await
        .0,
        StatusCode::ACCEPTED
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_los_fallos_no_gastan_la_cuota_del_proveedor(pool: PgPool) {
    sembrar(&pool).await;
    let app = router(estado(
        pool.clone(),
        ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some(SECRETO), 2),
    ));
    let ts = format!("{}-06:00", ahora_bd(&pool).await);
    // Dos fallos agotan la cuota de fallos de este origen.
    for _ in 0..2 {
        assert_eq!(
            post_gps(&app, reporte("EQ-1", &ts), Some("otro")).await.0,
            StatusCode::UNAUTHORIZED
        );
    }
    assert_eq!(
        post_gps(&app, reporte("EQ-1", &ts), Some("otro")).await.0,
        StatusCode::TOO_MANY_REQUESTS
    );
    // El proveedor, desde la misma IP, conserva su cuota.
    for _ in 0..2 {
        assert_eq!(
            post_gps(&app, reporte("EQ-1", &ts), Some(SECRETO)).await.0,
            StatusCode::ACCEPTED
        );
    }
    assert_eq!(
        post_gps(&app, reporte("EQ-1", &ts), Some(SECRETO)).await.0,
        StatusCode::TOO_MANY_REQUESTS
    );
}

#[test]
fn r2_un_secreto_corto_impide_arrancar_y_no_se_muestra() {
    let con = |proveedor: &str, secreto: Option<&str>| {
        let proveedor = proveedor.to_owned();
        let secreto = secreto.map(str::to_owned);
        ConfigGps::desde(move |variable| match variable {
            "GPS_PROVEEDOR" => Some(proveedor.clone()),
            "GPS_INGESTA_SECRETO" => secreto.clone(),
            _ => None,
        })
    };
    let error = con("http", Some("corto")).expect_err("un secreto corto no arranca");
    let texto = error.to_string();
    assert!(texto.contains("GPS_INGESTA_SECRETO"), "{texto}");
    assert!(!texto.contains("corto"), "{texto}");
    let largo = "x".repeat(32);
    assert!(con("http", Some(largo.as_str())).is_ok());
    // Con el proveedor apagado o falso no se exige longitud.
    assert!(con("apagado", Some("corto")).is_ok());
    assert!(con("falso", Some("corto")).is_ok());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_cuerpo_json_estricto(pool: PgPool) {
    sembrar(&pool).await;
    let app = router(estado(
        pool.clone(),
        ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some(SECRETO), 600),
    ));
    let ts = format!("{}-06:00", ahora_bd(&pool).await);
    let base = |extra: &str| {
        format!(
            r#"{{"economico_o_equipo":"EQ-1","lat":21.1,"lng":-101.6,"velocidad":50,"rumbo":90,"ts":"{ts}"{extra}}}"#
        )
    };
    let casos: Vec<(&str, String)> = vec![
        ("JSON inválido", "{\"lat\":".to_owned()),
        (
            "clave repetida",
            format!(
                r#"{{"economico_o_equipo":"EQ-1","lat":95,"lat":21.1,"lng":-101.6,"velocidad":50,"rumbo":90,"ts":"{ts}"}}"#
            ),
        ),
        (
            "NUL en el identificador",
            format!(
                r#"{{"economico_o_equipo":"EQ\u0000-1","lat":21.1,"lng":-101.6,"velocidad":50,"rumbo":90,"ts":"{ts}"}}"#
            ),
        ),
        (
            "JSON profundo",
            format!(
                r#"{{"economico_o_equipo":"EQ-1","lat":{},"lng":-101.6,"velocidad":50,"rumbo":90,"ts":"{ts}"}}"#,
                "[".repeat(200) + &"]".repeat(200)
            ),
        ),
        (
            "número enorme",
            format!(
                r#"{{"economico_o_equipo":"EQ-1","lat":1e400,"lng":-101.6,"velocidad":50,"rumbo":90,"ts":"{ts}"}}"#
            ),
        ),
        (
            "identificador vacío",
            format!(
                r#"{{"economico_o_equipo":"   ","lat":21.1,"lng":-101.6,"velocidad":50,"rumbo":90,"ts":"{ts}"}}"#
            ),
        ),
        (
            "longitud fuera de rango",
            format!(
                r#"{{"economico_o_equipo":"EQ-1","lat":21.1,"lng":181,"velocidad":50,"rumbo":90,"ts":"{ts}"}}"#
            ),
        ),
        ("tipo y rango válidos", base("")),
    ];
    for (caso, texto) in casos {
        let esperado = if caso == "tipo y rango válidos" {
            StatusCode::ACCEPTED
        } else {
            StatusCode::BAD_REQUEST
        };
        let (estado, _, respuesta) = post_gps_crudo(&app, &texto, Some(SECRETO)).await;
        assert_eq!(estado, esperado, "{caso}: {respuesta}");
        if esperado == StatusCode::BAD_REQUEST {
            assert_eq!(
                respuesta["error"]["code"], "datos_invalidos",
                "{caso}: {respuesta}"
            );
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_la_guarda_sql_detiene_nan_porque_postgres_lo_ordena_arriba(pool: PgPool) {
    // PostgreSQL no sigue IEEE 754 al comparar: trata NaN como mayor.
    let mayor: bool = sqlx::query_scalar("SELECT abs('NaN'::float8) > 90")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(mayor, "PostgreSQL ordena NaN arriba");
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_servicio")
        .execute(&mut *tx)
        .await
        .unwrap();
    let error = sqlx::query(
        "SELECT tracker_registrar_posicion('REV-3', now(), 'NaN'::float8, -101.6, 50, 90)",
    )
    .execute(&mut *tx)
    .await
    .unwrap_err();
    assert_eq!(error.as_database_error().unwrap().code().unwrap(), "22023");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_una_pasada_cancelada_no_deja_la_llave_tomada(pool: PgPool) {
    sembrar(&pool).await;
    sqlx::raw_sql(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         SELECT 913, 902, '2026-01-01 00:00:00-06'::timestamptz + (n || ' seconds')::interval, \
                ST_SetSRID(ST_MakePoint(-101.6, 21.1), 4326)::geography, 50, 90 \
           FROM generate_series(1, 3000) n;",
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
    // Con una sola conexión, lo que sigue a la cancelación espera a que sqlx la
    // devuelva con su transacción ya deshecha.
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect_with((*pool.connect_options()).clone())
        .await
        .unwrap();
    // Se cancela a media purga: muchos lotes de uno.
    let cancelada = tokio::time::timeout(
        Duration::from_millis(20),
        retencion::pasada(&pool, ahora, 1),
    )
    .await;
    assert!(
        cancelada.is_err(),
        "la pasada debía seguir en curso al cancelarse"
    );
    // Ninguna sesión de esta base conserva la llave: `pg_locks` es de todo el
    // servidor y otras pruebas purgan a la vez en la suya.
    let tomadas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_locks \
          WHERE locktype = 'advisory' AND granted AND objid::bigint = $1 \
            AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
    )
    .bind(retencion::LLAVE_ADVISORY)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(tomadas, 0, "la llave quedó tomada tras cancelar");
    // Y la siguiente pasada sí purga (lo que la cancelada no alcanzó).
    let borradas = retencion::pasada(&pool, ahora, 1000).await.unwrap();
    assert!(borradas > 0, "la pasada siguiente no pudo purgar");
    let quedan: i64 =
        sqlx::query_scalar("SELECT count(*) FROM posiciones_gps WHERE unidad_id = 913")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(quedan, 0, "quedaron posiciones vencidas");
}

// ── Huecos de cobertura (encargo 10) ────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_r3_en_convivencia_el_receptor_guarda_y_la_purga_borra(pool: PgPool) {
    sembrar(&pool).await;
    // Fase de escritura apagada de forma explícita.
    sqlx::raw_sql("SELECT tracker_cambiar_fase(false, 'prueba de convivencia')")
        .execute(&pool)
        .await
        .unwrap();
    let encendida: bool = sqlx::query_scalar("SELECT encendida FROM capacidad_escritura")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!encendida);

    // R2: el receptor guarda igual (tabla nueva sin contraparte en MariaDB).
    let app = router(estado(
        pool.clone(),
        ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some(SECRETO), 600),
    ));
    let ts = format!("{}-06:00", ahora_bd(&pool).await);
    let (estado1, _, cuerpo) = post_gps(&app, reporte("EQ-1", &ts), Some(SECRETO)).await;
    assert_eq!(estado1, StatusCode::ACCEPTED, "{cuerpo}");
    let filas: i64 = sqlx::query_scalar("SELECT count(*) FROM posiciones_gps")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(filas, 1);

    // R3: la purga también corre y borra lo vencido.
    sqlx::raw_sql(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         VALUES (913, 902, '2026-01-01 00:00:00-06', \
                 ST_SetSRID(ST_MakePoint(-101.6, 21.1), 4326)::geography, 50, 90);",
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
    assert_eq!(retencion::pasada(&pool, ahora, 1000).await.unwrap(), 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_la_purga_no_bloquea_lecturas_ni_ingesta(pool: PgPool) {
    sembrar(&pool).await;
    sqlx::raw_sql(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         SELECT 913, 902, '2026-01-01 00:00:00-06'::timestamptz + (n || ' seconds')::interval, \
                ST_SetSRID(ST_MakePoint(-101.6, 21.1), 4326)::geography, 50, 90 \
           FROM generate_series(1, 50) n; \
         INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         VALUES (913, 902, now() - interval '1 hour', \
                 ST_SetSRID(ST_MakePoint(-101.6, 21.1), 4326)::geography, 50, 90);",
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

    // Una purga abierta sobre un lote, sin confirmar.
    let mut conexion_purga = pool.acquire().await.unwrap();
    let mut purga = conexion_purga.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_servicio")
        .execute(&mut *purga)
        .await
        .unwrap();
    let tomada: bool = sqlx::query_scalar("SELECT pg_try_advisory_xact_lock($1)")
        .bind(retencion::LLAVE_ADVISORY)
        .fetch_one(&mut *purga)
        .await
        .unwrap();
    assert!(tomada);
    let borradas: i64 =
        sqlx::query_scalar("SELECT tracker_purgar_posiciones(to_timestamp($1), $2)")
            .bind(ahora)
            .bind(1000)
            .fetch_one(&mut *purga)
            .await
            .unwrap();
    assert!(borradas > 0);

    // Un usuario de monitoreo para la sesión de `tracker_app` de la lectura.
    sqlx::raw_sql(
        "INSERT INTO usuarios (id, email, nombre, password_hash, role, activo) \
         VALUES (901, 'revision@example.com', 'Revisión', 'x', 'admin', true); \
         INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
         VALUES (901, 'admin', 'admin', 'prueba');",
    )
    .execute(&pool)
    .await
    .unwrap();

    // Otra conexión como `tracker_app` lee la última posición con un tope de
    // tiempo corto: si la purga la bloqueara, la consulta fallaría.
    let mut conexion_lectora = pool.acquire().await.unwrap();
    let mut lectura = conexion_lectora.begin().await.unwrap();
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *lectura)
        .await
        .unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *lectura)
        .await
        .unwrap();
    sqlx::query("SELECT set_config('tracker.usuario_id', $1, true)")
        .bind("901")
        .execute(&mut *lectura)
        .await
        .unwrap();
    let ultima: Option<i64> =
        sqlx::query_scalar("SELECT id FROM posiciones_gps ORDER BY ts DESC LIMIT 1")
            .fetch_optional(&mut *lectura)
            .await
            .unwrap();
    assert!(ultima.is_some(), "no leyó la última posición");
    lectura.rollback().await.unwrap();

    // Y el receptor guarda otra posición distinta mientras la purga sigue abierta.
    let ts_segundos: i64 = sqlx::query_scalar("SELECT extract(epoch FROM now())::bigint")
        .fetch_one(&pool)
        .await
        .unwrap();
    let reporte = tracker_api::domain::gps::ReporteGps {
        identificador: "REV-3".to_owned(),
        lat: 21.1,
        lng: -101.6,
        velocidad: 50.0,
        rumbo: 90.0,
        ts_segundos: ts_segundos - 30,
    };
    let resultado = tokio::time::timeout(
        Duration::from_secs(2),
        tracker_api::gps::ingesta::registrar(&pool, &reporte),
    )
    .await
    .expect("la ingesta no debe esperar a la purga")
    .unwrap();
    assert!(matches!(
        resultado,
        tracker_api::gps::ingesta::ResultadoIngesta::Aceptado
    ));

    purga.rollback().await.unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_dos_pasadas_a_la_vez_borran_cada_fila_una_vez(pool: PgPool) {
    sembrar(&pool).await;
    sqlx::raw_sql(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         SELECT 913, 902, '2026-01-01 00:00:00-06'::timestamptz + (n || ' seconds')::interval, \
                ST_SetSRID(ST_MakePoint(-101.6, 21.1), 4326)::geography, 50, 90 \
           FROM generate_series(1, 400) n;",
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
    let (una, otra) = tokio::join!(
        retencion::pasada(&pool, ahora, 100),
        retencion::pasada(&pool, ahora, 100)
    );
    let total = una.unwrap() + otra.unwrap();
    assert_eq!(total, 400, "cada fila se borra una sola vez");
    let quedan: i64 =
        sqlx::query_scalar("SELECT count(*) FROM posiciones_gps WHERE unidad_id = 913")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(quedan, 0);
}

// ── Equipos confirmados (enmienda del 2026-12-17) ───────────────────────

/// Deja el equipo en esa unidad, confirmado hace tantos minutos.
async fn confirmar(pool: &PgPool, equipo: &str, unidad: i64, hace_minutos: i32) {
    sqlx::query(
        "INSERT INTO gps_equipos (identificador, unidad_id, confirmado_por, confirmado_at) \
         VALUES ($1, $2, 'prueba', now() - make_interval(mins => $3)) \
         ON CONFLICT (identificador) DO UPDATE \
            SET unidad_id = EXCLUDED.unidad_id, confirmado_at = EXCLUDED.confirmado_at",
    )
    .bind(equipo)
    .bind(unidad)
    .bind(hace_minutos)
    .execute(pool)
    .await
    .unwrap();
}

/// El instante de hace tantos minutos, como lo mandaría el proveedor.
async fn hace(pool: &PgPool, minutos: i32) -> String {
    sqlx::query_scalar(
        "SELECT to_char((now() - make_interval(mins => $1)) AT TIME ZONE 'UTC', \
                        'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')",
    )
    .bind(minutos)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// (unidad, cliente) de cada posición guardada, en orden.
async fn guardadas(pool: &PgPool) -> Vec<(i64, i64)> {
    sqlx::query_as("SELECT unidad_id, cliente_id FROM posiciones_gps ORDER BY ts")
        .fetch_all(pool)
        .await
        .unwrap()
}

fn receptor(pool: &PgPool) -> axum::Router {
    router(estado(
        pool.clone(),
        ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some(SECRETO), 600),
    ))
}

/// Lo que un cliente edita en el portal (R35 y R37 de la 15).
async fn el_cliente_b_declara(pool: &PgPool, equipo: &str) {
    sqlx::query("UPDATE unidades SET economico = $1, equipos = $1 WHERE id = 913")
        .bind(equipo)
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_un_cliente_que_declara_un_equipo_ajeno_no_corta_ni_recibe_sus_posiciones(pool: PgPool) {
    sembrar(&pool).await;
    let app = receptor(&pool);
    confirmar(&pool, "eq-7", 911, 60).await;
    el_cliente_b_declara(&pool, "EQ-7").await;
    let ts = hace(&pool, 1).await;
    let (estado, _, cuerpo) = post_gps(&app, reporte("EQ-7", &ts), Some(SECRETO)).await;
    assert_eq!(estado, StatusCode::ACCEPTED, "{cuerpo}");
    assert_eq!(guardadas(&pool).await, [(911, 901)]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_un_equipo_sin_confirmar_no_guarda_nada_aunque_un_cliente_lo_declare(pool: PgPool) {
    sembrar(&pool).await;
    let app = receptor(&pool);
    el_cliente_b_declara(&pool, "EQ-8").await;
    let ts = hace(&pool, 1).await;
    let (estado, _, cuerpo) = post_gps(&app, reporte("EQ-8", &ts), Some(SECRETO)).await;
    assert_eq!(estado, StatusCode::BAD_REQUEST, "{cuerpo}");
    let (_, _, desconocido) = post_gps(&app, reporte("EQ-9", &ts), Some(SECRETO)).await;
    assert_eq!(cuerpo, desconocido, "no se distingue de uno desconocido");
    assert_eq!(guardadas(&pool).await, []);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_mover_un_equipo_no_arrastra_posiciones_ni_acepta_reportes_de_antes(pool: PgPool) {
    sembrar(&pool).await;
    let app = receptor(&pool);
    confirmar(&pool, "eq-7", 911, 60).await;
    let antes = hace(&pool, 30).await;
    let (estado, _, _) = post_gps(&app, reporte("EQ-7", &antes), Some(SECRETO)).await;
    assert_eq!(estado, StatusCode::ACCEPTED);

    // Hace 10 minutos pasó a una unidad de otro cliente.
    confirmar(&pool, "eq-7", 913, 10).await;
    assert_eq!(guardadas(&pool).await, [(911, 901)], "la vieja se queda");
    // Un reporte atrasado es de cuando lo llevaba la otra unidad.
    let atrasado = hace(&pool, 20).await;
    let (estado, _, cuerpo) = post_gps(&app, reporte("EQ-7", &atrasado), Some(SECRETO)).await;
    assert_eq!(estado, StatusCode::BAD_REQUEST, "{cuerpo}");
    let despues = hace(&pool, 5).await;
    let (estado, _, _) = post_gps(&app, reporte("EQ-7", &despues), Some(SECRETO)).await;
    assert_eq!(estado, StatusCode::ACCEPTED);
    assert_eq!(guardadas(&pool).await, [(911, 901), (913, 902)]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_un_equipo_de_una_unidad_o_un_cliente_de_baja_no_guarda_nada(pool: PgPool) {
    sembrar(&pool).await;
    let app = receptor(&pool);
    confirmar(&pool, "eq-7", 913, 60).await;
    let ts = hace(&pool, 1).await;
    for (baja, alta) in [
        (
            "UPDATE unidades SET activo = false WHERE id = 913",
            "UPDATE unidades SET activo = true WHERE id = 913",
        ),
        (
            "UPDATE clientes SET activo = false WHERE id = 902",
            "UPDATE clientes SET activo = true WHERE id = 902",
        ),
    ] {
        sqlx::raw_sql(baja).execute(&pool).await.unwrap();
        let (estado, _, cuerpo) = post_gps(&app, reporte("EQ-7", &ts), Some(SECRETO)).await;
        assert_eq!(estado, StatusCode::BAD_REQUEST, "{baja}: {cuerpo}");
        assert_eq!(guardadas(&pool).await, [], "{baja}");
        sqlx::raw_sql(alta).execute(&pool).await.unwrap();
    }
    let (estado, _, _) = post_gps(&app, reporte("EQ-7", &ts), Some(SECRETO)).await;
    assert_eq!(estado, StatusCode::ACCEPTED, "de alta otra vez, sí");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_la_posicion_cero_cero_es_un_dato_invalido(pool: PgPool) {
    sembrar(&pool).await;
    let app = receptor(&pool);
    confirmar(&pool, "eq-7", 911, 60).await;
    let ts = hace(&pool, 1).await;
    for (lat, lng, esperado) in [
        (0.0, 0.0, StatusCode::BAD_REQUEST),
        (-0.0, 0.0, StatusCode::BAD_REQUEST),
        // El ecuador y el meridiano por separado son lugares reales.
        (0.0, -78.5, StatusCode::ACCEPTED),
    ] {
        let mut cuerpo = reporte("EQ-7", &ts);
        cuerpo["lat"] = json!(lat);
        cuerpo["lng"] = json!(lng);
        let (estado, _, respuesta) = post_gps(&app, cuerpo, Some(SECRETO)).await;
        assert_eq!(estado, esperado, "({lat}, {lng}): {respuesta}");
        if esperado == StatusCode::BAD_REQUEST {
            assert_eq!(respuesta["error"]["code"], "datos_invalidos");
        }
    }
    assert_eq!(guardadas(&pool).await.len(), 1);
}
