//! Contrato y extractores para la captura de monitoreo.
use super::{
    AppState,
    auth::UsuarioMonitoreo,
    envio::Envio,
    escritura::EscrituraNativa,
    respuestas::{ErrorDeLaApi, ErroresDeLectura, sin_cache},
};
use crate::{
    casos::guardar_viaje::{self, Cambio, Resultado},
    domain::roles::Usuario,
    error::AppError,
};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
    middleware,
    routing::{patch, post, put},
};
use serde::Serialize;
use utoipa::ToSchema;

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/viajes/{id}/tramos/{tramo_id}/seguimiento",
            patch(seguimiento),
        )
        .route("/api/v2/viajes/{id}/tramos/{tramo_id}/gps", put(gps))
        .route(
            "/api/v2/viajes/{id}/tramos/{tramo_id}/estado",
            put(estado_tramo),
        )
        .route("/api/v2/viajes/{id}/estado", put(estado_viaje))
        .route("/api/v2/viajes/{id}/notas", post(notas))
        .route("/api/v2/viajes/{id}/reaperturas", post(reaperturas))
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CapturaReal {
    pub salida_patio_real: Option<String>,
    pub cita_carga_real: Option<String>,
    pub salida_carga_real: Option<String>,
    pub descarga_real: Option<String>,
    pub vacio_real: Option<String>,
    pub regreso_origen_real: Option<String>,
    pub operador_monitoreo: Option<String>,
}
#[derive(Serialize, ToSchema)]
#[allow(dead_code)]
#[serde(rename_all = "lowercase")]
pub enum Comprobacion {
    Ok,
    Pending,
    Na,
}
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ConceptosGps {
    pub desactivar_puerta: Comprobacion,
    pub paro_motor: Comprobacion,
    pub boton_panico: Comprobacion,
    pub motor_puerta: Comprobacion,
    pub camara: Comprobacion,
    pub ubicacion_correcta: Comprobacion,
}
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ValidacionGps {
    pub gps_estado: ConceptosGps,
}
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NotaNueva {
    #[schema(min_length = 1, max_length = 4000)]
    pub texto: String,
}
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Reapertura {
    #[schema(min_length = 10, max_length = 500)]
    pub motivo: String,
    pub tramos: Vec<i64>,
}
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EstadoDelTramo {
    pub estado: super::viajes::EstadoDeTramo,
}
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EstadoDelViaje {
    pub estado: super::viajes::EstadoDeViaje,
}

type Respuesta = Result<(StatusCode, Json<Resultado>), AppError>;
pub(super) async fn ejecutar(
    estado: AppState,
    usuario: Usuario,
    viaje: i64,
    tramo: Option<i64>,
    accion: &'static str,
    metodo: &'static str,
    envio: Envio,
) -> Respuesta {
    if viaje < 1 || tramo.is_some_and(|id| id < 1) {
        return Err(AppError::NoEncontrado);
    }
    let solicitud = Cambio {
        viaje,
        tramo,
        accion,
        metodo,
        version: envio.version,
        clave: envio.clave,
        cuerpo: envio.cuerpo,
    };
    let (codigo, datos) = guardar_viaje::ejecutar(&estado.pool, &usuario, solicitud).await?;
    let status = StatusCode::from_u16(codigo as u16).map_err(|_| AppError::Interno)?;
    Ok((status, Json(datos)))
}

/// Guardar seguimiento. Solo monitoreo con segundo factor y escritura nativa.
/// JSON de hasta 64 KiB. Reintentar la misma operación con ambas cabeceras originales.
#[utoipa::path(patch, path="/api/v2/viajes/{id}/tramos/{tramo_id}/seguimiento", tag="monitoreo",
    params(("id"=i64,Path,minimum=1),("tramo_id"=i64,Path,minimum=1),
        ("Idempotency-Key"=String,Header,description="UUID único por operación"),
        ("If-Match"=String,Header,description="Versión del viaje entre comillas dobles")),
    request_body(content=CapturaReal,example=json!({"operador_monitoreo":"GEO-01"})),
    responses((status=200,description="Resultado confirmado",body=Resultado),
       ErroresDeLectura,
       (status=404,description="Destino no disponible",body=ErrorDeLaApi),
       (status=409,description="Conflicto de versión, estado o envío",body=ErrorDeLaApi),
       (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
       (status=415,description="Se requiere JSON",body=ErrorDeLaApi))
)]
pub async fn seguimiento(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Result<Path<(i64, i64)>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    let Path((id, tramo)) = ruta.map_err(|_| AppError::NoEncontrado)?;
    ejecutar(
        estado,
        usuario,
        id,
        Some(tramo),
        "seguimiento",
        "PATCH",
        envio,
    )
    .await
}

/// Guardar validación GPS manual. Solo monitoreo con segundo factor y escritura nativa.
/// JSON de hasta 64 KiB. Reintentar la misma operación con ambas cabeceras originales.
#[utoipa::path(put, path="/api/v2/viajes/{id}/tramos/{tramo_id}/gps", tag="monitoreo",
    params(("id"=i64,Path,minimum=1),("tramo_id"=i64,Path,minimum=1),
        ("Idempotency-Key"=String,Header,description="UUID único por operación"),
        ("If-Match"=String,Header,description="Versión del viaje entre comillas dobles")),
    request_body(content=ValidacionGps,example=json!({"gps_estado":{"desactivar_puerta":"ok","paro_motor":"ok","boton_panico":"na","motor_puerta":"ok","camara":"na","ubicacion_correcta":"pending"}})),
    responses((status=200,description="Resultado confirmado",body=Resultado),
       ErroresDeLectura,
       (status=404,description="Destino no disponible",body=ErrorDeLaApi),
       (status=409,description="Conflicto de versión, estado o envío",body=ErrorDeLaApi),
       (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
       (status=415,description="Se requiere JSON",body=ErrorDeLaApi))
)]
pub async fn gps(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Result<Path<(i64, i64)>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    let Path((id, tramo)) = ruta.map_err(|_| AppError::NoEncontrado)?;
    ejecutar(estado, usuario, id, Some(tramo), "gps", "PUT", envio).await
}

