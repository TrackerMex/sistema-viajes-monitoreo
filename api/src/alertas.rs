//! Alertas sin cuerpos, cabeceras, valores de consulta ni excepciones de terceros.
use crate::{clerk::http::ClienteHttp, error::AppError};
use axum::{
    Router,
    extract::{MatchedPath, Request},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use sentry::{Client, ClientOptions, Envelope, Level, protocol::Event, types::Dsn};
use std::{
    sync::{Arc, OnceLock},
    time::Duration,
};
use tokio::{sync::mpsc, task::JoinHandle, time::timeout};
use tower_http::catch_panic::CatchPanicLayer;

static EMISOR: OnceLock<Emisor> = OnceLock::new();

#[derive(Clone)]
pub struct Emisor {
    cliente: Option<Arc<Client>>,
    version: String,
}

enum Orden {
    Sobre(Box<Envelope>),
    Cerrar,
}
struct Transporte(mpsc::Sender<Orden>);

impl sentry::Transport for Transporte {
    fn send_envelope(&self, sobre: Envelope) {
        if self.0.try_send(Orden::Sobre(Box::new(sobre))).is_err() {
            tracing::warn!("no hay espacio en la cola de alertas");
        }
    }
}

async fn enviar(http: ClienteHttp, dsn: Dsn, mut cola: mpsc::Receiver<Orden>) {
    let url = dsn.envelope_api_url();
    let auth = dsn.to_auth(Some("tracker-api")).to_string();
    while let Some(Orden::Sobre(sobre)) = cola.recv().await {
        let mut contenido = Vec::new();
        if sobre.to_writer(&mut contenido).is_err() {
            tracing::warn!("no se pudo preparar la alerta");
            continue;
        }
        let Ok(peticion) = axum::http::Request::post(url.as_str())
            .header("X-Sentry-Auth", &auth)
            .header("Content-Type", "application/x-sentry-envelope")
            .body(http_body_util::Full::new(contenido.into()))
        else {
            tracing::warn!("destino de alertas no válido");
            continue;
        };
        if !matches!(http.pedir(peticion,Duration::from_secs(5),65536).await,Ok(r) if r.estado.is_success())
        {
            tracing::warn!("no se pudo entregar la alerta");
        }
    }
}

pub struct Guardia {
    tarea: Option<(mpsc::Sender<Orden>, JoinHandle<()>)>,
    pub emisor: Emisor,
}
impl Guardia {
    pub async fn cerrar(self) {
        if let Some((cola, mut tarea)) = self.tarea {
            let entrega = async {
                let _ = cola.send(Orden::Cerrar).await;
                let _ = (&mut tarea).await;
            };
            if timeout(Duration::from_secs(2), entrega).await.is_err() {
                tarea.abort();
            }
        }
    }
}

pub fn iniciar() -> Result<Guardia, &'static str> {
    let version = std::env::var("TRACKER_VERSION").unwrap_or_else(|_| "local".to_string());
    let mut tarea = None;
    let cliente = if let Some(texto) = std::env::var("SENTRY_DSN")
        .ok()
        .filter(|s| !s.trim().is_empty())
    {
        let error = "SENTRY_DSN debe ser un DSN https:// válido";
        let dsn = texto.parse::<Dsn>().map_err(|_| error)?;
        if dsn.envelope_api_url().scheme() != "https" {
            return Err(error);
        }
        let http =
            ClienteHttp::nuevo().map_err(|_| "no se pudo iniciar el transporte de alertas")?;
        let (tx, rx) = mpsc::channel(100);
        tarea = Some((tx.clone(), tokio::spawn(enviar(http, dsn.clone(), rx))));
        // El SDK recibe eventos construidos aquí. Las integraciones automáticas de
        // pánico y contexto podrían incluir el mensaje original y datos del proceso.
        let mut opciones = ClientOptions::default();
        opciones.dsn = Some(dsn);
        opciones.transport = Some(Arc::new(Arc::new(Transporte(tx))));
        opciones.default_integrations = false;
        opciones.send_default_pii = false;
        opciones.release = Some(version.clone().into());
        Some(Arc::new(Client::from_config(opciones)))
    } else {
        None
    };
    let emisor = Emisor { cliente, version };
    EMISOR
        .set(emisor.clone())
        .map_err(|_| "el emisor de alertas ya estaba preparado")?;
    Ok(Guardia { tarea, emisor })
}

enum Alerta<'a> {
    Peticion {
        metodo: &'static str,
        plantilla: &'a str,
    },
}

