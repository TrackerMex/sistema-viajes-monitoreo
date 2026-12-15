//! La transacción de usuario (specs/migracion-auth-roles, R15): toda
//! consulta de una petición con sesión pasa por aquí.
//!
//! `SET LOCAL ROLE tracker_app` hace que RLS aplique (R16), y
//! `tracker.usuario_id` le dice a las políticas quién consulta. Los dos son
//! locales a la transacción: al terminarla, con commit, rollback o al
//! soltarla, la conexión vuelve al pool con su rol y sin usuario.
//!
//! Las consultas de `db/` para rutas con sesión reciben
//! `&mut TransaccionDeUsuario`, no un `PgPool`: una consulta sin usuario no
//! compila.

use sqlx::{PgConnection, PgPool, Postgres, Transaction};

use crate::domain::roles::Usuario;

pub struct TransaccionDeUsuario {
    tx: Transaction<'static, Postgres>,
}

/// Abre la transacción de `usuario`: `BEGIN`, `SET LOCAL ROLE tracker_app` y
/// `tracker.usuario_id`.
pub async fn transaccion_de_usuario(
    pool: &PgPool,
    usuario: &Usuario,
) -> Result<TransaccionDeUsuario, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *tx)
        .await?;
    sqlx::query("SELECT set_config('tracker.usuario_id', $1, true)")
        .bind(usuario.id.to_string())
        .execute(&mut *tx)
        .await?;
    Ok(TransaccionDeUsuario { tx })
}

impl TransaccionDeUsuario {
    /// La conexión, para las consultas de `db/`.
    pub fn conexion(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    pub async fn commit(self) -> Result<(), sqlx::Error> {
        self.tx.commit().await
    }

    pub async fn rollback(self) -> Result<(), sqlx::Error> {
        self.tx.rollback().await
    }
}