/// Cambiar estado del tramo. Solo monitoreo con segundo factor y escritura nativa.
/// JSON de hasta 64 KiB. Reintentar la misma operación con ambas cabeceras originales.
#[utoipa::path(put, path="/api/v2/viajes/{id}/tramos/{tramo_id}/estado", tag="monitoreo",
    params(("id"=i64,Path,minimum=1),("tramo_id"=i64,Path,minimum=1),
        ("Idempotency-Key"=String,Header,description="UUID único por operación"),
        ("If-Match"=String,Header,description="Versión del viaje entre comillas dobles")),
    request_body(content=EstadoDelTramo,example=json!({"estado":"completado"})),
    responses((status=200,description="Resultado confirmado",body=Resultado),
       ErroresDeLectura,
       (status=404,description="Destino no disponible",body=ErrorDeLaApi),
       (status=409,description="Conflicto de versión, estado o envío",body=ErrorDeLaApi),
       (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
       (status=415,description="Se requiere JSON",body=ErrorDeLaApi))
)]
pub async fn estado_tramo(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Result<Path<(i64, i64)>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    let Path((id, tramo)) = ruta.map_err(|_| AppError::NoEncontrado)?;
    ejecutar(
        estado,
        usuario,
        id,
        Some(tramo),
        "estadoTramo",
        "PUT",
        envio,
    )
    .await
}

/// Cambiar estado del viaje. Solo monitoreo con segundo factor y escritura nativa.
/// JSON de hasta 64 KiB. Reintentar la misma operación con ambas cabeceras originales.
#[utoipa::path(put, path="/api/v2/viajes/{id}/estado", tag="monitoreo",
    params(("id"=i64,Path,minimum=1),
        ("Idempotency-Key"=String,Header,description="UUID único por operación"),
        ("If-Match"=String,Header,description="Versión del viaje entre comillas dobles")),
    request_body(content=EstadoDelViaje,example=json!({"estado":"en_curso"})),
    responses((status=200,description="Resultado confirmado",body=Resultado),
       ErroresDeLectura,
       (status=404,description="Destino no disponible",body=ErrorDeLaApi),
       (status=409,description="Conflicto de versión, estado o envío",body=ErrorDeLaApi),
       (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
       (status=415,description="Se requiere JSON",body=ErrorDeLaApi))
)]
pub async fn estado_viaje(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Result<Path<i64>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    let Path(id) = ruta.map_err(|_| AppError::NoEncontrado)?;
    ejecutar(estado, usuario, id, None, "estadoViaje", "PUT", envio).await
}

/// Añadir una nota permanente. Solo monitoreo con segundo factor y escritura nativa.
/// JSON de hasta 64 KiB. Reintentar la misma operación con ambas cabeceras originales.
#[utoipa::path(post, path="/api/v2/viajes/{id}/notas", tag="monitoreo",
    params(("id"=i64,Path,minimum=1),
        ("Idempotency-Key"=String,Header,description="UUID único por operación"),
        ("If-Match"=String,Header,description="Versión del viaje entre comillas dobles")),
    request_body(content=NotaNueva,example=json!({"texto":"Llegó al patio."})),
    responses((status=201,description="Resultado confirmado",body=Resultado),
       ErroresDeLectura,
       (status=404,description="Destino no disponible",body=ErrorDeLaApi),
       (status=409,description="Conflicto de versión, estado o envío",body=ErrorDeLaApi),
       (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
       (status=415,description="Se requiere JSON",body=ErrorDeLaApi))
)]
pub async fn notas(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Result<Path<i64>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    let Path(id) = ruta.map_err(|_| AppError::NoEncontrado)?;
    ejecutar(estado, usuario, id, None, "notas", "POST", envio).await
}

/// Reabrir viaje o tramos con motivo. Solo monitoreo con segundo factor y escritura nativa.
/// JSON de hasta 64 KiB. Reintentar la misma operación con ambas cabeceras originales.
#[utoipa::path(post, path="/api/v2/viajes/{id}/reaperturas", tag="monitoreo",
    params(("id"=i64,Path,minimum=1),
        ("Idempotency-Key"=String,Header,description="UUID único por operación"),
        ("If-Match"=String,Header,description="Versión del viaje entre comillas dobles")),
    request_body(content=Reapertura,example=json!({"motivo":"Corrección del cierre","tramos":[5]})),
    responses((status=201,description="Resultado confirmado",body=Resultado),
       ErroresDeLectura,
       (status=404,description="Destino no disponible",body=ErrorDeLaApi),
       (status=409,description="Conflicto de versión, estado o envío",body=ErrorDeLaApi),
       (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
       (status=415,description="Se requiere JSON",body=ErrorDeLaApi))
)]
pub async fn reaperturas(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Result<Path<i64>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    let Path(id) = ruta.map_err(|_| AppError::NoEncontrado)?;
    ejecutar(estado, usuario, id, None, "reaperturas", "POST", envio).await
}
