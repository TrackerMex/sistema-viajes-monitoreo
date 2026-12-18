//! `GET /api/v2/viajes` y `GET /api/v2/viajes/{id}` (specs/migracion-lectura-viajes,
//! R5–R13): DTO de respuesta y parámetros de URL.

use axum::extract::rejection::PathRejection;
use axum::extract::{Path, RawQuery, State};
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::casos::viajes::listar_viajes::{ListaDeViajes, listar_viajes};
use crate::casos::viajes::obtener_viaje::{DetalleLeido, obtener_viaje};
use crate::casos::viajes::{TramoLeido, ViajeLeido};
use crate::clerk::verificador::SesionClerk;
use crate::db::viajes::{FacetaUnidad, FilaEvento, FilaIncidencia, Resumen};
use crate::domain::paginacion::Paginacion;
use crate::domain::roles::Rol;
use crate::domain::viajes::{
    ConsultaDeViajes, EstadoViaje, FiltrosDeViajes, OrdenViajes, RUTA_FRECUENTE_MIN_USOS,
    ve_campos_internos,
};
use crate::error::AppError;
use crate::plaza::Plaza;
use crate::routes::AppState;
use crate::routes::auth::usuario_de_la_sesion;
use crate::routes::parametros::{self, CLIENTES, DESDE, Formato, HASTA, LIMITE, PAGINA, Parametro};
use crate::routes::respuestas::{ErrorDeLaApi, ErroresDeLectura};

// ── Esquemas solo para el contrato ──────────────────────────────────────

/// Estado de un viaje.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum EstadoDeViaje {
    Planificado,
    EnCurso,
    Completado,
    Cancelado,
}

/// Estado de un tramo.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum EstadoDeTramo {
    Pendiente,
    EnCurso,
    Completado,
    Cancelado,
}

/// Severidad de una incidencia.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum Severidad {
    Alta,
    Media,
    Baja,
}

/// Orden del listado (R8).
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum OrdenDeViajes {
    Reciente,
    SalidaAsc,
    SalidaDesc,
    Estado,
    Incidencias,
}

// ── DTO ─────────────────────────────────────────────────────────────────

/// Una incidencia de un tramo (R12).
#[derive(Debug, Serialize, ToSchema)]
pub struct Incidencia {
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
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub tramo_id: Option<i64>,
    pub tipo: String,
    #[schema(value_type = Severidad)]
    pub severidad: String,
    #[schema(format = DateTime)]
    pub fecha: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>)]
    pub direccion: Option<Option<String>>,
    /// Solo monitoreo (E3): a los roles cliente no les sale.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>)]
    pub notas: Option<Option<String>>,
    #[schema(format = DateTime, nullable = false)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
}

impl Incidencia {
    /// Con los campos internos solo si `internos` (E3).
    fn para(fila: FilaIncidencia, internos: bool) -> Self {
        Self {
            estado: fila.estado,
            importada: internos.then_some(fila.importada),
            version: internos.then_some(fila.version),
            id: internos.then_some(fila.id),
            tramo_id: internos.then_some(fila.tramo_id),
            tipo: fila.tipo,
            severidad: fila.severidad,
            fecha: fila.fecha,
            direccion: internos.then_some(fila.direccion),
            notas: internos.then_some(fila.notas),
            created_at: internos.then_some(fila.created_at),
        }
    }
}

/// Un tramo (R12). Los instantes van en RFC 3339 con el desfase de
/// `America/Mexico_City` (R4).
#[derive(Debug, Serialize, ToSchema)]
pub struct Tramo {
    pub id: i64,
    pub viaje_id: i64,
    pub tramo_numero: i64,
    /// El despacho del mismo cliente, unidad, folio y tramo del día de la
    /// salida a patio (o del inicio del viaje).
    pub despacho_id: Option<i64>,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
    pub ruta: Option<String>,
    pub instrucciones: Option<String>,
    /// El monitorista asignado (GEO). Solo monitoreo (E3).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>)]
    pub operador_monitoreo: Option<Option<String>>,
    pub gps_estado: Option<String>,
    #[schema(format = DateTime)]
    pub gps_timestamp: Option<String>,
    #[schema(format = DateTime)]
    pub salida_patio: Option<String>,
    #[schema(format = DateTime)]
    pub salida_patio_real: Option<String>,
    #[schema(format = DateTime)]
    pub cita_carga: Option<String>,
    #[schema(format = DateTime)]
    pub cita_carga_real: Option<String>,
    #[schema(format = DateTime)]
    pub salida_carga: Option<String>,
    #[schema(format = DateTime)]
    pub salida_carga_real: Option<String>,
    #[schema(format = DateTime)]
    pub descarga_programada: Option<String>,
    #[schema(format = DateTime)]
    pub descarga_real: Option<String>,
    #[schema(format = DateTime)]
    pub vacio_real: Option<String>,
    pub requiere_regreso_origen: bool,
    #[schema(format = DateTime)]
    pub regreso_origen_programado: Option<String>,
    #[schema(format = DateTime)]
    pub regreso_origen_real: Option<String>,
    #[schema(value_type = EstadoDeTramo)]
    pub estado: String,
    pub con_retraso: bool,
    /// Usos de la ruta en el catálogo de tramos del cliente (0 si no está).
    pub veces_usada: i64,
    pub es_favorito: bool,
    /// 5 usos o más.
    pub es_ruta_frecuente: bool,
    /// Solo en el detalle (`GET /viajes/{id}` y las escrituras del portal): el
    /// día, en `America/Mexico_City`, en que se capturó el despacho vinculado
    /// del tramo, o nulo si no tiene uno. Si es hoy, el `cliente_editor` puede
    /// corregir el tramo (migracion-portal-cliente, R43).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<String>, format = Date)]
    pub dia_captura: Option<Option<String>>,
    #[schema(format = DateTime)]
    pub created_at: String,
    #[schema(format = DateTime)]
    pub updated_at: String,
    pub incidencias: Vec<Incidencia>,
}

