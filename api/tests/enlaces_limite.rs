//! Límite por IP de la ruta pública (specs/enlace-publico-seguimiento, R9):
//! 120 por minuto contando los 404, con `X-Forwarded-For` solo desde proxies
//! de confianza. Cada prueba arma su propio límite, sin tocar el entorno.

#![allow(clippy::unwrap_used)]

mod comun;

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{Method, Request};
use comun::clerk::{JwksLocal, RelojDePrueba, estado};
use sqlx::PgPool;
use tower::ServiceExt;
use tracker_api::limite::{LimitePublico, leer_proxies};
use tracker_api::routes::seguimiento_publico;

const TOKEN_INVALIDO: &str = "x";

async fn app_con_limite(pool: &PgPool, proxies: Vec<tracker_api::limite::Red>) -> Router {
    let jwks = JwksLocal::con_la_principal().await;
    let verificador = jwks.verificador(RelojDePrueba::nuevo());
    Router::new()
        .merge(seguimiento_publico::rutas_con_limite(Arc::new(
            LimitePublico::nuevo(proxies),
        )))
        .with_state(estado(pool.clone(), verificador))
}

async fn pedir(
    app: &Router,
    conexion: IpAddr,
    xff: Option<&str>,
) -> (u16, axum::http::HeaderMap, String) {
    pedir_token(app, conexion, xff, TOKEN_INVALIDO).await
}

async fn pedir_token(
    app: &Router,
    conexion: IpAddr,
    xff: Option<&str>,
    token: &str,
) -> (u16, axum::http::HeaderMap, String) {
    let mut peticion = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v2/s/{token}"));
    if let Some(xff) = xff {
        peticion = peticion.header("x-forwarded-for", xff);
    }
    let mut peticion = peticion.body(Body::empty()).unwrap();
    peticion
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::new(conexion, 443)));
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status().as_u16();
    let cabeceras = respuesta.headers().clone();
    let cuerpo = to_bytes(respuesta.into_body(), 1024 * 1024).await.unwrap();
    (
        estado,
        cabeceras,
        String::from_utf8(cuerpo.to_vec()).unwrap(),
    )
}

