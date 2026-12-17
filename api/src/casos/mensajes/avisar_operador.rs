//! Registrar un aviso al operador y armar su enlace de WhatsApp (R5, R6).

use serde_json::Value;
use sqlx::PgPool;

use crate::db::mensajes::Aviso;
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn avisar_operador(
    _pool: &PgPool,
    _usuario: &Usuario,
    _viaje: i64,
    _clave: String,
    _cuerpo: &Value,
) -> Result<Aviso, AppError> {
    Err(AppError::Interno)
}
