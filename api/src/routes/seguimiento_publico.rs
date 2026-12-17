//! `GET /api/v2/s/{token}`: la única ruta sin sesión
//! (specs/enlace-publico-seguimiento, R7–R9). El orden importa: primero el
//! límite por IP (cuenta también los 404), luego el formato del token (sin
//! tocar la base si es malo) y al final la búsqueda por huella. El token
//! nunca se registra: ni en trazas ni en errores va más allá de la ruta.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{ConnectInfo, Extension, Path, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, header};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::{Router, routing::get};
use serde::Serialize;
use sha2::{Digest, Sha256};
use utoipa::ToSchema;

use crate::casos::seguimiento_publico::ver_publico::{
    self, HorariosPublicos, MapaPublico, TramoPublico, VistaPublica,
};
use crate::error::AppError;
use crate::limite::{Decision, LimitePublico};
use crate::routes::AppState;
use crate::routes::mapa::ParadaDelMapa;
use crate::routes::respuestas::ErrorDeLaApi;

/// Horarios de un tramo: solo con `mostrar_horarios` (R7). Sin el permiso el
/// campo `horarios` ni siquiera se serializa.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = HorariosDelEnlace)]
pub struct Horarios {
    pub salida_patio: Option<String>,
    pub cita_carga: Option<String>,
    pub salida_carga: Option<String>,
    pub descarga_programada: Option<String>,
    pub salida_patio_real: Option<String>,
    pub cita_carga_real: Option<String>,
    pub salida_carga_real: Option<String>,
    pub descarga_real: Option<String>,
    pub requiere_regreso_origen: bool,
    pub regreso_origen_programado: Option<String>,
    pub regreso_origen_real: Option<String>,
    /// Descarga real menos programada, en minutos, si están ambas.
    pub diferencia_descarga_minutos: Option<i64>,
}

impl From<HorariosPublicos> for Horarios {
    fn from(horarios: HorariosPublicos) -> Self {
        Self {
            salida_patio: horarios.salida_patio,
            cita_carga: horarios.cita_carga,
            salida_carga: horarios.salida_carga,
            descarga_programada: horarios.descarga_programada,
            salida_patio_real: horarios.salida_patio_real,
            cita_carga_real: horarios.cita_carga_real,
            salida_carga_real: horarios.salida_carga_real,
            descarga_real: horarios.descarga_real,
            requiere_regreso_origen: horarios.requiere_regreso_origen,
            regreso_origen_programado: horarios.regreso_origen_programado,
            regreso_origen_real: horarios.regreso_origen_real,
            diferencia_descarga_minutos: horarios.diferencia_descarga_minutos,
        }
    }
}

/// Un tramo de la vista pública.
#[derive(Debug, Serialize, ToSchema)]
#[schema(as = TramoDelEnlace)]
pub struct Tramo {
    pub tramo_numero: i64,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horarios: Option<Horarios>,
}

impl From<TramoPublico> for Tramo {
    fn from(tramo: TramoPublico) -> Self {
        Self {
            tramo_numero: tramo.tramo_numero,
            ruta: tramo.ruta,
            origen: tramo.origen,
            lugar_carga: tramo.lugar_carga,
            destino: tramo.destino,
            horarios: tramo.horarios.map(Horarios::from),
        }
    }
}

/// La última posición de la unidad durante este viaje. Sin velocidad, rumbo
/// ni si está detenida.
#[derive(Debug, Serialize, ToSchema)]
pub struct PosicionDelEnlace {
    pub lat: f64,
    pub lng: f64,
    #[schema(format = DateTime)]
    pub ts: String,
}

/// El mapa del viaje en curso (mapa-en-vivo, R12). Nunca trae el recorrido.
#[derive(Debug, Serialize, ToSchema)]
pub struct MapaDelEnlace {
    /// El origen y el destino del tramo en curso tienen coordenadas.
    pub geocodificado: bool,
    /// El texto para mostrar cuando `geocodificado` es `false`.
    pub aviso_ruta: Option<String>,
    /// `null` si la unidad no ha reportado durante el viaje.
    pub gps: Option<PosicionDelEnlace>,
    /// Llegada estimada al destino del tramo en curso.
    #[schema(format = DateTime)]
    pub eta: Option<String>,
    pub km_restantes: Option<f64>,
    /// De 0 a 100.
    #[schema(maximum = 100)]
    pub avance_pct: Option<u8>,
    pub paradas: Vec<ParadaDelMapa>,
}

impl From<MapaPublico> for MapaDelEnlace {
    fn from(mapa: MapaPublico) -> Self {
        Self {
            geocodificado: mapa.lugares.geocodificado(),
            aviso_ruta: mapa.lugares.aviso().map(str::to_owned),
            gps: mapa.recorrido.posicion.map(|posicion| PosicionDelEnlace {
                lat: posicion.lat,
                lng: posicion.lng,
                ts: posicion.ts,
            }),
            eta: mapa.eta,
            km_restantes: mapa.recorrido.km_restantes,
            avance_pct: mapa.recorrido.avance_pct,
            paradas: mapa.lugares.paradas().into_iter().map(Into::into).collect(),
        }
    }
}

