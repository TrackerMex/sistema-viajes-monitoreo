//! Papelera de viajes y tramos. Monitoreo con segundo factor.
use super::{
    AppState,
    auth::UsuarioMonitoreo,
    envio::Envio,
    escritura::EscrituraNativa,
    parametros,
    respuestas::{ErrorDeLaApi, ErroresDeLectura, sin_cache, solo_get},
};
use crate::casos::papelera::{self, Destino, ResultadoPapelera};
use crate::db::papelera::Fila;
use crate::error::AppError;
use axum::{
    Json, Router,
    extract::{Path, RawQuery, State, rejection::PathRejection},
    middleware,
    routing::{get, post},
};
use serde::Serialize;
use utoipa::ToSchema;

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/papelera",
            get(listar).layer(middleware::from_fn(solo_get)),
        )
        .route("/api/v2/viajes/{id}/papelera", post(eliminar_viaje))
        .route(
            "/api/v2/viajes/{id}/tramos/{tramo_id}/papelera",
            post(eliminar_tramo),
        )
        .route(
            "/api/v2/papelera/{operacion}/restauraciones",
            post(restaurar),
        )
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

#[derive(Serialize, ToSchema)]
pub struct ElementoPapelera {
    pub operacion: String,
    pub version: String,
    pub viaje_id: i64,
    #[schema(value_type = String, pattern="^(viaje|tramo)$")]
    pub entidad: String,
    pub id: i64,
    pub folio: String,
    pub cliente: String,
    pub economico: String,
    pub estado: String,
    pub tramo_numero: Option<i64>,
    pub total_tramos: i64,
    pub eliminado_por: Option<String>,
    #[schema(format=DateTime)]
    pub eliminado_at: String,
    pub eliminado_motivo: Option<String>,
    pub tramos: Vec<i64>,
    pub despachos: Vec<i64>,
    pub puede_restaurar: bool,
    pub bloqueo: Option<String>,
}
impl From<Fila> for ElementoPapelera {
    fn from(f: Fila) -> Self {
        Self {
            operacion: f.operacion,
            version: f.version,
            viaje_id: f.viaje_id,
            entidad: f.entidad,
            id: f.id,
            folio: f.folio,
            cliente: f.cliente,
            economico: f.economico,
            estado: f.estado,
            tramo_numero: f.tramo_numero,
            total_tramos: f.total_tramos,
            eliminado_por: f.eliminado_por,
            eliminado_at: f.eliminado_at,
            eliminado_motivo: f.eliminado_motivo,
            tramos: f.tramos,
            despachos: f.despachos,
            puede_restaurar: f.bloqueo.is_none(),
            bloqueo: f.bloqueo,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct PaginaPapelera {
    pub pagina: i64,
    pub limite: i64,
    pub total: i64,
    pub elementos: Vec<ElementoPapelera>,
}

#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MotivoPapelera {
    #[schema(min_length = 1, max_length = 255)]
    pub motivo: String,
}
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Restauracion {
    /// Operación devuelta por la lista y confirmada en su totalidad.
    pub operacion: String,
}

/// Viajes y tramos de la papelera, incluidos los importados. Solo monitoreo.
#[utoipa::path(get,path="/api/v2/papelera",operation_id="listar_papelera",tag="monitoreo",
    params(("pagina"=Option<i64>,Query,minimum=1,maximum=10000),("limite"=Option<i64>,Query,minimum=1,maximum=500)),
    responses((status=200,description="Conjuntos en orden de eliminación descendente",body=PaginaPapelera),ErroresDeLectura))]
pub async fn listar(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    RawQuery(q): RawQuery,
) -> Result<Json<PaginaPapelera>, AppError> {
    let p = parametros::leer(q.as_deref(), &[parametros::PAGINA, parametros::LIMITE])?.paginacion();
    let (total, filas) = papelera::listar(&estado.pool, &usuario, p).await?;
    Ok(Json(PaginaPapelera {
        pagina: p.pagina,
        limite: p.limite,
        total,
        elementos: filas.into_iter().map(Into::into).collect(),
    }))
}

type Respuesta = Result<Json<ResultadoPapelera>, AppError>;
async fn ejecutar(
    estado: AppState,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    destino: Destino,
    e: Envio,
) -> Respuesta {
    Ok(Json(
        papelera::ejecutar(
            &estado.pool,
            &usuario,
            destino,
            &e.version,
            e.clave,
            e.cuerpo,
        )
        .await?,
    ))
}

