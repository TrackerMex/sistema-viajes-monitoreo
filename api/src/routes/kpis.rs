//! `GET /api/v2/kpis/hoy` (specs/migracion-lectura-viajes, R15).

use axum::Json;
use axum::extract::{RawQuery, State};
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::casos::kpis::kpis_de_hoy::kpis_de_hoy;
use crate::clerk::verificador::SesionClerk;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::usuario_de_la_sesion;
use crate::routes::parametros::{self, CLIENTES, Parametro};
use crate::routes::respuestas::ErroresDeLectura;
use crate::routes::viajes::ResumenDeViajes;

/// Incidencias de los tramos visibles de los viajes de hoy, por severidad.
#[derive(Debug, Serialize, ToSchema)]
pub struct IncidenciasDeHoy {
    pub total: i64,
    pub alta: i64,
    pub media: i64,
    pub baja: i64,
}

/// `GET /api/v2/kpis/hoy`.
#[derive(Debug, Serialize, ToSchema)]
pub struct KpisDeHoy {
    /// Hoy en `America/Mexico_City`.
    #[schema(format = Date)]
    pub fecha: String,
    /// El `resumen` de `GET /api/v2/viajes?desde=<hoy>&hasta=<hoy>`.
    pub viajes: ResumenDeViajes,
    /// Tramos visibles `en_curso` de esos viajes.
    pub tramos_en_curso: i64,
    pub incidencias: IncidenciasDeHoy,
}

const PARAMETROS: &[Parametro] = &[CLIENTES];

/// Parámetros de `GET /api/v2/kpis/hoy`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeKpis {
    /// Ids de cliente separados por comas (1 a 100), como en el listado.
    #[param(pattern = r"^[0-9]+(,[0-9]+){0,99}$")]
    clientes: Option<String>,
}

/// `GET /api/v2/kpis/hoy`: los KPI del día (R15).
#[utoipa::path(
    get,
    path = "/api/v2/kpis/hoy",
    tag = "kpis",
    params(ParametrosDeKpis),
    responses(
        (status = 200, description = "Los KPI de hoy", body = KpisDeHoy),
        ErroresDeLectura,
    ),
)]
pub async fn de_hoy(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<KpisDeHoy>, AppError> {
    let p = parametros::leer(cruda.as_deref(), PARAMETROS)?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let kpis = kpis_de_hoy(
        &estado.pool,
        &usuario,
        p.ids("clientes"),
        estado.reloj.ahora(),
    )
    .await
    .map_err(|error| AppError::de_la_base(&error))?;
    Ok(Json(KpisDeHoy {
        fecha: kpis.fecha.to_string(),
        viajes: ResumenDeViajes::from(kpis.viajes),
        tramos_en_curso: kpis.conteos.tramos_en_curso,
        incidencias: IncidenciasDeHoy {
            total: kpis.conteos.incidencias,
            alta: kpis.conteos.alta,
            media: kpis.conteos.media,
            baja: kpis.conteos.baja,
        },
    }))
}
