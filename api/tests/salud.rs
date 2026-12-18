//! R9 y R10: `GET /api/v2/salud` dice si PostgreSQL responde.
//! Desde migracion-auth-roles el `AppState` lleva el verificador de Clerk;
//! `/salud` no lo usa.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tower::ServiceExt;
use tracker_api::clerk::http::ClienteHttp;
use tracker_api::clerk::verificador::{RelojDelSistema, Verificador};
use tracker_api::config::ConfigClerk;
use tracker_api::routes::{AppState, router};

/// El estado de la API con un verificador de Clerk que nunca se usa.
fn estado(pool: PgPool) -> AppState {
    let clerk = ConfigClerk {
        emisor: "http://127.0.0.1:9".to_owned(),
        partes_autorizadas: vec!["http://localhost:5173".to_owned()],
    };
    let verificador = Verificador::nuevo(
        clerk,
        ClienteHttp::nuevo().unwrap(),
        Arc::new(RelojDelSistema),
    );
    AppState {
        pool,
        verificador: Arc::new(verificador),
        reloj: Arc::new(RelojDelSistema),
        gps: Arc::new(tracker_api::gps::ConfigGpsRuntime::apagado()),
        eventos: tokio::sync::broadcast::channel(16).0,
    }
}

struct Respuesta {
    estado: StatusCode,
    tipo: String,
    cuerpo: String,
    tardo: Duration,
}

async fn pedir_salud(pool: PgPool) -> Respuesta {
    let inicio = Instant::now();
    let respuesta = router(estado(pool))
        .oneshot(Request::get("/api/v2/salud").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let tardo = inicio.elapsed();
    let estado = respuesta.status();
    let tipo = respuesta
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|valor| valor.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let cuerpo = to_bytes(respuesta.into_body(), 64 * 1024).await.unwrap();
    Respuesta {
        estado,
        tipo,
        cuerpo: String::from_utf8(cuerpo.to_vec()).unwrap(),
        tardo,
    }
}

/// Pool hacia un servidor TCP que acepta conexiones y nunca contesta: un
/// PostgreSQL colgado.
async fn pool_hacia_servidor_mudo() -> PgPool {
    let servidor = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let puerto = servidor.local_addr().unwrap().port();
    tokio::spawn(async move {
        let mut abiertas = Vec::new();
        while let Ok((conexion, _)) = servidor.accept().await {
            abiertas.push(conexion);
        }
    });
    PgPoolOptions::new()
        .connect_lazy(&format!(
            "postgres://tracker:tracker@127.0.0.1:{puerto}/tracker"
        ))
        .unwrap()
}

/// Pool hacia un puerto donde no escucha nadie: un PostgreSQL apagado.
async fn pool_hacia_puerto_cerrado() -> PgPool {
    let puerto = {
        let libre = TcpListener::bind("127.0.0.1:0").await.unwrap();
        libre.local_addr().unwrap().port()
    };
    PgPoolOptions::new()
        .connect_lazy(&format!(
            "postgres://tracker:tracker@127.0.0.1:{puerto}/tracker"
        ))
        .unwrap()
}

const CUERPO_503: &str =
    r#"{"error":{"code":"base_no_disponible","message":"La base de datos no responde."}}"#;

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_salud_responde_200_con_estado_ok_y_base_ok(pool: PgPool) {
    let respuesta = pedir_salud(pool).await;

    assert_eq!(respuesta.estado, StatusCode::OK);
    assert_eq!(respuesta.tipo, "application/json");
    assert_eq!(respuesta.cuerpo, r#"{"estado":"ok","base":"ok"}"#);
}

#[tokio::test]
async fn r10_salud_responde_503_si_postgres_no_contesta_en_2_segundos() {
    let respuesta = pedir_salud(pool_hacia_servidor_mudo().await).await;

    assert_eq!(respuesta.estado, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(respuesta.tipo, "application/json");
    assert_eq!(respuesta.cuerpo, CUERPO_503);
    assert!(
        respuesta.tardo >= Duration::from_millis(1_900)
            && respuesta.tardo < Duration::from_millis(2_900),
        "debía rendirse a los 2 s; tardó {:?}",
        respuesta.tardo
    );
}

#[tokio::test]
async fn r10_salud_responde_503_sin_detalles_si_postgres_rechaza_la_conexion() {
    let respuesta = pedir_salud(pool_hacia_puerto_cerrado().await).await;

    assert_eq!(respuesta.estado, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(respuesta.cuerpo, CUERPO_503);
    assert!(
        respuesta.tardo < Duration::from_millis(2_900),
        "tardó {:?}",
        respuesta.tardo
    );
}

#[tokio::test]
async fn r9_salud_solo_acepta_get() {
    // Entrada externa pública (docs/security.md): cualquier otro método se
    // rechaza en el borde sin tocar la base.
    for metodo in ["POST", "PUT", "DELETE"] {
        let respuesta = router(estado(pool_hacia_puerto_cerrado().await))
            .oneshot(
                Request::builder()
                    .method(metodo)
                    .uri("/api/v2/salud")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            respuesta.status(),
            StatusCode::METHOD_NOT_ALLOWED,
            "{metodo}"
        );
    }
}

/// Mata el proceso del binario aunque la prueba falle.
struct Proceso(Child);

impl Drop for Proceso {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[tokio::test]
async fn r9_el_binario_sirve_la_salud_en_api_addr() {
    let puerto = {
        let libre = TcpListener::bind("127.0.0.1:0").await.unwrap();
        libre.local_addr().unwrap().port()
    };
    let direccion = format!("127.0.0.1:{puerto}");
    let _api = Proceso(
        Command::new(env!("CARGO_BIN_EXE_tracker-api"))
            .env_clear()
            .env("DATABASE_URL", std::env::var("DATABASE_URL").unwrap())
            .env("API_ADDR", &direccion)
            // Obligatorias desde migracion-auth-roles (R5); /salud no las usa.
            .env("CLERK_ISSUER", "https://clerk.example.com")
            .env("CLERK_AUTHORIZED_PARTIES", "http://localhost:5173")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );

    let mut conexion = None;
    for _ in 0..100 {
        if let Ok(abierta) = TcpStream::connect(&direccion) {
            conexion = Some(abierta);
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let mut conexion = conexion.expect("el binario no abrió API_ADDR en 5 s");
    conexion
        .write_all(b"GET /api/v2/salud HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .unwrap();
    let mut respuesta = String::new();
    conexion.read_to_string(&mut respuesta).unwrap();

    assert!(respuesta.starts_with("HTTP/1.1 200"), "{respuesta}");
    assert!(
        respuesta.ends_with(r#"{"estado":"ok","base":"ok"}"#),
        "{respuesta}"
    );
}
