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

use crate::domain::roles::{Rol, Usuario};

/// El acceso de un usuario de Clerk (R6, R7): el usuario de PostgreSQL de su
/// vínculo, su rol efectivo y sus clientes activos (vacío para monitoreo).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccesoClerk {
    pub usuario_id: i64,
    /// `None` si el usuario no existe, está inactivo o no tiene rol efectivo.
    pub rol: Option<Rol>,
    pub clientes: Vec<i64>,
}

/// Busca el vínculo de `clerk_user_id` con `tracker_acceso_por_clerk` (el
/// rol efectivo de la vista `accesos_efectivos`, R8). `None` si no hay
/// vínculo. Corre con el rol de la conexión: todavía no hay usuario.
pub async fn acceso_por_clerk(
    pool: &PgPool,
    clerk_user_id: &str,
) -> Result<Option<AccesoClerk>, sqlx::Error> {
    let fila: Option<(i64, Option<String>, Vec<i64>)> =
        sqlx::query_as("SELECT usuario_id, rol::text, clientes FROM tracker_acceso_por_clerk($1)")
            .bind(clerk_user_id)
            .fetch_optional(pool)
            .await?;
    Ok(fila.map(|(usuario_id, rol, clientes)| AccesoClerk {
        usuario_id,
        rol: rol.and_then(|rol| rol.parse().ok()),
        clientes,
    }))
}

/// El rol efectivo y los clientes que el usuario tiene ahora, que pueden no
/// ser los que tenía al empezar la petición.
pub async fn acceso_vigente(
    pool: &PgPool,
    usuario: &Usuario,
) -> Result<(Option<Rol>, Vec<i64>), sqlx::Error> {
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let (rol, clientes): (Option<String>, Vec<i64>) =
        sqlx::query_as("SELECT tracker_rol_actual()::text, tracker_clientes_del_usuario()")
            .fetch_one(tx.conexion())
            .await?;
    tx.commit().await?;
    Ok((rol.and_then(|rol| rol.parse().ok()), clientes))
}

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
    sqlx::query(
        "SELECT set_config('tracker.usuario_id', $1, true), set_config('TimeZone', $2, true)",
    )
    .bind(usuario.id.to_string())
    .bind(ZONA_HORARIA)
    .execute(&mut *tx)
    .await?;
    Ok(TransaccionDeUsuario { tx })
}

/// El rol que tiene ahora el usuario de la transacción. Puede haber cambiado
/// desde que se comprobó la sesión: la RLS ya lo aplica, pero una lista vacía
/// o una fila que falta no dicen que el motivo es el rol. `None` sin acceso.
pub async fn rol_vigente(tx: &mut TransaccionDeUsuario) -> Result<Option<Rol>, sqlx::Error> {
    let rol: Option<String> = sqlx::query_scalar("SELECT tracker_rol_actual()::text")
        .fetch_one(tx.conexion())
        .await?;
    Ok(rol.and_then(|rol| rol.parse().ok()))
}

/// Zona horaria de las rutas de lectura: los instantes salen con su desfase
/// (specs/migracion-lectura-viajes, R4).
pub const ZONA_HORARIA: &str = "America/Mexico_City";

/// La transacción de usuario de las rutas de lectura
/// (specs/migracion-lectura-viajes, design): de solo lectura y `REPEATABLE
/// READ`, para que las fases de un listado (página, total, tramos, resumen)
/// vean la misma foto de la base, y con `TimeZone` en `America/Mexico_City`.
pub async fn transaccion_de_lectura(
    pool: &PgPool,
    usuario: &Usuario,
) -> Result<TransaccionDeUsuario, sqlx::Error> {
    iniciar_lectura(pool, usuario, false).await
}

/// El detalle de un viaje siempre pide un único id. Su plan no depende del
/// ancho del intervalo de fechas ni de la página como sucede en el listado.
pub async fn transaccion_de_detalle(
    pool: &PgPool,
    usuario: &Usuario,
) -> Result<TransaccionDeUsuario, sqlx::Error> {
    iniciar_lectura(pool, usuario, true).await
}

async fn iniciar_lectura(
    pool: &PgPool,
    usuario: &Usuario,
    detalle: bool,
) -> Result<TransaccionDeUsuario, sqlx::Error> {
    // Instrucciones constantes en un único mensaje. SET LOCAL no modifica
    // las siguientes peticiones que reutilicen esta conexión.
    let inicio = if detalle {
        "BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY; SET LOCAL ROLE tracker_app; \
         SET LOCAL plan_cache_mode = force_generic_plan"
    } else {
        "BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY; SET LOCAL ROLE tracker_app"
    };
    let mut tx = pool.begin_with(inicio).await?;
    sqlx::query(
        "SELECT set_config('tracker.usuario_id', $1, true), set_config('TimeZone', $2, true)",
    )
    .bind(usuario.id.to_string())
    .bind(ZONA_HORARIA)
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
