//! `GET /api/v2/empalmes` (specs/migracion-portal-cliente, R28).

use axum::Json;
use axum::extract::{RawQuery, State};
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use super::viajes::EstadoDeViaje;
use crate::casos::consultar_empalmes::{Consulta, consultar_empalmes};
use crate::clerk::verificador::SesionClerk;
use crate::db::programacion::{self, Motivo};
use crate::domain::horarios::texto_cdmx;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::usuario_de_la_sesion;
use crate::routes::parametros::{self, Formato, Parametro, Parametros};
use crate::routes::respuestas::{ErrorDeLaApi, ErroresDeLectura};

/// Por qué se empalma un viaje.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum MotivoDeEmpalme {
    Unidad,
    Operador,
}

/// Un viaje activo que ocupa la unidad o el operador en ese intervalo.
#[derive(Debug, Serialize, ToSchema)]
pub struct Empalme {
    pub viaje_id: i64,
    pub folio: String,
    #[schema(value_type = EstadoDeViaje)]
    pub estado: String,
    pub unidad_id: i64,
    pub economico: String,
    pub operador_id: Option<i64>,
    pub operador: Option<String>,
    #[schema(format = DateTime)]
    pub ocupacion_inicio: String,
    #[schema(format = DateTime)]
    pub ocupacion_fin: String,
    #[schema(value_type = MotivoDeEmpalme)]
    pub motivo: &'static str,
    /// Le faltan horarios: su ocupación se tomó por días completos.
    pub estimada: bool,
}

impl From<programacion::Empalme> for Empalme {
    fn from(empalme: programacion::Empalme) -> Self {
        Self {
            viaje_id: empalme.viaje_id,
            folio: empalme.folio,
            estado: empalme.estado,
            unidad_id: empalme.unidad_id,
            economico: empalme.economico,
            operador_id: empalme.operador_id,
            operador: empalme.operador,
            ocupacion_inicio: texto_cdmx(empalme.inicio),
            ocupacion_fin: texto_cdmx(empalme.fin),
            motivo: match empalme.motivo {
                Motivo::Unidad => "unidad",
                Motivo::Operador => "operador",
            },
            estimada: empalme.estimada,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeEmpalmes {
    /// Por inicio de ocupación e id.
    pub empalmes: Vec<Empalme>,
}

const PARAMETROS: &[Parametro] = &[
    ("unidad", Formato::Id),
    ("operador", Formato::Id),
    ("inicio", Formato::Instante),
    ("fin", Formato::Instante),
    ("excluir_viaje", Formato::Id),
];

fn leer(p: &Parametros) -> Result<Consulta, AppError> {
    let unidad = p.id_obligatorio("unidad")?;
    let inicio = p.instante_obligatorio("inicio")?;
    let fin = p.instante_obligatorio("fin")?;
    if inicio >= fin {
        return Err(AppError::invalido("inicio", "debe ser anterior a «fin»"));
    }
    Ok(Consulta {
        unidad,
        operador: p.id("operador"),
        inicio,
        fin,
        excluir_viaje: p.id("excluir_viaje"),
    })
}

/// Parámetros de `GET /api/v2/empalmes`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeEmpalmes {
    #[param(minimum = 1)]
    unidad: i64,
    /// RFC 3339 con segundos y zona; antes que `fin`.
    #[param(format = DateTime)]
    inicio: String,
    #[param(format = DateTime)]
    fin: String,
    /// Por omisión, el operador asignado a la unidad.
    #[param(minimum = 1)]
    operador: Option<i64>,
    #[param(minimum = 1)]
    excluir_viaje: Option<i64>,
}

/// `GET /api/v2/empalmes`: los viajes activos que se empalman con un
/// intervalo. Es orientativa: cada escritura vuelve a comprobar (R28).
#[utoipa::path(
    get,
    path = "/api/v2/empalmes",
    operation_id = "consultar_empalmes",
    tag = "viajes",
    params(ParametrosDeEmpalmes),
    responses(
        (status = 200, description = "Los empalmes", body = ListadoDeEmpalmes),
        (status = 404, description = "`no_encontrado`: la unidad o el operador no existe o no \
            se puede ver", body = ErrorDeLaApi),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListadoDeEmpalmes>, AppError> {
    let consulta = leer(&parametros::leer(cruda.as_deref(), PARAMETROS)?)?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let empalmes = consultar_empalmes(&estado.pool, &usuario, &consulta).await?;
    Ok(Json(ListadoDeEmpalmes {
        empalmes: empalmes.into_iter().map(Empalme::from).collect(),
    }))
}
