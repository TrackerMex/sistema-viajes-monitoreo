//! `GET /api/v2/unidades?cliente=` (specs/migracion-lectura-viajes, R14).

use axum::Json;
use axum::extract::{RawQuery, State};
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::casos::unidades::listar_unidades::listar_unidades;
use crate::db::unidades::FilaUnidad;
use crate::domain::roles::Usuario;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::parametros::{self, Formato, Parametro};
use crate::routes::respuestas::ErroresDeLectura;

/// Una unidad activa.
#[derive(Debug, Serialize, ToSchema)]
pub struct Unidad {
    pub id: i64,
    pub economico: String,
    pub placas: Option<String>,
    pub operador: Option<String>,
    pub telefonos: Option<String>,
    pub equipos: Option<String>,
}

impl From<FilaUnidad> for Unidad {
    fn from(fila: FilaUnidad) -> Self {
        Self {
            id: fila.id,
            economico: fila.economico,
            placas: fila.placas,
            operador: fila.operador,
            telefonos: fila.telefonos,
            equipos: fila.equipos,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeUnidades {
    /// Por `economico` e `id`; vacío si el cliente no existe o el usuario no
    /// puede verlo.
    pub unidades: Vec<Unidad>,
}

const PARAMETROS: &[Parametro] = &[("cliente", Formato::Id)];

/// Parámetros de `GET /api/v2/unidades`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeUnidades {
    /// Obligatorio.
    #[param(minimum = 1)]
    cliente: i64,
}

/// `GET /api/v2/unidades`: las unidades activas de un cliente (R14).
#[utoipa::path(
    get,
    path = "/api/v2/unidades",
    tag = "unidades",
    params(ParametrosDeUnidades),
    responses(
        (status = 200, description = "Las unidades activas del cliente", body = ListadoDeUnidades),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    usuario: Usuario,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListadoDeUnidades>, AppError> {
    let p = parametros::leer(cruda.as_deref(), PARAMETROS)?;
    let cliente = p.id_obligatorio("cliente")?;
    let unidades = listar_unidades(&estado.pool, &usuario, cliente)
        .await
        .map_err(|error| AppError::de_la_base(&error))?;
    Ok(Json(ListadoDeUnidades {
        unidades: unidades.into_iter().map(Unidad::from).collect(),
    }))
}