impl Tramo {
    /// Con los campos internos solo si `internos` (E3).
    fn para(leido: TramoLeido, internos: bool) -> Self {
        let t = leido.tramo;
        Self {
            id: t.id,
            viaje_id: t.viaje_id,
            tramo_numero: t.tramo_numero,
            despacho_id: t.despacho_id,
            origen: t.origen,
            lugar_carga: t.lugar_carga,
            destino: t.destino,
            ruta: t.ruta,
            instrucciones: t.instrucciones,
            operador_monitoreo: internos.then_some(t.operador_monitoreo),
            gps_estado: t.gps_estado,
            gps_timestamp: t.gps_timestamp,
            salida_patio: t.salida_patio,
            salida_patio_real: t.salida_patio_real,
            cita_carga: t.cita_carga,
            cita_carga_real: t.cita_carga_real,
            salida_carga: t.salida_carga,
            salida_carga_real: t.salida_carga_real,
            descarga_programada: t.descarga_programada,
            descarga_real: t.descarga_real,
            vacio_real: t.vacio_real,
            requiere_regreso_origen: t.requiere_regreso_origen,
            regreso_origen_programado: t.regreso_origen_programado,
            regreso_origen_real: t.regreso_origen_real,
            estado: t.estado,
            con_retraso: t.con_retraso,
            veces_usada: t.veces_usada,
            es_favorito: t.es_favorito,
            es_ruta_frecuente: t.veces_usada >= RUTA_FRECUENTE_MIN_USOS,
            dia_captura: leido.dia_captura,
            created_at: t.created_at,
            updated_at: t.updated_at,
            incidencias: leido
                .incidencias
                .into_iter()
                .map(|incidencia| Incidencia::para(incidencia, internos))
                .collect(),
        }
    }
}

/// Un viaje (R5).
#[derive(Debug, Serialize, ToSchema)]
pub struct Viaje {
    pub id: i64,
    pub folio: String,
    pub cliente_id: i64,
    pub cliente_nombre: String,
    pub unidad_id: i64,
    pub economico: String,
    pub placas: Option<String>,
    pub operador: Option<String>,
    pub telefonos: Option<String>,
    pub equipos: Option<String>,
    #[schema(format = Date)]
    pub fecha_inicio: String,
    #[schema(format = Date)]
    pub fecha_fin: Option<String>,
    pub es_multi_dia: bool,
    #[schema(value_type = EstadoDeViaje)]
    pub estado: String,
    pub notas: Option<String>,
    pub total_tramos: i64,
    pub tramos_completados: i64,
    #[schema(format = DateTime)]
    pub primera_salida: Option<String>,
    #[schema(format = DateTime)]
    pub ultima_descarga: Option<String>,
    pub con_retraso: bool,
    pub con_incidencias: bool,
    #[schema(format = DateTime)]
    pub created_at: String,
    #[schema(format = DateTime)]
    pub updated_at: String,
    /// Sus tramos visibles por `tramo_numero`; no viene con `con_tramos=false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tramos: Option<Vec<Tramo>>,
}

impl Viaje {
    /// Con los campos internos de sus tramos solo si `internos` (E3).
    fn para(leido: ViajeLeido, internos: bool) -> Self {
        let v = leido.viaje;
        Self {
            id: v.id,
            folio: v.folio,
            cliente_id: v.cliente_id,
            cliente_nombre: v.cliente_nombre,
            unidad_id: v.unidad_id,
            economico: v.economico,
            placas: v.placas,
            operador: v.operador,
            telefonos: v.telefonos,
            equipos: v.equipos,
            fecha_inicio: v.fecha_inicio,
            fecha_fin: v.fecha_fin,
            es_multi_dia: v.es_multi_dia,
            estado: v.estado,
            notas: v.notas,
            total_tramos: v.total_tramos,
            tramos_completados: v.tramos_completados,
            primera_salida: v.primera_salida,
            ultima_descarga: v.ultima_descarga,
            con_retraso: v.con_retraso,
            con_incidencias: v.con_incidencias,
            created_at: v.created_at,
            updated_at: v.updated_at,
            tramos: leido.tramos.map(|tramos| {
                tramos
                    .into_iter()
                    .map(|tramo| Tramo::para(tramo, internos))
                    .collect()
            }),
        }
    }
}

