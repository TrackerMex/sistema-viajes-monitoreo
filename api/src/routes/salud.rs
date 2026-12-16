//! `GET /api/v2/salud`: la API está arriba y PostgreSQL responde.

use axum::Json;
use axum::extract::State;
use serde::Serialize;
use utoipa::ToSchema;

use crate::casos::salud::comprobar_base::comprobar_base;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::respuestas::ErrorDeLaApi;

#[derive(Serialize, ToSchema)]
pub struct Salud {
    #[schema(example = "ok")]
    estado: &'static str,
    #[schema(example = "ok")]
    base: &'static str,
}

/// `GET /api/v2/salud`: sin sesión.
#[utoipa::path(
    get,
    path = "/api/v2/salud",
    tag = "salud",
    responses(
        (status = 200, description = "La API y PostgreSQL responden", body = Salud),
        (status = 503, description = "`base_no_disponible`: PostgreSQL no responde",
            body = ErrorDeLaApi),
    ),
)]
pub async fn salud(State(state): State<AppState>) -> Result<Json<Salud>, AppError> {
    comprobar_base(&state.pool).await?;
    Ok(Json(Salud {
        estado: "ok",
        base: "ok",
    }))
}
