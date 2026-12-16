//! `GET /api/v2/despachos` (specs/migracion-lectura-viajes, R16).

use axum::Json;
use axum::extract::{RawQuery, State};
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::casos::despachos::listar_despachos::{PeticionDeDespachos, listar_despachos};
use crate::clerk::verificador::SesionClerk;
use crate::db::despachos::FilaDespacho;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::usuario_de_la_sesion;
use crate::routes::parametros::{self, CLIENTES, DESDE, Formato, HASTA, LIMITE, PAGINA, Parametro};
use crate::routes::respuestas::ErroresDeLectura;

/// Un despacho fuera de la papelera.
#[derive(Debug, Serialize, ToSchema)]
pub struct Despacho {
    pub id: i64,
    pub cliente_id: i64,
    pub cliente_nombre: String,
    pub unidad_id: i64,
    pub economico: String,
    pub placas: Option<String>,
    pub equipos: Option<String>,
    pub operador: Option<String>,
    pub telefonos: Option<String>,
    pub folio: String,
    #[schema(format = Date)]
    pub fecha_programada: String,
    pub tramo_numero: i64,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
    pub instrucciones: Option<String>,
    #[schema(format = DateTime)]
    pub salida_patio_programada: Option<String>,
    #[schema(format = DateTime)]
    pub cita_carga: Option<String>,
    #[schema(format = DateTime)]
    pub salida_carga_programada: Option<String>,
    #[schema(format = DateTime)]
    pub descarga_programada: Option<String>,
    /// Correos de sus lectores, ordenados. Un rol cliente solo ve el suyo.
    pub lectores: Vec<String>,
    #[serde(flatten)]
    pub edicion: Option<crate::casos::solicitudes::EdicionDisponible>,
}

impl From<FilaDespacho> for Despacho {
    fn from(d: FilaDespacho) -> Self {
        Self {
            id: d.id,
            cliente_id: d.cliente_id,
            cliente_nombre: d.cliente_nombre,
            unidad_id: d.unidad_id,
            economico: d.economico,
            placas: d.placas,
            equipos: d.equipos,
            operador: d.operador,
            telefonos: d.telefonos,
            folio: d.folio,
            fecha_programada: d.fecha_programada,
            tramo_numero: d.tramo_numero,
            ruta: d.ruta,
            origen: d.origen,
            lugar_carga: d.lugar_carga,
            destino: d.destino,
            instrucciones: d.instrucciones,
            salida_patio_programada: d.salida_patio_programada,
            cita_carga: d.cita_carga,
            salida_carga_programada: d.salida_carga_programada,
            descarga_programada: d.descarga_programada,
            lectores: d.lectores,
            edicion: None,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeDespachos {
    pub despachos: Vec<Despacho>,
    pub total: i64,
    pub pagina: i64,
    pub limite: i64,
}

const PARAMETROS: &[Parametro] = &[
    CLIENTES,
    DESDE,
    HASTA,
    ("lector", Formato::Correo),
    LIMITE,
    PAGINA,
];

/// Parámetros de `GET /api/v2/despachos`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeDespachos {
    /// Ids de cliente separados por comas (1 a 100).
    #[param(pattern = r"^[0-9]+(,[0-9]+){0,99}$")]
    clientes: Option<String>,
    /// `fecha_programada` desde este día.
    #[param(format = Date)]
    desde: Option<String>,
    /// `fecha_programada` hasta este día.
    #[param(format = Date)]
    hasta: Option<String>,
    /// Despachos con este lector (correo, sin distinguir mayúsculas).
    #[param(min_length = 3, max_length = 255)]
    lector: Option<String>,
    #[param(minimum = 1, maximum = 500)]
    limite: Option<i64>,
    #[param(minimum = 1, maximum = 10000)]
    pagina: Option<i64>,
}

/// `GET /api/v2/despachos`: despachos fuera de la papelera (R16).
#[utoipa::path(
    get,
    path = "/api/v2/despachos",
    operation_id = "listar_despachos",
    tag = "despachos",
    params(ParametrosDeDespachos),
    responses(
        (status = 200, description = "Una página de despachos", body = ListadoDeDespachos),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListadoDeDespachos>, AppError> {
    let p = parametros::leer(cruda.as_deref(), PARAMETROS)?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let peticion = PeticionDeDespachos {
        clientes: p.ids("clientes"),
        desde: p.fecha("desde"),
        hasta: p.fecha("hasta"),
        lector: p.texto("lector"),
        paginacion: p.paginacion(),
    };
    let (despachos, total, edicion) =
        listar_despachos(&estado.pool, &usuario, &peticion, estado.reloj.ahora())
            .await
            .map_err(|error| AppError::de_la_base(&error))?;
    Ok(Json(ListadoDeDespachos {
        despachos: despachos
            .into_iter()
            .map(|d| {
                let mut dto = Despacho::from(d);
                dto.edicion = edicion
                    .iter()
                    .find(|e| e.id == dto.id)
                    .map(crate::casos::solicitudes::disponibilidad);
                dto
            })
            .collect(),
        total,
        pagina: peticion.paginacion.pagina,
        limite: peticion.paginacion.limite,
    }))
}
