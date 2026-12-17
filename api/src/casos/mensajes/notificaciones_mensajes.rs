//! La campana de mensajes y sus marcas de lectura (R7, R8).

use sqlx::PgPool;

use crate::db::mensajes::Conversacion;
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub struct SinLeer {
    pub conversaciones: Vec<Conversacion>,
    pub solo_lectura: bool,
}

pub enum Marca {
    Una(i64),
    Todas,
}

pub async fn listar_sin_leer(_pool: &PgPool, _usuario: &Usuario) -> Result<SinLeer, AppError> {
    Err(AppError::Interno)
}

pub async fn marcar_leidos(
    _pool: &PgPool,
    _usuario: &Usuario,
    _marca: Marca,
) -> Result<SinLeer, AppError> {
    Err(AppError::Interno)
}
