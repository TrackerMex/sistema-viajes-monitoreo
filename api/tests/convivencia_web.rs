//! Convivencia R5–R9. El router real con un build mínimo y el pool cerrado.
//! Ninguna petición necesita credenciales, conectividad ni Docker.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_compression::tokio::bufread::{BrotliDecoder, GzipDecoder};
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use axum::response::Response;
use axum::routing::get;
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use comun::clerk::{JwksLocal, RelojDePrueba, estado, pool_sin_base};
use tokio::io::AsyncReadExt;
use tower::ServiceExt;
use tracker_api::routes::{
    cabeceras, router,
    web::{self, Web},
};

const EMISOR: &str = "https://cuentas.example";
const MARCADOR: &str = "__TRACKER_CSP_NONCE__";
const ICONO: &str = r#"<link rel="icon" type="image/svg+xml" href="/marca/tracker.svg" />"#;

struct Sitio(PathBuf);

impl Sitio {
    fn nuevo() -> Self {
        static N: AtomicUsize = AtomicUsize::new(1);
        let numero = N.fetch_add(1, Ordering::Relaxed);
        let raiz =
            std::env::temp_dir().join(format!("tracker-web-{}-{numero}", std::process::id()));
        fs::create_dir(&raiz).unwrap();
        let sitio = Self(raiz);
        fs::create_dir(sitio.dist()).unwrap();
        fs::create_dir(sitio.dist().join("assets")).unwrap();
        let html = format!(
            r#"<!doctype html><html><head><meta property="csp-nonce" nonce="{MARCADOR}">
            {ICONO}<link rel="stylesheet" href="/assets/a.css" nonce="{MARCADOR}">
            <style nonce="{MARCADOR}"></style></head><body>{}
            <script type="module" nonce="{MARCADOR}"></script></body></html>"#,
            "Inicio".repeat(200)
        );
        fs::write(sitio.dist().join("index.html"), html).unwrap();
        fs::write(sitio.0.join("fuera.txt"), "privado").unwrap();
        for nombre in [
            "assets/a.js",
            "assets/a.css",
            "logo.svg",
            "assets/fuente.woff2",
            "foto.webp",
            "foto.png",
        ] {
            fs::write(sitio.dist().join(nombre), "x".repeat(1025)).unwrap();
        }
        fs::write(sitio.dist().join("limite.css"), "x".repeat(1024)).unwrap();
        sitio
    }

    fn dist(&self) -> PathBuf {
        self.0.join("dist")
    }

    async fn app(&self) -> Router {
        let web = Web::desde(Some(self.dist().into_os_string()), EMISOR).unwrap();
        cabeceras::aplicar(web::montar(api().await, web))
    }
}

impl Drop for Sitio {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

async fn api() -> Router {
    let jwks = JwksLocal::con_la_principal().await;
    let pool = pool_sin_base();
    pool.close().await;
    router(estado(pool, jwks.verificador(RelojDePrueba::nuevo())))
        .route("/api/v2/datos", get(|| async { Json("x".repeat(1025)) }))
}

async fn peticion(app: &Router, metodo: Method, ruta: &str, codificacion: &str) -> Response {
    let mut pedido = Request::builder()
        .method(metodo.clone())
        .uri(ruta)
        .header(header::ORIGIN, "https://otro.example")
        .header(header::ACCEPT_ENCODING, codificacion);
    if metodo == Method::OPTIONS {
        pedido = pedido.header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET");
    }
    app.clone()
        .oneshot(pedido.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn obtener(app: &Router, ruta: &str) -> Response {
    peticion(app, Method::GET, ruta, "identity").await
}

async fn cuerpo(respuesta: Response) -> Vec<u8> {
    to_bytes(respuesta.into_body(), 65536)
        .await
        .unwrap()
        .to_vec()
}

#[tokio::test]
async fn r5_archivos_con_cache_segun_ruta_y_navegacion_sin_cache() {
    let sitio = Sitio::nuevo();
    let app = sitio.app().await;
    for ruta in [
        "/",
        "/index.html",
        "/inicio",
        "/viajes/7?q=carga",
        "/%69ndex.html",
    ] {
        let respuesta = obtener(&app, ruta).await;
        assert_eq!(respuesta.status(), 200, "{ruta}");
        assert_eq!(respuesta.headers()[header::CACHE_CONTROL], "no-store");
        assert_eq!(
            respuesta.headers()[header::CONTENT_TYPE],
            "text/html; charset=utf-8"
        );
        assert!(cuerpo(respuesta).await.starts_with(b"<!doctype html>"));
        let head = peticion(&app, Method::HEAD, ruta, "identity").await;
        assert_eq!(head.status(), 200);
        assert!(cuerpo(head).await.is_empty());
    }
    for (ruta, tipo, cache) in [
        (
            "/assets/a.css",
            "text/css",
            "public, max-age=31536000, immutable",
        ),
        ("/logo.svg", "image/svg+xml", "no-cache"),
    ] {
        for metodo in [Method::GET, Method::HEAD] {
            let respuesta = peticion(&app, metodo.clone(), ruta, "identity").await;
            assert_eq!(respuesta.status(), 200);
            assert_eq!(respuesta.headers()[header::CONTENT_TYPE], tipo);
            assert_eq!(respuesta.headers()[header::CACHE_CONTROL], cache);
            let bytes = cuerpo(respuesta).await;
            if metodo == Method::GET {
                assert_eq!(bytes, vec![b'x'; 1025]);
            } else {
                assert!(bytes.is_empty());
            }
        }
    }
}

#[tokio::test]
async fn r5_errores_de_api_y_assets_no_devuelven_la_aplicacion() {
    let sitio = Sitio::nuevo();
    let app = sitio.app().await;
    let respuesta = obtener(&app, "/api/v2/desconocida").await;
    assert_eq!(respuesta.status(), 404);
    let json: serde_json::Value = serde_json::from_slice(&cuerpo(respuesta).await).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"error":{"code":"no_encontrado","message":"No existe esa ruta."}})
    );
    let respuesta = obtener(&app, "/assets/no-existe.js").await;
    assert_eq!(respuesta.status(), 404);
    assert!(cuerpo(respuesta).await.is_empty());
    for ruta in ["/", "/inicio", "/logo.svg", "/assets/a.js"] {
        assert_eq!(
            peticion(&app, Method::POST, ruta, "identity")
                .await
                .status(),
            405
        );
    }
}

