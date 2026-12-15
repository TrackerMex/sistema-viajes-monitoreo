//! Rol efectivo y `tracker-api accesos` (specs/migracion-auth-roles, R8–R10).
//!
//! Necesita la base PostgreSQL de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use sqlx::{PgPool, Row};

/// Datos de los casos de R8, directo en PostgreSQL (sin importar):
/// - cliente 1 activo y cliente 2 inactivo;
/// - un usuario por caso, con su rol legacy, sus clientes y su decisión.
const CASOS_R8: &str = "
INSERT INTO clientes (id, nombre, slug, activo) VALUES
  (1, 'Cliente Activo', 'activo', true),
  (2, 'Cliente Inactivo', 'inactivo', false);
INSERT INTO usuarios (id, email, password_hash, nombre, role, activo) VALUES
  (1,  'u1@example.com',  'x', 'Admin sin decisión',             'admin',  true),
  (2,  'u2@example.com',  'x', 'Editor sin decisión',            'editor', true),
  (3,  'u3@example.com',  'x', 'Lector con cliente',             'lector', true),
  (4,  'u4@example.com',  'x', 'Lector con cliente inactivo',    'lector', true),
  (5,  'u5@example.com',  'x', 'Lector sin clientes',            'lector', true),
  (6,  'u6@example.com',  'x', 'Lector inactivo',                'lector', false),
  (7,  'u7@example.com',  'x', 'Editor con decisión',            'editor', true),
  (8,  'u8@example.com',  'x', 'Admin con decisión',             'admin',  true),
  (9,  'u9@example.com',  'x', 'Ascendido en el PHP',            'editor', true),
  (10, 'u10@example.com', 'x', 'Lector con decisión vieja',      'lector', true),
  (11, 'u11@example.com', 'x', 'Lector decidido monitorista',    'lector', true),
  (12, 'u12@example.com', 'x', 'Inactivo con decisión',          'editor', false),
  (13, 'u13@example.com', 'x', 'Admin decidido, ahora editor',   'editor', true);
INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES
  (3, 1), (4, 2), (6, 1), (7, 1), (10, 1), (11, 1), (12, 1), (13, 1);
INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) VALUES
  (7,  'cliente_editor', 'editor', 'prueba'),
  (8,  'admin',          'admin',  'prueba'),
  (9,  'cliente_editor', 'lector', 'prueba'),
  (10, 'monitorista',    'admin',  'prueba'),
  (11, 'monitorista',    'lector', 'prueba'),
  (12, 'cliente_editor', 'editor', 'prueba'),
  (13, 'monitorista',    'admin',  'prueba'),
  -- Una decisión sin usuario (dado de baja del todo en el PHP) no hace nada.
  (99, 'admin',          'admin',  'prueba');
";

/// (usuario, activo, rol efectivo, origen, motivo)
type Acceso = (i64, bool, Option<String>, Option<String>, Option<String>);

fn caso(
    id: i64,
    activo: bool,
    rol: Option<&str>,
    origen: Option<&str>,
    motivo: Option<&str>,
) -> Acceso {
    (
        id,
        activo,
        rol.map(str::to_owned),
        origen.map(str::to_owned),
        motivo.map(str::to_owned),
    )
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_el_rol_efectivo_sigue_las_tres_reglas_en_orden(pool: PgPool) {
    sqlx::raw_sql(CASOS_R8).execute(&pool).await.unwrap();

    let obtenidos: Vec<Acceso> = sqlx::query_as(
        "SELECT usuario_id, activo, rol_efectivo::text, origen, motivo \
           FROM accesos_efectivos ORDER BY usuario_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    let esperados = vec![
        // Regla 3: ningún admin ni editor legacy recibe rol sin decisión.
        caso(1, true, None, None, Some("admin_legacy")),
        caso(2, true, None, None, Some("editor_legacy")),
        // Regla 2: lector con al menos un cliente activo.
        caso(3, true, Some("cliente_lector"), Some("automatico"), None),
        caso(4, true, None, None, Some("lector_sin_clientes")),
        caso(5, true, None, None, Some("lector_sin_clientes")),
        // Un usuario inactivo no tiene rol efectivo.
        caso(6, false, None, None, None),
        // Regla 1: decisión con el mismo rol legacy de hoy.
        caso(7, true, Some("cliente_editor"), Some("decision"), None),
        caso(8, true, Some("admin"), Some("decision"), None),
        // La decisión dejó de valer: el rol legacy cambió en el PHP.
        caso(9, true, None, None, Some("rol_legacy_cambio")),
        // Dejó de valer, pero la regla 2 le da cliente_lector.
        caso(10, true, Some("cliente_lector"), Some("automatico"), None),
        // La decisión manda sobre la regla 2.
        caso(11, true, Some("monitorista"), Some("decision"), None),
        caso(12, false, None, None, None),
        caso(13, true, None, None, Some("rol_legacy_cambio")),
    ];
    assert_eq!(obtenidos, esperados);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_rls_y_la_busqueda_por_clerk_usan_el_mismo_rol_efectivo(pool: PgPool) {
    sqlx::raw_sql(CASOS_R8).execute(&pool).await.unwrap();
    let vista: Vec<(i64, Option<String>)> = sqlx::query_as(
        "SELECT usuario_id, rol_efectivo::text FROM accesos_efectivos ORDER BY usuario_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(!vista.is_empty());

    for (id, rol) in vista {
        // RLS: la función que leen las políticas, con el usuario fijado.
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SELECT set_config('tracker.usuario_id', $1, true)")
            .bind(id.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        let de_rls: Option<String> = sqlx::query_scalar("SELECT tracker_rol_actual()::text")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        tx.rollback().await.unwrap();
        assert_eq!(de_rls, rol, "tracker_rol_actual() del usuario {id}");

        // La búsqueda del extractor, con un vínculo de Clerk.
        let clerk = format!("user_prueba{id}");
        sqlx::query("INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) VALUES ($1, $2)")
            .bind(id)
            .bind(&clerk)
            .execute(&pool)
            .await
            .unwrap();
        let fila = sqlx::query("SELECT usuario_id, rol::text FROM tracker_acceso_por_clerk($1)")
            .bind(&clerk)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(fila.get::<i64, _>(0), id);
        assert_eq!(
            fila.get::<Option<String>, _>(1),
            rol,
            "tracker_acceso_por_clerk del usuario {id}"
        );
    }
}
