//! Reglas del motor (motor-reglas, R1–R3). Provisional de la parte 1: las
//! guardas ya responden 401/403 como en lectura; el cuerpo lo implementa la
//! parte 2.
use super::{
    AppState,
    auth::UsuarioAdmin,
    escritura::EscrituraNativa,
    respuestas::{ErrorDeLaApi, sin_cache, solo_get},
};
use crate::error::AppError;
use axum::{
    Json, Router,
    extract::{Path, RawQuery, State},
    middleware,
    routing::get,
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoResponses, ToSchema};

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/reglas",
            get(listar).layer(middleware::from_fn(solo_get)),
        )
        .route("/api/v2/reglas/{clave}", axum::routing::put(actualizar))
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

#[derive(Serialize, ToSchema)]
pub struct Regla {
    pub clave: String,
    pub nombre: String,
    pub descripcion: String,
    pub condicion: String,
    pub umbral: i64,
    pub unidad: String,
    pub activa: bool,
    pub severidad: String,
}

#[derive(Serialize, ToSchema)]
pub struct ListaReglas {
    pub reglas: Vec<Regla>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EditarRegla {
    #[schema(minimum = 1)]
    pub umbral: Option<i64>,
    pub activa: Option<bool>,
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasReglas {
    /// Las reglas con su umbral vigente.
    #[response(status = 200)]
    Listado(ListaReglas),
    /// datos_invalidos
    #[response(status = 400)]
    Invalido(ErrorDeLaApi),
    /// sin_sesion
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// sin_permiso, sin_acceso o doble_factor_requerido
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// no_encontrado (la clave no existe)
    #[response(status = 404)]
    NoEncontrado(ErrorDeLaApi),
    /// error_interno (provisional de la parte 1)
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// solo_lectura durante la convivencia (al editar)
    #[response(status = 503)]
    SoloLectura(ErrorDeLaApi),
}

#[utoipa::path(
    get,
    path = "/api/v2/reglas",
    operation_id = "listar_reglas",
    tag = "reglas",
    responses(RespuestasReglas)
)]
pub async fn listar(
    _admin: UsuarioAdmin,
    State(_estado): State<AppState>,
    RawQuery(consulta): RawQuery,
) -> Result<Json<ListaReglas>, AppError> {
    super::parametros::leer(consulta.as_deref(), &[])?;
    // Provisional (parte 1): la lista llega con la parte 2.
    Err(AppError::Interno)
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasEdicionRegla {
    /// La regla ya guardada.
    #[response(status = 200)]
    Guardada(Regla),
    /// datos_invalidos
    #[response(status = 400)]
    Invalido(ErrorDeLaApi),
    /// sin_sesion
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// sin_permiso, sin_acceso o doble_factor_requerido
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// no_encontrado (la clave no existe)
    #[response(status = 404)]
    NoEncontrado(ErrorDeLaApi),
    /// error_interno (provisional de la parte 1)
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// solo_lectura durante la convivencia
    #[response(status = 503)]
    SoloLectura(ErrorDeLaApi),
}

#[utoipa::path(
    put, path = "/api/v2/reglas/{clave}", operation_id = "actualizar_regla", tag = "reglas",
    params(("clave" = String, Path, description = "Clave de la regla")),
    request_body = EditarRegla,
    responses(RespuestasEdicionRegla)
)]
pub async fn actualizar(
    _admin: UsuarioAdmin,
    // Fase antes que el cuerpo (R25): apagada responde 503 sin validar nada.
    _escritura: EscrituraNativa,
    State(_estado): State<AppState>,
    Path(_clave): Path<String>,
    Json(_cuerpo): Json<EditarRegla>,
) -> Result<Json<Regla>, AppError> {
    // Provisional (parte 1): la edición llega con la parte 2.
    Err(AppError::Interno)
}
