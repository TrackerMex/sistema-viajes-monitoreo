//! Bandeja de administración e historial del portal. La guarda de rol se
//! ejecuta antes de comprobar la fase y antes de extraer el cuerpo.
use super::{
    AppState,
    auth::{UsuarioAdmin, UsuarioCliente},
    envio::Envio,
    escritura::EscrituraNativa,
    parametros::{self, Formato, LIMITE, PAGINA},
    respuestas::{ErrorDeLaApi, ErroresDeLectura, sin_cache, solo_get},
};
use crate::{
    casos::solicitudes::{self, Accion, BandejaSolicitudes, EnvioSolicitud, SolicitudConfirmada},
    db::{formato::segundos, solicitudes::Filtros},
    domain::roles::{Rol, Usuario},
    error::AppError,
};
use axum::{
    Json, Router,
    extract::{FromRequestParts, Path, RawQuery, State, rejection::PathRejection},
    http::{StatusCode, request::Parts},
    middleware,
    routing::{get, post, put},
};
use serde::Serialize;
use utoipa::ToSchema;

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route("/api/v2/solicitudes-edicion", get(listar))
        .route("/api/v2/solicitudes-edicion/propias", get(propias))
        .layer(middleware::from_fn(solo_get))
        .route("/api/v2/despachos/{id}/solicitudes-edicion", post(crear))
        .route("/api/v2/solicitudes-edicion/{id}/estado", put(revisar))
        .route(
            "/api/v2/solicitudes-edicion/{id}/aplicaciones",
            post(aplicar),
        )
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

pub struct Editor(Usuario);
impl FromRequestParts<AppState> for Editor {
    type Rejection = AppError;
    async fn from_request_parts(p: &mut Parts, estado: &AppState) -> Result<Self, AppError> {
        let UsuarioCliente(u) = UsuarioCliente::from_request_parts(p, estado).await?;
        if u.rol != Rol::ClienteEditor {
            return Err(AppError::SinPermiso);
        }
        Ok(Self(u))
    }
}

#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ProgramaSolicitado {
    pub folio: Option<String>,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
    pub instrucciones: Option<String>,
    pub salida_patio_programada: Option<String>,
    pub cita_carga: Option<String>,
    pub salida_carga_programada: Option<String>,
    pub descarga_programada: Option<String>,
}
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PropuestaEdicion {
    #[schema(min_length = 5, max_length = 500)]
    pub motivo: String,
    pub cambios: ProgramaSolicitado,
}
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DecisionEdicion {
    #[schema(pattern = "^(en_revision|rechazada)$")]
    pub estado: String,
    #[schema(max_length = 500)]
    pub comentario: Option<String>,
}
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AplicacionEdicion {
    #[schema(max_length = 500)]
    pub comentario: Option<String>,
}

/// Solo administración. El resumen se calcula antes del filtro de estado.
#[utoipa::path(get,path="/api/v2/solicitudes-edicion",tag="solicitudes",
    params(("cliente"=Option<i64>,Query,minimum=1),("grupo"=Option<String>,Query,description="pendientes o atendidas"),
    ("estado"=Option<String>,Query,description="Estado del grupo seleccionado"),
    ("pagina"=Option<i64>,Query,minimum=1,maximum=10000),("limite"=Option<i64>,Query,minimum=1,maximum=500)),
    responses((status=200,body=BandejaSolicitudes,description="Solicitudes y totales del cliente o globales"),ErroresDeLectura))]
pub async fn listar(
    State(e): State<AppState>,
    UsuarioAdmin(u): UsuarioAdmin,
    RawQuery(q): RawQuery,
) -> Result<Json<BandejaSolicitudes>, AppError> {
    let p = parametros::leer(
        q.as_deref(),
        &[
            PAGINA,
            LIMITE,
            ("cliente", Formato::Id),
            (
                "grupo",
                Formato::UnoDe {
                    opciones: &["pendientes", "atendidas"],
                    regla: "elige pendientes o atendidas",
                },
            ),
            (
                "estado",
                Formato::UnoDe {
                    opciones: &[
                        "pendiente",
                        "en_revision",
                        "aplicada",
                        "rechazada",
                        "cancelada",
                    ],
                    regla: "elige un estado de solicitud",
                },
            ),
        ],
    )?;
    let atendidas = p.texto("grupo") == Some("atendidas");
    let estado = p.texto("estado");
    if estado.is_some_and(|s| matches!(s, "pendiente" | "en_revision") == atendidas) {
        return Err(AppError::datos(
            "estado",
            "debe pertenecer al grupo seleccionado",
        ));
    }
    let f = Filtros {
        propias: false,
        cliente: p.id("cliente"),
        estado,
        atendidas,
        pagina: p.paginacion(),
    };
    Ok(Json(
        solicitudes::listar(&e.pool, &u, f, segundos(e.reloj.ahora())).await?,
    ))
}

/// Historial propio del lector o editor en sus clientes activos.
#[utoipa::path(get,path="/api/v2/solicitudes-edicion/propias",tag="solicitudes",
    params(("pagina"=Option<i64>,Query,minimum=1,maximum=10000),("limite"=Option<i64>,Query,minimum=1,maximum=500)),
    responses((status=200,body=BandejaSolicitudes,description="Solicitudes propias más recientes primero"),ErroresDeLectura))]
