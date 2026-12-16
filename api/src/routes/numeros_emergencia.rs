//! `GET /api/v2/numeros-emergencia` (specs/migracion-portal-cliente, R41).

use axum::Json;
use axum::extract::{RawQuery, State};
use serde::Serialize;
use utoipa::ToSchema;

use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::UsuarioMonitoreo;
use crate::routes::parametros;
use crate::routes::respuestas::ErroresDeLectura;

#[derive(Debug, Serialize, ToSchema)]
pub struct NumeroDeEmergencia {
    pub estado: String,
    /// En mayúsculas.
    pub municipio: String,
    /// Sin espacios.
    pub telefono: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeNumeros {
    pub numeros: Vec<NumeroDeEmergencia>,
}

/// `GET /api/v2/numeros-emergencia`: solo monitoreo; los roles cliente
/// reciben 403 `sin_permiso` (R41).
#[utoipa::path(
    get,
    path = "/api/v2/numeros-emergencia",
    operation_id = "listar_numeros_emergencia",
    tag = "catalogos",
    responses(
        (status = 200, description = "El catálogo por estado y municipio", body = ListadoDeNumeros),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(_estado): State<AppState>,
    UsuarioMonitoreo(_usuario): UsuarioMonitoreo,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListadoDeNumeros>, AppError> {
    parametros::leer(cruda.as_deref(), &[])?;
    Err(AppError::Interno)
}
