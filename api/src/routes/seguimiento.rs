//! `GET /api/v2/seguimiento` (specs/migracion-lectura-viajes, R17).

use axum::Json;
use axum::extract::{RawQuery, State};
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::casos::seguimiento::listar_seguimiento::{
    PeticionDeSeguimiento, SeguimientoLeido, listar_seguimiento,
};
use crate::clerk::verificador::SesionClerk;
use crate::db::seguimiento::FilaIncidenciaDeSeguimiento;
use crate::domain::viajes::ve_campos_internos;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::usuario_de_la_sesion;
use crate::routes::parametros::{self, CLIENTES, DESDE, Formato, HASTA, LIMITE, PAGINA, Parametro};
use crate::routes::respuestas::ErroresDeLectura;

/// Una incidencia del seguimiento legacy.
#[derive(Debug, Serialize, ToSchema)]
pub struct IncidenciaDeSeguimiento {
    #[schema(value_type = super::incidencias::EstadoIncidencia)]
    pub estado: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub importada: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub id: Option<i64>,
    pub tipo: String,
    pub severidad: Option<String>,
    #[schema(format = DateTime)]
    pub fecha: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>)]
    pub direccion: Option<Option<String>>,
}

impl IncidenciaDeSeguimiento {
    fn para(i: FilaIncidenciaDeSeguimiento, internos: bool) -> Self {
        Self {
            estado: i.estado,
            importada: internos.then_some(i.importada),
            version: internos.then_some(i.version),
            id: internos.then_some(i.id),
            tipo: i.tipo,
            severidad: i.severidad,
            fecha: i.fecha,
            direccion: internos.then_some(i.direccion),
        }
    }
}

/// Una fila del seguimiento legacy.
#[derive(Debug, Serialize, ToSchema)]
pub struct Seguimiento {
    pub id: i64,
    /// El suyo o, si no tiene, el de su despacho.
    pub cliente_id: Option<i64>,
    pub despacho_id: Option<i64>,
    /// El del despacho, o `null` sin despacho.
    pub tramo_numero: Option<i64>,
    pub folio: String,
    pub unidad: String,
    #[schema(format = Date)]
    pub fecha_programada: String,
    /// El monitorista (GEO). Solo monitoreo (E3).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>)]
    pub operador_monitoreo: Option<Option<String>>,
    pub gps_estado: Option<String>,
    #[schema(format = DateTime)]
    pub gps_timestamp: Option<String>,
    #[schema(format = DateTime)]
    pub real_salida_unidad: Option<String>,
    #[schema(format = DateTime)]
    pub real_carga: Option<String>,
    #[schema(format = DateTime)]
    pub real_salida: Option<String>,
    #[schema(format = DateTime)]
    pub real_descarga: Option<String>,
    #[schema(format = DateTime)]
    pub real_vacio: Option<String>,
    pub requiere_regreso_origen: bool,
    #[schema(format = DateTime)]
    pub regreso_origen_programado: Option<String>,
    #[schema(format = DateTime)]
    pub regreso_origen_real: Option<String>,
    #[schema(format = DateTime)]
    pub cita_salida_unidad: Option<String>,
    #[schema(format = DateTime)]
    pub cita_carga: Option<String>,
    #[schema(format = DateTime)]
    pub cita_salida: Option<String>,
    #[schema(format = DateTime)]
    pub cita_descarga: Option<String>,
    pub confirmacion_entrega: Option<String>,
    pub estatus: Option<String>,
    pub estatus_especial: Option<String>,
    /// Solo monitoreo (E3).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>)]
    pub observaciones: Option<Option<String>>,
    /// Por `fecha` e `id`.
    pub incidencias: Vec<IncidenciaDeSeguimiento>,
}

impl Seguimiento {
    /// Con los campos internos solo si `internos` (E3).
    fn para(leido: SeguimientoLeido, internos: bool) -> Self {
        let s = leido.fila;
        Self {
            id: s.id,
            cliente_id: s.cliente_id,
            despacho_id: s.despacho_id,
            tramo_numero: s.tramo_numero,
            folio: s.folio,
            unidad: s.unidad,
            fecha_programada: s.fecha_programada,
            operador_monitoreo: internos.then_some(s.operador_monitoreo),
            gps_estado: s.gps_estado,
            gps_timestamp: s.gps_timestamp,
            real_salida_unidad: s.real_salida_unidad,
            real_carga: s.real_carga,
            real_salida: s.real_salida,
            real_descarga: s.real_descarga,
            real_vacio: s.real_vacio,
            requiere_regreso_origen: s.requiere_regreso_origen,
            regreso_origen_programado: s.regreso_origen_programado,
            regreso_origen_real: s.regreso_origen_real,
            cita_salida_unidad: s.cita_salida_unidad,
            cita_carga: s.cita_carga,
            cita_salida: s.cita_salida,
            cita_descarga: s.cita_descarga,
            confirmacion_entrega: s.confirmacion_entrega,
            estatus: s.estatus,
            estatus_especial: s.estatus_especial,
            observaciones: internos.then_some(s.observaciones),
            incidencias: leido
                .incidencias
                .into_iter()
                .map(|i| IncidenciaDeSeguimiento::para(i, internos))
                .collect(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeSeguimiento {
    pub seguimientos: Vec<Seguimiento>,
    pub total: i64,
    pub pagina: i64,
    pub limite: i64,
}

const PARAMETROS: &[Parametro] = &[
    CLIENTES,
    ("despachos", Formato::Ids),
    DESDE,
    HASTA,
    LIMITE,
    PAGINA,
];

/// Parámetros de `GET /api/v2/seguimiento`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeSeguimiento {
    /// Ids de cliente separados por comas (1 a 100), sobre el cliente de la fila.
    #[param(pattern = r"^[0-9]+(,[0-9]+){0,99}$")]
    clientes: Option<String>,
    /// Ids de despacho separados por comas (1 a 100).
    #[param(pattern = r"^[0-9]+(,[0-9]+){0,99}$")]
    despachos: Option<String>,
    /// `fecha_programada` desde este día.
    #[param(format = Date)]
    desde: Option<String>,
    /// `fecha_programada` hasta este día.
    #[param(format = Date)]
    hasta: Option<String>,
    #[param(minimum = 1, maximum = 500)]
    limite: Option<i64>,
    #[param(minimum = 1, maximum = 10000)]
    pagina: Option<i64>,
}

/// `GET /api/v2/seguimiento`: el seguimiento legacy (R17).
#[utoipa::path(
    get,
    path = "/api/v2/seguimiento",
    operation_id = "listar_seguimiento",
    tag = "seguimiento",
    params(ParametrosDeSeguimiento),
    responses(
        (status = 200, description = "Una página del seguimiento", body = ListadoDeSeguimiento),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListadoDeSeguimiento>, AppError> {
    let p = parametros::leer(cruda.as_deref(), PARAMETROS)?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let peticion = PeticionDeSeguimiento {
        clientes: p.ids("clientes"),
        despachos: p.ids("despachos"),
        desde: p.fecha("desde"),
        hasta: p.fecha("hasta"),
        paginacion: p.paginacion(),
    };
    let (filas, total) = listar_seguimiento(&estado.pool, &usuario, &peticion)
        .await
        .map_err(|error| AppError::de_la_base(&error))?;
    Ok(Json(ListadoDeSeguimiento {
        seguimientos: filas
            .into_iter()
            .map(|fila| Seguimiento::para(fila, ve_campos_internos(usuario.rol)))
            .collect(),
        total,
        pagina: peticion.paginacion.pagina,
        limite: peticion.paginacion.limite,
    }))
}
