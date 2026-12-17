//! APPLICATION: importar programación desde Excel
//! (specs/migracion-importar-informes, R7–R16 y R27).

pub mod aplicar;
pub mod diagnosticos;
pub mod inspeccion;
pub mod plantillas;

use crate::db::importaciones_plantillas as db;
use crate::db::sesion::TransaccionDeUsuario;
use crate::error::{AppError, Recurso};

/// 404 si el cliente no existe o está dado de baja.
async fn cliente_activo(tx: &mut TransaccionDeUsuario, cliente_id: i64) -> Result<(), AppError> {
    if db::cliente_activo(tx, cliente_id).await? {
        Ok(())
    } else {
        Err(AppError::NoEncontradoDe(Recurso::Cliente))
    }
}
