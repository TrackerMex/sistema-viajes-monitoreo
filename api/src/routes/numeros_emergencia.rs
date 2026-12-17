//! `GET /api/v2/numeros-emergencia` (specs/migracion-portal-cliente, R41).

use axum::Json;
use axum::extract::{RawQuery, State};
use serde::Serialize;
use utoipa::ToSchema;

use crate::casos::catalogos::contactos;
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
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListadoDeNumeros>, AppError> {
    parametros::leer(cruda.as_deref(), &[])?;
    let numeros = contactos::numeros_de_emergencia(&estado.pool, &usuario).await?;
    Ok(Json(ListadoDeNumeros {
        numeros: numeros
            .into_iter()
            .map(|numero| NumeroDeEmergencia {
                estado: numero.estado,
                municipio: numero.municipio,
                telefono: numero.telefono,
            })
            .collect(),
    }))
}
