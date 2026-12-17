//! Lo común a las respuestas de las rutas de lectura
//! (specs/migracion-lectura-viajes, R1–R3 y R26): `Cache-Control: no-store`
//! y el contrato de los errores de `AppError`.

use crate::error::AppError;
use axum::extract::Request;
use axum::http::{HeaderValue, Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::MethodRouter;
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

/// Una ruta que lee y escribe. Todo método que no está en `permitidos`, también
/// HEAD, que Axum mandaría al handler de GET, recibe 405 antes de extraer la
/// sesión, como en `solo_get`.
pub fn solo<S>(permitidos: &'static str, metodos: MethodRouter<S>) -> MethodRouter<S>
where
    S: Clone + Send + Sync + 'static,
{
    let rechazo =
        move || async move { ([(header::ALLOW, permitidos)], AppError::MetodoNoPermitido) };
    metodos.head(rechazo).fallback(rechazo)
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
    Empalme,
    FolioRepetido,
    EstadoNoPermite,
    SinDespacho,
    FueraDeVentana,
    OperadorRepetido,
    OperadorAsignado,
    OperadorRequerido,
    UnidadRepetida,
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
    ArchivoInvalido,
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
    /// Solo en el 409 de copia de informe duplicada (R22): el id de la
    /// copia vigente para poder reemplazarla.
    #[schema(minimum = 1)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub informe_id: Option<i64>,
    /// Versión vigente de esa copia, para el `If-Match` del reemplazo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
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

/// Los errores de toda ruta de escritura del portal del cliente
/// (migracion-portal-cliente, R1–R9). Los 409 propios de cada ruta van en su
/// descripción.
#[derive(IntoResponses)]
#[allow(dead_code)]
pub enum ErroresDelPortal {
    /// `datos_invalidos`: cabecera, cuerpo o campo que no cumple su regla. El
    /// mensaje nombra el campo como el contrato (`tramos[2].cita_carga`).
    #[response(status = 400)]
    DatosInvalidos(ErrorDeLaApi),
    /// `sin_sesion`: sin token de Clerk válido.
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// `sin_acceso` (sin vínculo, usuario inactivo o sin rol efectivo),
    /// `doble_factor_requerido` o `sin_permiso` (no es `cliente_editor`, o el
    /// cuerpo trae un campo reservado a monitoreo).
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// `no_encontrado`: lo que nombra la URL o el cuerpo no existe, está dado
    /// de baja o en la papelera, o no es de los clientes del usuario.
    #[response(status = 404)]
    NoEncontrado(ErrorDeLaApi),
    /// `cuerpo_demasiado_grande`: más de 1 MiB al programar o corregir un
    /// viaje, o de 64 KiB en las demás rutas.
    #[response(status = 413)]
    CuerpoGrande(ErrorDeLaApi),
    /// `tipo_no_admitido`: el cuerpo no es `application/json`.
    #[response(status = 415)]
    TipoNoAdmitido(ErrorDeLaApi),
    /// `error_interno`.
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// `solo_lectura` (la escritura nativa está apagada),
    /// `base_no_disponible` o `autenticacion_no_disponible`.
    #[response(status = 503)]
    NoDisponible(ErrorDeLaApi),
}
