//! Caso de uso: el mapa de un viaje (specs/mapa-en-vivo, R4 y R5).

use std::time::SystemTime;

use sqlx::PgPool;

use crate::domain::mapa::{LugaresDelTramo, Recorrido};
use crate::domain::roles::Usuario;
use crate::error::AppError;

#[derive(Debug, Clone, PartialEq)]
pub struct Mapa {
    pub viaje_id: i64,
    pub folio: String,
    pub economico: String,
    pub estado: String,
    pub con_retraso: bool,
    pub lugares: LugaresDelTramo,
    pub recorrido: Recorrido,
    pub eta: Option<String>,
    /// `[lng, lat]`, del más viejo al más nuevo.
    pub traza_real: Vec<[f64; 2]>,
    pub tramo_programado: Vec<[f64; 2]>,
}

pub async fn leer(
    _pool: &PgPool,
    _usuario: &Usuario,
    _id: i64,
    _ahora: SystemTime,
) -> Result<Mapa, AppError> {
    Err(AppError::Interno)
}
