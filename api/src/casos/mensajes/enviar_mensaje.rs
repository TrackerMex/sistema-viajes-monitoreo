//! Enviar un mensaje a la conversación de un viaje (R3).

use serde_json::Value;
use sqlx::PgPool;

use crate::db::mensajes::Mensaje;
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn enviar_mensaje(
    _pool: &PgPool,
    _usuario: &Usuario,
    _viaje: i64,
    _clave: String,
    _cuerpo: &Value,
) -> Result<Mensaje, AppError> {
    Err(AppError::Interno)
}
