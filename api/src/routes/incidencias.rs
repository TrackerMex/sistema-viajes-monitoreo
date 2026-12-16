//! API de incidencias (R17–R21).
use serde::Serialize;
use utoipa::ToSchema;

use super::{
    AppState,
    auth::UsuarioMonitoreo,
    envio::Envio,
    escritura::EscrituraNativa,
    parametros::{self, Formato, LIMITE, PAGINA},
    respuestas::{ErrorDeLaApi, ErroresDeLectura, sin_cache},
};
use crate::{
    casos::{
        guardar_viaje::Resultado,
        incidencias::{self, Cambio},
    },
    domain::{incidencias::Origen, roles::Usuario},
    error::AppError,
};
use axum::{
    Json, Router,
    extract::{Path, RawQuery, State, rejection::PathRejection},
    http::StatusCode,
    middleware,
    routing::{post, put},
};

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/viajes/{id}/tramos/{tramo_id}/incidencias",
            post(registrar),
        )
        .route(
            "/api/v2/incidencias/{origen}/{incidencia_id}/estado",
            put(avanzar),
        )
        .route(
            "/api/v2/incidencias/{origen}/{incidencia_id}/anulaciones",
            post(anular),
        )
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EstadoIncidencia {
    Abierta,
    EnSeguimiento,
    Resuelta,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrigenIncidencia {
    Viaje,
    Seguimiento,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FiltroIncidencias {
    Activas,
    Abiertas,
    EnSeguimiento,
    Resueltas,
    Todas,
}

#[derive(Serialize, ToSchema)]
pub struct IncidenciaEnCola {
    pub id: i64,
    #[schema(value_type = OrigenIncidencia)]
    pub origen: &'static str,
    #[schema(value_type = EstadoIncidencia)]
    pub estado: String,
    pub importada: bool,
    pub version: String,
    pub folio: String,
    pub unidad: String,
    pub tipo: String,
    #[schema(required = true)]
    pub severidad: Option<String>,
    #[schema(format = DateTime, required = true)]
    pub fecha: Option<String>,
    #[schema(required = true)]
    pub direccion: Option<String>,
    #[schema(required = true)]
    pub notas: Option<String>,
    #[schema(required = true)]
    pub viaje_id: Option<i64>,
    #[schema(required = true)]
    pub tramo_id: Option<i64>,
    #[schema(required = true)]
    pub tramo_numero: Option<i64>,
    #[schema(required = true)]
    pub despacho_id: Option<i64>,
    #[schema(format = Date, required = true)]
    pub fecha_programada: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ListaIncidencias {
    pub incidencias: Vec<IncidenciaEnCola>,
    pub total: i64,
    pub activas: i64,
    pub pagina: i64,
    pub limite: i64,
}

#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct IncidenciaNueva {
    #[schema(min_length = 1, max_length = 120)]
    pub tipo: String,
    #[schema(format = DateTime)]
    pub fecha: String,
    #[schema(nullable = false)]
    pub severidad: Option<super::viajes::Severidad>,
    #[schema(max_length = 255)]
    pub direccion: Option<String>,
    #[schema(max_length = 4000)]
    pub notas: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AvanceIncidencia {
    pub estado: EstadoIncidencia,
}

#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AnulacionIncidencia {
    #[schema(min_length = 1, max_length = 255)]
    pub motivo: String,
}

/// Cola de monitoreo. Por omisión devuelve las activas de viaje. El total
/// corresponde al filtro y las activas a todo el origen, incluso fuera de página.
#[utoipa::path(get,path="/api/v2/incidencias",operation_id="listar_incidencias",tag="incidencias",
    params(("origen"=Option<OrigenIncidencia>,Query),("estado"=Option<FiltroIncidencias>,Query),
        ("pagina"=Option<i64>,Query,minimum=1,maximum=10000),("limite"=Option<i64>,Query,minimum=1,maximum=500)),
    responses((status=200,description="Página de incidencias visibles",body=ListaIncidencias),ErroresDeLectura))]
