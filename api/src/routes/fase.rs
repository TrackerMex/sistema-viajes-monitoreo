//! Estado de la convivencia. Una fase desconocida nunca autoriza una escritura.
use crate::{
    casos::consultar_fase::consultar_fase,
    clerk::verificador::SesionClerk,
    error::AppError,
    routes::{AppState, auth::usuario_de_la_sesion, parametros, respuestas::ErroresDeLectura},
};
use axum::{
    Json,
    extract::{RawQuery, State},
};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct EstadoFase {
    pub escritura_nativa: bool,
    pub solo_lectura: bool,
    #[schema(required, format=DateTime)]
    pub ultimo_refresco: Option<String>,
    pub atrasado: bool,
}

#[utoipa::path(get,path="/api/v2/fase",tag="fase",responses(
 (status=200,description="Fase de escritura y última copia de MariaDB",body=EstadoFase),
 ErroresDeLectura,
))]
pub async fn fase(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<EstadoFase>, AppError> {
    parametros::leer(cruda.as_deref(), &[])?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let fase = consultar_fase(&estado.pool, &usuario, estado.reloj.ahora())
        .await
        .map_err(|_| {
            tracing::warn!("no se pudo leer la fase de escritura");
            AppError::BaseNoDisponible
        })?;
    Ok(Json(EstadoFase {
        escritura_nativa: fase.escritura_nativa,
        solo_lectura: !fase.escritura_nativa,
        ultimo_refresco: fase.ultimo_refresco,
        atrasado: fase.atrasado,
    }))
}
