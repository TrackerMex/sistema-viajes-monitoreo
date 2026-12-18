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
use crate::routes::cabeceras::{CSP_DEL_WORKER, csp_de_la_web};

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

/// Formato del build de Vite: atributos sin valor (crossorigin) o con valor
/// entre comillas. No contar como atributo un nonce dentro de otro valor.
fn atributos(mut texto: &str) -> Result<Vec<(&str, &str)>, ErrorConfig> {
    let mut pares = Vec::new();
    texto = texto.trim_ascii().trim_end_matches('/').trim_ascii_end();
    while !texto.is_empty() {
        let fin = texto
            .find(|c: char| c == '=' || c.is_ascii_whitespace())
            .unwrap_or(texto.len());
        let (nombre, resto) = texto.split_at(fin);
        if nombre.is_empty() {
            return Err(configuracion_invalida());
        }
        texto = resto.trim_ascii_start();
        let mut valor = "";
        if let Some(asignacion) = texto.strip_prefix('=') {
            let asignacion = asignacion.trim_ascii_start();
            let Some(comilla @ ('"' | '\'')) = asignacion.chars().next() else {
                return Err(configuracion_invalida());
            };
            (valor, texto) = asignacion[1..]
                .split_once(comilla)
                .ok_or_else(configuracion_invalida)?;
            texto = texto.trim_ascii_start();
        }
        pares.push((nombre, valor));
    }
    Ok(pares)
}

/// Validar una vez al arrancar. Solo el favicon de la plantilla puede venir
/// sin marcador. Nunca autorizar automáticamente un script o estilo sin él.
fn preparar_indice(mut html: String) -> Result<Vec<String>, ErrorConfig> {
    let mut metas = 0;
    let mut iconos = Vec::new();
    for (inicio, _) in html.match_indices('<') {
        let resto = &html[inicio + 1..];
        let fin = resto
            .find(|c: char| c.is_ascii_whitespace() || matches!(c, '>' | '/'))
            .ok_or_else(configuracion_invalida)?;
        let etiqueta = resto[..fin].to_ascii_lowercase();
        if !matches!(etiqueta.as_str(), "meta" | "script" | "link" | "style") {
            continue;
        }
        let (texto, _) = resto[fin..]
            .split_once('>')
            .ok_or_else(configuracion_invalida)?;
        let atributos = atributos(texto)?;
        let tiene = |clave: &str, valor: &str| {
            atributos
                .iter()
                .any(|(k, v)| k.eq_ignore_ascii_case(clave) && *v == valor)
        };
        if etiqueta == "meta" {
            if !tiene("property", "csp-nonce") {
                continue;
            }
            metas += 1;
        }
        let mut nonces = atributos
            .iter()
            .filter(|(k, _)| k.eq_ignore_ascii_case("nonce"));
        match (nonces.next(), nonces.next()) {
            (Some((_, MARCADOR)), None) => {}
            (None, None) if etiqueta == "link" && tiene("rel", "icon") => {
                iconos.push(inicio + 1 + fin)
            }
            _ => return Err(configuracion_invalida()),
        }
    }
    if metas != 1 {
        return Err(configuracion_invalida());
    }
    for posicion in iconos.into_iter().rev() {
        html.insert_str(posicion, &format!(" nonce=\"{MARCADOR}\""));
    }
    Ok(html.split(MARCADOR).map(str::to_owned).collect())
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
        let partes = preparar_indice(html)?;
        let archivos = ServeDir::new(&directorio).append_index_html_on_directories(false);
        Ok(Some(Self {
            directorio,
            archivos,
            partes,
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

/// H2/R9: el HTML de `/s/*` lleva `no-referrer` desde la primera respuesta
/// —antes de que React monte el `<meta>`— y `noindex`, para que el token no
/// viaje en el `Referer` de los CSS/JS ni quede en registros del proxy.
async fn servir(estado: State<Arc<Web>>, peticion: Request) -> Result<Response, AppError> {
    let es_enlace = peticion.uri().path().starts_with("/s/");
    let mut respuesta = servir_base(estado, peticion).await?;
    if es_enlace {
        let cabeceras = respuesta.headers_mut();
        cabeceras.insert(
            header::REFERRER_POLICY,
            axum::http::HeaderValue::from_static("no-referrer"),
        );
        cabeceras.insert(
            axum::http::HeaderName::from_static("x-robots-tag"),
            axum::http::HeaderValue::from_static("noindex, nofollow"),
        );
    }
    Ok(respuesta)
}

async fn servir_base(State(web): State<Arc<Web>>, peticion: Request) -> Result<Response, AppError> {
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
        if asset && ruta.extension().and_then(|ext| ext.to_str()) == Some("mjs") {
            respuesta.headers_mut().insert(
                header::CONTENT_SECURITY_POLICY,
                axum::http::HeaderValue::from_static(CSP_DEL_WORKER),
            );
        }
    }
    Ok(respuesta)
}
