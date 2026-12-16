//! `/api/v2/viajes/{id}/enlaces` (enlace-publico-seguimiento, R1–R6): el enlace
//! público de un viaje, para monitoreo y `cliente_editor`. La guarda de rol va
//! antes que la fase y la fase antes que el cuerpo. La respuesta lleva la URL
//! con el token: ninguna se guarda en caché.

use axum::{
    Json, Router,
    extract::{FromRequestParts, Path, State, rejection::PathRejection},
    http::{StatusCode, header, request::Parts},
    middleware,
    response::IntoResponse,
    routing::get,
};
use serde::Serialize;
use utoipa::ToSchema;

use super::{
    AppState,
    envio::EnvioDeAlta,
    escritura::EscrituraNativa,
    respuestas::{ErrorDeLaApi, ErroresDeLectura, sin_cache},
};
use crate::domain::roles::{Rol, Usuario};
use crate::error::AppError;

const METODOS: &str = "GET,POST,PATCH,DELETE";

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/viajes/{id}/enlaces",
            get(ver)
                .post(crear)
                .patch(actualizar)
                .delete(revocar)
                .fallback(metodo_no_permitido)
                .head(metodo_no_permitido),
        )
        .layer(middleware::map_response(sin_cache))
}

async fn metodo_no_permitido() -> impl IntoResponse {
    ([(header::ALLOW, METODOS)], AppError::MetodoNoPermitido)
}

/// Pasan monitoreo y `cliente_editor`; un `cliente_lector` recibe 403 (R6).
pub struct QuienComparte(Usuario);

impl FromRequestParts<AppState> for QuienComparte {
    type Rejection = AppError;

    async fn from_request_parts(partes: &mut Parts, estado: &AppState) -> Result<Self, AppError> {
        let usuario = Usuario::from_request_parts(partes, estado).await?;
        if usuario.rol.es_monitoreo() || usuario.rol == Rol::ClienteEditor {
            Ok(Self(usuario))
        } else {
            Err(AppError::SinPermiso)
        }
    }
}

/// Cuánto vale el enlace desde que se creó.
#[derive(Serialize, ToSchema)]
#[allow(dead_code)]
pub enum VigenciaDeEnlace {
    #[serde(rename = "24h")]
    UnDia,
    #[serde(rename = "7d")]
    SieteDias,
    #[serde(rename = "30d")]
    TreintaDias,
}

/// Un enlace nuevo. Lo omitido toma su valor por defecto; `{}` es válido.
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EnlaceNuevo {
    /// Por defecto, `true`.
    #[schema(nullable = false)]
    pub mostrar_mapa: Option<bool>,
    /// Por defecto, `true`.
    #[schema(nullable = false)]
    pub mostrar_horarios: Option<bool>,
    /// Por defecto, `false`.
    #[schema(nullable = false)]
    pub mostrar_operador: Option<bool>,
    /// Por defecto, `24h`.
    #[schema(nullable = false)]
    pub vigencia: Option<VigenciaDeEnlace>,
}

/// Lo que cambia en el enlace activo, al menos un campo. Lo omitido conserva su
/// valor. `vigencia` cuenta desde la creación del enlace, no desde el cambio:
/// envíala solo si la persona la cambió.
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CambioDeEnlace {
    #[schema(nullable = false)]
    pub mostrar_mapa: Option<bool>,
    #[schema(nullable = false)]
    pub mostrar_horarios: Option<bool>,
    #[schema(nullable = false)]
    pub mostrar_operador: Option<bool>,
    #[schema(nullable = false)]
    pub vigencia: Option<VigenciaDeEnlace>,
}

/// El enlace activo de un viaje.
#[derive(Serialize, ToSchema)]
pub struct EnlaceDelViaje {
    /// Ruta relativa `/s/<token>`; la web la completa con su origen.
    #[schema(example = "/s/<token>")]
    pub url: String,
    pub mostrar_mapa: bool,
    pub mostrar_horarios: bool,
    pub mostrar_operador: bool,
    #[schema(format = DateTime)]
    pub vence_el: String,
}