#[tokio::test]
async fn r5_nunca_sirve_archivos_fuera_del_directorio_ni_el_marcador_sin_procesar() {
    let sitio = Sitio::nuevo();
    #[cfg(unix)]
    std::os::unix::fs::symlink(sitio.0.join("fuera.txt"), sitio.dist().join("enlace")).unwrap();
    let app = sitio.app().await;
    let mut rutas = vec![
        "/../fuera.txt",
        "/%2E%2e/fuera.txt",
        "/a%2fb",
        "/%2Ffuera.txt",
        "/..%5cfuera.txt",
        "/..\\fuera.txt",
        "/./index.html",
        "/%2e/index.html",
        "//index.html",
    ];
    if cfg!(unix) {
        rutas.push("/enlace");
    }
    for ruta in rutas {
        let respuesta = obtener(&app, ruta).await;
        assert!(
            matches!(
                respuesta.status(),
                StatusCode::NOT_FOUND | StatusCode::BAD_REQUEST
            ),
            "{ruta}"
        );
        let texto = String::from_utf8(cuerpo(respuesta).await).unwrap();
        assert!(!texto.contains("privado") && !texto.contains(MARCADOR));
    }
}

#[tokio::test]
async fn r6_comprime_json_html_js_css_y_svg_sobre_un_kibibyte() {
    let sitio = Sitio::nuevo();
    let app = sitio.app().await;
    for ruta in [
        "/api/v2/datos",
        "/",
        "/assets/a.js",
        "/assets/a.css",
        "/logo.svg",
    ] {
        for (acepta, esperado) in [
            ("gzip, br", "br"),
            ("gzip", "gzip"),
            ("br;q=0, gzip", "gzip"),
        ] {
            let respuesta = peticion(&app, Method::GET, ruta, acepta).await;
            assert_eq!(respuesta.status(), 200);
            assert_eq!(
                respuesta.headers()[header::CONTENT_ENCODING],
                esperado,
                "{ruta}"
            );
            assert!(
                respuesta.headers()[header::VARY]
                    .as_bytes()
                    .eq_ignore_ascii_case(b"accept-encoding")
            );
            let bytes = cuerpo(respuesta).await;
            let mut original = Vec::new();
            if esperado == "br" {
                BrotliDecoder::new(bytes.as_slice())
                    .read_to_end(&mut original)
                    .await
                    .unwrap();
            } else {
                GzipDecoder::new(bytes.as_slice())
                    .read_to_end(&mut original)
                    .await
                    .unwrap();
            }
            if ruta == "/" {
                assert!(original.starts_with(b"<!doctype html>"));
            } else {
                assert_eq!(original, cuerpo(obtener(&app, ruta).await).await);
            }
        }
    }
    for ruta in [
        "/limite.css",
        "/foto.webp",
        "/foto.png",
        "/assets/fuente.woff2",
    ] {
        let respuesta = peticion(&app, Method::GET, ruta, "br,gzip").await;
        assert_eq!(respuesta.status(), 200);
        assert!(!respuesta.headers().contains_key(header::CONTENT_ENCODING));
    }
}

