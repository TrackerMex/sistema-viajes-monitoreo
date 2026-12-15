//! Consultas de `clientes` para rutas con sesión: reciben la transacción de
//! usuario (R15), así que pasan por RLS además del filtro por cliente.

use crate::db::sesion::TransaccionDeUsuario;

/// `(id, nombre)` de los clientes `ids`, ordenados por nombre.
pub async fn nombres(
    tx: &mut TransaccionDeUsuario,
    ids: &[i64],
) -> Result<Vec<(i64, String)>, sqlx::Error> {
    sqlx::query_as("SELECT id, nombre::text FROM clientes WHERE id = ANY($1) ORDER BY nombre, id")
        .bind(ids)
        .fetch_all(tx.conexion())
        .await
}