#[derive(Serialize, ToSchema)]
pub struct RespuestaDeEnlace {
    pub enlace: EnlaceDelViaje,
}

type Id = Result<Path<i64>, PathRejection>;

/// Crea el enlace del viaje. Si ya había uno activo, lo reemplaza: el anterior
/// deja de funcionar. Repetir la misma clave devuelve el mismo enlace; si ese
/// enlace ya se revocó o venció, 409.
#[utoipa::path(post, path = "/api/v2/viajes/{id}/enlaces", operation_id = "crear_enlace",
    tag = "enlaces",
    params(("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = EnlaceNuevo,
    responses((status = 201, description = "Enlace creado", body = RespuestaDeEnlace),
        ErroresDeLectura,
        (status = 404, description = "El viaje no existe, está en la papelera o es de otro cliente",
            body = ErrorDeLaApi),
        (status = 409, description = "`conflicto`: la clave ya se usó con otros datos o su enlace \
            dejó de estar activo", body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi)))]
pub async fn crear(
    State(_): State<AppState>,
    QuienComparte(_): QuienComparte,
    _fase: EscrituraNativa,
    _ruta: Id,
    _envio: EnvioDeAlta,
) -> Result<(StatusCode, Json<RespuestaDeEnlace>), AppError> {
    Err(AppError::NoEncontrado)
}

/// El enlace activo del viaje. Funciona también en modo de solo lectura.
#[utoipa::path(get, path = "/api/v2/viajes/{id}/enlaces", operation_id = "ver_enlace",
    tag = "enlaces",
    params(("id" = i64, Path, minimum = 1)),
    responses((status = 200, description = "Enlace activo", body = RespuestaDeEnlace),
        ErroresDeLectura,
        (status = 404, description = "Sin enlace activo, o un viaje que no se puede ver",
            body = ErrorDeLaApi)))]
pub async fn ver(
    State(_): State<AppState>,
    QuienComparte(_): QuienComparte,
    _ruta: Id,
) -> Result<Json<RespuestaDeEnlace>, AppError> {
    Err(AppError::NoEncontrado)
}

/// Cambia los permisos o la vigencia del enlace activo. La URL no cambia.
#[utoipa::path(patch, path = "/api/v2/viajes/{id}/enlaces", operation_id = "actualizar_enlace",
    tag = "enlaces",
    params(("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = CambioDeEnlace,
    responses((status = 200, description = "Enlace vigente", body = RespuestaDeEnlace),
        ErroresDeLectura,
        (status = 404, description = "Sin enlace activo, o un viaje que no se puede ver",
            body = ErrorDeLaApi),
        (status = 409, description = "`conflicto`: la clave ya se usó con otros datos o su enlace \
            dejó de estar activo", body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi)))]
pub async fn actualizar(
    State(_): State<AppState>,
    QuienComparte(_): QuienComparte,
    _fase: EscrituraNativa,
    _ruta: Id,
    _envio: EnvioDeAlta,
) -> Result<Json<RespuestaDeEnlace>, AppError> {
    Err(AppError::NoEncontrado)
}

/// Desactiva el enlace activo: la URL deja de funcionar al momento. Sin cuerpo.
#[utoipa::path(delete, path = "/api/v2/viajes/{id}/enlaces", operation_id = "revocar_enlace",
    tag = "enlaces",
    params(("id" = i64, Path, minimum = 1)),
    responses((status = 204, description = "Enlace desactivado"),
        ErroresDeLectura,
        (status = 404, description = "Sin enlace activo, o un viaje que no se puede ver",
            body = ErrorDeLaApi)))]
pub async fn revocar(
    State(_): State<AppState>,
    QuienComparte(_): QuienComparte,
    _fase: EscrituraNativa,
    _ruta: Id,
) -> Result<StatusCode, AppError> {
    Err(AppError::NoEncontrado)
}
