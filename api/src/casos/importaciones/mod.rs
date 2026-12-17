//! APPLICATION: importar programación desde Excel
//! (specs/migracion-importar-informes, R7–R16 y R27).

pub mod analisis;
pub mod aplicar;
pub mod confirmar;
pub mod diagnosticos;
pub mod inspeccion;
pub mod plantillas;
pub mod resultado;
pub mod vista_previa;

use crate::db::importaciones_alta::rol_actual_es_admin;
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

/// 403 si la persona dejó de ser admin después de que empezó la petición.
async fn exigir_admin(tx: &mut TransaccionDeUsuario) -> Result<(), AppError> {
    if rol_actual_es_admin(tx).await? {
        Ok(())
    } else {
        Err(AppError::SinPermiso)
    }
}

/// Los códigos de la base de las funciones restringidas, sin filtrar SQL:
/// 42501 es rol/fase/cliente (la fase ya se confirmó arriba; queda el rol),
/// 23505 un choque de unicidad al aplicar.
fn mapear(error: sqlx::Error) -> AppError {
    match error.as_database_error().and_then(|e| e.code()).as_deref() {
        Some("42501") => AppError::SinPermiso,
        Some("23505") => AppError::ConflictoDelPortal,
        _ => AppError::from(error),
    }
}
