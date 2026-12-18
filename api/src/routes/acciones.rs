//! Acciones propuestas del motor (motor-reglas, R9, R12–R15). Provisional
//! de la parte 1: la guarda de monitoreo ya responde 401/403; aprobar,
//! editar y descartar los implementa la parte 2.
use super::{
    AppState,
    auth::UsuarioMonitoreo,
    escritura::EscrituraNativa,
    respuestas::{ErrorDeLaApi, sin_cache},
};
use crate::error::AppError;
use axum::{
    Json, Router,
    extract::{Path, RawQuery, State},
    http::HeaderMap,
    middleware,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoResponses, ToSchema};

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route("/api/v2/acciones", get(listar))
        .route("/api/v2/acciones/{id}", axum::routing::patch(editar))
        .route("/api/v2/acciones/{id}/aprobar", post(aprobar))
        .route("/api/v2/acciones/{id}/descartar", post(descartar))
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

#[derive(Serialize, ToSchema)]
pub struct Accion {
    pub id: i64,
    pub alerta_id: i64,
    pub regla: String,
    #[schema(required)]
    pub viaje_id: Option<i64>,
    #[schema(required)]
    pub folio: Option<String>,
    #[schema(required)]
    pub tramo_numero: Option<i64>,
    pub tipo: String,
    pub parametros: serde_json::Value,
    pub estado: String,
    #[schema(required)]
    pub decidido_por: Option<i64>,
    #[schema(required, format = DateTime)]
    pub decidido_en: Option<String>,
    #[schema(required)]
    pub motivo_descarte: Option<String>,
    pub version: i64,
    #[schema(format = DateTime)]
    pub creada_en: String,
}

#[derive(Serialize, ToSchema)]
pub struct ListaAcciones {
    pub acciones: Vec<Accion>,
    pub total: i64,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EditarAccion {
    pub parametros: serde_json::Value,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DescartarAccion {
    #[schema(max_length = 500)]
    pub motivo: Option<String>,
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasListaAcciones {
    /// Las acciones paginadas.
    #[response(status = 200)]
    Listado(ListaAcciones),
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

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasAccion {
    /// La acción ya editada, aprobada o descartada.
    #[response(status = 200)]
    Accion(Accion),
    /// datos_invalidos
    #[response(status = 400)]
    Invalido(ErrorDeLaApi),
    /// sin_sesion
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// sin_permiso, sin_acceso o doble_factor_requerido
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// no_encontrado
    #[response(status = 404)]
    NoEncontrado(ErrorDeLaApi),
    /// conflicto (versión desactualizada o acción no pendiente)
    #[response(status = 409)]
    Conflicto(ErrorDeLaApi),
    /// error_interno (provisional de la parte 1)
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// solo_lectura durante la convivencia (al escribir)
    #[response(status = 503)]
    SoloLectura(ErrorDeLaApi),
}

#[utoipa::path(
    get, path = "/api/v2/acciones", operation_id = "listar_acciones", tag = "acciones",
    params(
        ("estado" = Option<String>, Query, description = "pendiente (primero en el orden), aprobada o descartada"),
        ("regla" = Option<String>, Query, description = "Clave de la regla"),
        ("viaje" = Option<i64>, Query, description = "Id del viaje"),
        ("limite" = Option<i64>, Query),
        ("pagina" = Option<i64>, Query),
    ),
    responses(RespuestasListaAcciones)
)]
pub async fn listar(
    _monitoreo: UsuarioMonitoreo,
    State(_estado): State<AppState>,
    RawQuery(_consulta): RawQuery,
) -> Result<Json<ListaAcciones>, AppError> {
    Err(AppError::Interno)
}

#[utoipa::path(
    patch, path = "/api/v2/acciones/{id}", operation_id = "editar_accion", tag = "acciones",
    params(
        ("id" = i64, Path, description = "Id de la acción"),
        ("If-Match" = String, Header, description = "Versión de la acción, entre comillas"),
    ),
    request_body = EditarAccion,
    responses(RespuestasAccion)
)]
pub async fn editar(
    _monitoreo: UsuarioMonitoreo,
    // Fase antes que el cuerpo (R25): apagada responde 503 sin validar nada.
    _escritura: EscrituraNativa,
    State(_estado): State<AppState>,
    Path(_id): Path<i64>,
    _cabeceras: HeaderMap,
    Json(_cuerpo): Json<EditarAccion>,
) -> Result<Json<Accion>, AppError> {
    Err(AppError::Interno)
}

#[utoipa::path(
    post, path = "/api/v2/acciones/{id}/aprobar", operation_id = "aprobar_accion", tag = "acciones",
    params(
        ("id" = i64, Path, description = "Id de la acción"),
        ("Idempotency-Key" = String, Header, description = "UUID de la aprobación"),
    ),
    responses(RespuestasAccion)
)]
pub async fn aprobar(
    _monitoreo: UsuarioMonitoreo,
    _escritura: EscrituraNativa,
    State(_estado): State<AppState>,
    Path(_id): Path<i64>,
    _cabeceras: HeaderMap,
) -> Result<Json<Accion>, AppError> {
    Err(AppError::Interno)
}

#[utoipa::path(
    post, path = "/api/v2/acciones/{id}/descartar", operation_id = "descartar_accion", tag = "acciones",
    params(
        ("id" = i64, Path, description = "Id de la acción"),
        ("If-Match" = String, Header, description = "Versión de la acción, entre comillas"),
    ),
    request_body = DescartarAccion,
    responses(RespuestasAccion)
)]
pub async fn descartar(
    _monitoreo: UsuarioMonitoreo,
    _escritura: EscrituraNativa,
    State(_estado): State<AppState>,
    Path(_id): Path<i64>,
    _cabeceras: HeaderMap,
    Json(_cuerpo): Json<DescartarAccion>,
) -> Result<Json<Accion>, AppError> {
    Err(AppError::Interno)
}
