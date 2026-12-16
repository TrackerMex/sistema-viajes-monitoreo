//! El escenario de las fotografías importado a PostgreSQL, con sus usuarios
//! listos para entrar (migracion-lectura-viajes, R22 y las pruebas de las
//! rutas de lectura).
//!
//! Clientes: 1 «Transportes del Norte» y 2 «Logística Bajío» (activos) y 3
//! «Transportes Sierra Gorda» (inactivo). Usuarios, con su vínculo de Clerk
//! `user_escenario<id>`:
//! - 1 `admin@bitacora.local`: decisión `admin`;
//! - 2 `editor@bitacora.local`: decisión `monitorista`;
//! - 3 `lector@bitacora.local`: `cliente_lector` de los clientes 1 y 2;
//! - 4 `lector.bajio@bitacora.local`: `cliente_lector` del cliente 2, sin
//!   decisión (el caso `lector-un-cliente`);
//! - 5 `editor.bajio@bitacora.local`: decisión `cliente_editor`, cliente 2;
//! - 6 `sin.clientes@bitacora.local`: lector sin clientes (sin rol efectivo).

use sqlx::PgPool;
use tracker_api::importador::Modo;

use super::importador::correr_bien;
use super::maria::{self, BaseMaria};

pub const ADMIN: i64 = 1;
pub const MONITORISTA: i64 = 2;
pub const LECTOR_DOS_CLIENTES: i64 = 3;
pub const LECTOR_BAJIO: i64 = 4;
pub const EDITOR_BAJIO: i64 = 5;
pub const SIN_CLIENTES: i64 = 6;

/// El cliente de los usuarios de Bajío y el otro cliente activo.
pub const BAJIO: i64 = 2;
pub const NORTE: i64 = 1;

/// `sub` de Clerk del usuario `id`.
pub fn clerk_de(id: i64) -> String {
    format!("user_escenario{id}")
}

/// Carga el escenario en MariaDB con la fecha ancla, lo importa completo a
/// `pool` y prepara a los usuarios: vínculo de Clerk para los seis y las
/// decisiones de rol de `admin`, `monitorista` y `cliente_editor`.
pub async fn escenario(pool: &PgPool) {
    let base = BaseMaria::en_fecha_ancla(maria::CON_ESCENARIO).await;
    correr_bien(Modo::Completo, pool, &base).await;
    drop(base);
    sqlx::raw_sql(
        "INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) \
         SELECT id, 'user_escenario' || id FROM usuarios WHERE id BETWEEN 1 AND 6; \
         INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
         SELECT id, d.rol::rol_usuario, role, 'Prueba de lectura' \
           FROM usuarios \
           JOIN (VALUES (1, 'admin'), (2, 'monitorista'), (5, 'cliente_editor')) \
                AS d (usuario, rol) ON d.usuario = usuarios.id;",
    )
    .execute(pool)
    .await
    .expect("no se pudieron preparar los usuarios del escenario");
}
