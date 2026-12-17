//! Caso de uso: las unidades activas con su última posición
//! (specs/mapa-en-vivo, R4 y R5).

use std::time::SystemTime;

use sqlx::PgPool;

use crate::domain::mapa::Recorrido;
use crate::domain::roles::Usuario;
use crate::error::AppError;

/// El viaje en curso de una unidad.
#[derive(Debug, Clone, PartialEq)]
pub struct ViajeEnCurso {
    pub id: i64,
    pub folio: String,
    pub con_retraso: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Unidad {
    pub id: i64,
    pub economico: String,
    pub cliente_id: i64,
    pub cliente: String,
    pub operador: Option<String>,
    pub viaje: Option<ViajeEnCurso>,
    pub recorrido: Recorrido,
    pub eta: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnVivo {
    pub unidades: Vec<Unidad>,
    pub actualizado_at: String,
}

pub async fn leer(
    _pool: &PgPool,
    _usuario: &Usuario,
    _ahora: SystemTime,
) -> Result<EnVivo, AppError> {
    Err(AppError::Interno)
}
