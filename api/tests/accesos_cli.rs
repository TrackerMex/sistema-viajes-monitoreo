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

// ── R9 y R10: `tracker-api accesos` ─────────────────────────────────────

use std::time::Duration;

use comun::importador::{binario, todo};

/// Hash que no debe salir nunca en la salida (R9).
const HASH_MARCADOR: &str = "hash-marcador-que-nunca-se-imprime";

/// Usuarios de las pruebas de la línea de comandos.
const USUARIOS_CLI: &str = "
INSERT INTO clientes (id, nombre, slug, activo) VALUES
  (1, 'Transportes del Norte', 'tn', true),
  (2, 'Logística Bajío', 'lb', true),
  (3, 'Sierra Gorda', 'sg', false);
INSERT INTO usuarios (id, email, password_hash, nombre, role, activo) VALUES
  (1, 'admin@example.com',   'hash-marcador-que-nunca-se-imprime', 'Administrador',  'admin',  true),
  (2, 'editor@example.com',  'hash-marcador-que-nunca-se-imprime', 'Editor Norte',   'editor', true),
  (3, 'lector@example.com',  'hash-marcador-que-nunca-se-imprime', 'Lector Dos',     'lector', true),
  (4, 'baja@example.com',    'hash-marcador-que-nunca-se-imprime', 'Dado de Baja',   'lector', false),
  (5, 'sinclie@example.com', 'hash-marcador-que-nunca-se-imprime', 'Sin Clientes',   'lector', true),
  (6, 'sierra@example.com',  'hash-marcador-que-nunca-se-imprime', 'Solo Inactivo',  'editor', true);
INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES
  (2, 1), (3, 2), (3, 1), (4, 1), (6, 3);
INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por, decidido_at)
VALUES (1, 'admin', 'admin', 'Ana Revisora', '2026-12-15 18:00:00+00');
";

fn accesos(pool: &PgPool, argumentos: &[&str]) -> std::process::Output {
    let url = comun::url_postgres_de(pool);
    let mut todos = vec!["accesos"];
    todos.extend_from_slice(argumentos);
    binario(&todos, &[("DATABASE_URL", &url)], Duration::from_secs(30))
}

