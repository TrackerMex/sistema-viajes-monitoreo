//! `POST /api/v2/gps/ingesta` (specs/mapa-en-vivo, R2): donde el proveedor de
//! GPS deja sus reportes. Sin sesión de Clerk: lo protege un secreto
//! compartido. Por ahora solo el contrato: el receptor está apagado.

use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::respuestas::ErrorDeLaApi;

pub const CABECERA_DEL_SECRETO: &str = "X-Tracker-Gps-Token";

/// Un reporte de posición.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReporteDePosicion {
    /// El económico de la unidad o uno de sus equipos.
    pub economico_o_equipo: String,
    #[schema(minimum = -90, maximum = 90)]
    pub lat: f64,
    #[schema(minimum = -180, maximum = 180)]
    pub lng: f64,
    /// Kilómetros por hora.
    #[schema(minimum = 0)]
    pub velocidad: f64,
    /// Grados desde el norte.
    #[schema(minimum = 0, maximum = 360)]
    pub rumbo: f64,
    /// RFC 3339 con desfase: de hace 30 días a 5 minutos en el futuro.
    #[schema(format = DateTime)]
    pub ts: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReporteAceptado {
    /// Siempre `true`, también si el reporte ya se había recibido.
    pub aceptado: bool,
}

/// `POST /api/v2/gps/ingesta`: guarda un reporte del proveedor de GPS (R2).
#[utoipa::path(
    post,
    path = "/api/v2/gps/ingesta",
    operation_id = "recibir_posicion",
    tag = "gps",
    security(("gps" = [])),
    request_body = ReporteDePosicion,
    responses(
        (status = 202, description = "Reporte aceptado; repetirlo no lo duplica", body = ReporteAceptado),
        (status = 400, description = "`datos_invalidos`: un campo fuera de su regla, o una unidad \
            que no se reconoce", body = ErrorDeLaApi),
        (status = 401, description = "`gps_no_autorizado`: secreto ausente o incorrecto, o \
            receptor apagado", body = ErrorDeLaApi),
        (status = 413, description = "`cuerpo_demasiado_grande`: más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "`tipo_no_admitido`: no es JSON", body = ErrorDeLaApi),
        (status = 429, description = "`limite_excedido`, con `Retry-After`", body = ErrorDeLaApi),
        (status = 500, description = "`error_interno`", body = ErrorDeLaApi),
        (status = 503, description = "`base_no_disponible`", body = ErrorDeLaApi),
    ),
)]
pub async fn recibir() -> Result<Json<ReporteAceptado>, AppError> {
    Err(AppError::GpsNoAutorizado)
}

pub fn rutas() -> Router<AppState> {
    Router::new().route("/api/v2/gps/ingesta", post(recibir))
}