/// Conteos sobre todos los viajes que cumplen los filtros (R11).
#[derive(Debug, Serialize, ToSchema)]
pub struct ResumenDeViajes {
    pub total: i64,
    pub planificados: i64,
    pub en_curso: i64,
    pub completados: i64,
    pub cancelados: i64,
    /// `planificado` o `en_curso`.
    pub activos: i64,
    pub en_curso_con_retraso: i64,
    pub completados_con_retraso: i64,
    pub activos_con_incidencias: i64,
}

impl From<Resumen> for ResumenDeViajes {
    fn from(r: Resumen) -> Self {
        Self {
            total: r.total,
            planificados: r.planificados,
            en_curso: r.en_curso,
            completados: r.completados,
            cancelados: r.cancelados,
            activos: r.activos,
            en_curso_con_retraso: r.en_curso_con_retraso,
            completados_con_retraso: r.completados_con_retraso,
            activos_con_incidencias: r.activos_con_incidencias,
        }
    }
}

/// Una unidad con viajes, para el filtro de unidad (R11).
#[derive(Debug, Serialize, ToSchema)]
pub struct FacetaDeUnidad {
    pub unidad_id: i64,
    pub economico: String,
    pub cliente_nombre: String,
    pub viajes: i64,
}

impl From<FacetaUnidad> for FacetaDeUnidad {
    fn from(f: FacetaUnidad) -> Self {
        Self {
            unidad_id: f.unidad_id,
            economico: f.economico,
            cliente_nombre: f.cliente_nombre,
            viajes: f.viajes,
        }
    }
}

/// Facetas del listado (R11): con todos los filtros menos `unidad`, como
/// mucho 2 000 filas.
#[derive(Debug, Serialize, ToSchema)]
pub struct FacetasDeViajes {
    pub unidades: Vec<FacetaDeUnidad>,
    /// Solo con `vista_informe` (16, R17): clientes con viajes en la selección.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clientes: Option<Vec<FacetaDeCliente>>,
}

/// Un cliente con viajes, para el filtro de informes (16, R17).
#[derive(Debug, Serialize, ToSchema)]
pub struct FacetaDeCliente {
    pub cliente_id: i64,
    pub nombre: String,
    pub viajes: i64,
}

impl From<crate::db::informes_periodo::FacetaCliente> for FacetaDeCliente {
    fn from(f: crate::db::informes_periodo::FacetaCliente) -> Self {
        Self {
            cliente_id: f.cliente_id,
            nombre: f.nombre,
            viajes: f.viajes,
        }
    }
}

/// `GET /api/v2/viajes` (R5).
#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeViajes {
    pub viajes: Vec<Viaje>,
    /// Viajes que cumplen los filtros, en todas las páginas.
    pub total: i64,
    pub pagina: i64,
    pub limite: i64,
    #[schema(value_type = OrdenDeViajes)]
    pub orden: &'static str,
    /// Solo con `incluir_resumen=true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resumen: Option<ResumenDeViajes>,
    /// Solo con `incluir_resumen=true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facetas: Option<FacetasDeViajes>,
    /// Solo con `vista_informe=kpis|ejecutivo` (16, R17–R19).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub informe: Option<super::informes::InformeDePeriodo>,
}

/// `GET /api/v2/viajes/{id}` (R13).
#[derive(Debug, Serialize, ToSchema)]
pub struct DetalleDeViaje {
    /// Con `tramos` siempre: todos los que están fuera de la papelera.
    pub viaje: ViajeDetallado,
}

impl DetalleDeViaje {
    pub(super) fn para(detalle: DetalleLeido, rol: Rol, pagina: Paginacion) -> Self {
        Self {
            viaje: ViajeDetallado {
                viaje: Viaje::para(detalle.viaje, ve_campos_internos(rol)),
                version: detalle.version,
                eventos: detalle.bitacora.map(|bitacora| PaginaDeEventos {
                    pagina: pagina.pagina,
                    limite: pagina.limite,
                    total: bitacora.total,
                    eventos: bitacora
                        .eventos
                        .into_iter()
                        .map(EventoViaje::from)
                        .collect(),
                }),
            },
        }
    }
}

