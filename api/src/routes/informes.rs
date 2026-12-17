//! `/api/v2/informes` (specs/migracion-importar-informes, R17–R28): las copias
//! guardadas de informes y sus archivos. Monitoreo guarda, reemplaza y retira;
//! los roles de cliente solo leen su proyección.

use axum::{
    Json, Router,
    extract::{Path, RawQuery, State, rejection::PathRejection},
    http::StatusCode,
    middleware,
    response::Response,
    routing::get,
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, IntoResponses, ToSchema};

use super::{
    AppState,
    auth::UsuarioMonitoreo,
    escritura::EscrituraNativa,
    respuestas::{ErrorDeLaApi, ErroresDeLectura, sin_cache, solo},
};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/informes",
            solo("GET, POST", get(listar).post(guardar)),
        )
        .route(
            "/api/v2/informes/{id}",
            solo(
                "GET, PUT, DELETE",
                get(obtener).put(reemplazar).delete(retirar),
            ),
        )
        .route("/api/v2/informes/{id}/pdf", solo("GET", get(pdf)))
        .route("/api/v2/informes/{id}/csv", solo("GET", get(csv)))
        .layer(middleware::map_response(sin_cache))
}

// ── Formas ──────────────────────────────────────────────────────────────

/// `total_tramos` es la suma de los cinco conteos que le siguen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct IndicadoresDeInforme {
    pub total_tramos: i64,
    pub a_tiempo: i64,
    pub con_retraso: i64,
    pub en_ruta: i64,
    pub programados: i64,
    pub cancelados: i64,
    pub total_incidencias: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct IncidenciasPorTipo {
    pub tipo: String,
    pub cantidad: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ValidacionGpsDeInforme {
    /// «Validado», «Validación parcial», «No aplica» o «Pendiente de
    /// validación».
    pub estado: String,
    #[schema(format = DateTime)]
    pub fecha: Option<String>,
    pub antiguedad_minutos: Option<i64>,
}

/// Un tramo del informe. Nunca trae contactos, monitorista, notas,
/// instrucciones ni descripción de incidencias.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct FilaDeInforme {
    pub viaje_id: i64,
    pub folio: String,
    pub economico: String,
    pub cliente: Option<String>,
    pub tramo_numero: Option<i64>,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub destino: Option<String>,
    pub estado: Option<String>,
    /// `a_tiempo`, `con_retraso`, `en_ruta`, `programados` o `cancelados`.
    pub categoria: Option<String>,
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
    pub requiere_regreso_origen: Option<bool>,
    #[schema(format = DateTime)]
    pub regreso_origen_programado: Option<String>,
    #[schema(format = DateTime)]
    pub regreso_origen_real: Option<String>,
    pub validacion_gps: Option<ValidacionGpsDeInforme>,
    pub incidencias: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DetalleDeInforme {
    pub pagina: i64,
    pub limite: i64,
    pub total: i64,
    pub filas: Vec<FilaDeInforme>,
}

/// `informe` de `GET /api/v2/viajes?vista_informe=kpis|ejecutivo` (R17–R20).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct InformeDePeriodo {
    #[schema(format = DateTime)]
    pub hora_calculo: String,
    /// Versión opaca del resultado completo, para guardar o descargar.
    pub version_consulta: String,
    pub indicadores: IndicadoresDeInforme,
    pub tipos_incidencia: Vec<IncidenciasPorTipo>,
    pub detalle: DetalleDeInforme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrigenDeInforme {
    /// Guardado en esta aplicación.
    Nativo,
    /// Importado del sistema anterior; solo lo ve `admin`.
    Heredado,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ResumenDeInforme {
    pub id: i64,
    /// Para los roles de cliente, siempre «Informe ejecutivo».
    pub titulo: String,
    pub cliente_id: Option<i64>,
    pub cliente: Option<String>,
    #[schema(format = Date)]
    pub desde: String,
    #[schema(format = Date)]
    pub hasta: String,
    #[schema(format = DateTime)]
    pub creado_en: String,
    /// Solo para monitoreo.
    pub autor_nombre: Option<String>,
    /// Solo para monitoreo.
    pub origen: Option<OrigenDeInforme>,
    pub detalle_disponible: bool,
    /// Versión opaca para `If-Match`.
    pub version: String,
    pub totales: IndicadoresDeInforme,
    pub puede_reemplazar: bool,
    pub puede_retirar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct InformeGuardado {
    #[serde(flatten)]
    pub resumen: ResumenDeInforme,
    /// Nula en un informe heredado.
    #[schema(format = DateTime)]
    pub calculado_en: Option<String>,
    pub unidad: Option<String>,
    pub estado: Option<String>,
    pub tipos_incidencia: Vec<IncidenciasPorTipo>,
    /// Nulo si `detalle_disponible` es falso.
    pub detalle: Option<DetalleDeInforme>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListaDeInformes {
    /// Del más reciente al más antiguo.
    pub informes: Vec<ResumenDeInforme>,
    pub total: i64,
    pub pagina: i64,
    pub limite: i64,
    pub solo_lectura: bool,
}

/// La copia la calcula el servidor: el cuerpo solo dice qué consulta se vio.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct InformeNuevo {
    #[schema(min_length = 1, max_length = 255)]
    titulo: String,
    #[schema(minimum = 1)]
    cliente_id: i64,
    #[schema(format = Date)]
    desde: String,
    #[schema(format = Date)]
    hasta: String,
    #[schema(minimum = 1)]
    unidad: Option<i64>,
    /// Estado del viaje.
    estado: Option<String>,
    /// `version_consulta` del informe ejecutivo en pantalla.
    version_consulta: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct InformeRetirado {
    pub id: i64,
    #[schema(format = DateTime)]
    pub retirado_en: String,
}

/// Los bytes de un PDF.
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
#[allow(dead_code)]
pub struct ArchivoPdf(Vec<u8>);

/// Los errores de las escrituras de informes.
#[derive(IntoResponses)]
#[allow(dead_code)]
pub enum ErroresDeInforme {
    /// `datos_invalidos`: cabecera o campo que no cumple su regla, o una
    /// consulta sin tramos.
    #[response(status = 400)]
    DatosInvalidos(ErrorDeLaApi),
    /// `sin_sesion`.
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// `sin_permiso`, `sin_acceso` o `doble_factor_requerido`.
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// `no_encontrado`: el informe o el cliente no existe, está retirado o no
    /// lo puede ver quien lo pide.
    #[response(status = 404)]
    NoEncontrado(ErrorDeLaApi),
    /// `conflicto`: el resultado o la copia cambió, ya hay una copia con ese
    /// cliente, periodo y filtros, o la clave ya se usó con otros datos.
    #[response(status = 409)]
    Conflicto(ErrorDeLaApi),
    /// `limite_excedido`: más de 10 000 tramos o 16 MiB.
    /// `cuerpo_demasiado_grande`: más de 64 KiB de JSON.
    #[response(status = 413)]
    LimiteExcedido(ErrorDeLaApi),
    /// `tipo_no_admitido`: el cuerpo no es `application/json`.
    #[response(status = 415)]
    TipoNoAdmitido(ErrorDeLaApi),
    /// `error_interno`.
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// `solo_lectura`, `base_no_disponible` o `autenticacion_no_disponible`.
    #[response(status = 503)]
    NoDisponible(ErrorDeLaApi),
}

/// Los errores propios de una descarga, además de los de lectura.
#[derive(IntoResponses)]
#[allow(dead_code)]
pub enum ErroresDeDescarga {
    /// `no_encontrado`.
    #[response(status = 404)]
    NoEncontrado(ErrorDeLaApi),
    /// `limite_excedido`: más de 10 000 filas, 500 páginas o 25 MB.
    #[response(status = 413)]
    LimiteExcedido(ErrorDeLaApi),
    /// `archivo_invalido`: no hay detalle o un texto no se puede representar.
    #[response(status = 422)]
    ArchivoInvalido(ErrorDeLaApi),
    /// `limite`: hay otro archivo en proceso. Lleva `Retry-After`.
    #[response(status = 429)]
    Limite(ErrorDeLaApi),
}

/// Parámetros de `GET /api/v2/informes`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeInformes {
    /// Ids separados por comas.
    clientes: Option<String>,
    /// Primer día del periodo; incluye las copias que lo cruzan.
    #[param(format = Date)]
    desde: Option<String>,
    #[param(format = Date)]
    hasta: Option<String>,
    #[param(minimum = 1)]
    unidad: Option<i64>,
    /// Título, fecha o económico; para monitoreo, también el autor.
    #[param(max_length = 100)]
    q: Option<String>,
    con_incidencias: Option<bool>,
    #[param(minimum = 1, maximum = 10000, default = 1)]
    pagina: Option<i64>,
    #[param(minimum = 1, maximum = 500, default = 50)]
    limite: Option<i64>,
}

/// Parámetros de `GET /api/v2/informes/{id}`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDelInforme {
    #[param(minimum = 1, maximum = 10000, default = 1)]
    pagina_detalle: Option<i64>,
    #[param(minimum = 1, maximum = 500, default = 50)]
    limite_detalle: Option<i64>,
}

// ── Rutas ───────────────────────────────────────────────────────────────

type Id = Result<Path<i64>, PathRejection>;

/// Los informes guardados que puede ver el usuario (R21, R23).
#[utoipa::path(get, path = "/api/v2/informes", operation_id = "listar_informes", tag = "informes",
    params(ParametrosDeInformes),
    responses((status = 200, description = "Una página de informes", body = ListaDeInformes),
        ErroresDeLectura))]
