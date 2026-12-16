//! `GET /api/v2/origen-destino` (specs/migracion-lectura-viajes, R18).

use axum::Json;
use axum::extract::{RawQuery, State};
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::casos::origen_destino::listar_origen_destino::listar_origen_destino;
use crate::clerk::verificador::SesionClerk;
use crate::db::origen_destino::FilaOrigenDestino;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::usuario_de_la_sesion;
use crate::routes::parametros::{self, LIMITE, PAGINA, Parametro};
use crate::routes::respuestas::ErroresDeLectura;

/// Origen, lugar de carga y destino capturados a mano para un despacho.
#[derive(Debug, Serialize, ToSchema)]
pub struct OrigenDestino {
    pub id: i64,
    pub folio: String,
    pub unidad: String,
    #[schema(format = Date)]
    pub fecha_programada: String,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
}

impl From<FilaOrigenDestino> for OrigenDestino {
    fn from(o: FilaOrigenDestino) -> Self {
        Self {
            id: o.id,
            folio: o.folio,
            unidad: o.unidad,
            fecha_programada: o.fecha_programada,
            origen: o.origen,
            lugar_carga: o.lugar_carga,
            destino: o.destino,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeOrigenDestino {
    pub registros: Vec<OrigenDestino>,
    pub total: i64,
    pub pagina: i64,
    pub limite: i64,
}

const PARAMETROS: &[Parametro] = &[LIMITE, PAGINA];

/// Parámetros de `GET /api/v2/origen-destino`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeOrigenDestino {
    #[param(minimum = 1, maximum = 500)]
    limite: Option<i64>,
    #[param(minimum = 1, maximum = 10000)]
    pagina: Option<i64>,
}

/// `GET /api/v2/origen-destino` (R18). Un rol cliente solo ve los registros
/// con un despacho de sus clientes.
#[utoipa::path(
    get,
    path = "/api/v2/origen-destino",
    operation_id = "listar_origen_destino",
    tag = "origen-destino",
    params(ParametrosDeOrigenDestino),
    responses(
        (status = 200, description = "Una página de origen-destino", body = ListadoDeOrigenDestino),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListadoDeOrigenDestino>, AppError> {
    let p = parametros::leer(cruda.as_deref(), PARAMETROS)?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let paginacion = p.paginacion();
    let (registros, total) = listar_origen_destino(&estado.pool, &usuario, paginacion)
        .await
        .map_err(|error| AppError::de_la_base(&error))?;
    Ok(Json(ListadoDeOrigenDestino {
        registros: registros.into_iter().map(OrigenDestino::from).collect(),
        total,
        pagina: paginacion.pagina,
        limite: paginacion.limite,
    }))
}
