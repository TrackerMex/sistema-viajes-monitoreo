//! `GET /api/v2/salud`: la API está arriba y PostgreSQL responde.

use axum::Json;
use axum::extract::State;
use serde::Serialize;

use crate::casos::salud::comprobar_base::comprobar_base;
use crate::error::AppError;
use crate::routes::AppState;

#[derive(Serialize)]
pub struct Salud {
    estado: &'static str,
    base: &'static str,
}

pub async fn salud(State(state): State<AppState>) -> Result<Json<Salud>, AppError> {
    comprobar_base(&state.pool).await?;
    Ok(Json(Salud {
        estado: "ok",
        base: "ok",
    }))
}
