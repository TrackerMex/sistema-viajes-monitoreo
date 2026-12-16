//! `GET /api/v2/viajes` y `GET /api/v2/viajes/{id}` (specs/migracion-lectura-viajes,
//! R5–R13): DTO de respuesta y parámetros de URL.

use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, RawQuery, State};
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::casos::viajes::listar_viajes::{ListaDeViajes, listar_viajes};
use crate::casos::viajes::obtener_viaje::obtener_viaje;
use crate::casos::viajes::{TramoLeido, ViajeLeido};
use crate::clerk::verificador::SesionClerk;
use crate::db::viajes::{FacetaUnidad, FilaEvento, FilaIncidencia, Resumen};
use crate::domain::paginacion::Paginacion;
use crate::domain::viajes::{
    ConsultaDeViajes, EstadoViaje, FiltrosDeViajes, OrdenViajes, RUTA_FRECUENTE_MIN_USOS,
    ve_campos_internos,
};
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::{UsuarioEditor, usuario_de_la_sesion};
use crate::routes::envio::{Envio, EnvioDeAlta};
use crate::routes::escritura::EscrituraNativa;
use crate::routes::parametros::{self, CLIENTES, DESDE, Formato, HASTA, LIMITE, PAGINA, Parametro};
use crate::routes::respuestas::{ErrorDeLaApi, ErroresDeLectura, ErroresDelPortal};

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
            dia_captura: None,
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
}

/// `GET /api/v2/viajes/{id}` (R13).
#[derive(Debug, Serialize, ToSchema)]
pub struct DetalleDeViaje {
    /// Con `tramos` siempre: todos los que están fuera de la papelera.
    pub viaje: ViajeDetallado,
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
    ("q", Formato::Texto),
    ("monitorista", Formato::Texto),
    ("solo_activos", Formato::Bandera),
    ("con_incidencias", Formato::Bandera),
    ("con_retraso", Formato::Bandera),
    ("incluir_cancelados", Formato::Bandera),
    ("con_tramos", Formato::Bandera),
    ("incluir_resumen", Formato::Bandera),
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
    params(ParametrosDelListado),
    responses(
        (status = 200, description = "Una página de viajes", body = ListadoDeViajes),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListadoDeViajes>, AppError> {
    let p = parametros::leer(cruda.as_deref(), PARAMETROS_DEL_LISTADO)?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let internos = ve_campos_internos(usuario.rol);
    if p.texto("monitorista").is_some() && !internos {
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
    let lista: ListaDeViajes = listar_viajes(
        &estado.pool,
        &usuario,
        &consulta,
        p.ids("clientes"),
        estado.reloj.ahora(),
    )
    .await
    .map_err(|error| AppError::de_la_base(&error))?;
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
        facetas: lista.facetas.map(|unidades| FacetasDeViajes {
            unidades: unidades.into_iter().map(FacetaDeUnidad::from).collect(),
        }),
    }))
}

/// El id de la ruta: solo dígitos, de 1 a `i64::MAX`. Si no, el viaje no
/// existe (R13).
fn id_de_la_ruta(texto: &str) -> Option<i64> {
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
    let (version, eventos) = match detalle.monitoreo {
        Some(datos) => (
            Some(datos.version),
            Some(PaginaDeEventos {
                pagina: pagina.pagina,
                limite: pagina.limite,
                total: datos.total,
                eventos: datos.eventos.into_iter().map(EventoViaje::from).collect(),
            }),
        ),
        None => (None, None),
    };
    Ok(Json(DetalleDeViaje {
        viaje: ViajeDetallado {
            viaje: Viaje::para(detalle.viaje, ve_campos_internos(usuario.rol)),
            version,
            eventos,
        },
    }))
}

// ── Escrituras del portal del cliente (migracion-portal-cliente) ─────────

/// Un tramo que programa el cliente (R11). Los textos se recortan a los
/// lados; un opcional vacío equivale a nulo. Los horarios van en RFC 3339
/// con segundos y zona, y en orden estricto.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct TramoNuevo {
    #[schema(max_length = 100)]
    ruta: Option<String>,
    #[schema(min_length = 1, max_length = 255)]
    origen: String,
    #[schema(max_length = 255)]
    lugar_carga: Option<String>,
    #[schema(min_length = 1, max_length = 255)]
    destino: String,
    #[schema(max_length = 2000)]
    instrucciones: Option<String>,
    #[schema(format = DateTime)]
    salida_patio: String,
    #[schema(format = DateTime)]
    cita_carga: String,
    #[schema(format = DateTime)]
    salida_carga: String,
    #[schema(format = DateTime)]
    descarga_programada: String,
    /// Por omisión, falso.
    #[schema(nullable = false)]
    requiere_regreso_origen: Option<bool>,
    /// Solo si el tramo requiere regreso; posterior a su descarga.
    #[schema(format = DateTime)]
    regreso_origen_programado: Option<String>,
}

