//! Consultas de `tracker-api clerk` (migracion-auth-roles, R19–R24): los
//! usuarios con su vínculo de Clerk. Corren con el rol de la conexión (el
//! operador), sin usuario fijado, y son las únicas que leen
//! `usuarios.password_hash`: el hash sale de aquí solo hacia Clerk.

use sqlx::{FromRow, PgConnection};

/// Clave del `pg_try_advisory_lock` que impide dos corridas a la vez contra
/// la misma base (R24).
pub const CLAVE_DEL_BLOQUEO: i64 = 0x7472_6163_6b65_7201;

/// El vínculo guardado de un usuario.
#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct Vinculo {
    pub clerk_user_id: String,
    pub correo_enviado: Option<String>,
    pub huella_clave: Option<String>,
    pub baneado: bool,
}

/// Un usuario a comparar con Clerk: los activos, y todo el que tiene
/// vínculo (también si ya no está en `usuarios`).
#[derive(Debug, Clone)]
pub struct UsuarioParaClerk {
    pub usuario_id: i64,
    /// `None` si el vínculo apunta a un usuario que ya no existe.
    pub datos: Option<DatosDeUsuario>,
    pub vinculo: Option<Vinculo>,
}

#[derive(Clone)]
pub struct DatosDeUsuario {
    pub correo: String,
    pub hash: String,
    pub activo: bool,
}

// A mano: ni el correo ni el hash llegan a un log.
impl std::fmt::Debug for DatosDeUsuario {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DatosDeUsuario")
            .field("activo", &self.activo)
            .finish_non_exhaustive()
    }
}

#[derive(FromRow)]
struct Fila {
    usuario_id: i64,
    correo: Option<String>,
    hash: Option<String>,
    activo: Option<bool>,
    clerk_user_id: Option<String>,
    correo_enviado: Option<String>,
    huella_clave: Option<String>,
    baneado: Option<bool>,
}

impl From<Fila> for UsuarioParaClerk {
    fn from(fila: Fila) -> Self {
        let datos = match (fila.correo, fila.hash, fila.activo) {
            (Some(correo), Some(hash), Some(activo)) => Some(DatosDeUsuario {
                correo,
                hash,
                activo,
            }),
            _ => None,
        };
        let vinculo = fila.clerk_user_id.map(|clerk_user_id| Vinculo {
            clerk_user_id,
            correo_enviado: fila.correo_enviado,
            huella_clave: fila.huella_clave,
            baneado: fila.baneado.unwrap_or(false),
        });
        Self {
            usuario_id: fila.usuario_id,
            datos,
            vinculo,
        }
    }
}

const SELECCION: &str = "SELECT coalesce(u.id, v.usuario_id) AS usuario_id, \
            u.email::text AS correo, u.password_hash::text AS hash, u.activo, \
            v.clerk_user_id, v.correo_enviado::text AS correo_enviado, \
            v.huella_clave::text AS huella_clave, v.baneado \
       FROM usuarios u \
       FULL JOIN vinculos_clerk v ON v.usuario_id = u.id";

/// También las filas sin usuario: son vínculos de uno que el PHP borró.
const HEREDADA: &str = "u.origen IS DISTINCT FROM 'nativo'";

/// Toma el bloqueo de las corridas de `tracker-api clerk` en esta conexión,
/// hasta que se cierre. `false` si otra corrida lo tiene.
pub async fn tomar_bloqueo(conn: &mut PgConnection) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT pg_try_advisory_lock($1)")
        .bind(CLAVE_DEL_BLOQUEO)
        .fetch_one(conn)
        .await
}

pub async fn hay_vinculos(conn: &mut PgConnection) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM vinculos_clerk)")
        .fetch_one(conn)
        .await
}

/// Los activos y los vinculados, por id. Una ficha nativa no entra: no tiene
/// hash que copiar y su vínculo es del canal de operador (administración, R8).
pub async fn para_sincronizar(
    conn: &mut PgConnection,
) -> Result<Vec<UsuarioParaClerk>, sqlx::Error> {
    let consulta = format!(
        "{SELECCION} WHERE (u.activo OR v.usuario_id IS NOT NULL) AND {HEREDADA} ORDER BY 1"
    );
    let filas: Vec<Fila> = sqlx::query_as(sqlx::AssertSqlSafe(consulta))
        .fetch_all(conn)
        .await?;
    Ok(filas.into_iter().map(UsuarioParaClerk::from).collect())
}

/// El usuario `id`, con su vínculo si lo tiene. `None` si no existe ni
/// tiene vínculo, o si es una ficha nativa.
pub async fn uno(
    conn: &mut PgConnection,
    id: i64,
) -> Result<Option<UsuarioParaClerk>, sqlx::Error> {
    let consulta = format!("{SELECCION} WHERE coalesce(u.id, v.usuario_id) = $1 AND {HEREDADA}");
    let fila: Option<Fila> = sqlx::query_as(sqlx::AssertSqlSafe(consulta))
        .bind(id)
        .fetch_optional(conn)
        .await?;
    Ok(fila.map(UsuarioParaClerk::from))
}

/// Guarda (o reemplaza) el vínculo de `usuario_id` tal como quedó en Clerk.
pub async fn guardar(
    conn: &mut PgConnection,
    usuario_id: i64,
    vinculo: &Vinculo,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO vinculos_clerk \
             (usuario_id, clerk_user_id, correo_enviado, huella_clave, baneado, sincronizado_at) \
         VALUES ($1, $2, $3, $4, $5, now()) \
         ON CONFLICT (usuario_id) DO UPDATE \
            SET clerk_user_id = EXCLUDED.clerk_user_id, \
                correo_enviado = EXCLUDED.correo_enviado, \
                huella_clave = EXCLUDED.huella_clave, \
                baneado = EXCLUDED.baneado, \
                sincronizado_at = EXCLUDED.sincronizado_at",
    )
    .bind(usuario_id)
    .bind(&vinculo.clerk_user_id)
    .bind(&vinculo.correo_enviado)
    .bind(&vinculo.huella_clave)
    .bind(vinculo.baneado)
    .execute(conn)
    .await
    .map(|_| ())
}
