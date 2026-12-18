//! Acciones propuestas del motor (motor-reglas, R9, R12–R15): listar,
//! editar, aprobar y descartar, siempre con la fase consultada antes del
//! cuerpo (R25) y el evento SSE tras el commit (R17).
use super::{
    AppState,
    auth::UsuarioMonitoreo,
    envio::{clave, version},
    escritura::EscrituraNativa,
    notificaciones::cuerpo,
    parametros::{Formato, Parametro, TEXTO},
    respuestas::{ErrorDeLaApi, sin_cache},
};
use crate::{
    casos::reglas::{
        FiltrosDeAcciones, aprobar_accion, descartar_accion, editar_accion, emitir, listar_acciones,
    },
    db::alertas::AccionFila,
    error::AppError,
};
use axum::{
    Json, Router,
    extract::{Path, RawQuery, Request, State},
    http::HeaderMap,
    middleware,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoResponses, ToSchema};

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route("/api/v2/acciones", get(listar))
        .route("/api/v2/acciones/{id}", axum::routing::patch(editar))
        .route("/api/v2/acciones/{id}/aprobar", post(aprobar))
        .route("/api/v2/acciones/{id}/descartar", post(descartar))
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

#[derive(Serialize, ToSchema)]
pub struct Accion {
    pub id: i64,
    pub alerta_id: i64,
    pub regla: String,
    #[schema(required)]
    pub viaje_id: Option<i64>,
    #[schema(required)]
    pub folio: Option<String>,
    #[schema(required)]
    pub tramo_numero: Option<i64>,
    // (viajes.tramo_numero es bigint; la bitácora guarda i32 aparte)
    pub tipo: String,
    pub parametros: serde_json::Value,
    pub estado: String,
    #[schema(required)]
    pub decidido_por: Option<i64>,
    #[schema(required, format = DateTime)]
    pub decidido_en: Option<String>,
    #[schema(required)]
    pub motivo_descarte: Option<String>,
    pub version: i64,
    #[schema(format = DateTime)]
    pub creada_en: String,
}

