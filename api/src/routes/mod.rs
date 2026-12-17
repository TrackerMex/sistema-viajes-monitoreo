//! INFRASTRUCTURE: rutas HTTP con Axum. Un módulo por recurso; los handlers
//! no escriben SQL: llaman a `casos`.

pub mod administracion;
pub mod auth;
pub mod bitacora;
pub mod cabeceras;
pub mod despachos;
pub mod enlaces;
mod envio;
pub mod escritura;
pub mod fase;
pub mod gps;
pub mod incidencias;
pub mod kpis;
pub mod mapa;
pub mod monitoreo;
pub mod notificaciones;
pub mod openapi;
pub mod origen_destino;
pub mod papelera;
pub mod parametros;
pub mod respuestas;
pub mod salud;
pub mod seguimiento;
pub mod seguimiento_publico;
pub mod solicitudes;
pub mod ubicaciones;
pub mod unidades;
pub mod viajes;
pub mod web;

use std::sync::Arc;

use axum::Router;
use axum::middleware;
use axum::routing::get;
use sqlx::PgPool;

use crate::clerk::verificador::{Reloj, Verificador};

/// Estado compartido que Axum entrega a los handlers con `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    /// Verifica el token de Clerk de las rutas con sesión (migracion-auth-roles).
    pub verificador: Arc<Verificador>,
    /// «Ahora» de las rutas de lectura (retrasos y hoy): el del sistema en
    /// producción, uno fijo en las pruebas (migracion-lectura-viajes, R10).
    pub reloj: Arc<dyn Reloj>,
    /// El receptor de GPS: modo, secreto y límite (mapa-en-vivo, R2).
    pub gps: Arc<crate::gps::ConfigGpsRuntime>,
}

/// Todas las rutas de la API, bajo `/api/v2`.
pub fn router(state: AppState) -> Router {
    // Rutas de lectura (migracion-lectura-viajes): solo GET (405 a lo demás)
    // y toda respuesta con `Cache-Control: no-store` (R1).
    let lectura = Router::new()
        .route("/api/v2/bitacora", get(bitacora::listar))
        .route("/api/v2/incidencias", get(incidencias::listar))
        .route("/api/v2/viajes", get(viajes::listar))
        .route("/api/v2/viajes/{id}", get(viajes::obtener))
        .route("/api/v2/viajes/{id}/mapa", get(mapa::del_viaje))
        .route("/api/v2/seguimiento-vivo", get(mapa::en_vivo))
        .route("/api/v2/unidades", get(unidades::listar))
        .route("/api/v2/kpis/hoy", get(kpis::de_hoy))
        .route("/api/v2/fase", get(fase::fase))
        .route("/api/v2/despachos", get(despachos::listar))
        .route("/api/v2/seguimiento", get(seguimiento::listar))
        .route("/api/v2/origen-destino", get(origen_destino::listar))
        .route("/api/v2/openapi.json", get(openapi::documento))
        .layer(middleware::from_fn(respuestas::solo_get))
        .layer(middleware::map_response(respuestas::sin_cache));
    Router::new()
        .route("/api/v2/salud", get(salud::salud))
        .route("/api/v2/auth/yo", get(auth::yo))
        .merge(lectura)
        .merge(monitoreo::rutas())
        .merge(notificaciones::rutas())
        .merge(solicitudes::rutas())
        .merge(papelera::rutas())
        .merge(incidencias::rutas())
        .merge(administracion::rutas())
        .merge(enlaces::rutas())
        .merge(ubicaciones::rutas())
        .merge(seguimiento_publico::rutas())
        .merge(gps::rutas())
        .with_state(state)
}
