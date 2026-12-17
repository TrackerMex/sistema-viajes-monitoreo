//! Alertas del motor y resumen por viaje (motor-reglas, R10, R11, R16).
//! Provisional de la parte 1: la guarda de monitoreo ya responde 401/403;
//! el contenido lo implementa la parte 2.
use super::{
    AppState,
    auth::UsuarioMonitoreo,
    respuestas::{ErrorDeLaApi, sin_cache, solo_get},
};
use crate::error::AppError;
use axum::{
    Json, Router,
    extract::{RawQuery, State},
    middleware,
    routing::get,
};
use serde::Serialize;
use std::collections::BTreeMap;
use utoipa::{IntoResponses, ToSchema};

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/alertas",
            get(listar).layer(middleware::from_fn(solo_get)),
        )
        .route(
            "/api/v2/alertas/resumen",
            get(resumen).layer(middleware::from_fn(solo_get)),
        )
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

#[derive(Serialize, ToSchema)]
pub struct Alerta {
    pub id: i64,
    pub regla: String,
    pub alcance: String,
    #[schema(required)]
    pub viaje_id: Option<i64>,
    #[schema(required)]
    pub folio: Option<String>,
    #[schema(required)]
    pub tramo_id: Option<i64>,
    pub datos: serde_json::Value,
    pub estado: String,
    #[schema(required)]
    pub resuelta_por: Option<String>,
    #[schema(format = DateTime)]
    pub creada_en: String,
    #[schema(required, format = DateTime)]
    pub resuelta_en: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ListaAlertas {
    pub alertas: Vec<Alerta>,
    pub total: i64,
}

#[derive(Serialize, ToSchema)]
pub struct ResumenPorViaje {
    pub activas: i64,
    pub en_riesgo: bool,
}

#[derive(Serialize, ToSchema)]
pub struct ResumenAlertas {
    #[serde(flatten)]
    pub por_viaje: BTreeMap<String, ResumenPorViaje>,
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasAlertas {
    /// Las alertas paginadas.
    #[response(status = 200)]
    Listado(ListaAlertas),
    /// datos_invalidos
    #[response(status = 400)]
    Invalido(ErrorDeLaApi),
    /// sin_sesion
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// sin_permiso, sin_acceso o doble_factor_requerido
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// error_interno (provisional de la parte 1)
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
}

#[utoipa::path(
    get, path = "/api/v2/alertas", operation_id = "listar_alertas", tag = "alertas",
    params(
        ("estado" = Option<String>, Query, description = "activa (por omisión) o resuelta"),
        ("regla" = Option<String>, Query, description = "Clave de la regla"),
        ("viaje" = Option<i64>, Query, description = "Id del viaje"),
        ("limite" = Option<i64>, Query),
        ("pagina" = Option<i64>, Query),
    ),
    responses(RespuestasAlertas)
)]
pub async fn listar(
    _monitoreo: UsuarioMonitoreo,
    State(_estado): State<AppState>,
    RawQuery(_consulta): RawQuery,
) -> Result<Json<ListaAlertas>, AppError> {
    Err(AppError::Interno)
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasResumen {
    /// Alertas activas y riesgo por viaje.
    #[response(status = 200)]
    Resumen(ResumenAlertas),
    /// datos_invalidos
    #[response(status = 400)]
    Invalido(ErrorDeLaApi),
    /// sin_sesion
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// sin_permiso, sin_acceso o doble_factor_requerido
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// error_interno (provisional de la parte 1)
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
}

#[utoipa::path(
    get, path = "/api/v2/alertas/resumen", operation_id = "resumen_alertas", tag = "alertas",
    params(
        ("viajes" = String, Query, description = "Ids de viaje separados por coma (1–100)"),
    ),
    responses(RespuestasResumen)
)]
pub async fn resumen(
    _monitoreo: UsuarioMonitoreo,
    State(_estado): State<AppState>,
    RawQuery(_consulta): RawQuery,
) -> Result<Json<ResumenAlertas>, AppError> {
    Err(AppError::Interno)
}
