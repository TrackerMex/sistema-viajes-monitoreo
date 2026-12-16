//! Catálogo de operadores del cliente (specs/migracion-portal-cliente,
//! R31–R34).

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

/// Un operador activo.
#[derive(Debug, Serialize, ToSchema)]
pub struct Operador {
    pub id: i64,
    pub nombre: String,
    pub telefonos: Option<String>,
    /// Versión opaca para `If-Match`.
    pub version: String,
    #[schema(format = DateTime)]
    pub created_at: String,
    #[schema(format = DateTime)]
    pub updated_at: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeOperadores {
    /// Por nombre e id.
    pub operadores: Vec<Operador>,
    pub total: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct OperadorGuardado {
    pub operador: Operador,
}

/// Cuerpo de `POST /api/v2/operadores`.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct OperadorNuevo {
    #[schema(minimum = 1)]
    cliente_id: i64,
    #[schema(min_length = 1, max_length = 150)]
    nombre: String,
    #[schema(max_length = 255)]
    telefonos: Option<String>,
}

/// Cuerpo de `PATCH /api/v2/operadores/{id}`: solo lo que cambia.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct CambioDeOperador {
    #[schema(nullable = false, min_length = 1, max_length = 150)]
    nombre: Option<String>,
    #[schema(max_length = 255)]
    telefonos: Option<String>,
}

/// Parámetros de `GET /api/v2/operadores`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeOperadores {
    #[param(minimum = 1)]
    cliente: i64,
}

/// `GET /api/v2/operadores`: los operadores activos de un cliente (R31).
#[utoipa::path(
    get,
    path = "/api/v2/operadores",
    operation_id = "listar_operadores",
    tag = "catalogos",
    params(ParametrosDeOperadores),
    responses(
        (status = 200, description = "Los operadores; vacío si el cliente no es visible",
            body = ListadoDeOperadores),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(_cruda): RawQuery,
) -> Result<Json<ListadoDeOperadores>, AppError> {
    usuario_de_la_sesion(&estado, sesion).await?;
    Err(AppError::Interno)
}

/// `POST /api/v2/operadores` (R32). Solo `cliente_editor`.
#[utoipa::path(
    post,
    path = "/api/v2/operadores",
    operation_id = "crear_operador",
    tag = "catalogos",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = OperadorNuevo,
    responses(
        (status = 201, description = "El operador", body = OperadorGuardado),
        (status = 409, description = "`operador_repetido` o `conflicto` (la clave ya se usó con \
            otro envío)", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn crear(
    State(_estado): State<AppState>,
    UsuarioEditor(_usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    _envio: EnvioDeAlta,
) -> Result<(StatusCode, Json<OperadorGuardado>), AppError> {
    Err(AppError::Interno)
}

/// `PATCH /api/v2/operadores/{id}` (R33). Solo `cliente_editor`.
#[utoipa::path(
    patch,
    path = "/api/v2/operadores/{id}",
    operation_id = "cambiar_operador",
    tag = "catalogos",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión del operador entre comillas dobles"),
    ),
    request_body = CambioDeOperador,
    responses(
        (status = 200, description = "El operador", body = OperadorGuardado),
        (status = 409, description = "`conflicto` u `operador_repetido`", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn cambiar(
    State(_estado): State<AppState>,
    UsuarioEditor(_usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    _ruta: Result<Path<String>, PathRejection>,
    _envio: Envio,
) -> Result<Json<OperadorGuardado>, AppError> {
    Err(AppError::Interno)
}

/// `DELETE /api/v2/operadores/{id}`: lo da de baja (R34). Sin cuerpo. Solo
/// `cliente_editor`.
#[utoipa::path(
    delete,
    path = "/api/v2/operadores/{id}",
    operation_id = "dar_de_baja_operador",
    tag = "catalogos",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión del operador entre comillas dobles"),
    ),
    responses(
        (status = 204, description = "Quedó dado de baja"),
        (status = 409, description = "`conflicto` u `operador_asignado`", body = ErrorDeLaApi),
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