/// Enviar a papelera el viaje y sus tramos visibles. Solo monitoreo en fase de escritura.
/// Cuerpo JSON de hasta 64 KiB. Conservar ambas cabeceras al reintentar.
#[utoipa::path(post,path="/api/v2/viajes/{id}/papelera",tag="monitoreo",
    params(("id"=i64,Path,minimum=1),("Idempotency-Key"=String,Header,description="UUID único por envío"),
           ("If-Match"=String,Header,description="Versión del viaje entre comillas dobles")),
    request_body(content=MotivoPapelera,example=json!({"motivo":"Viaje duplicado"})),
    responses((status=200,description="Cambio confirmado",body=ResultadoPapelera),
        ErroresDeLectura,
        (status=404,description="Destino no disponible",body=ErrorDeLaApi),
        (status=409,description="Conflicto de versión, vínculo o programación",body=ErrorDeLaApi),
        (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
        (status=415,description="Se requiere JSON",body=ErrorDeLaApi)))]
pub async fn eliminar_viaje(
    State(estado): State<AppState>,
    usuario: UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Result<Path<i64>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    let Path(id) = ruta.map_err(|_| AppError::NoEncontrado)?;
    ejecutar(
        estado,
        usuario,
        Destino::Eliminar {
            viaje: id,
            tramo: None,
        },
        envio,
    )
    .await
}

/// Enviar a papelera el tramo y su despacho vinculado. Solo monitoreo en fase de escritura.
/// Cuerpo JSON de hasta 64 KiB. Conservar ambas cabeceras al reintentar.
#[utoipa::path(post,path="/api/v2/viajes/{id}/tramos/{tramo_id}/papelera",tag="monitoreo",
    params(("id"=i64,Path,minimum=1),("tramo_id"=i64,Path,minimum=1),("Idempotency-Key"=String,Header,description="UUID único por envío"),
           ("If-Match"=String,Header,description="Versión del viaje entre comillas dobles")),
    request_body(content=MotivoPapelera,example=json!({"motivo":"Tramo duplicado"})),
    responses((status=200,description="Cambio confirmado",body=ResultadoPapelera),
        ErroresDeLectura,
        (status=404,description="Destino no disponible",body=ErrorDeLaApi),
        (status=409,description="Conflicto de versión, vínculo o programación",body=ErrorDeLaApi),
        (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
        (status=415,description="Se requiere JSON",body=ErrorDeLaApi)))]
pub async fn eliminar_tramo(
    State(estado): State<AppState>,
    usuario: UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Result<Path<(i64, i64)>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    let Path(id) = ruta.map_err(|_| AppError::NoEncontrado)?;
    ejecutar(
        estado,
        usuario,
        Destino::Eliminar {
            viaje: id.0,
            tramo: Some(id.1),
        },
        envio,
    )
    .await
}

/// Restaurar todas las filas de una eliminación comprobada. Solo monitoreo en fase de escritura.
/// Cuerpo JSON de hasta 64 KiB. Conservar ambas cabeceras al reintentar.
#[utoipa::path(post,path="/api/v2/papelera/{operacion}/restauraciones",tag="monitoreo",
    params(("operacion"=String,Path),("Idempotency-Key"=String,Header,description="UUID único por envío"),
           ("If-Match"=String,Header,description="Versión del conjunto entre comillas dobles")),
    request_body(content=Restauracion,example=json!({"operacion":"9514a6d9-9813-45fa-88c9-bbb7cc603845"})),
    responses((status=200,description="Cambio confirmado",body=ResultadoPapelera),
        ErroresDeLectura,
        (status=404,description="Destino no disponible",body=ErrorDeLaApi),
        (status=409,description="Conflicto de versión, vínculo o programación",body=ErrorDeLaApi),
        (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
        (status=415,description="Se requiere JSON",body=ErrorDeLaApi)))]
pub async fn restaurar(
    State(estado): State<AppState>,
    usuario: UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Result<Path<String>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    let Path(id) = ruta.map_err(|_| AppError::NoEncontrado)?;
    ejecutar(estado, usuario, Destino::Restaurar(id), envio).await
}
