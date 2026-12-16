//! Archivos del build y navegación de TanStack Router (convivencia R5 y R7).
//! El índice se prepara al arrancar y nunca se sirve como archivo estático.

use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{Method, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::any;
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use percent_encoding::percent_decode_str;
use ring::rand::{SecureRandom, SystemRandom};
use serde_json::json;
use tower_http::services::ServeDir;

use crate::config::ErrorConfig;
use crate::error::AppError;
use crate::routes::cabeceras::csp_de_la_web;

const MARCADOR: &str = "__TRACKER_CSP_NONCE__";

pub struct Web {
    directorio: PathBuf,
    archivos: ServeDir,
    partes: Vec<String>,
    emisor: String,
    aleatorio: SystemRandom,
}

fn configuracion_invalida() -> ErrorConfig {
    ErrorConfig::Invalida {
        variable: "WEB_DIR",
        motivo: "debe ser una carpeta con el index.html del build y su marcador de nonce"
            .to_owned(),
    }
}

impl Web {
    /// El emisor ya está validado y normalizado por ConfigClerk.
    pub fn desde(directorio: Option<OsString>, emisor: &str) -> Result<Option<Self>, ErrorConfig> {
        let Some(directorio) = directorio else {
            return Ok(None);
        };
        let directorio = PathBuf::from(directorio)
            .canonicalize()
            .map_err(|_| configuracion_invalida())?;
        let archivo = directorio.join("index.html");
        if archivo.is_symlink() || !archivo.is_file() {
            return Err(configuracion_invalida());
        }
        let html = std::fs::read_to_string(archivo).map_err(|_| configuracion_invalida())?;
        if !html.contains(MARCADOR) {
            return Err(configuracion_invalida());
        }
        // Vite solo añade nonce a los links de estilos y precarga. El favicon
        // de web/index.html es el único link adicional de la plantilla.
        let html = html.replace(
            "<link rel=\"icon\"",
            &format!("<link rel=\"icon\" nonce=\"{MARCADOR}\""),
        );
        let archivos = ServeDir::new(&directorio).append_index_html_on_directories(false);
        Ok(Some(Self {
            directorio,
            archivos,
            partes: html.split(MARCADOR).map(str::to_owned).collect(),
            emisor: emisor.to_owned(),
            aleatorio: SystemRandom::new(),
        }))
    }

    fn indice(&self) -> Result<Response, AppError> {
        let mut bytes = [0u8; 16];
        self.aleatorio
            .fill(&mut bytes)
            .map_err(|_| AppError::Interno)?;
        let nonce = STANDARD.encode(bytes);
        let politica = csp_de_la_web(&nonce, &self.emisor);
        Ok((
            [
                (header::CACHE_CONTROL, "no-store"),
                (header::CONTENT_SECURITY_POLICY, politica.as_str()),
            ],
            Html(self.partes.join(&nonce)),
        )
            .into_response())
    }
}

pub fn montar(api: Router, web: Option<Web>) -> Router {
    match web {
        Some(web) => api.fallback_service(any(servir).with_state(Arc::new(web))),
        None => api,
    }
}

/// Decodificar cada segmento una sola vez, igual que ServeDir. Un separador
/// codificado o un segmento relativo podría cambiar el significado de la ruta.
fn ruta_web(ruta: &str) -> Option<PathBuf> {
    let mut archivo = PathBuf::new();
    for parte in ruta.strip_prefix('/')?.split_terminator('/') {
        let parte = percent_decode_str(parte).decode_utf8().ok()?;
        if matches!(parte.as_ref(), "" | "." | "..") || parte.contains(['/', '\\', '\0']) {
            return None;
        }
        archivo.push(parte.as_ref());
    }
    Some(archivo)
}

async fn servir(State(web): State<Arc<Web>>, peticion: Request) -> Result<Response, AppError> {
    let Some(ruta) = ruta_web(peticion.uri().path()) else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    if ruta.starts_with("api") {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(json!({"error":{"code":"no_encontrado","message":"No existe esa ruta."}})),
        )
            .into_response());
    }
    if !matches!(*peticion.method(), Method::GET | Method::HEAD) {
        return Ok((
            StatusCode::METHOD_NOT_ALLOWED,
            [(header::ALLOW, "GET, HEAD")],
        )
            .into_response());
    }
    if ruta.as_os_str().is_empty() || ruta.as_os_str() == "index.html" {
        return web.indice();
    }

    // El build es de solo lectura. No permitir enlaces ni alias hacia fuera
    // de la carpeta o hacia el índice original sin su nonce.
    let archivo = web.directorio.join(&ruta);
    let asset = ruta.starts_with("assets");
    match tokio::fs::canonicalize(&archivo).await {
        Ok(real) if real == archivo => {}
        Err(error)
            if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) && !asset =>
        {
            return web.indice();
        }
        _ => return Ok(StatusCode::NOT_FOUND.into_response()),
    }

    let mut archivos = web.archivos.clone();
    let mut respuesta = archivos
        .try_call(peticion)
        .await
        .map_err(|_| AppError::Interno)?
        .map(axum::body::Body::new);
    if respuesta.status() == StatusCode::NOT_FOUND && !asset {
        return web.indice();
    }
    if respuesta.status().is_success() || respuesta.status() == StatusCode::NOT_MODIFIED {
        let cache = if asset {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        respuesta.headers_mut().insert(
            header::CACHE_CONTROL,
            axum::http::HeaderValue::from_static(cache),
        );
    }
    Ok(respuesta)
}
