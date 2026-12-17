//! Eventos en tiempo real (motor-reglas, R17): el canal `broadcast` que
//! vive en `AppState` y el flujo SSE. Provisional de la parte 1: la guarda
//! de monitoreo ya responde 401/403; el flujo lo implementa la parte 2.
use super::{AppState, auth::UsuarioMonitoreo};
use crate::error::AppError;
use axum::{
    Router,
    extract::{RawQuery, State},
    routing::get,
};
use serde::Serialize;
use tokio::sync::broadcast;
use utoipa::{IntoResponses, ToSchema};

/// Canal de invalidación mínima entre réplicas: tipo y ids, sin contenido.
pub type CanalEventos = broadcast::Sender<EventoMotor>;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct EventoMotor {
    pub tipo: String,
    #[schema(required)]
    pub alerta_id: Option<i64>,
    #[schema(required)]
    pub accion_id: Option<i64>,
    #[schema(required)]
    pub viaje_id: Option<i64>,
    #[schema(required)]
    pub lote_id: Option<i64>,
}

pub fn rutas() -> Router<AppState> {
    Router::new().route("/api/v2/eventos", get(eventos))
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasEventos {
    /// Flujo de eventos (y latido cada 15 s). Sin reenvío: al conectar se
    /// recargan las consultas.
    #[response(
        status = 200,
        description = "Flujo SSE de eventos del motor",
        content_type = "text/event-stream"
    )]
    Flujo(EventoMotor),
    /// datos_invalidos (credenciales en la URL)
    #[response(status = 400)]
    Invalido(super::respuestas::ErrorDeLaApi),
    /// sin_sesion
    #[response(status = 401)]
    SinSesion(super::respuestas::ErrorDeLaApi),
    /// sin_permiso, sin_acceso o doble_factor_requerido
    #[response(status = 403)]
    SinPermiso(super::respuestas::ErrorDeLaApi),
    /// error_interno (provisional de la parte 1)
    #[response(status = 500)]
    Interno(super::respuestas::ErrorDeLaApi),
}

#[utoipa::path(
    get,
    path = "/api/v2/eventos",
    operation_id = "eventos",
    tag = "eventos",
    responses(RespuestasEventos)
)]
pub async fn eventos(
    _monitoreo: UsuarioMonitoreo,
    State(_estado): State<AppState>,
    RawQuery(_consulta): RawQuery,
) -> Result<axum::response::Response, AppError> {
    // Provisional (parte 1): el flujo SSE llega con la parte 2.
    Err(AppError::Interno)
}