#[tokio::test]
async fn r7_nonce_distinto_por_respuesta_en_todas_las_etiquetas_y_en_la_csp() {
    let sitio = Sitio::nuevo();
    let app = sitio.app().await;
    let mut nonces = std::collections::HashSet::new();
    for ruta in ["/", "/", "/inicio", "/index.html"] {
        let respuesta = obtener(&app, ruta).await;
        let csp = respuesta.headers()[header::CONTENT_SECURITY_POLICY]
            .to_str()
            .unwrap()
            .to_owned();
        let html = String::from_utf8(cuerpo(respuesta).await).unwrap();
        assert!(!html.contains(MARCADOR));
        let nonce = html
            .split_once("nonce=\"")
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap();
        assert_eq!(STANDARD.decode(nonce).unwrap().len(), 16);
        assert!(nonces.insert(nonce.to_owned()));
        for etiqueta in [
            "<script ",
            "<link ",
            "<style ",
            "<meta property=\"csp-nonce\"",
        ] {
            let mut etiquetas = html.split(etiqueta).skip(1).peekable();
            assert!(etiquetas.peek().is_some());
            for resto in etiquetas {
                assert!(
                    resto
                        .split_once('>')
                        .unwrap()
                        .0
                        .contains(&format!("nonce=\"{nonce}\""))
                );
            }
        }
        assert_eq!(
            csp,
            format!(
                "default-src 'self'; script-src 'nonce-{nonce}' 'strict-dynamic' https: 'unsafe-inline'; style-src 'self' 'nonce-{nonce}'; img-src 'self' data: https://img.clerk.com; font-src 'self'; connect-src 'self' {EMISOR}; frame-src https://challenges.cloudflare.com; worker-src 'self' blob:; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'"
            )
        );
    }
}

#[tokio::test]
async fn r8_cabeceras_para_web_api_errores_y_rutas_desconocidas() {
    let sitio = Sitio::nuevo();
    let app = sitio.app().await;
    for ruta in [
        "/",
        "/assets/a.js",
        "/api/v2/datos",
        "/api/v2/salud",
        "/api/v2/viajes",
        "/api/no-existe",
        "/assets/ausente.css",
    ] {
        let respuesta = obtener(&app, ruta).await;
        let cabeceras = respuesta.headers();
        for (nombre, valor) in [
            ("Strict-Transport-Security", "max-age=31536000"),
            ("X-Content-Type-Options", "nosniff"),
            ("Referrer-Policy", "strict-origin-when-cross-origin"),
            ("X-Frame-Options", "DENY"),
            (
                "Permissions-Policy",
                "camera=(), microphone=(), geolocation=(), payment=(), usb=()",
            ),
            ("Cross-Origin-Opener-Policy", "same-origin"),
        ] {
            assert_eq!(cabeceras[nombre], valor, "{ruta}");
        }
        if ruta != "/" {
            assert_eq!(
                cabeceras[header::CONTENT_SECURITY_POLICY],
                "default-src 'none'; frame-ancestors 'none'; base-uri 'none'"
            );
        }
    }
}

#[tokio::test]
async fn r9_sin_cors_para_salud_rutas_con_sesion_y_preflight() {
    let sitio = Sitio::nuevo();
    let app = sitio.app().await;
    for (metodo, ruta, estado) in [
        (Method::GET, "/api/v2/salud", 503),
        (Method::GET, "/api/v2/viajes", 401),
        (Method::OPTIONS, "/api/v2/viajes", 405),
    ] {
        let respuesta = peticion(&app, metodo, ruta, "identity").await;
        assert_eq!(respuesta.status(), estado);
        assert!(
            !respuesta
                .headers()
                .keys()
                .any(|h| h.as_str().starts_with("access-control-"))
        );
    }
}

#[tokio::test]
async fn r5_web_opcional_o_error_de_arranque_sin_mostrar_la_ruta() {
    let sitio = Sitio::nuevo();
    let sin_web = Web::desde(None, EMISOR).unwrap();
    let app = cabeceras::aplicar(web::montar(api().await, sin_web));
    assert_eq!(obtener(&app, "/inicio").await.status(), 404);
    assert_eq!(obtener(&app, "/api/v2/datos").await.status(), 200);
    let indice = sitio.dist().join("index.html");
    fs::write(&indice, "Sin marcador").unwrap();
    for ruta in [
        sitio.0.clone(),
        sitio.dist(),
        indice,
        sitio.0.join("ausente"),
    ] {
        let error = Web::desde(Some(ruta.clone().into_os_string()), EMISOR)
            .err()
            .expect("debe fallar")
            .to_string();
        assert!(error.contains("WEB_DIR"));
        assert!(!error.contains(&ruta.display().to_string()));
    }
}

#[test]
fn r5_el_binario_rechaza_web_dir_sin_marcador_antes_de_abrir_el_puerto() {
    let sitio = Sitio::nuevo();
    fs::write(sitio.dist().join("index.html"), "Sin marcador").unwrap();
    // Un puerto ocupado permite distinguir el error de configuración del de
    // arranque y evita dejar al proceso escuchando si la validación se pierde.
    let reserva = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let salida = std::process::Command::new(env!("CARGO_BIN_EXE_tracker-api"))
        .env_clear()
        .env("API_ADDR", reserva.local_addr().unwrap().to_string())
        .env("DATABASE_URL", "postgres://localhost:5433/tracker")
        .env("CLERK_ISSUER", EMISOR)
        .env("CLERK_AUTHORIZED_PARTIES", "https://viajes.example")
        .env("WEB_DIR", sitio.dist())
        .output()
        .unwrap();
    assert_eq!(salida.status.code(), Some(1));
    let error = String::from_utf8_lossy(&salida.stderr);
    assert!(error.contains("WEB_DIR"));
    assert!(!error.contains(&sitio.0.display().to_string()));
}