/// Los eventos se omiten para ambos roles de cliente; la versión, solo para
/// `cliente_lector`, que no escribe.
#[derive(Debug, Serialize, ToSchema)]
pub struct ViajeDetallado {
    #[serde(flatten)]
    pub viaje: Viaje,
    /// Versión opaca para `If-Match`. Solo monitoreo y `cliente_editor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = String, pattern = "^[0-9a-f]{64}$")]
    pub version: Option<String>,
    /// Bitácora del viaje. Solo monitoreo.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = PaginaDeEventos)]
    pub eventos: Option<PaginaDeEventos>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginaDeEventos {
    pub pagina: i64,
    pub limite: i64,
    pub total: i64,
    pub eventos: Vec<EventoViaje>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EventoViaje {
    pub id: i64,
    #[schema(format = DateTime)]
    pub instante: String,
    pub actor_nombre: String,
    pub accion: String,
    pub entidad: String,
    pub tramo_numero: Option<i32>,
    #[schema(value_type = Option<Object>)]
    pub antes: Option<serde_json::Value>,
    #[schema(value_type = Option<Object>)]
    pub despues: Option<serde_json::Value>,
    pub motivo: Option<String>,
    pub regla_proponente: Option<String>,
}

impl From<FilaEvento> for EventoViaje {
    fn from(fila: FilaEvento) -> Self {
        Self {
            id: fila.id,
            instante: fila.instante,
            actor_nombre: fila.actor_nombre,
            accion: fila.accion,
            entidad: fila.entidad,
            tramo_numero: fila.tramo_numero,
            antes: fila.antes,
            despues: fila.despues,
            motivo: fila.motivo,
            regla_proponente: fila.regla_proponente,
        }
    }
}

// ── Parámetros ──────────────────────────────────────────────────────────

const ESTADO: Parametro = (
    "estado",
    Formato::UnoDe {
        opciones: &["planificado", "en_curso", "completado", "cancelado"],
        regla: "debe ser planificado, en_curso, completado o cancelado",
    },
);

const ORDEN: Parametro = (
    "orden",
    Formato::UnoDe {
        opciones: &[
            "reciente",
            "salida_asc",
            "salida_desc",
            "estado",
            "incidencias",
        ],
        regla: "debe ser reciente, salida_asc, salida_desc, estado o incidencias",
    },
);

const PARAMETROS_DEL_LISTADO: &[Parametro] = &[
    CLIENTES,
    ("unidad", Formato::Id),
    DESDE,
    HASTA,
    ESTADO,
    ("q", parametros::TEXTO),
    ("monitorista", parametros::TEXTO),
    ("solo_activos", Formato::Bandera),
    ("con_incidencias", Formato::Bandera),
    ("con_retraso", Formato::Bandera),
    ("en_riesgo", Formato::Bandera),
    ("incluir_cancelados", Formato::Bandera),
    ("con_tramos", Formato::Bandera),
    ("incluir_resumen", Formato::Bandera),
    ("vista_informe", parametros::TEXTO),
    ("formato", parametros::TEXTO),
    ("categoria", parametros::TEXTO),
    (
        "pagina_detalle",
        Formato::Entero {
            minimo: 1,
            maximo: 10_000,
            regla: "debe ser un número del 1 al 10000",
        },
    ),
    (
        "limite_detalle",
        Formato::Entero {
            minimo: 1,
            maximo: 500,
            regla: "debe ser un número del 1 al 500",
        },
    ),
    ORDEN,
    LIMITE,
    PAGINA,
];

/// Parámetros de `GET /api/v2/viajes` (R2, R7–R11). Solo describen el
/// contrato: la ruta los lee con `routes/parametros.rs`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDelListado {
    /// Ids de cliente separados por comas (1 a 100). Para un rol cliente se
    /// cruzan con los suyos.
    #[param(pattern = r"^[0-9]+(,[0-9]+){0,99}$")]
    clientes: Option<String>,
    #[param(minimum = 1)]
    unidad: Option<i64>,
    /// Viajes con `fecha_fin` (o, sin ella, `fecha_inicio`) desde este día.
    #[param(format = Date)]
    desde: Option<String>,
    /// Viajes con `fecha_inicio` hasta este día.
    #[param(format = Date)]
    hasta: Option<String>,
    #[param(value_type = Option<EstadoDeViaje>)]
    estado: Option<String>,
    /// Texto en folio, económico, placas, operador, cliente o en la ruta,
    /// origen, lugar de carga, destino o instrucciones de un tramo; sin
    /// mayúsculas ni acentos y sin comodines.
    #[param(min_length = 1, max_length = 100)]
    q: Option<String>,
    /// `operador_monitoreo` de un tramo (p. ej. `GEO-01`). Solo monitoreo:
    /// un rol cliente recibe 403 `sin_permiso` (E3).
    #[param(min_length = 1, max_length = 100)]
    monitorista: Option<String>,
    /// Solo `planificado` o `en_curso`.
    solo_activos: Option<bool>,
    con_incidencias: Option<bool>,
    con_retraso: Option<bool>,
    /// También tramos `cancelado` y viajes `cancelado` sin tramos visibles.
    incluir_cancelados: Option<bool>,
    /// `false` quita `tramos` de cada viaje (por omisión, `true`).
    con_tramos: Option<bool>,
    /// Agrega `resumen` y `facetas`.
    incluir_resumen: Option<bool>,
    /// `kpis` o `ejecutivo`: agrega `informe` y `facetas.clientes` (16, R17–R19).
    vista_informe: Option<String>,
    /// `pdf` o `csv`: descarga el periodo consultado en vez del listado
    /// (16, R26–R27; csv solo en ejecutivo). Solo monitoreo.
    formato: Option<String>,
    /// Categoría de tramo del detalle (`a_tiempo`, `con_retraso`, `en_ruta`,
    /// `programados`, `cancelados`); solo con `vista_informe`.
    categoria: Option<String>,
    /// Página del detalle del informe (con `vista_informe`).
    #[param(minimum = 1, maximum = 10000, default = 1)]
    pagina_detalle: Option<i64>,
    /// Filas del detalle del informe por página (con `vista_informe`).
    #[param(minimum = 1, maximum = 500, default = 25)]
    limite_detalle: Option<i64>,
    #[param(value_type = Option<OrdenDeViajes>)]
    orden: Option<String>,
    #[param(minimum = 1, maximum = 500)]
    limite: Option<i64>,
    #[param(minimum = 1, maximum = 10000)]
    pagina: Option<i64>,
}

/// `GET /api/v2/viajes`: el listado de viajes visibles (R5–R12).
#[utoipa::path(
    get,
    path = "/api/v2/viajes",
    operation_id = "listar_viajes",
    tag = "viajes",
    params(
        ParametrosDelListado,
        ("If-Match" = Option<String>, Header, description = "`version_consulta` que vio la persona; obligatoria con `formato`, opcional en el listado normal (16, R26)"),
    ),
    responses(
        (status = 200, description = "Una página de viajes", body = ListadoDeViajes),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    Extension(plaza): Extension<Plaza>,
    sesion: SesionClerk,
    cabeceras: axum::http::HeaderMap,
    RawQuery(cruda): RawQuery,
) -> Result<axum::response::Response, AppError> {
    let p = parametros::leer(cruda.as_deref(), PARAMETROS_DEL_LISTADO)?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let internos = ve_campos_internos(usuario.rol);
    if p.texto("monitorista").is_some() && !internos {
        return Err(AppError::SinPermiso);
    }
    // La vista del periodo (y su categoría) es solo de monitoreo (2j/1):
    // un rol cliente recibe 403 también sin `formato`.
    if (p.texto("vista_informe").is_some() || p.texto("categoria").is_some())
        && !usuario.rol.es_monitoreo()
    {
        return Err(AppError::SinPermiso);
    }
    let bandera = |nombre: &str| p.bandera(nombre).unwrap_or(false);
    let consulta = ConsultaDeViajes {
        filtros: FiltrosDeViajes {
            unidad: p.id("unidad"),
            desde: p.fecha("desde"),
            hasta: p.fecha("hasta"),
            estado: p
                .texto("estado")
                .and_then(|estado| estado.parse::<EstadoViaje>().ok()),
            q: p.texto("q").map(str::to_owned),
            monitorista: p.texto("monitorista").map(str::to_owned),
            solo_activos: bandera("solo_activos"),
            con_incidencias: bandera("con_incidencias"),
            con_retraso: bandera("con_retraso"),
            en_riesgo: p.bandera("en_riesgo"),
            incluir_cancelados: bandera("incluir_cancelados"),
        },
        orden: p
            .texto("orden")
            .and_then(|orden| orden.parse::<OrdenViajes>().ok())
            .unwrap_or_default(),
        paginacion: p.paginacion(),
        con_tramos: p.bandera("con_tramos").unwrap_or(true),
        incluir_resumen: bandera("incluir_resumen"),
    };

    // Descarga del periodo consultado (16, R26–R27): con `formato` no hay
    // listado JSON, sino el archivo del conjunto completo (la categoría solo
    // explora la tabla). Solo monitoreo; compare la versión que vio.
    if let Some(formato) = p.texto("formato") {
        if formato != "pdf" && formato != "csv" {
            return Err(AppError::invalido("formato", "debe ser «pdf» o «csv»"));
        }
        let Some(vista_texto) = p.texto("vista_informe") else {
            return Err(AppError::invalido(
                "vista_informe",
                "es obligatorio con formato",
            ));
        };
        if !usuario.rol.es_monitoreo() {
            return Err(AppError::SinPermiso);
        }
        let vista = match vista_texto {
            "kpis" => crate::casos::informes::periodo::VistaInforme::Kpis,
            "ejecutivo" => crate::casos::informes::periodo::VistaInforme::Ejecutivo,
            _ => {
                return Err(AppError::invalido(
                    "vista_informe",
                    "debe ser «kpis» o «ejecutivo»",
                ));
            }
        };
        if formato == "csv" && vista == crate::casos::informes::periodo::VistaInforme::Kpis {
            return Err(AppError::invalido(
                "formato",
                "el csv solo existe para el informe ejecutivo",
            ));
        }
        let (Some(desde), Some(hasta)) = (p.fecha("desde"), p.fecha("hasta")) else {
            return Err(AppError::invalido(
                "desde",
                "desde y hasta son obligatorios con formato",
            ));
        };
        let _reserva = plaza.reservar(usuario.id)?;
        let ahora = crate::db::formato::segundos(estado.reloj.ahora()) as i64;
        let filtros_periodo = crate::casos::informes::periodo::FiltrosDePeriodo {
            desde,
            hasta,
            clientes: p.ids("clientes").map(<[i64]>::to_vec).unwrap_or_default(),
            unidad: consulta.filtros.unidad,
            estado_viaje: consulta.filtros.estado.map(|e| e.como_texto().to_string()),
            categoria: None,
            vista,
        };
        let mut tx = crate::db::sesion::transaccion_de_lectura(&estado.pool, &usuario)
            .await
            .map_err(|error| AppError::de_la_base(&error))?;
        let calculado = crate::casos::informes::periodo::calcular_periodo(
            &mut tx,
            &usuario,
            &filtros_periodo,
            ahora,
        )
        .await
        .map_err(|error| AppError::de_la_base(&error))?;
        let clientes_filtros = crate::domain::viajes::FiltroDeCliente::para(&usuario, None);
        let faceta_clientes = crate::db::informes_periodo::facetas_de_clientes(
            &mut tx,
            ahora as f64,
            &consulta.filtros,
            &clientes_filtros,
        )
        .await
        .map_err(|error| AppError::de_la_base(&error))?;
        let nombre_unidad = match filtros_periodo.unidad {
            Some(unidad) => crate::db::informes_guardados::nombre_unidad(&mut tx, unidad)
                .await
                .map_err(|error| AppError::de_la_base(&error))?,
            None => None,
        };
        tx.commit()
            .await
            .map_err(|error| AppError::de_la_base(&error))?;

        // Sin `If-Match` no se descarga (2i, R26): el archivo podría no ser
        // el resultado que la persona está viendo.
        let Some(version_vista) = cabeceras
            .get(axum::http::header::IF_MATCH)
            .and_then(|v| v.to_str().ok())
        else {
            return Err(AppError::invalido(
                "If-Match",
                "es obligatorio al descargar el periodo",
            ));
        };
        if version_vista.trim().trim_matches('"') != calculado.version_consulta {
            return Err(AppError::ConflictoDelPortal);
        }
        if calculado.filas.is_empty() {
            return Err(AppError::ArchivoInvalido(
                "La selección no tiene filas; ajusta el periodo o los filtros.".to_string(),
            ));
        }
        if calculado.filas.len() > 10_000 {
            return Err(AppError::LimiteExcedido(
                "La selección supera las 10 000 filas; acota los filtros antes de descargar.",
            ));
        }
        let nombres_clientes = faceta_clientes
            .iter()
            .filter(|f| {
                filtros_periodo.clientes.is_empty()
                    || filtros_periodo.clientes.contains(&f.cliente_id)
            })
            .map(|f| f.nombre.clone())
            .collect::<Vec<_>>()
            .join(", ");
        let modelo = crate::casos::informes::archivos::modelo_archivo(
            &calculado,
            &filtros_periodo,
            &nombres_clientes,
            nombre_unidad.as_deref(),
        );
        let nombre_archivo = format!(
            "informe-{vista_texto}-{}-{}.{}",
            filtros_periodo.desde, filtros_periodo.hasta, formato
        );
        if formato == "pdf" {
            let generado = crate::casos::informes::archivos::fecha_de_archivo(
                &super::informes::fecha_hora_de_ahora(ahora),
            );
            let bytes = match tokio::time::timeout(
                std::time::Duration::from_secs(30),
                crate::pdf::generar_pdf_async(modelo, generado),
            )
            .await
            {
                Ok(Ok(Ok(bytes))) => bytes,
                Ok(Ok(Err(crate::pdf::ErrorPdf::DemasiadasPaginas))) => {
                    return Err(AppError::LimiteExcedido(
                        "El archivo supera las 500 páginas; acota los filtros antes de descargar.",
                    ));
                }
                Ok(Ok(Err(crate::pdf::ErrorPdf::DemasiadoGrande))) => {
                    return Err(AppError::LimiteExcedido(
                        "El archivo supera los 25 MiB; acota los filtros antes de descargar.",
                    ));
                }
                Ok(Ok(Err(crate::pdf::ErrorPdf::TiempoAgotado))) => {
                    return Err(AppError::BaseNoDisponible);
                }
                Ok(Err(_)) => return Err(AppError::Interno),
                Err(_) => return Err(AppError::BaseNoDisponible),
            };
            if bytes.len() > crate::pdf::MAX_BYTES_ARCHIVO {
                return Err(AppError::LimiteExcedido(
                    "El archivo supera los 25 MiB; acota los filtros antes de descargar.",
                ));
            }
            return super::informes::archivo_resp(bytes, "application/pdf", &nombre_archivo);
        }
        let texto = crate::pdf::generar_csv(&modelo);
        if texto.len() > crate::pdf::MAX_BYTES_ARCHIVO {
            return Err(AppError::LimiteExcedido(
                "El archivo supera los 25 MiB; acota los filtros antes de descargar.",
            ));
        }
        return super::informes::archivo_resp(
            texto.into_bytes(),
            "text/csv; charset=utf-8",
            &nombre_archivo,
        );
    }

    let lista: ListaDeViajes = listar_viajes(
        &estado.pool,
        &usuario,
        &consulta,
        p.ids("clientes"),
        estado.reloj.ahora(),
    )
    .await
    .map_err(|error| AppError::de_la_base(&error))?;

    // Vista de informe (16, R17–R19): con `vista_informe` el listado normal
    // no cambia; se agregan el cálculo del periodo y `facetas.clientes`.
    let (informe, facetas_con_clientes) = if let Some(vista_texto) = p.texto("vista_informe") {
        let vista = match vista_texto {
            "kpis" => crate::casos::informes::periodo::VistaInforme::Kpis,
            "ejecutivo" => crate::casos::informes::periodo::VistaInforme::Ejecutivo,
            _ => {
                return Err(AppError::invalido(
                    "vista_informe",
                    "debe ser «kpis» o «ejecutivo»",
                ));
            }
        };
        let (Some(desde), Some(hasta)) = (p.fecha("desde"), p.fecha("hasta")) else {
            return Err(AppError::invalido(
                "desde",
                "desde y hasta son obligatorios con vista_informe",
            ));
        };
        let categoria = match p.texto("categoria") {
            None => None,
            Some("a_tiempo") => Some(crate::domain::informes::CategoriaTramo::ATiempo),
            Some("con_retraso") => Some(crate::domain::informes::CategoriaTramo::ConRetraso),
            Some("en_ruta") => Some(crate::domain::informes::CategoriaTramo::EnCurso),
            Some("programados") => Some(crate::domain::informes::CategoriaTramo::Pendiente),
            Some("cancelados") => Some(crate::domain::informes::CategoriaTramo::Cancelado),
            Some(_) => {
                return Err(AppError::invalido(
                    "categoria",
                    "debe ser una de las cinco categorías del informe",
                ));
            }
        };
        let pagina_detalle = p.id("pagina_detalle").unwrap_or(1);
        let limite_detalle = p.id("limite_detalle").unwrap_or(25);
        let ahora = crate::db::formato::segundos(estado.reloj.ahora()) as i64;
        let filtros_periodo = crate::casos::informes::periodo::FiltrosDePeriodo {
            desde,
            hasta,
            clientes: p.ids("clientes").map(<[i64]>::to_vec).unwrap_or_default(),
            unidad: consulta.filtros.unidad,
            estado_viaje: consulta.filtros.estado.map(|e| e.como_texto().to_string()),
            categoria,
            vista,
        };
        let mut tx = crate::db::sesion::transaccion_de_lectura(&estado.pool, &usuario)
            .await
            .map_err(|error| AppError::de_la_base(&error))?;
        let calculado = crate::casos::informes::periodo::calcular_periodo(
            &mut tx,
            &usuario,
            &filtros_periodo,
            ahora,
        )
        .await
        .map_err(|error| AppError::de_la_base(&error))?;
        let clientes_filtros = crate::domain::viajes::FiltroDeCliente::para(&usuario, None);
        let faceta_clientes = crate::db::informes_periodo::facetas_de_clientes(
            &mut tx,
            ahora as f64,
            &consulta.filtros,
            &clientes_filtros,
        )
        .await
        .map_err(|error| AppError::de_la_base(&error))?;
        tx.commit()
            .await
            .map_err(|error| AppError::de_la_base(&error))?;

        let filtradas: Vec<_> = calculado
            .filas
            .iter()
            .filter(|fila| categoria.is_none_or(|c| fila.categoria == c))
            .cloned()
            .collect();
        let total_detalle = filtradas.len() as i64;
        let inicio = ((pagina_detalle - 1) * limite_detalle).max(0) as usize;
        let pagina_filas: Vec<_> = filtradas
            .into_iter()
            .skip(inicio)
            .take(limite_detalle.max(0) as usize)
            .collect();
        let informe = super::informes::informe_de_periodo(
            &calculado,
            &pagina_filas,
            pagina_detalle,
            limite_detalle,
            total_detalle,
        );
        (Some(informe), Some(faceta_clientes))
    } else {
        (None, None)
    };

    Ok(Json(ListadoDeViajes {
        viajes: lista
            .viajes
            .into_iter()
            .map(|viaje| Viaje::para(viaje, internos))
            .collect(),
        total: lista.total,
        pagina: consulta.paginacion.pagina,
        limite: consulta.paginacion.limite,
        orden: consulta.orden.como_texto(),
        resumen: lista.resumen.map(ResumenDeViajes::from),
        facetas: match (lista.facetas, facetas_con_clientes) {
            (Some(unidades), Some(clientes)) => Some(FacetasDeViajes {
                unidades: unidades.into_iter().map(FacetaDeUnidad::from).collect(),
                clientes: Some(clientes.into_iter().map(FacetaDeCliente::from).collect()),
            }),
            (Some(unidades), None) => Some(FacetasDeViajes {
                unidades: unidades.into_iter().map(FacetaDeUnidad::from).collect(),
                clientes: None,
            }),
            (None, Some(clientes)) => Some(FacetasDeViajes {
                unidades: Vec::new(),
                clientes: Some(clientes.into_iter().map(FacetaDeCliente::from).collect()),
            }),
            (None, None) => None,
        },
        informe,
    })
    .into_response())
}

/// El id de la ruta: solo dígitos, de 1 a `i64::MAX`. Si no, el viaje no
/// existe (R13).
pub(super) fn id_de_la_ruta(texto: &str) -> Option<i64> {
    if texto.is_empty() || !texto.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    texto.parse::<i64>().ok().filter(|id| *id >= 1)
}

fn pagina_de_eventos(cruda: Option<&str>) -> Result<Paginacion, AppError> {
    let parametros = parametros::leer(
        cruda,
        &[("pagina_eventos", PAGINA.1), ("limite_eventos", LIMITE.1)],
    )?;
    let base = Paginacion::default();
    Ok(Paginacion {
        pagina: parametros.id("pagina_eventos").unwrap_or(base.pagina),
        limite: parametros.id("limite_eventos").unwrap_or(base.limite),
    })
}

/// `GET /api/v2/viajes/{id}`: un viaje con todos sus tramos (R13).
#[utoipa::path(
    get,
    path = "/api/v2/viajes/{id}",
    tag = "viajes",
    params(
        ("id" = String, Path, description = "Id del viaje (entero de 1 a 9223372036854775807)"),
        ("pagina_eventos" = Option<i64>, Query, minimum = 1, maximum = 10000, description = "Página de la bitácora. Solo monitoreo. Por omisión 1."),
        ("limite_eventos" = Option<i64>, Query, minimum = 1, maximum = 500, description = "Eventos por página. Solo monitoreo. Por omisión 50."),
    ),
    responses(
        (status = 200, description = "El viaje", body = DetalleDeViaje),
        (status = 404, description = "`no_encontrado`: no existe, está en la papelera, no es \
            visible o es de un cliente que el usuario no puede ver", body = ErrorDeLaApi),
        ErroresDeLectura,
    ),
)]
pub async fn obtener(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
    ruta: Result<Path<String>, PathRejection>,
) -> Result<Json<DetalleDeViaje>, AppError> {
    let pagina = pagina_de_eventos(cruda.as_deref())?;
    let id = ruta
        .ok()
        .and_then(|Path(id)| id_de_la_ruta(&id))
        .ok_or(AppError::NoEncontrado)?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let detalle = obtener_viaje(&estado.pool, &usuario, id, estado.reloj.ahora(), pagina)
        .await
        .map_err(|error| AppError::de_la_base(&error))?
        .ok_or(AppError::NoEncontrado)?;
    Ok(Json(DetalleDeViaje::para(detalle, usuario.rol, pagina)))
}

