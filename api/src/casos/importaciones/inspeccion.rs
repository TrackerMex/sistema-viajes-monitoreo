//! APPLICATION: qué trae un libro antes de importarlo (R8–R10). No guarda nada.

use axum::body::Bytes;
use sqlx::PgPool;

use super::{cliente_activo, exigir_admin};
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::roles::Usuario;
use crate::error::AppError;
use crate::excel::{HojaLeida, proceso};

pub struct Inspeccion {
    pub cliente_id: i64,
    pub hoja: Option<String>,
    pub fila_encabezado: Option<u32>,
}

pub async fn inspeccionar(
    pool: &PgPool,
    usuario: &Usuario,
    pedida: Inspeccion,
    libro: Bytes,
) -> Result<Vec<HojaLeida>, AppError> {
    // La conexión no espera a que se lea el libro.
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    exigir_admin(&mut tx).await?;
    cliente_activo(&mut tx, pedida.cliente_id).await?;
    tx.commit().await?;
    proceso::hojas(pedida.hoja, pedida.fila_encabezado, &libro).await
}