/// Cuerpo de `POST /api/v2/viajes` (R11).
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct ViajeNuevo {
    #[schema(minimum = 1)]
    cliente_id: i64,
    #[schema(min_length = 1, max_length = 100)]
    folio: String,
    #[schema(minimum = 1)]
    unidad_id: i64,
    /// Si no es el asignado a la unidad, se le asigna (R18).
    #[schema(minimum = 1)]
    operador_id: i64,
    #[schema(min_items = 1, max_items = 20)]
    tramos: Vec<TramoNuevo>,
}

/// Un tramo por corregir: su `id` y solo lo que cambia (R25). Nulo o vacío
/// quita un dato opcional.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct TramoCorregido {
    #[schema(minimum = 1)]
    id: i64,
    #[schema(max_length = 100)]
    ruta: Option<String>,
    #[schema(nullable = false, min_length = 1, max_length = 255)]
    origen: Option<String>,
    #[schema(max_length = 255)]
    lugar_carga: Option<String>,
    #[schema(nullable = false, min_length = 1, max_length = 255)]
    destino: Option<String>,
    #[schema(max_length = 2000)]
    instrucciones: Option<String>,
    #[schema(nullable = false, format = DateTime)]
    salida_patio: Option<String>,
    #[schema(nullable = false, format = DateTime)]
    cita_carga: Option<String>,
    #[schema(nullable = false, format = DateTime)]
    salida_carga: Option<String>,
    #[schema(nullable = false, format = DateTime)]
    descarga_programada: Option<String>,
    #[schema(nullable = false)]
    requiere_regreso_origen: Option<bool>,
    #[schema(format = DateTime)]
    regreso_origen_programado: Option<String>,
}

/// Cuerpo de `PATCH /api/v2/viajes/{id}` (R25): el folio, los tramos o los
/// dos.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct CorreccionDeViaje {
    #[schema(nullable = false, min_length = 1, max_length = 100)]
    folio: Option<String>,
    #[schema(nullable = false, min_items = 1, max_items = 20)]
    tramos: Option<Vec<TramoCorregido>>,
}

/// `POST /api/v2/viajes`: programar un viaje (R11–R22). Solo `cliente_editor`.
#[utoipa::path(
    post,
    path = "/api/v2/viajes",
    operation_id = "programar_viaje",
    tag = "viajes",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = ViajeNuevo,
    responses(
        (status = 201, description = "El viaje programado", body = DetalleDeViaje,
            headers(("Location" = String, description = "`/api/v2/viajes/<id>`"))),
        (status = 409, description = "`empalme`, `folio_repetido` o `conflicto` (la clave ya se \
            usó con otro envío)", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn programar(
    State(_estado): State<AppState>,
    UsuarioEditor(_usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    _envio: EnvioDeAlta,
) -> Result<Json<DetalleDeViaje>, AppError> {
    Err(AppError::Interno)
}

/// `POST /api/v2/viajes/{id}/tramos`: agregar un tramo al final (R23 y R24).
/// Solo `cliente_editor`.
#[utoipa::path(
    post,
    path = "/api/v2/viajes/{id}/tramos",
    operation_id = "agregar_tramo",
    tag = "viajes",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión del viaje entre comillas dobles"),
    ),
    request_body = TramoNuevo,
    responses(
        (status = 201, description = "El viaje con el tramo nuevo", body = DetalleDeViaje),
        (status = 409, description = "`conflicto`, `estado_no_permite`, `empalme` o \
            `folio_repetido`", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn agregar_tramo(
    State(_estado): State<AppState>,
    UsuarioEditor(_usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    _ruta: Result<Path<String>, PathRejection>,
    _envio: Envio,
) -> Result<Json<DetalleDeViaje>, AppError> {
    Err(AppError::Interno)
}

/// `PATCH /api/v2/viajes/{id}`: corregir la programación el día de captura
/// (R25–R27). Solo `cliente_editor`.
#[utoipa::path(
    patch,
    path = "/api/v2/viajes/{id}",
    operation_id = "corregir_programacion",
    tag = "viajes",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión del viaje entre comillas dobles"),
    ),
    request_body = CorreccionDeViaje,
    responses(
        (status = 200, description = "El viaje corregido; sin cambios, como estaba",
            body = DetalleDeViaje),
        (status = 409, description = "`conflicto`, `estado_no_permite`, `sin_despacho`, \
            `fuera_de_ventana`, `empalme` o `folio_repetido`", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn corregir(
    State(_estado): State<AppState>,
    UsuarioEditor(_usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    _ruta: Result<Path<String>, PathRejection>,
    _envio: Envio,
) -> Result<Json<DetalleDeViaje>, AppError> {
    Err(AppError::Interno)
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