pub async fn listar(
    State(_): State<AppState>,
    _: Usuario,
    RawQuery(_): RawQuery,
) -> Result<Json<ListaDeInformes>, AppError> {
    Err(AppError::Interno)
}

/// Guarda el informe ejecutivo de una consulta (R22). Solo monitoreo.
#[utoipa::path(post, path = "/api/v2/informes", operation_id = "guardar_informe", tag = "informes",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = InformeNuevo,
    responses((status = 201, description = "La copia guardada", body = ResumenDeInforme),
        ErroresDeInforme))]
pub async fn guardar(
    State(_): State<AppState>,
    UsuarioMonitoreo(_): UsuarioMonitoreo,
    _fase: EscrituraNativa,
) -> Result<(StatusCode, Json<ResumenDeInforme>), AppError> {
    Err(AppError::Interno)
}

/// Un informe guardado con una página de su detalle (R23, R24).
#[utoipa::path(get, path = "/api/v2/informes/{id}", operation_id = "obtener_informe",
    tag = "informes",
    params(("id" = i64, Path, minimum = 1), ParametrosDelInforme),
    responses((status = 200, description = "El informe", body = InformeGuardado),
        (status = 404, description = "No existe, está retirado o no lo puede ver",
            body = ErrorDeLaApi),
        ErroresDeLectura))]
