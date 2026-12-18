//! Listado de alertas (motor-reglas, R10): `activa` por omisión, filtros
//! por regla y viaje, paginado como en lectura.

use sqlx::PgPool;

use crate::db::{alertas, sesion::transaccion_de_lectura};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub struct FiltrosDeAlertas {
    pub estado: String,
    pub regla: Option<String>,
    pub viaje: Option<i64>,
    pub limite: i64,
    pub pagina: i64,
}

pub async fn listar_alertas(
    pool: &PgPool,
    usuario: &Usuario,
    filtros: &FiltrosDeAlertas,
) -> Result<(Vec<alertas::AlertaFila>, i64), AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let filas = alertas::listar_alertas(
        &mut tx,
        &filtros.estado,
        filtros.regla.as_deref(),
        filtros.viaje,
        filtros.limite,
        (filtros.pagina - 1) * filtros.limite,
    )
    .await?;
    tx.commit().await?;
    Ok(filas)
}
