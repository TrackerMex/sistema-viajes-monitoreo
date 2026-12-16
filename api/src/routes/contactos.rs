//! Directorio de monitoreo del cliente (specs/migracion-portal-cliente,
//! R38–R40).

use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, RawQuery, State};
use axum::http::StatusCode;
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::clerk::verificador::SesionClerk;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::{UsuarioEditor, usuario_de_la_sesion};
use crate::routes::envio::{Envio, EnvioDeAlta, EnvioDeBaja};
use crate::routes::escritura::EscrituraNativa;
use crate::routes::respuestas::{ErrorDeLaApi, ErroresDeLectura, ErroresDelPortal};

/// Un contacto activo del directorio.
#[derive(Debug, Serialize, ToSchema)]
pub struct Contacto {
    pub id: i64,
    pub cliente_id: i64,
    pub cliente: String,
    pub nombre: String,
    pub cargo: Option<String>,
    pub area: Option<String>,
    /// «Normal» si está vacía.
    pub prioridad: String,
    pub telefonos: Vec<String>,
    pub correos: Vec<String>,
    pub acciones: Option<String>,
    pub observaciones: Option<String>,
    /// Versión opaca para `If-Match`.
    pub version: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeContactos {
    /// Por nombre e id.
    pub contactos: Vec<Contacto>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ContactoGuardado {
    pub contacto: Contacto,
}

/// Cuerpo de `POST /api/v2/contactos`. Al menos un teléfono o un correo.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct ContactoNuevo {
    #[schema(minimum = 1)]
    cliente_id: i64,
    #[schema(min_length = 1, max_length = 150)]
    nombre: String,
    #[schema(max_length = 150)]
    cargo: Option<String>,
    #[schema(max_length = 150)]
    area: Option<String>,
    #[schema(max_length = 190)]
    prioridad: Option<String>,
    /// Cada uno de 7 a 20 caracteres (dígitos, espacios, `+`, `-`, `(` y
    /// `)`), con al menos 7 dígitos.
    #[schema(nullable = false, max_items = 10)]
    telefonos: Option<Vec<String>>,
    /// Cada uno de hasta 254 caracteres.
    #[schema(nullable = false, max_items = 10)]
    correos: Option<Vec<String>>,
    #[schema(max_length = 500)]
    acciones: Option<String>,
    #[schema(max_length = 2000)]
    observaciones: Option<String>,
}

/// Cuerpo de `PATCH /api/v2/contactos/{id}`: solo lo que cambia. Una lista
/// sustituye a la guardada.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct CambioDeContacto {
    #[schema(nullable = false, min_length = 1, max_length = 150)]
    nombre: Option<String>,
    #[schema(max_length = 150)]
    cargo: Option<String>,
    #[schema(max_length = 150)]
    area: Option<String>,
    #[schema(max_length = 190)]
    prioridad: Option<String>,
    #[schema(nullable = false, max_items = 10)]
    telefonos: Option<Vec<String>>,
    #[schema(nullable = false, max_items = 10)]
    correos: Option<Vec<String>>,
    #[schema(max_length = 500)]
    acciones: Option<String>,
    #[schema(max_length = 2000)]
    observaciones: Option<String>,
}

/// Parámetros de `GET /api/v2/contactos`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeContactos {
    /// Por omisión, todos los clientes que el usuario puede ver.
    #[param(minimum = 1)]
    cliente: Option<i64>,
}

/// `GET /api/v2/contactos`: los contactos activos del directorio (R38).
#[utoipa::path(
    get,
    path = "/api/v2/contactos",
    operation_id = "listar_contactos",
    tag = "catalogos",
    params(ParametrosDeContactos),
    responses(
        (status = 200, description = "Los contactos; vacío si el cliente no es visible",
            body = ListadoDeContactos),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(_cruda): RawQuery,
) -> Result<Json<ListadoDeContactos>, AppError> {
    usuario_de_la_sesion(&estado, sesion).await?;
    Err(AppError::Interno)
}

/// `POST /api/v2/contactos` (R39). Solo `cliente_editor`.
#[utoipa::path(
    post,
    path = "/api/v2/contactos",
    operation_id = "crear_contacto",
    tag = "catalogos",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = ContactoNuevo,
    responses(
        (status = 201, description = "El contacto", body = ContactoGuardado),
        (status = 409, description = "`conflicto`: la clave ya se usó con otro envío",
            body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn crear(
    State(_estado): State<AppState>,
    UsuarioEditor(_usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    _envio: EnvioDeAlta,
) -> Result<(StatusCode, Json<ContactoGuardado>), AppError> {
    Err(AppError::Interno)
}

/// `PATCH /api/v2/contactos/{id}` (R39). Solo `cliente_editor`.
#[utoipa::path(
    patch,
    path = "/api/v2/contactos/{id}",
    operation_id = "cambiar_contacto",
    tag = "catalogos",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión del contacto entre comillas dobles"),
    ),
    request_body = CambioDeContacto,
    responses(
        (status = 200, description = "El contacto", body = ContactoGuardado),
        (status = 409, description = "`conflicto`", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn cambiar(
    State(_estado): State<AppState>,
    UsuarioEditor(_usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    _ruta: Result<Path<String>, PathRejection>,
    _envio: Envio,
) -> Result<Json<ContactoGuardado>, AppError> {
    Err(AppError::Interno)
}

/// `DELETE /api/v2/contactos/{id}`: lo da de baja (R40). Sin cuerpo. Solo
/// `cliente_editor`.
#[utoipa::path(
    delete,
    path = "/api/v2/contactos/{id}",
    operation_id = "dar_de_baja_contacto",
    tag = "catalogos",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión del contacto entre comillas dobles"),
    ),
    responses(
        (status = 204, description = "Quedó dado de baja"),
        (status = 409, description = "`conflicto`", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn dar_de_baja(
    State(_estado): State<AppState>,
    UsuarioEditor(_usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    _ruta: Result<Path<String>, PathRejection>,
    _envio: EnvioDeBaja,
) -> Result<StatusCode, AppError> {
    Err(AppError::Interno)
}
