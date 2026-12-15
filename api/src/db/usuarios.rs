//! Consultas de `usuarios` para rutas con sesión: reciben la transacción de
//! usuario (R15), así que pasan por RLS. Nunca leen `password_hash`, que
//! `tracker_app` no puede leer.

use crate::db::sesion::TransaccionDeUsuario;

/// Nombre y correo del usuario `id`, si RLS lo deja ver.
pub async fn nombre_y_correo(
    tx: &mut TransaccionDeUsuario,
    id: i64,
) -> Result<Option<(String, String)>, sqlx::Error> {
    sqlx::query_as("SELECT nombre::text, email::text FROM usuarios WHERE id = $1")
        .bind(id)
        .fetch_optional(tx.conexion())
        .await
}