pub async fn listar(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListaIncidencias>, AppError> {
    let p = parametros::leer(
        cruda.as_deref(),
        &[
            LIMITE,
            PAGINA,
            (
                "origen",
                Formato::UnoDe {
                    opciones: &["viaje", "seguimiento"],
                    regla: "debe ser viaje o seguimiento",
                },
            ),
            (
                "estado",
                Formato::UnoDe {
                    opciones: &[
                        "activas",
                        "abiertas",
                        "en_seguimiento",
                        "resueltas",
                        "todas",
                    ],
                    regla: "debe ser activas, abiertas, en_seguimiento, resueltas o todas",
                },
            ),
        ],
    )?;
    let origen = Origen::leer(p.texto("origen").unwrap_or("viaje")).ok_or(AppError::Interno)?;
    let pagina = p.paginacion();
    let (filas, total, activas) = incidencias::listar(
        &estado.pool,
        &usuario,
        origen,
        p.texto("estado").unwrap_or("activas"),
        pagina,
    )
    .await?;
    Ok(Json(ListaIncidencias {
        incidencias: filas
            .into_iter()
            .map(|i| IncidenciaEnCola {
                id: i.id,
                origen: origen.nombre(),
                estado: i.estado,
                importada: i.importada,
                version: i.version,
                folio: i.folio,
                unidad: i.unidad,
                tipo: i.tipo,
                severidad: i.severidad,
                fecha: i.fecha,
                direccion: i.direccion,
                notas: i.notas,
                viaje_id: i.viaje_id,
                tramo_id: i.tramo_id,
                tramo_numero: i.tramo_numero,
                despacho_id: i.despacho_id,
                fecha_programada: i.fecha_programada,
            })
            .collect(),
        total,
        activas,
        pagina: pagina.pagina,
        limite: pagina.limite,
    }))
}

type Respuesta = Result<(StatusCode, Json<Resultado>), AppError>;
type Destino = Result<Path<(String, i64)>, PathRejection>;

/// Registra una incidencia en un tramo abierto. Severidad media por omisión.
#[utoipa::path(post,path="/api/v2/viajes/{id}/tramos/{tramo_id}/incidencias",operation_id="registrar_incidencia",tag="incidencias",
    params(("id"=i64,Path,minimum=1),("tramo_id"=i64,Path,minimum=1),
        ("Idempotency-Key"=String,Header,description="UUID único por operación"),
        ("If-Match"=String,Header,description="Versión del viaje entre comillas dobles")),
    request_body=IncidenciaNueva,
    responses((status=201,description="Incidencia abierta y versión del viaje",body=Resultado),ErroresDeLectura,
        (status=404,description="Tramo no disponible",body=ErrorDeLaApi),
        (status=409,description="Conflicto de versión, estado o envío",body=ErrorDeLaApi),
        (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
        (status=415,description="Se requiere JSON",body=ErrorDeLaApi)))]
pub async fn registrar(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Result<Path<(i64, i64)>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    let Path((viaje, tramo)) = ruta.map_err(|_| AppError::NoEncontrado)?;
    super::monitoreo::ejecutar(
        estado,
        usuario,
        viaje,
        Some(tramo),
        "incidencias",
        "POST",
        envio,
    )
    .await
}

async fn modificar(
    estado: AppState,
    usuario: Usuario,
    ruta: Destino,
    envio: Envio,
    anular: bool,
) -> Respuesta {
    let Path((origen, id)) = ruta.map_err(|_| AppError::NoEncontrado)?;
    let origen = Origen::leer(&origen)
        .filter(|_| id > 0)
        .ok_or(AppError::NoEncontrado)?;
    let cambio = Cambio {
        origen,
        id,
        anular,
        version: envio.version,
        clave: envio.clave,
        cuerpo: envio.cuerpo,
    };
    let (codigo, resultado) = incidencias::guardar(&estado.pool, &usuario, cambio).await?;
    Ok((
        StatusCode::from_u16(codigo as u16).map_err(|_| AppError::Interno)?,
        Json(resultado),
    ))
}

/// Avanza de abierta a en seguimiento o de en seguimiento a resuelta.
#[utoipa::path(put,path="/api/v2/incidencias/{origen}/{incidencia_id}/estado",operation_id="avanzar_incidencia",tag="incidencias",
    params(("origen"=OrigenIncidencia,Path),("incidencia_id"=i64,Path,minimum=1),
        ("Idempotency-Key"=String,Header,description="UUID único por operación"),
        ("If-Match"=String,Header,description="Versión de la incidencia entre comillas dobles")),
    request_body=AvanceIncidencia,
    responses((status=200,description="Nueva versión de la incidencia",body=Resultado),ErroresDeLectura,
        (status=404,description="Incidencia no disponible",body=ErrorDeLaApi),
        (status=409,description="Conflicto de versión, estado o envío",body=ErrorDeLaApi),
        (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
        (status=415,description="Se requiere JSON",body=ErrorDeLaApi)))]
pub async fn avanzar(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Destino,
    envio: Envio,
) -> Respuesta {
    modificar(estado, usuario, ruta, envio, false).await
}

/// Anula una captura equivocada sin borrar su contenido ni el historial.
#[utoipa::path(post,path="/api/v2/incidencias/{origen}/{incidencia_id}/anulaciones",operation_id="anular_incidencia",tag="incidencias",
    params(("origen"=OrigenIncidencia,Path),("incidencia_id"=i64,Path,minimum=1),
        ("Idempotency-Key"=String,Header,description="UUID único por operación"),
        ("If-Match"=String,Header,description="Versión de la incidencia entre comillas dobles")),
    request_body=AnulacionIncidencia,
    responses((status=201,description="Anulación confirmada",body=Resultado),ErroresDeLectura,
        (status=404,description="Incidencia no disponible",body=ErrorDeLaApi),
        (status=409,description="Conflicto de versión, estado o envío",body=ErrorDeLaApi),
        (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
        (status=415,description="Se requiere JSON",body=ErrorDeLaApi)))]
pub async fn anular(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Destino,
    envio: Envio,
) -> Respuesta {
    modificar(estado, usuario, ruta, envio, true).await
}
