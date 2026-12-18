//! `/api/v2/ubicaciones` y `/api/v2/ubicaciones/{id}` (mapa-en-vivo, R6).
//! Solo monitoreo; no depende de `EscrituraNativa` (convivencia).

use axum::{
    Json, Router,
    extract::{
        DefaultBodyLimit, Path, RawQuery, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::header,
    middleware,
    response::IntoResponse,
    routing::{get, patch},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{
    AppState,
    auth::UsuarioMonitoreo,
    parametros,
    respuestas::{ErrorDeLaApi, ErroresConSesion, ErroresDeLectura, sin_cache},
    viajes::id_de_la_ruta,
};
use crate::casos::mapa::ubicaciones::{self as caso, CambioDeUbicacion};
use crate::db::ubicaciones::Ubicacion;
use crate::error::AppError;

const METODOS_COLECCION: &str = "GET";
const METODOS_RECURSO: &str = "PATCH";
const MAXIMO_DEL_CUERPO: usize = 64 * 1024;

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/ubicaciones",
            get(listar)
                .fallback(metodo_no_permitido_coleccion)
                .head(metodo_no_permitido_coleccion),
        )
        .route(
            "/api/v2/ubicaciones/{id}",
            patch(actualizar)
                .fallback(metodo_no_permitido_recurso)
                .head(metodo_no_permitido_recurso),
        )
        .layer(DefaultBodyLimit::max(MAXIMO_DEL_CUERPO))
        .layer(middleware::map_response(sin_cache))
}

async fn metodo_no_permitido_coleccion() -> impl IntoResponse {
    (
        [(header::ALLOW, METODOS_COLECCION)],
        AppError::MetodoNoPermitido,
    )
}

async fn metodo_no_permitido_recurso() -> impl IntoResponse {
    (
        [(header::ALLOW, METODOS_RECURSO)],
        AppError::MetodoNoPermitido,
    )
}

#[derive(Serialize, ToSchema)]
pub struct RespuestaDeUbicaciones {
    pub ubicaciones: Vec<Ubicacion>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PeticionActualizarUbicacion {
    pub lat: f64,
    pub lng: f64,
    pub etiqueta: String,
    pub verificado: bool,
}

#[utoipa::path(
    get,
    path = "/api/v2/ubicaciones",
    operation_id = "listar_ubicaciones",
    tag = "mapa",
    responses(
        (status = 200, description = "Ubicaciones ordenadas (no verificadas primero)", body = RespuestaDeUbicaciones),
        ErroresDeLectura,
    )
)]
pub async fn listar(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    RawQuery(cruda): RawQuery,
) -> Result<Json<RespuestaDeUbicaciones>, AppError> {
    parametros::leer(cruda.as_deref(), &[])?;
    let ubicaciones = caso::listar(&estado.pool, &usuario).await?;
    Ok(Json(RespuestaDeUbicaciones { ubicaciones }))
}

#[utoipa::path(
    patch,
    path = "/api/v2/ubicaciones/{id}",
    operation_id = "actualizar_ubicacion",
    tag = "mapa",
    params(("id" = String, Path, description = "Id de la ubicación")),
    request_body = PeticionActualizarUbicacion,
    responses(
        (status = 200, description = "Ubicación actualizada", body = Ubicacion),
        (status = 400, description = "Datos inválidos", body = ErrorDeLaApi),
        (status = 404, description = "Ubicación no encontrada", body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "No es JSON", body = ErrorDeLaApi),
        ErroresConSesion,
    )
)]
pub async fn actualizar(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    RawQuery(cruda): RawQuery,
    ruta: Result<Path<String>, PathRejection>,
    cuerpo: Result<Json<PeticionActualizarUbicacion>, JsonRejection>,
) -> Result<Json<Ubicacion>, AppError> {
    parametros::leer(cruda.as_deref(), &[])?;
    let id = ruta
        .ok()
        .and_then(|Path(id)| id_de_la_ruta(&id))
        .ok_or(AppError::NoEncontrado)?;
    let Json(peticion) = cuerpo.map_err(rechazo_del_cuerpo)?;
    let cambio = CambioDeUbicacion {
        lat: peticion.lat,
        lng: peticion.lng,
        etiqueta: peticion.etiqueta,
        verificado: peticion.verificado,
    };
    let actualizada = caso::actualizar(&estado.pool, &usuario, id, cambio).await?;
    Ok(Json(actualizada))
}

fn rechazo_del_cuerpo(rechazo: JsonRejection) -> AppError {
    match rechazo {
        JsonRejection::MissingJsonContentType(_) => AppError::TipoNoAdmitido,
        JsonRejection::BytesRejection(_) => AppError::CuerpoGrande,
        _ => AppError::datos(
            "cuerpo",
            "debe ser un objeto JSON solo con lat, lng, etiqueta y verificado",
        ),
    }
}
