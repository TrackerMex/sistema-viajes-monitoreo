//! La página, su conteo y las facetas comparten la misma instantánea.
use sqlx::PgPool;

use crate::db::eventos::{self, Facetas, FilaBitacora, FiltrosBitacora};
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::{paginacion::Paginacion, roles::Usuario};
use crate::error::AppError;

pub struct ListaBitacora {
    pub total: i64,
    pub eventos: Vec<FilaBitacora>,
    pub facetas: Option<Facetas>,
}

pub async fn listar_bitacora(
    pool: &PgPool,
    usuario: &Usuario,
    filtros: &FiltrosBitacora<'_>,
    pagina: Paginacion,
    incluir_facetas: bool,
) -> Result<ListaBitacora, AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let (total, eventos) = eventos::pagina_global(&mut tx, filtros, pagina).await?;
    let facetas = if incluir_facetas {
        Some(eventos::facetas(&mut tx).await?)
    } else {
        None
    };
    tx.commit().await?;
    Ok(ListaBitacora {
        total,
        eventos,
        facetas,
    })
}