impl From<AccionFila> for Accion {
    fn from(fila: AccionFila) -> Self {
        Self {
            id: fila.id,
            alerta_id: fila.alerta_id,
            regla: fila.regla,
            viaje_id: fila.viaje_id,
            folio: fila.folio,
            tramo_numero: fila.tramo_numero,
            tipo: fila.tipo,
            parametros: fila.parametros,
            estado: fila.estado,
            decidido_por: fila.decidido_por,
            decidido_en: fila.decidido_en,
            motivo_descarte: fila.motivo_descarte,
            version: fila.version,
            creada_en: fila.creada_en,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ListaAcciones {
    pub acciones: Vec<Accion>,
    pub total: i64,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EditarAccion {
    pub parametros: serde_json::Value,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DescartarAccion {
    #[schema(max_length = 500)]
    pub motivo: Option<String>,
}

const LIMITE: Parametro = (
    "limite",
    Formato::Entero {
        minimo: 1,
        maximo: 500,
        regla: "debe ser un número del 1 al 500",
    },
);
const PAGINA: Parametro = (
    "pagina",
    Formato::Entero {
        minimo: 1,
        maximo: 10_000,
        regla: "debe ser un número del 1 al 10000",
    },
);

fn cuerpo_json<T: serde::de::DeserializeOwned>(datos: &[u8]) -> Result<T, AppError> {
    let invalido = || AppError::datos("cuerpo", "se requiere un objeto JSON válido");
    if !datos.trim_ascii_start().starts_with(b"{") {
        return Err(invalido());
    }
    serde_json::from_slice(datos).map_err(|_| invalido())
}

fn version_de(h: &HeaderMap) -> Result<i64, AppError> {
    version(h)?
        .parse()
        .map_err(|_| AppError::datos("If-Match", "se requiere una versión válida"))
}

async fn avisar(estado: &AppState, accion: &AccionFila) {
    emitir(
        &estado.pool,
        "accion",
        Some(accion.alerta_id),
        Some(accion.id),
        accion.viaje_id,
        None,
    )
    .await;
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasListaAcciones {
    /// Las acciones paginadas.
    #[response(status = 200)]
    Listado(ListaAcciones),
    /// datos_invalidos
    #[response(status = 400)]
    Invalido(ErrorDeLaApi),
    /// sin_sesion
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// sin_permiso, sin_acceso o doble_factor_requerido
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// error_interno
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasAccion {
    /// La acción ya editada, aprobada o descartada.
    #[response(status = 200)]
    Accion(Accion),
    /// datos_invalidos
    #[response(status = 400)]
    Invalido(ErrorDeLaApi),
    /// sin_sesion
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// sin_permiso, sin_acceso o doble_factor_requerido
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// no_encontrado
    #[response(status = 404)]
    NoEncontrado(ErrorDeLaApi),
    /// conflicto (versión desactualizada o acción no pendiente)
    #[response(status = 409)]
    Conflicto(ErrorDeLaApi),
    /// error_interno
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// solo_lectura durante la convivencia
    #[response(status = 503)]
    SoloLectura(ErrorDeLaApi),
}

#[utoipa::path(
    get, path = "/api/v2/acciones", operation_id = "listar_acciones", tag = "acciones",
    params(
        ("estado" = Option<String>, Query, description = "pendiente (primero en el orden), aprobada o descartada"),
        ("regla" = Option<String>, Query, description = "Clave de la regla"),
        ("viaje" = Option<i64>, Query, description = "Id del viaje"),
        ("limite" = Option<i64>, Query),
        ("pagina" = Option<i64>, Query),
    ),
    responses(RespuestasListaAcciones)
)]
pub async fn listar(
    monitoreo: UsuarioMonitoreo,
    State(estado): State<AppState>,
    RawQuery(consulta): RawQuery,
) -> Result<Json<ListaAcciones>, AppError> {
    let p = super::parametros::leer(
        consulta.as_deref(),
        &[
            (
                "estado",
                Formato::UnoDe {
                    opciones: &["pendiente", "aprobada", "descartada"],
                    regla: "debe ser pendiente, aprobada o descartada",
                },
            ),
            ("regla", TEXTO),
            ("viaje", Formato::Id),
            LIMITE,
            PAGINA,
        ],
    )?;
    let paginacion = p.paginacion();
    let filtros = FiltrosDeAcciones {
        estado: p.texto("estado").map(str::to_owned),
        regla: p.texto("regla").map(str::to_owned),
        viaje: p.id("viaje"),
        limite: paginacion.limite,
        pagina: paginacion.pagina,
    };
    let (filas, total) = listar_acciones(&estado.pool, &monitoreo.0, &filtros).await?;
    Ok(Json(ListaAcciones {
        acciones: filas.into_iter().map(Accion::from).collect(),
        total,
    }))
}

#[utoipa::path(
    patch, path = "/api/v2/acciones/{id}", operation_id = "editar_accion", tag = "acciones",
    params(
        ("id" = i64, Path, description = "Id de la acción"),
        ("If-Match" = String, Header, description = "Versión de la acción, entre comillas"),
    ),
    request_body = EditarAccion,
    responses(RespuestasAccion)
)]
pub async fn editar(
    monitoreo: UsuarioMonitoreo,
    // Fase antes que el cuerpo (R25): apagada responde 503 sin validar nada.
    _escritura: EscrituraNativa,
    State(estado): State<AppState>,
    Path(id): Path<i64>,
    req: Request,
) -> Result<Json<Accion>, AppError> {
    let cabeceras = req.headers().clone();
    let version = version_de(&cabeceras)?;
    let datos = cuerpo(req).await?;
    let entrada: EditarAccion = cuerpo_json(&datos)?;
    let fila = editar_accion(&estado.pool, &monitoreo.0, id, version, &entrada.parametros).await?;
    avisar(&estado, &fila).await;
    Ok(Json(fila.into()))
}

#[utoipa::path(
    post, path = "/api/v2/acciones/{id}/aprobar", operation_id = "aprobar_accion", tag = "acciones",
    params(
        ("id" = i64, Path, description = "Id de la acción"),
        ("Idempotency-Key" = String, Header, description = "UUID de la aprobación"),
    ),
    responses(RespuestasAccion)
)]
pub async fn aprobar(
    monitoreo: UsuarioMonitoreo,
    _escritura: EscrituraNativa,
    State(estado): State<AppState>,
    Path(id): Path<i64>,
    cabeceras: HeaderMap,
) -> Result<Json<Accion>, AppError> {
    let clave = clave(&cabeceras)?;
    let fila = aprobar_accion(&estado.pool, &monitoreo.0, id, &clave, estado.reloj.ahora()).await?;
    avisar(&estado, &fila).await;
    Ok(Json(fila.into()))
}

#[utoipa::path(
    post, path = "/api/v2/acciones/{id}/descartar", operation_id = "descartar_accion", tag = "acciones",
    params(
        ("id" = i64, Path, description = "Id de la acción"),
        ("If-Match" = String, Header, description = "Versión de la acción, entre comillas"),
    ),
    request_body = DescartarAccion,
    responses(RespuestasAccion)
)]
pub async fn descartar(
    monitoreo: UsuarioMonitoreo,
    _escritura: EscrituraNativa,
    State(estado): State<AppState>,
    Path(id): Path<i64>,
    req: Request,
) -> Result<Json<Accion>, AppError> {
    let cabeceras = req.headers().clone();
    let version = version_de(&cabeceras)?;
    let datos = cuerpo(req).await?;
    let motivo: Option<String> = if datos.is_empty() {
        None
    } else {
        Some(cuerpo_json::<DescartarAccion>(&datos)?.motivo)
    }
    .flatten();
    let fila = descartar_accion(&estado.pool, &monitoreo.0, id, version, motivo.as_deref()).await?;
    avisar(&estado, &fila).await;
    Ok(Json(fila.into()))
}
