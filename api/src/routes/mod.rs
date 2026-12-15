//! INFRASTRUCTURE: rutas HTTP con Axum. Un módulo por recurso; los handlers
//! no escriben SQL: llaman a `casos`.

pub mod auth;
pub mod salud;

use std::sync::Arc;

use axum::Router;
use axum::routing::get;
use sqlx::PgPool;

use crate::clerk::verificador::Verificador;

/// Estado compartido que Axum entrega a los handlers con `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    /// Verifica el token de Clerk de las rutas con sesión (migracion-auth-roles).
    pub verificador: Arc<Verificador>,
}

/// Todas las rutas de la API, bajo `/api/v2`.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/v2/salud", get(salud::salud))
        .route("/api/v2/auth/yo", get(auth::yo))
        .with_state(state)
}
