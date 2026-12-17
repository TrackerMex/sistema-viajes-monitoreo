//! Lo común a las respuestas de las rutas de lectura
//! (specs/migracion-lectura-viajes, R1–R3 y R26): `Cache-Control: no-store`
//! y el contrato de los errores de `AppError`.

use crate::error::AppError;
use axum::extract::Request;
use axum::http::{HeaderValue, Method, header};
use axum::middleware::Next;
use axum::response::IntoResponse;
use axum::response::Response;
use serde::Serialize;
use utoipa::{IntoResponses, ToSchema};

/// Axum atiende HEAD con el handler de GET por defecto. Rechazarlo antes
/// de extraer la sesión evita consultar PostgreSQL para métodos no admitidos.
pub async fn solo_get(peticion: Request, siguiente: Next) -> Response {
    if peticion.method() != Method::GET {
        return ([(header::ALLOW, "GET")], AppError::MetodoNoPermitido).into_response();
    }
    siguiente.run(peticion).await
}

/// Toda respuesta de una ruta de lectura, también los errores y el 405, sale
/// con `Cache-Control: no-store` (R1).
pub async fn sin_cache(mut respuesta: Response) -> Response {
    respuesta
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    respuesta
}

/// `code` estable de un error (docs/conventions.md, «Manejo de errores»).
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum CodigoDeError {
    DatosInvalidos,
    SinSesion,
    SinAcceso,
    DobleFactorRequerido,
    SinPermiso,
    NoEncontrado,
    Limite,
    LimiteExcedido,
    GpsNoAutorizado,
    MetodoNoPermitido,
    SoloLectura,
    Conflicto,
    VersionRequerida,
    FichaActualizada,
    ClienteYaExiste,
    CorreoYaRegistrado,
    ClienteInactivo,
    SinClienteActivo,
    ReservadoAlOperador,
    UltimoAdmin,
    CuerpoDemasiadoGrande,
    TipoNoAdmitido,
    AutenticacionNoDisponible,
    BaseNoDisponible,
    ErrorInterno,
}

/// El cuerpo de todo error: `{ "error": { "code", "message" } }`.
#[derive(Serialize, ToSchema)]
pub struct ErrorDeLaApi {
    pub error: DetalleDelError,
}

#[derive(Serialize, ToSchema)]
pub struct DetalleDelError {
    #[schema(value_type = CodigoDeError)]
    pub code: String,
    /// Texto para el usuario, en español; nunca trae detalles internos.
    pub message: String,
}

/// Los errores que puede dar cualquier ruta con sesión (R1, R3).
#[derive(IntoResponses)]
#[allow(dead_code)]
pub enum ErroresConSesion {
    /// `sin_sesion`: sin token de Clerk válido.
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// `sin_acceso` (sin vínculo, usuario inactivo o sin rol efectivo) o
    /// `doble_factor_requerido` (monitoreo sin segundo factor).
    #[response(status = 403)]
    SinAcceso(ErrorDeLaApi),
    /// `error_interno`.
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// `base_no_disponible` (PostgreSQL no responde) o
    /// `autenticacion_no_disponible` (sin llaves de Clerk para verificar).
    #[response(status = 503)]
    NoDisponible(ErrorDeLaApi),
}

/// Los errores de una ruta de lectura: los de [`ErroresConSesion`] y el 400
/// de los parámetros de URL (R2).
#[derive(IntoResponses)]
#[allow(dead_code)]
pub enum ErroresDeLectura {
    /// `datos_invalidos`: un parámetro de URL desconocido, repetido, vacío o
    /// fuera de su formato. El mensaje nombra el primero y su regla.
    #[response(status = 400)]
    DatosInvalidos(ErrorDeLaApi),
    /// `sin_sesion`: sin token de Clerk válido.
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// `sin_acceso` (sin vínculo, usuario inactivo o sin rol efectivo) o
    /// `doble_factor_requerido` (monitoreo sin segundo factor).
    #[response(status = 403)]
    SinAcceso(ErrorDeLaApi),
    /// `error_interno`.
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// `base_no_disponible` (PostgreSQL no responde) o
    /// `autenticacion_no_disponible` (sin llaves de Clerk para verificar).
    #[response(status = 503)]
    NoDisponible(ErrorDeLaApi),
}