pub async fn obtener(
    State(_): State<AppState>,
    _: Usuario,
    _ruta: Id,
    RawQuery(_): RawQuery,
) -> Result<Json<InformeGuardado>, AppError> {
    Err(AppError::Interno)
}

/// Vuelve a calcular una copia propia (R22). Cliente, periodo y filtros tienen
/// que ser los suyos. Solo su autor.
#[utoipa::path(put, path = "/api/v2/informes/{id}", operation_id = "reemplazar_informe",
    tag = "informes",
    params(("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión entrecomillada de la copia")),
    request_body = InformeNuevo,
    responses((status = 200, description = "La copia reemplazada", body = ResumenDeInforme),
        ErroresDeInforme))]
pub async fn reemplazar(
    State(_): State<AppState>,
    UsuarioMonitoreo(_): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    _ruta: Id,
) -> Result<Json<ResumenDeInforme>, AppError> {
    Err(AppError::Interno)
}

/// Retira un informe de la lista, sin borrarlo (R25). Su autor o `admin`. No
/// lleva cuerpo.
#[utoipa::path(delete, path = "/api/v2/informes/{id}", operation_id = "retirar_informe",
    tag = "informes",
    params(("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión entrecomillada de la copia")),
    responses((status = 200, description = "Quedó retirado", body = InformeRetirado),
        ErroresDeInforme))]
pub async fn retirar(
    State(_): State<AppState>,
    UsuarioMonitoreo(_): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    _ruta: Id,
) -> Result<Json<InformeRetirado>, AppError> {
    Err(AppError::Interno)
}

/// El informe guardado en PDF (R26).
#[utoipa::path(get, path = "/api/v2/informes/{id}/pdf", operation_id = "descargar_informe_pdf",
    tag = "informes", params(("id" = i64, Path, minimum = 1)),
    responses((status = 200, description = "PDF", content_type = "application/pdf",
            body = ArchivoPdf),
        ErroresDeDescarga, ErroresDeLectura))]
pub async fn pdf(
    State(_): State<AppState>,
    _: Usuario,
    _ruta: Id,
    RawQuery(_): RawQuery,
) -> Result<Response, AppError> {
    Err(AppError::Interno)
}

/// El detalle del informe guardado en CSV (R28).
#[utoipa::path(get, path = "/api/v2/informes/{id}/csv", operation_id = "descargar_informe_csv",
    tag = "informes", params(("id" = i64, Path, minimum = 1)),
    responses((status = 200, description = "CSV UTF-8", content_type = "text/csv", body = String),
        ErroresDeDescarga, ErroresDeLectura))]
pub async fn csv(
    State(_): State<AppState>,
    _: Usuario,
    _ruta: Id,
    RawQuery(_): RawQuery,
) -> Result<Response, AppError> {
    Err(AppError::Interno)
}