fn salida(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Las filas de `accesos lista` sin el encabezado, como columnas.
fn filas_de(output: &std::process::Output) -> Vec<Vec<String>> {
    salida(output)
        .lines()
        .skip(1)
        .map(|linea| linea.split('\t').map(str::to_owned).collect())
        .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_lista_una_fila_por_usuario_ordenada_por_id(pool: PgPool) {
    sqlx::raw_sql(USUARIOS_CLI).execute(&pool).await.unwrap();

    let output = accesos(&pool, &["lista"]);

    assert!(output.status.success(), "{}", todo(&output));
    let encabezado = salida(&output)
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned();
    assert_eq!(
        encabezado,
        "id\tnombre\tcorreo\trol_legacy\trol\torigen\tclientes"
    );
    let esperado: Vec<Vec<&str>> = vec![
        vec![
            "1",
            "Administrador",
            "admin@example.com",
            "admin",
            "admin",
            "decision 2026-12-15 Ana Revisora",
            "-",
        ],
        vec![
            "2",
            "Editor Norte",
            "editor@example.com",
            "editor",
            "pendiente",
            "editor_legacy",
            "Transportes del Norte",
        ],
        vec![
            "3",
            "Lector Dos",
            "lector@example.com",
            "lector",
            "cliente_lector",
            "automatico",
            "Logística Bajío, Transportes del Norte",
        ],
        vec![
            "4",
            "Dado de Baja",
            "baja@example.com",
            "lector",
            "inactivo",
            "-",
            "Transportes del Norte",
        ],
        vec![
            "5",
            "Sin Clientes",
            "sinclie@example.com",
            "lector",
            "pendiente",
            "lector_sin_clientes",
            "-",
        ],
        vec![
            "6",
            "Solo Inactivo",
            "sierra@example.com",
            "editor",
            "pendiente",
            "editor_legacy",
            "-",
        ],
    ];
    assert_eq!(filas_de(&output), esperado);
    assert!(
        !todo(&output).contains(HASH_MARCADOR),
        "se imprimió el hash"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_con_pendientes_solo_salen_los_pendientes_de_revision(pool: PgPool) {
    sqlx::raw_sql(USUARIOS_CLI).execute(&pool).await.unwrap();

    let output = accesos(&pool, &["lista", "--pendientes"]);

    assert!(output.status.success(), "{}", todo(&output));
    let ids: Vec<String> = filas_de(&output)
        .into_iter()
        .map(|f| f[0].clone())
        .collect();
    assert_eq!(ids, ["2", "5", "6"]);
    assert!(!todo(&output).contains(HASH_MARCADOR));
}

#[test]
fn r9_argumentos_invalidos_terminan_con_1_y_el_uso_sin_conectarse() {
    for argumentos in [
        vec!["accesos"],
        vec!["accesos", "lista", "--pendiente"],
        vec!["accesos", "lista", "--pendientes", "--pendientes"],
        vec!["accesos", "lista", "extra"],
        vec!["accesos", "borrar"],
    ] {
        // Sin DATABASE_URL: si leyera el entorno o se conectara, el mensaje
        // hablaría de la variable.
        let output = binario(&argumentos, &[], Duration::from_secs(10));
        assert_eq!(
            output.status.code(),
            Some(1),
            "{argumentos:?}: {}",
            todo(&output)
        );
        let texto = todo(&output);
        assert!(texto.contains("uso:"), "{argumentos:?}: {texto}");
        assert!(!texto.contains("DATABASE_URL"), "{argumentos:?}: {texto}");
    }
}

/// (rol, rol legacy al decidir, por, nota, decidido hace menos de 1 min)
type Decision = (String, String, String, Option<String>, bool);

async fn decisiones(pool: &PgPool) -> Vec<(i64, Decision)> {
    let filas: Vec<(i64, String, String, String, Option<String>, bool)> = sqlx::query_as(
        "SELECT usuario_id, rol::text, rol_legacy_al_decidir::text, decidido_por::text, \
                nota::text, decidido_at > now() - interval '1 minute' \
           FROM decisiones_rol ORDER BY usuario_id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    filas
        .into_iter()
        .map(|(id, rol, legacy, por, nota, reciente)| (id, (rol, legacy, por, nota, reciente)))
        .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_asignar_guarda_la_decision_con_el_rol_legacy_de_hoy(pool: PgPool) {
    sqlx::raw_sql(USUARIOS_CLI).execute(&pool).await.unwrap();

    let output = accesos(
        &pool,
        &[
            "asignar",
            "2",
            "cliente_editor",
            "--por",
            "Ana Revisora",
            "--nota",
            "Captura viajes en el Planificador",
        ],
    );

    assert!(output.status.success(), "{}", todo(&output));
    let texto = salida(&output);
    assert!(
        texto.contains("antes: pendiente (editor_legacy)"),
        "{texto}"
    );
    assert!(texto.contains("después: cliente_editor"), "{texto}");
    let guardadas = decisiones(&pool).await;
    let de_2 = guardadas
        .iter()
        .find(|(id, _)| *id == 2)
        .map(|(_, d)| d.clone());
    assert_eq!(
        de_2,
        Some((
            "cliente_editor".to_owned(),
            "editor".to_owned(),
            "Ana Revisora".to_owned(),
            Some("Captura viajes en el Planificador".to_owned()),
            true
        ))
    );
    assert!(!todo(&output).contains(HASH_MARCADOR));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_asignar_reemplaza_la_decision_anterior(pool: PgPool) {
    sqlx::raw_sql(USUARIOS_CLI).execute(&pool).await.unwrap();
    let por = "x".repeat(100);
    let nota = "n".repeat(500);

    let output = accesos(
        &pool,
        &[
            "asignar",
            "1",
            "monitorista",
            "--nota",
            &nota,
            "--por",
            &por,
        ],
    );

    assert!(output.status.success(), "{}", todo(&output));
    let texto = salida(&output);
    assert!(texto.contains("antes: admin"), "{texto}");
    assert!(texto.contains("después: monitorista"), "{texto}");
    let guardadas = decisiones(&pool).await;
    assert_eq!(
        guardadas,
        vec![(
            1,
            (
                "monitorista".to_owned(),
                "admin".to_owned(),
                por,
                Some(nota),
                true
            )
        )]
    );
}

#[test]
fn r10_argumentos_invalidos_terminan_con_1_y_el_uso_sin_conectarse() {
    let por_largo = "x".repeat(101);
    let nota_larga = "n".repeat(501);
    for argumentos in [
        vec!["accesos", "asignar", "2", "supervisor", "--por", "Ana"],
        vec!["accesos", "asignar", "2", "cliente_editor"],
        vec!["accesos", "asignar", "2", "cliente_editor", "--por", "  "],
        vec![
            "accesos",
            "asignar",
            "2",
            "cliente_editor",
            "--por",
            &por_largo,
        ],
        vec![
            "accesos",
            "asignar",
            "2",
            "cliente_editor",
            "--por",
            "Ana",
            "--nota",
            &nota_larga,
        ],
        vec![
            "accesos",
            "asignar",
            "2",
            "cliente_editor",
            "--por",
            "Ana",
            "sobra",
        ],
        vec![
            "accesos",
            "asignar",
            "dos",
            "cliente_editor",
            "--por",
            "Ana",
        ],
        vec![
            "accesos",
            "asignar",
            "2",
            "cliente_editor",
            "--por",
            "Ana",
            "--por",
            "Bea",
        ],
        vec!["accesos", "asignar", "2", "cliente_editor", "--por"],
        vec!["accesos", "asignar", "2"],
    ] {
        let output = binario(&argumentos, &[], Duration::from_secs(10));
        assert_eq!(
            output.status.code(),
            Some(1),
            "{argumentos:?}: {}",
            todo(&output)
        );
        let texto = todo(&output);
        assert!(texto.contains("uso:"), "{argumentos:?}: {texto}");
        assert!(!texto.contains("DATABASE_URL"), "{argumentos:?}: {texto}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_usuario_inexistente_inactivo_o_cliente_sin_clientes_termina_con_2(pool: PgPool) {
    sqlx::raw_sql(USUARIOS_CLI).execute(&pool).await.unwrap();
    let antes = decisiones(&pool).await;

    for (id, rol, se_espera) in [
        ("99", "monitorista", "no existe"),
        ("4", "cliente_lector", "inactivo"),
        // Solo tiene un cliente inactivo.
        ("6", "cliente_lector", "clientes"),
        ("5", "cliente_editor", "clientes"),
    ] {
        let output = accesos(&pool, &["asignar", id, rol, "--por", "Ana"]);
        assert_eq!(output.status.code(), Some(2), "{id}: {}", todo(&output));
        assert!(todo(&output).contains(se_espera), "{id}: {}", todo(&output));
    }
    assert_eq!(decisiones(&pool).await, antes, "la base cambió");

    // Un rol de monitoreo no pide clientes.
    let output = accesos(&pool, &["asignar", "5", "monitorista", "--por", "Ana"]);
    assert!(output.status.success(), "{}", todo(&output));
}
