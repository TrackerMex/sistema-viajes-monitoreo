//! Casos de uso del mapa en vivo (specs/mapa-en-vivo).

pub mod seguimiento_vivo;
pub mod ubicaciones;
pub mod viaje_mapa;

use crate::db::sesion::{TransaccionDeUsuario, rol_vigente};
use crate::error::AppError;

/// Si no hay nada que ver porque el acceso se perdió a media petición, es un
/// 403: la RLS ya no enseña nada, pero no dice por qué.
async fn exigir_acceso(tx: &mut TransaccionDeUsuario) -> Result<(), AppError> {
    match rol_vigente(tx).await? {
        Some(_) => Ok(()),
        None => Err(AppError::SinAcceso),
    }
}
