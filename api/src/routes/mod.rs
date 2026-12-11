//! INFRASTRUCTURE: rutas HTTP con Axum. Un módulo por recurso; los handlers
//! no escriben SQL: llaman a `casos`.

pub mod salud;

use axum::Router;
use axum::routing::get;
use sqlx::PgPool;

/// Estado compartido que Axum entrega a los handlers con `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}

/// Todas las rutas de la API, bajo `/api/v2`.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/v2/salud", get(salud::salud))
        .with_state(state)
}