fn ip(texto: &str) -> IpAddr {
    texto.parse().unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_a_las_121_peticiones_responde_429_con_retry_after(pool: PgPool) {
    let app = app_con_limite(&pool, vec![]).await;
    let cliente = ip("203.0.113.10");
    for i in 0..120 {
        let (estado, _, _) = pedir(&app, cliente, None).await;
        assert_eq!(estado, 404, "petición {i}");
    }
    let (estado, cabeceras, texto) = pedir(&app, cliente, None).await;
    assert_eq!(estado, 429, "{texto}");
    assert!(texto.contains("\"code\":\"limite\""), "{texto}");
    let reintentar: u64 = cabeceras
        .get("retry-after")
        .unwrap()
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((1..=60).contains(&reintentar), "Retry-After: {reintentar}");
    assert_eq!(cabeceras.get("x-robots-tag").unwrap(), "noindex, nofollow");
    // Otra dirección no hereda el límite.
    let (estado, _, _) = pedir(&app, ip("203.0.113.11"), None).await;
    assert_eq!(estado, 404);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_token_no_utf8_cuenta_para_el_limite_y_da_el_404_unico(pool: PgPool) {
    // H1/R8: `%FF` no es UTF-8; Axum lo rechaza antes del cuerpo, pero la
    // petición cuenta para el límite y el cuerpo es el 404 único.
    let app = app_con_limite(&pool, vec![]).await;
    let cliente = ip("203.0.113.20");
    for i in 0..120 {
        let (estado, _, texto) = pedir_token(&app, cliente, None, "%FF").await;
        assert_eq!(estado, 404, "petición {i}: {texto}");
        assert_eq!(
            texto,
            r#"{"error":{"code":"no_encontrado","message":"Este enlace venció o no está disponible."}}"#
        );
    }
    let (estado, cabeceras, texto) = pedir_token(&app, cliente, None, "%FF").await;
    assert_eq!(estado, 429, "{texto}");
    assert!(texto.contains("\"code\":\"limite\""), "{texto}");
    assert!(cabeceras.get("retry-after").is_some(), "{cabeceras:?}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_xff_falsa_sin_proxy_no_cambia_la_direccion(pool: PgPool) {
    let app = app_con_limite(&pool, vec![]).await;
    let conexion = ip("198.51.100.4");
    // Cada petición inventa otra dirección en XFF: todas cuentan en la misma.
    for i in 0..120 {
        let (estado, _, _) = pedir(&app, conexion, Some(&format!("203.0.113.{i}"))).await;
        assert_eq!(estado, 404, "petición {i}");
    }
    let (estado, _, _) = pedir(&app, conexion, Some("203.0.113.250")).await;
    assert_eq!(estado, 429);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_xff_con_proxy_confiable_manda_el_cliente(pool: PgPool) {
    let app = app_con_limite(&pool, leer_proxies("10.0.0.0/8")).await;
    let proxy = ip("10.1.2.3");
    // El cliente real es la primera dirección no confiable desde la derecha;
    // variar la izquierda inventada no cambia su clave.
    for i in 0..120 {
        let (estado, _, _) =
            pedir(&app, proxy, Some(&format!("203.0.113.{i}, 198.51.100.8"))).await;
        assert_eq!(estado, 404, "petición {i}");
    }
    let (estado, _, _) = pedir(&app, proxy, Some("203.0.113.250, 198.51.100.8")).await;
    assert_eq!(estado, 429);
    // Otro cliente real tras el mismo proxy no está limitado.
    let (estado, _, _) = pedir(&app, proxy, Some("198.51.100.9")).await;
    assert_eq!(estado, 404);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_dos_cabeceras_xff_cuentan_una_sola_direccion(pool: PgPool) {
    let app = app_con_limite(&pool, leer_proxies("10.0.0.0/8")).await;
    let proxy = ip("10.1.1.1");
    // El cliente inventa una primera cabecera distinta en cada petición; el
    // proxy de confianza añade la suya al final con la dirección real.
    for i in 0..120 {
        let (estado, _, _) =
            pedir_con_xff(&app, proxy, &[&format!("203.0.113.{i}"), "198.51.100.8"]).await;
        assert_eq!(estado, 404, "petición {i}");
    }
    let (estado, _, _) = pedir_con_xff(&app, proxy, &["203.0.113.250", "198.51.100.8"]).await;
    assert_eq!(estado, 429);
    // Otra dirección real tras el mismo proxy no está limitada.
    let (estado, _, _) = pedir_con_xff(&app, proxy, &["198.51.100.9"]).await;
    assert_eq!(estado, 404);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_post_responde_405_con_allow_get_y_cabeceras(pool: PgPool) {
    let app = app_con_limite(&pool, vec![]).await;
    let mut peticion = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v2/s/{TOKEN_INVALIDO}"))
        .body(Body::empty())
        .unwrap();
    peticion
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::new(ip("203.0.113.10"), 443)));
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    assert_eq!(respuesta.status().as_u16(), 405);
    assert_eq!(respuesta.headers().get("allow").unwrap(), "GET");
    assert_eq!(
        respuesta.headers().get("x-robots-tag").unwrap(),
        "noindex, nofollow"
    );
    assert_eq!(
        respuesta.headers().get("cache-control").unwrap(),
        "no-store"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_ipv6_misma_64_comparte_el_limite(pool: PgPool) {
    let app = app_con_limite(&pool, vec![]).await;
    for i in 0..120 {
        let sufijo = if i % 2 == 0 { "1" } else { "2" };
        let (estado, _, _) = pedir(&app, ip(&format!("2001:db8:abcd:12::{sufijo}")), None).await;
        assert_eq!(estado, 404, "petición {i}");
    }
    let (estado, _, _) = pedir(&app, ip("2001:db8:abcd:12::3"), None).await;
    assert_eq!(estado, 429);
    let (estado, _, _) = pedir(&app, ip("2001:db8:abcd:13::1"), None).await;
    assert_eq!(estado, 404);
}

async fn pedir_con_xff(
    app: &Router,
    conexion: IpAddr,
    cabeceras: &[&str],
) -> (u16, axum::http::HeaderMap, String) {
    let mut peticion = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v2/s/{TOKEN_INVALIDO}"));
    for cabecera in cabeceras {
        peticion = peticion.header("x-forwarded-for", *cabecera);
    }
    let mut peticion = peticion.body(Body::empty()).unwrap();
    peticion
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::new(conexion, 443)));
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status().as_u16();
    let cabeceras = respuesta.headers().clone();
    let cuerpo = to_bytes(respuesta.into_body(), 1024 * 1024).await.unwrap();
    (
        estado,
        cabeceras,
        String::from_utf8(cuerpo.to_vec()).unwrap(),
    )
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_xff_malformada_cuenta_por_la_conexion(pool: PgPool) {
    let app = app_con_limite(&pool, leer_proxies("10.0.0.0/8")).await;
    let proxy = ip("10.1.2.3");
    for _ in 0..120 {
        let (estado, _, _) = pedir(&app, proxy, Some("no-es-una-ip")).await;
        assert_eq!(estado, 404);
    }
    let (estado, _, _) = pedir(&app, proxy, Some("tampoco")).await;
    assert_eq!(estado, 429);
}
