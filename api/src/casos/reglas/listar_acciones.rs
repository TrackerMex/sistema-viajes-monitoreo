//! Listado de acciones propuestas (motor-reglas, R9): pendientes primero
//! por `creada_en` asc (desempate por `id`), con filtros y paginado.

use sqlx::PgPool;

use crate::db::{alertas, sesion::transaccion_de_lectura};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub struct FiltrosDeAcciones {
    pub estado: Option<String>,
    pub regla: Option<String>,
    pub viaje: Option<i64>,
    pub limite: i64,
    pub pagina: i64,
}

pub async fn listar_acciones(
    pool: &PgPool,
    usuario: &Usuario,
    filtros: &FiltrosDeAcciones,
) -> Result<(Vec<alertas::AccionFila>, i64), AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let filas = alertas::listar_acciones(
        &mut tx,
        filtros.estado.as_deref(),
        filtros.regla.as_deref(),
        filtros.viaje,
        filtros.limite,
        (filtros.pagina - 1) * filtros.limite,
    )
    .await?;
    tx.commit().await?;
    Ok(filas)
}
