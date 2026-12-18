//! Eventos en tiempo real (motor-reglas, R17): flujo SSE con la cabecera
//! `Authorization: Bearer`, latido cada 15 s con revalidación de sesión y
//! rol, sin credenciales en la URL y sin reenvío.
use super::{AppState, auth::UsuarioMonitoreo};
use crate::error::AppError;
use axum::{
    Router,
    body::Body,
    extract::{RawQuery, State},
    http::header,
    response::Response,
    routing::get,
};
use futures_util::stream::unfold;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::sync::broadcast;
use utoipa::{IntoResponses, ToSchema};

/// Canal de invalidación mínima entre réplicas: tipo y ids, sin contenido.
pub type CanalEventos = broadcast::Sender<EventoMotor>;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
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

impl EventoMotor {
    fn marco(&self) -> String {
        let carga = serde_json::json!({
            "tipo": self.tipo,
            "alerta_id": self.alerta_id,
            "accion_id": self.accion_id,
            "viaje_id": self.viaje_id,
            "lote_id": self.lote_id,
        });
        format!("event: {}\ndata: {}\n\n", self.tipo, carga)
    }
}

pub fn rutas() -> Router<AppState> {
    Router::new().route("/api/v2/eventos", get(eventos))
}

/// Relevo entre réplicas (R17): escucha `tracker_eventos` y reparte cada
/// aviso al canal broadcast de este proceso. Termina en silencio si la
/// base deja de responder: al reconectar, la web recarga sus consultas.
pub async fn relevar(pool: sqlx::PgPool, canal: CanalEventos) {
    let mut escuchador = match sqlx::postgres::PgListener::connect_with(&pool).await {
        Ok(es) => es,
        Err(error) => {
            tracing::warn!(%error, "no se pudo escuchar el canal de eventos del motor");
            return;
        }
    };
    if escuchador.listen("tracker_eventos").await.is_err() {
        return;
    }
    loop {
        match escuchador.recv().await {
            Ok(notificacion) => {
                if let Ok(evento) = serde_json::from_str::<EventoMotor>(notificacion.payload()) {
                    let _ = canal.send(evento);
                }
            }
            Err(error) => {
                tracing::warn!(%error, "el relevo de eventos del motor se detuvo");
                return;
            }
        }
    }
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
    /// error_interno
    #[response(status = 500)]
    Interno(super::respuestas::ErrorDeLaApi),
}

const LATIDO: Duration = Duration::from_secs(15);
const CLAVES_CON_CREDENCIAL: [&str; 5] = ["token", "access_token", "api_key", "apikey", "password"];

struct EstadoFlujo {
    receptor: broadcast::Receiver<EventoMotor>,
    intervalo: tokio::time::Interval,
    pool: sqlx::PgPool,
    usuario: crate::domain::roles::Usuario,
}

#[utoipa::path(
    get,
    path = "/api/v2/eventos",
    operation_id = "eventos",
    tag = "eventos",
    responses(RespuestasEventos)
)]
pub async fn eventos(
    monitoreo: UsuarioMonitoreo,
    State(estado): State<AppState>,
    RawQuery(consulta): RawQuery,
) -> Result<Response, AppError> {
    // Las credenciales nunca viajan en la URL (R17): se rechaza antes de
    // abrir el flujo, haya o no sesión válida en la cabecera.
    if let Some(cruda) = consulta.as_deref() {
        for par in cruda.split('&') {
            let clave = par.split('=').next().unwrap_or_default();
            let clave = urlencoding(clave);
            if CLAVES_CON_CREDENCIAL.contains(&clave.to_lowercase().as_str()) {
                return Err(AppError::datos(
                    "token",
                    "las credenciales van en la cabecera Authorization, no en la URL",
                ));
            }
        }
    }

    let receptor = estado.eventos.subscribe();
    let mut intervalo = tokio::time::interval(LATIDO);
    intervalo.tick().await; // El primer latido llega a los 15 s, no al conectar.
    let inicial = EstadoFlujo {
        receptor,
        intervalo,
        pool: estado.pool.clone(),
        usuario: monitoreo.0,
    };
    let flujo = unfold(inicial, |mut st| async move {
        loop {
            tokio::select! {
                recibido = st.receptor.recv() => {
                    match recibido {
                        Ok(evento) => {
                            if !vigente(&st).await {
                                return None;
                            }
                            return Some((Ok::<_, std::convert::Infallible>(evento.marco()), st));
                        }
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(broadcast::error::RecvError::Closed) => return None,
                    }
                }
                _ = st.intervalo.tick() => {
                    if !vigente(&st).await {
                        return None;
                    }
                    return Some((Ok("event: ping\ndata: {}\n\n".to_owned()), st));
                }
            }
        }
    });

    Ok(Response::builder()
        .header(header::CONTENT_TYPE, "text/event-stream")
        .header(header::CACHE_CONTROL, "no-store")
        .body(Body::from_stream(flujo))
        .expect("la respuesta SSE siempre es válida"))
}

async fn vigente(st: &EstadoFlujo) -> bool {
    match crate::db::sesion::acceso_vigente(&st.pool, &st.usuario).await {
        Ok((rol, _clientes)) => rol.is_some_and(|rol| rol.es_monitoreo()),
        Err(_) => false,
    }
}

fn urlencoding(clave: &str) -> String {
    // Solo se compara el nombre del parámetro ya decodificado por el
    // porcentaje mínimo: `%74oken` no debe colarse como credencial.
    let mut salida = String::new();
    let bytes = clave.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(codigo) = u8::from_str_radix(hex, 16)
        {
            salida.push(codigo as char);
            i += 3;
        } else {
            salida.push(bytes[i] as char);
            i += 1;
        }
    }
    salida
}
