//! Flujo SSE del motor (motor-reglas, R17/R19): sin sesión 401, cliente
//! 403, credenciales en la URL 400, eventos tras el commit que los origina,
//! cierre al bajar el rol y `planificacion` del detector de la 12.
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::http::{Method, StatusCode};
use comun::lectura::{ADMIN, Api, BAJIO, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, escenario};
use futures_util::StreamExt;
use sqlx::PgPool;
use tower::ServiceExt;
use tracker_api::casos::notificaciones::pasada_periodica;
use tracker_api::casos::reglas::evaluar_reglas;

const AHORA: i64 = 1_769_904_000;

fn ahora() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(AHORA as u64)
}

async fn encender(pool: &PgPool) {
    sqlx::query("SELECT tracker_cambiar_fase(true, 'prueba del motor')")
        .execute(pool)
        .await
        .unwrap();
}

/// Abre el flujo como `usuario` y devuelve el stream de bytes ya abierto.
async fn abrir_flujo(api: &Api, usuario: i64) -> axum::body::BodyDataStream {
    let token = api.token_de(usuario, true);
    let peticion = axum::http::Request::builder()
        .method(Method::GET)
        .uri("/api/v2/eventos")
        .header(axum::http::header::AUTHORIZATION, format!("Bearer {token}"))
        .body(axum::body::Body::empty())
        .unwrap();
    let respuesta = api.app.clone().oneshot(peticion).await.unwrap();
    assert_eq!(respuesta.status(), StatusCode::OK, "{respuesta:?}");
    assert_eq!(respuesta.headers()["content-type"], "text/event-stream");
    respuesta.into_body().into_data_stream()
}

async fn siguiente_bloque(
    flujo: &mut axum::body::BodyDataStream,
    acumulado: &mut String,
) -> Option<String> {
    loop {
        if let Some(corte) = acumulado.find("\n\n") {
            let bloque = acumulado[..corte].to_owned();
            acumulado.drain(..corte + 2);
            return Some(bloque);
        }
        match tokio::time::timeout(Duration::from_secs(10), flujo.next()).await {
            Ok(Some(Ok(bytes))) => acumulado.push_str(&String::from_utf8_lossy(&bytes)),
            _ => return None,
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_sin_sesion_401_cliente_403_y_credenciales_en_url_400(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;

    let sin_sesion = api.pedir(Method::GET, "/api/v2/eventos", None).await;
    assert_eq!(
        sin_sesion.estado,
        StatusCode::UNAUTHORIZED,
        "{}",
        sin_sesion.texto
    );

    let token = api.token_de(LECTOR_BAJIO, true);
    let cliente = api
        .pedir(Method::GET, "/api/v2/eventos", Some(&token))
        .await;
    assert_eq!(cliente.estado, StatusCode::FORBIDDEN, "{}", cliente.texto);
    assert_eq!(cliente.error().0, "sin_permiso");

    let token = api.token_de(ADMIN, true);
    for ruta in [
        "/api/v2/eventos?token=abc",
        "/api/v2/eventos?access_token=abc",
    ] {
        let respuesta = api.pedir(Method::GET, ruta, Some(&token)).await;
        assert_eq!(
            respuesta.estado,
            StatusCode::BAD_REQUEST,
            "{ruta}: {}",
            respuesta.texto
        );
        assert_eq!(respuesta.error().0, "datos_invalidos");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_un_disparo_del_job_llega_como_evento_alerta(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    encender(&pool).await;

    let mut flujo = abrir_flujo(&api, MONITORISTA).await;
    let mut acumulado = String::new();

    // Un tramo tardío de más: la pasada crea la alerta y publica el evento.
    let unidad: i64 =
        sqlx::query_scalar("SELECT id FROM unidades WHERE cliente_id = $1 AND activo LIMIT 1")
            .bind(BAJIO)
            .fetch_one(&pool)
            .await
            .unwrap();
    let viaje: i64 = sqlx::query_scalar(
        "INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio, estado) \
         VALUES ($1, $2, 'TN-SSE-1', '2026-02-02', 'en_curso') RETURNING id",
    )
    .bind(BAJIO)
    .bind(unidad)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO viaje_tramos (viaje_id, tramo_numero, estado, operador_monitoreo, \
            salida_carga, salida_carga_real) \
         VALUES ($1, 1, 'en_curso', 'GEO-01', to_timestamp($2), to_timestamp($3))",
    )
    .bind(viaje)
    .bind(AHORA - 7200)
    .bind(AHORA - 7200 + 40 * 60)
    .execute(&pool)
    .await
    .unwrap();
    evaluar_reglas(&pool, ahora()).await.unwrap();

    // Pueden llegar latidos antes que el evento si la pasada tardó: se leen
    // bloques hasta el de la alerta.
    let mut bloque = String::new();
    for _ in 0..10 {
        bloque = siguiente_bloque(&mut flujo, &mut acumulado)
            .await
            .expect("el disparo debió llegar como evento SSE");
        if bloque.contains("event: alerta") {
            break;
        }
    }
    assert!(bloque.contains("event: alerta"), "{bloque}");
    assert!(bloque.contains(&viaje.to_string()), "{bloque}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_si_el_rol_baja_el_flujo_se_cierra(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let mut flujo = abrir_flujo(&api, ADMIN).await;
    let mut acumulado = String::new();

    // El admin pierde el rol de monitoreo y llega un evento cualquiera: el
    // handler revalida sesión/rol y cierra el flujo (decisión 3 de dudas).
    sqlx::query("UPDATE decisiones_rol SET rol = 'cliente_editor' WHERE usuario_id = $1")
        .bind(ADMIN)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("SELECT pg_notify('tracker_eventos', '{\"tipo\":\"alerta\",\"alerta_id\":1,\"accion_id\":null,\"viaje_id\":null,\"lote_id\":null}')")
        .execute(&pool)
        .await
        .unwrap();

    let bloque = siguiente_bloque(&mut flujo, &mut acumulado).await;
    assert_eq!(
        bloque, None,
        "el flujo debió cerrarse sin entregar el evento: {bloque:?}"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_el_detector_publica_planificacion_tras_confirmar(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    encender(&pool).await;
    sqlx::query(
        "INSERT INTO notificaciones_estado (clave, valor) \
         VALUES ('planificacion_baseline_viaje_id', 0) ON CONFLICT DO NOTHING",
    )
    .execute(&pool)
    .await
    .unwrap();

    let mut flujo = abrir_flujo(&api, MONITORISTA).await;
    let mut acumulado = String::new();

    // Un viaje nuevo del editor dispara la detección de la 12.
    let unidad: i64 =
        sqlx::query_scalar("SELECT id FROM unidades WHERE cliente_id = $1 AND activo LIMIT 1")
            .bind(BAJIO)
            .fetch_one(&pool)
            .await
            .unwrap();
    sqlx::query(
        "INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio, estado, created_by_usuario_id) \
         VALUES ($1, $2, 'TN-SSE-PLAN', '2026-02-02', 'planificado', $3)",
    )
    .bind(BAJIO)
    .bind(unidad)
    .bind(EDITOR_BAJIO)
    .execute(&pool)
    .await
    .unwrap();

    pasada_periodica(&pool, ahora()).await;

    let bloque = siguiente_bloque(&mut flujo, &mut acumulado)
        .await
        .expect("la planificación debió llegar como evento SSE");
    assert!(bloque.contains("event: planificacion"), "{bloque}");
    assert!(bloque.contains("\"lote_id\""), "{bloque}");
}