impl Emisor {
    fn emitir(&self, alerta: Alerta<'_>) {
        let mut evento = Event {
            release: Some(self.version.clone().into()),
            ..Default::default()
        };
        let (nivel, texto, componente, modo, codigo) = match alerta {
            Alerta::Peticion { metodo, plantilla } => {
                evento.tags.insert("metodo".into(), metodo.into());
                evento.tags.insert("ruta".into(), plantilla.into());
                (
                    Level::Error,
                    format!("{metodo} {plantilla} error_interno"),
                    "servidor",
                    "http",
                    Some("500".into()),
                )
            }
        };
        if let Some(cliente) = &self.cliente {
            evento.tags.insert("componente".into(), componente.into());
            evento.tags.insert("modo".into(), modo.into());
            if let Some(codigo) = codigo {
                evento.tags.insert("codigo".into(), codigo);
            }
            evento.level = nivel;
            evento.message = Some(texto);
            cliente.capture_event(evento, None);
        } else if nivel == Level::Warning {
            tracing::warn!(componente,modo,?codigo,version=%self.version,"{texto}");
        } else {
            tracing::error!(componente,modo,?codigo,version=%self.version,"{texto}");
        }
    }
}

pub fn proteger(app: Router, emisor: Emisor) -> Router {
    app.layer(CatchPanicLayer::custom(|_| {
        AppError::Interno.into_response()
    }))
    .layer(middleware::from_fn(move |req: Request, siguiente: Next| {
        let emisor = emisor.clone();
        async move {
            let plantilla = req.extensions().get::<MatchedPath>().cloned();
            let metodo = match req.method().as_str() {
                "GET" => "GET",
                "POST" => "POST",
                "PATCH" => "PATCH",
                "PUT" => "PUT",
                "DELETE" => "DELETE",
                "HEAD" => "HEAD",
                "OPTIONS" => "OPTIONS",
                _ => "otro",
            };
            let respuesta: Response = siguiente.run(req).await;
            if respuesta.status() == 500 {
                emisor.emitir(Alerta::Peticion {
                    metodo,
                    plantilla: plantilla.as_ref().map_or("sin ruta", |r| r.as_str()),
                });
            }
            respuesta
        }
    }))
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod pruebas {
    use super::*;
    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode},
        routing::get,
    };
    use std::sync::Mutex;
    use tower::ServiceExt;
    #[derive(Default)]
    struct Memoria(Mutex<Vec<u8>>);
    impl sentry::Transport for Memoria {
        fn send_envelope(&self, sobre: sentry::Envelope) {
            sobre
                .to_writer(&mut *self.0.lock().expect("memoria"))
                .expect("sobre");
        }
    }
    fn emisor_con_memoria() -> (Emisor, Arc<Memoria>) {
        let memoria = Arc::new(Memoria::default());
        let mut opciones = ClientOptions::default();
        opciones.dsn = Some("https://prueba@example.invalid/1".parse().expect("dsn"));
        opciones.transport = Some(Arc::new(memoria.clone()));
        opciones.default_integrations = false;
        opciones.send_default_pii = false;
        let emisor = Emisor {
            cliente: Some(Arc::new(sentry::Client::from_config(opciones))),
            version: "build-prueba".into(),
        };
        (emisor, memoria)
    }

    fn texto_de(memoria: &Memoria) -> String {
        String::from_utf8(memoria.0.lock().expect("memoria").clone()).expect("json")
    }

    #[tokio::test]
    async fn r21_error_y_panico_solo_emiten_la_plantilla_y_etiquetas_seguras() {
        let (emisor, memoria) = emisor_con_memoria();
        let app = proteger(
            Router::new()
                .route(
                    "/viajes/{id}",
                    get(|| async { StatusCode::INTERNAL_SERVER_ERROR }),
                )
                .route("/panico", get(|| async { panic!("cuerpo-secreto") })),
            emisor,
        );
        let app = crate::routes::cabeceras::aplicar(app);
        for url in ["/viajes/id-privado?q=consulta-oculta", "/panico"] {
            let r = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri(url)
                        .header("authorization", "token-oculto")
                        .header("cookie", "sesion=valor-cookie-secreto")
                        .header("x-correo", "secreto@example.invalid")
                        .body(Body::from(
                            "cuerpo-secreto $2y$10$hashsecreto secreto@example.invalid",
                        ))
                        .expect("petición"),
                )
                .await
                .expect("respuesta");
            assert_eq!(r.status(), StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(r.headers()["x-content-type-options"], "nosniff");
            assert_eq!(r.headers()["x-frame-options"], "DENY");
            assert!(r.headers().contains_key("content-security-policy"));
        }
        let texto = texto_de(&memoria);
        for esperado in [
            "GET",
            "/viajes/{id}",
            "/panico",
            "error_interno",
            "build-prueba",
            "servidor",
            "http",
        ] {
            assert!(texto.contains(esperado), "{esperado}");
        }
        for privado in [
            "id-privado",
            "consulta-oculta",
            "token-oculto",
            "cuerpo-secreto",
            "valor-cookie-secreto",
            "secreto@example.invalid",
            "$2y$10$hashsecreto",
            "$2y$",
        ] {
            assert!(!texto.contains(privado), "se filtró {privado}");
        }
    }
}
