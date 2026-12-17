//! APPLICATION: los diagnósticos de un lote para descargar en CSV
//! (migracion-importar-informes, R27). Solo admin y solo lotes propios (la
//! RLS de `lote_propio` lo repite dentro de la consulta).

use sqlx::PgPool;

use crate::db::importaciones_alta::{DiagnosticoDeLote, diagnosticos_del_lote};
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::roles::{Rol, Usuario};
use crate::error::{AppError, Recurso};

pub async fn descargar(
    pool: &PgPool,
    usuario: &Usuario,
    lote_id: i64,
) -> Result<Vec<DiagnosticoDeLote>, AppError> {
    if usuario.rol != Rol::Admin {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let filas = diagnosticos_del_lote(&mut tx, lote_id)
        .await?
        .ok_or(AppError::NoEncontradoDe(Recurso::VistaPrevia))?;
    tx.commit().await?;
    Ok(filas)
}
