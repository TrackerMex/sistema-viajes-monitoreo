//! La conversación de un viaje, de lo más reciente hacia atrás (R2).

use sqlx::PgPool;

use crate::db::mensajes::Mensaje;
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub struct Pagina {
    pub mensajes: Vec<Mensaje>,
    pub total: i64,
    pub hay_anteriores: bool,
    pub limite: i64,
}

pub async fn listar_mensajes(
    _pool: &PgPool,
    _usuario: &Usuario,
    _viaje: i64,
    _limite: i64,
    _antes_de: Option<i64>,
) -> Result<Pagina, AppError> {
    Err(AppError::Interno)
}
