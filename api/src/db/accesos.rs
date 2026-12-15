//! Consultas de `tracker-api accesos` (specs/migracion-auth-roles, R9 y R10):
//! el rol efectivo de cada usuario (vista `accesos_efectivos`, R8) y las
//! decisiones de rol. Corren con el rol de la conexión, sin usuario fijado:
//! son de un operador con acceso a la base, no de una petición con sesión.
//! Nunca leen `usuarios.password_hash`.

use sqlx::{FromRow, PgConnection};

use crate::domain::roles::Rol;

/// Una fila de `tracker-api accesos lista`.
#[derive(Debug, Clone, FromRow)]
pub struct FilaAcceso {
    pub id: i64,
    pub nombre: String,
    pub correo: String,
    pub rol_legacy: String,
    pub activo: bool,
    pub rol_efectivo: Option<String>,
    /// `decision` o `automatico`; NULL si no tiene rol efectivo.
    pub origen: Option<String>,
    /// Motivo de R8 de un pendiente de revisión.
    pub motivo: Option<String>,
    /// Fecha de la decisión vigente en `America/Mexico_City` (`AAAA-MM-DD`).
    pub decidido_el: Option<String>,
    pub decidido_por: Option<String>,
    /// Nombres de sus clientes activos, en orden alfabético.
    pub clientes: Vec<String>,
}

/// Todos los usuarios, o solo los pendientes de revisión, ordenados por `id`.
pub async fn listar(
    conn: &mut PgConnection,
    solo_pendientes: bool,
) -> Result<Vec<FilaAcceso>, sqlx::Error> {
    sqlx::query_as(
        "SELECT u.id, u.nombre::text AS nombre, u.email::text AS correo, \
                u.role::text AS rol_legacy, a.activo, a.rol_efectivo::text AS rol_efectivo, \
                a.origen, a.motivo, \
                CASE WHEN a.origen = 'decision' THEN \
                     to_char(d.decidido_at AT TIME ZONE 'America/Mexico_City', 'YYYY-MM-DD') \
                END AS decidido_el, \
                CASE WHEN a.origen = 'decision' THEN d.decidido_por::text END AS decidido_por, \
                coalesce((SELECT array_agg(c.nombre::text ORDER BY c.nombre) \
                            FROM usuario_clientes uc \
                            JOIN clientes c ON c.id = uc.cliente_id \
                           WHERE uc.usuario_id = u.id AND c.activo), \
                         '{}') AS clientes \
           FROM usuarios u \
           JOIN accesos_efectivos a ON a.usuario_id = u.id \
           LEFT JOIN decisiones_rol d ON d.usuario_id = u.id \
          WHERE NOT $1 OR (a.activo AND a.rol_efectivo IS NULL) \
          ORDER BY u.id",
    )
    .bind(solo_pendientes)
    .fetch_all(conn)
    .await
}

/// El usuario y su acceso, para decidir su rol (R10).
#[derive(Debug, Clone, FromRow)]
pub struct EstadoDeAcceso {
    pub nombre: String,
    pub activo: bool,
    pub rol_efectivo: Option<String>,
    pub origen: Option<String>,
    pub motivo: Option<String>,
    /// Si tiene al menos un cliente activo.
    pub tiene_clientes: bool,
}

/// El acceso de `usuario_id`, con la fila de `usuarios` bloqueada hasta el
/// final de la transacción. `None` si el usuario no existe.
pub async fn estado_para_decidir(
    conn: &mut PgConnection,
    usuario_id: i64,
) -> Result<Option<EstadoDeAcceso>, sqlx::Error> {
    sqlx::query("SELECT 1 FROM usuarios WHERE id = $1 FOR UPDATE")
        .bind(usuario_id)
        .execute(&mut *conn)
        .await?;
    estado(conn, usuario_id).await
}

/// El acceso de `usuario_id`, sin bloquear. `None` si no existe.
pub async fn estado(
    conn: &mut PgConnection,
    usuario_id: i64,
) -> Result<Option<EstadoDeAcceso>, sqlx::Error> {
    sqlx::query_as(
        "SELECT u.nombre::text AS nombre, a.activo, a.rol_efectivo::text AS rol_efectivo, \
                a.origen, a.motivo, \
                EXISTS (SELECT 1 FROM usuario_clientes uc \
                          JOIN clientes c ON c.id = uc.cliente_id \
                         WHERE uc.usuario_id = u.id AND c.activo) AS tiene_clientes \
           FROM usuarios u \
           JOIN accesos_efectivos a ON a.usuario_id = u.id \
          WHERE u.id = $1",
    )
    .bind(usuario_id)
    .fetch_optional(conn)
    .await
}

/// Guarda (o reemplaza) la decisión de rol de `usuario_id` con su rol legacy
/// de hoy y la hora de ahora.
pub async fn guardar_decision(
    conn: &mut PgConnection,
    usuario_id: i64,
    rol: Rol,
    por: &str,
    nota: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO decisiones_rol \
             (usuario_id, rol, rol_legacy_al_decidir, decidido_por, decidido_at, nota) \
         SELECT u.id, $2::rol_usuario, u.role, $3, now(), $4 FROM usuarios u WHERE u.id = $1 \
         ON CONFLICT (usuario_id) DO UPDATE \
            SET rol = EXCLUDED.rol, \
                rol_legacy_al_decidir = EXCLUDED.rol_legacy_al_decidir, \
                decidido_por = EXCLUDED.decidido_por, \
                decidido_at = EXCLUDED.decidido_at, \
                nota = EXCLUDED.nota",
    )
    .bind(usuario_id)
    .bind(rol.como_texto())
    .bind(por)
    .bind(nota)
    .execute(conn)
    .await
    .map(|_| ())
}