pub async fn propias(
    State(e): State<AppState>,
    UsuarioCliente(u): UsuarioCliente,
    RawQuery(q): RawQuery,
) -> Result<Json<BandejaSolicitudes>, AppError> {
    let p = parametros::leer(q.as_deref(), &[PAGINA, LIMITE])?;
    let f = Filtros {
        propias: true,
        cliente: None,
        estado: None,
        atendidas: false,
        pagina: p.paginacion(),
    };
    Ok(Json(
        solicitudes::listar(&e.pool, &u, f, segundos(e.reloj.ahora())).await?,
    ))
}
type Respuesta = Result<(StatusCode, Json<SolicitudConfirmada>), AppError>;

async fn guardar(
    e: AppState,
    u: Usuario,
    ruta: Result<Path<i64>, PathRejection>,
    accion: Accion,
    envio: Envio,
) -> Respuesta {
    let Path(id) = ruta.map_err(|_| AppError::NoEncontrado)?;
    if id <= 0 {
        return Err(AppError::NoEncontrado);
    }
    let datos = EnvioSolicitud {
        id,
        accion,
        clave: envio.clave,
        version: envio.version,
        cuerpo: envio.cuerpo,
        ahora: segundos(e.reloj.ahora()),
    };
    let (codigo, confirmada) = solicitudes::guardar(&e.pool, &u, datos).await?;
    Ok((
        StatusCode::from_u16(codigo as u16).map_err(|_| AppError::Interno)?,
        Json(confirmada),
    ))
}

/// Solo editor. Solicitar cambios tras el día de captura.
#[utoipa::path(post, path="/api/v2/despachos/{id}/solicitudes-edicion",tag="solicitudes",
    params(("id"=i64,Path,minimum=1),("Idempotency-Key"=String,Header,description="UUID de este envío"),
       ("If-Match"=String,Header,description="Versión de despacho entre comillas dobles")),
    request_body(content=PropuestaEdicion,example=json!({"motivo":"Cambió el andén","cambios":{"destino":"Patio 2"}})),
    responses((status=201,description="Solicitud confirmada",body=SolicitudConfirmada),
        ErroresDeLectura,(status=404,description="Destino no disponible",body=ErrorDeLaApi),
        (status=409,description="Conflicto de versión, envío o programación",body=ErrorDeLaApi),
        (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
        (status=415,description="Se requiere JSON",body=ErrorDeLaApi)))]
pub async fn crear(
    State(e): State<AppState>,
    Editor(u): Editor,
    _fase: EscrituraNativa,
    ruta: Result<Path<i64>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    guardar(e, u, ruta, Accion::Crear, envio).await
}

/// Solo admin. Tomar o rechazar con motivo.
#[utoipa::path(put, path="/api/v2/solicitudes-edicion/{id}/estado",tag="solicitudes",
    params(("id"=i64,Path,minimum=1),("Idempotency-Key"=String,Header,description="UUID de este envío"),
       ("If-Match"=String,Header,description="Versión de solicitud entre comillas dobles")),
    request_body(content=DecisionEdicion,example=json!({"estado":"rechazada","comentario":"Cambio no autorizado"})),
    responses((status=200,description="Solicitud confirmada",body=SolicitudConfirmada),
        ErroresDeLectura,(status=404,description="Destino no disponible",body=ErrorDeLaApi),
        (status=409,description="Conflicto de versión, envío o programación",body=ErrorDeLaApi),
        (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
        (status=415,description="Se requiere JSON",body=ErrorDeLaApi)))]
pub async fn revisar(
    State(e): State<AppState>,
    UsuarioAdmin(u): UsuarioAdmin,
    _fase: EscrituraNativa,
    ruta: Result<Path<i64>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    guardar(e, u, ruta, Accion::Revisar, envio).await
}

/// Solo admin. Aplicar exactamente la propuesta vigente.
#[utoipa::path(post, path="/api/v2/solicitudes-edicion/{id}/aplicaciones",tag="solicitudes",
    params(("id"=i64,Path,minimum=1),("Idempotency-Key"=String,Header,description="UUID de este envío"),
       ("If-Match"=String,Header,description="Versión de solicitud entre comillas dobles")),
    request_body(content=AplicacionEdicion,example=json!({"comentario":"Confirmado"})),
    responses((status=200,description="Solicitud confirmada",body=SolicitudConfirmada),
        ErroresDeLectura,(status=404,description="Destino no disponible",body=ErrorDeLaApi),
        (status=409,description="Conflicto de versión, envío o programación",body=ErrorDeLaApi),
        (status=413,description="Más de 64 KiB",body=ErrorDeLaApi),
        (status=415,description="Se requiere JSON",body=ErrorDeLaApi)))]
pub async fn aplicar(
    State(e): State<AppState>,
    UsuarioAdmin(u): UsuarioAdmin,
    _fase: EscrituraNativa,
    ruta: Result<Path<i64>, PathRejection>,
    envio: Envio,
) -> Respuesta {
    guardar(e, u, ruta, Accion::Aplicar, envio).await
}