/// La vista pública: folio y económico, estado y ruta por tramo; el operador
/// solo con su permiso. Nunca ids internos, placas ni teléfonos (R7).
#[derive(Debug, Serialize, ToSchema)]
pub struct VistaDelEnlace {
    pub folio: String,
    pub economico: String,
    pub estado: String,
    pub con_retraso: bool,
    pub operador: Option<String>,
    pub mostrar_mapa: bool,
    pub tramo_en_curso: Option<i64>,
    pub tramos: Vec<Tramo>,
    /// `null` sin `mostrar_mapa` o si el viaje no está en curso.
    pub mapa: Option<MapaDelEnlace>,
}

impl From<VistaPublica> for VistaDelEnlace {
    fn from(vista: VistaPublica) -> Self {
        Self {
            folio: vista.folio,
            economico: vista.economico,
            estado: vista.estado,
            con_retraso: vista.con_retraso,
            operador: vista.operador,
            mostrar_mapa: vista.mostrar_mapa,
            tramo_en_curso: vista.tramo_en_curso,
            tramos: vista.tramos.into_iter().map(Tramo::from).collect(),
            mapa: vista.mapa.map(MapaDelEnlace::from),
        }
    }
}

/// 32 bytes en base64url sin relleno: 43 caracteres de ese alfabeto (Términos).
fn formato_valido(token: &str) -> bool {
    token.len() == 43
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn huella(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Cabeceras de la ruta pública en **todas** sus respuestas (R9): sin caché,
/// sin índice y sin referente. La capa global del servidor ya pone
/// `Referrer-Policy`; esta la fija también dentro de la ruta.
async fn cabeceras_publicas(respuesta: Response) -> Response {
    let mut respuesta = respuesta;
    let cabeceras = respuesta.headers_mut();
    cabeceras.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    cabeceras.insert(
        HeaderName::from_static("x-robots-tag"),
        HeaderValue::from_static("noindex, nofollow"),
    );
    cabeceras.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    respuesta
}

/// `GET /api/v2/s/{token}` (R7–R9): sin sesión, con límite por IP. Los
/// cuatro casos de R8 responden el mismo 404.
#[utoipa::path(
    get,
    path = "/api/v2/s/{token}",
    operation_id = "ver_seguimiento_publico",
    tag = "seguimiento-publico",
    params(("token" = String, Path, description = "Token del enlace (43 caracteres base64url)")),
    responses(
        (status = 200, description = "El viaje filtrado por los permisos del enlace", body = VistaDelEnlace),
        (status = 404, description = "El mismo cuerpo para token malo, inexistente, revocado o vencido", body = ErrorDeLaApi),
        (status = 429, description = "`limite`: 120 peticiones por minuto desde la misma IP", body = ErrorDeLaApi),
    ),
)]
pub async fn ver(
    State(estado): State<AppState>,
    Extension(limite): Extension<Arc<LimitePublico>>,
    ConnectInfo(direccion): ConnectInfo<SocketAddr>,
    cabeceras: HeaderMap,
    // H1/R8: un token que no es UTF-8 (`/api/v2/s/%FF`) lo rechaza Axum antes
    // del cuerpo; se recibe el rechazo y se trata como formato inválido
    // abajo, ya contando para el límite, con el mismo 404 único.
    ruta: Result<Path<String>, PathRejection>,
) -> Result<Json<VistaDelEnlace>, AppError> {
    let token = ruta.ok().map(|Path(token)| token);
    // Todas las cabeceras, en orden: un proxy puede añadir la suya como
    // cabecera aparte en vez de fusionarla con la del cliente, y solo la
    // primera (la del cliente) sería falsificable si se lee una sola.
    let xff: Vec<&str> = cabeceras
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|valor| valor.to_str().ok())
        .collect();
    let ip = limite.ip_del_cliente(direccion.ip(), &xff);
    if let Decision::Denegado {
        reintentar_en_segundos,
    } = limite.registrar(ip, Instant::now())
    {
        return Err(AppError::Limite {
            reintentar_en_segundos: reintentar_en_segundos.min(u64::from(u32::MAX)) as u32,
        });
    }
    let Some(token) = token.filter(|token| formato_valido(token)) else {
        return Err(AppError::EnlaceNoDisponible);
    };
    let ahora = estado.reloj.ahora();
    let vista = ver_publico::ver_publico(&estado.pool, &huella(&token), ahora).await?;
    Ok(Json(VistaDelEnlace::from(vista)))
}

/// La ruta pública con su límite (desde el entorno) y sus cabeceras.
pub fn rutas() -> Router<AppState> {
    rutas_con_limite(Arc::new(LimitePublico::desde_entorno()))
}

/// Como [`rutas`] con un límite ya armado (pruebas).
pub fn rutas_con_limite(limite: Arc<LimitePublico>) -> Router<AppState> {
    Router::new()
        .route("/api/v2/s/{token}", get(ver))
        .method_not_allowed_fallback(|| async {
            let mut respuesta = AppError::MetodoNoPermitido.into_response();
            respuesta
                .headers_mut()
                .insert(header::ALLOW, HeaderValue::from_static("GET"));
            respuesta
        })
        .layer(Extension(limite))
        .layer(middleware::map_response(cabeceras_publicas))
}