#[cfg(test)]
mod pruebas {
    use super::{id_de_la_ruta, pagina_de_eventos};
    use crate::domain::paginacion::Paginacion;

    #[test]
    fn r9_paginacion_de_eventos_independiente_y_estricta() {
        assert_eq!(pagina_de_eventos(None), Ok(Paginacion::default()));
        assert_eq!(
            pagina_de_eventos(Some("pagina_eventos=2&limite_eventos=7")),
            Ok(Paginacion {
                pagina: 2,
                limite: 7
            })
        );
        for cruda in [
            "pagina_eventos=0",
            "pagina_eventos=10001",
            "limite_eventos=",
            "limite_eventos=501",
            "pagina_eventos=1&pagina_eventos=2",
            "pagina=1",
        ] {
            assert!(pagina_de_eventos(Some(cruda)).is_err(), "{cruda}");
        }
    }

    #[test]
    fn r13_un_id_de_la_ruta_invalido_no_nombra_un_viaje() {
        assert_eq!(id_de_la_ruta("5"), Some(5));
        assert_eq!(id_de_la_ruta("9223372036854775807"), Some(i64::MAX));
        for invalido in ["0", "-1", "+1", "1a", "", "9223372036854775808", "1.0"] {
            assert_eq!(id_de_la_ruta(invalido), None, "{invalido}");
        }
    }
}
