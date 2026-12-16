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

// ── migracion-administracion: el operador y los admin (R9, R12, R14, R16, R17) ──

use serde_json::{Value, json};

async fn fase(pool: &PgPool, encendida: bool) {
    sqlx::query("SELECT tracker_cambiar_fase($1, 'prueba')")
        .bind(encendida)
        .execute(pool)
        .await
        .unwrap();
}

/// `USUARIOS_CLI` con la escritura encendida, el admin 1 vinculado y otro
/// admin, el 7, en el estado que diga la prueba.
async fn con_dos_admin(pool: &PgPool, activo: bool, vinculado: bool, baneado: bool) {
    sqlx::raw_sql(USUARIOS_CLI).execute(pool).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO usuarios (id, email, password_hash, nombre, role, activo) VALUES
           (7, 'admin2@example.com', 'hash-marcador-que-nunca-se-imprime', 'Segundo', 'editor', true);
         INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por)
         VALUES (7, 'admin', 'editor', 'prueba');
         INSERT INTO vinculos_clerk (usuario_id, clerk_user_id)
         VALUES (1, 'user_2uno'), (7, 'user_2siete');",
    )
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("UPDATE usuarios SET activo = $1 WHERE id = 7")
        .bind(activo)
        .execute(pool)
        .await
        .unwrap();
    if vinculado {
        sqlx::query("UPDATE vinculos_clerk SET baneado = $1 WHERE usuario_id = 7")
            .bind(baneado)
            .execute(pool)
            .await
            .unwrap();
    } else {
        sqlx::query("DELETE FROM vinculos_clerk WHERE usuario_id = 7")
            .execute(pool)
            .await
            .unwrap();
    }
    fase(pool, true).await;
}

/// (acción, entidad_id, actor_id, actor_nombre, antes, después, motivo)
type Evento = (
    String,
    i64,
    Option<i64>,
    String,
    Value,
    Value,
    Option<String>,
);

async fn eventos(pool: &PgPool) -> Vec<Evento> {
    sqlx::query(
        "SELECT accion, entidad_id, actor_id, actor_nombre, antes::text AS antes, \
                despues::text AS despues, motivo \
           FROM bitacora_eventos WHERE entidad = 'usuario' ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
    .iter()
    .map(|fila| {
        let json = |columna| serde_json::from_str(&fila.get::<String, _>(columna)).unwrap();
        (
            fila.get("accion"),
            fila.get("entidad_id"),
            fila.get("actor_id"),
            fila.get("actor_nombre"),
            json("antes"),
            json("despues"),
            fila.get("motivo"),
        )
    })
    .collect()
}

fn evento(accion: &str, id: i64, antes: Value, despues: Value, motivo: Option<&str>) -> Evento {
    (
        accion.to_owned(),
        id,
        None,
        "Operador: Ana".to_owned(),
        antes,
        despues,
        motivo.map(str::to_owned),
    )
}

/// (activo, rol efectivo) de un usuario.
async fn acceso(pool: &PgPool, id: i64) -> (bool, Option<String>) {
    sqlx::query_as("SELECT activo, rol_efectivo::text FROM accesos_efectivos WHERE usuario_id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Corre la orden con `--por Ana` y exige su código y su texto.
fn exigir(pool: &PgPool, argumentos: &[&str], codigo: i32, se_espera: &str) {
    let mut todos = argumentos.to_vec();
    todos.extend(["--por", "Ana"]);
    let output = accesos(pool, &todos);
    let texto = todo(&output);
    assert_eq!(
        output.status.code(),
        Some(codigo),
        "{argumentos:?}: {texto}"
    );
    assert!(texto.contains(se_espera), "{argumentos:?}: {texto}");
    assert!(!texto.contains(HASH_MARCADOR), "{texto}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_r16_asignar_deja_un_evento_con_el_operador_y_la_nota(pool: PgPool) {
    sqlx::raw_sql(USUARIOS_CLI).execute(&pool).await.unwrap();
    let editor = ["asignar", "2", "cliente_editor", "--nota", "Captura viajes"];
    exigir(&pool, &editor, 0, "después: cliente_editor");
    // La misma decisión otra vez no es un cambio de rol.
    exigir(&pool, &editor, 0, "después: cliente_editor");
    exigir(&pool, &["asignar", "2", "admin"], 0, "después: admin");
    // Un intento rechazado tampoco deja evento.
    exigir(&pool, &["asignar", "5", "cliente_lector"], 2, "clientes");

    assert_eq!(
        eventos(&pool).await,
        [
            evento(
                "rol_cambiado",
                2,
                json!({"rol": null, "origen": null}),
                json!({"rol": "cliente_editor", "origen": "decision"}),
                Some("Captura viajes"),
            ),
            evento(
                "rol_cambiado",
                2,
                json!({"rol": "cliente_editor", "origen": "decision"}),
                json!({"rol": "admin", "origen": "decision"}),
                None,
            ),
        ]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_si_la_auditoria_falla_el_rol_y_el_estado_no_cambian(pool: PgPool) {
    con_dos_admin(&pool, true, true, false).await;
    sqlx::raw_sql("ALTER TABLE bitacora_eventos ADD CHECK (entidad <> 'usuario')")
        .execute(&pool)
        .await
        .unwrap();
    let antes = decisiones(&pool).await;
    exigir(&pool, &["asignar", "2", "monitorista"], 1, "PostgreSQL");
    exigir(&pool, &["desactivar", "7"], 1, "PostgreSQL");
    assert_eq!(decisiones(&pool).await, antes);
    assert_eq!(acceso(&pool, 7).await, (true, Some("admin".to_owned())));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_el_primer_admin_se_decide_antes_de_encender_la_escritura(pool: PgPool) {
    sqlx::raw_sql(USUARIOS_CLI).execute(&pool).await.unwrap();
    // Sin ningún admin con acceso no hay último admin que proteger.
    exigir(&pool, &["asignar", "1", "monitorista"], 0, "monitorista");
    exigir(&pool, &["asignar", "1", "admin"], 0, "después: admin");
    sqlx::query("INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) VALUES (1, 'user_2uno')")
        .execute(&pool)
        .await
        .unwrap();
    // Ya vinculado, sí: también con la escritura apagada.
    exigir(&pool, &["asignar", "1", "monitorista"], 2, "único admin");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_con_otro_admin_inactivo_no_se_quita_el_ultimo(pool: PgPool) {
    con_dos_admin(&pool, false, true, false).await;
    el_admin_1_es_el_ultimo(&pool).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_con_otro_admin_sin_vinculo_no_se_quita_el_ultimo(pool: PgPool) {
    con_dos_admin(&pool, true, false, false).await;
    el_admin_1_es_el_ultimo(&pool).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_con_otro_admin_baneado_no_se_quita_el_ultimo(pool: PgPool) {
    con_dos_admin(&pool, true, true, true).await;
    el_admin_1_es_el_ultimo(&pool).await;
}

async fn el_admin_1_es_el_ultimo(pool: &PgPool) {
    let antes = decisiones(pool).await;
    exigir(pool, &["asignar", "1", "monitorista"], 2, "único admin");
    exigir(pool, &["desactivar", "1"], 2, "único admin");
    // Volver a decidir que es admin no le quita nada.
    exigir(pool, &["asignar", "1", "admin"], 0, "después: admin");
    assert_eq!(acceso(pool, 1).await, (true, Some("admin".to_owned())));
    assert_eq!(decisiones(pool).await.len(), antes.len());
    assert_eq!(eventos(pool).await, []);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_dos_comandos_a_la_vez_no_dejan_tracker_sin_admin(pool: PgPool) {
    con_dos_admin(&pool, true, true, false).await;
    // Los dos esperan el bloqueo administrativo antes de leer nada.
    let mut pausa = pool.begin().await.unwrap();
    sqlx::query("SELECT tracker_bloquear_administracion()")
        .execute(&mut *pausa)
        .await
        .unwrap();
    let lanzar = |argumentos: &'static [&'static str]| {
        let pool = pool.clone();
        tokio::task::spawn_blocking(move || accesos(&pool, argumentos))
    };
    let rol = lanzar(&["asignar", "1", "monitorista", "--por", "Ana"]);
    let baja = lanzar(&["desactivar", "7", "--por", "Bea"]);
    let mut esperando = 0_i64;
    for _ in 0..400 {
        esperando = sqlx::query_scalar(
            "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND NOT granted \
                AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        if esperando == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(esperando, 2, "los comandos no esperan el bloqueo");
    pausa.rollback().await.unwrap();

    let (rol, baja) = (rol.await.unwrap(), baja.await.unwrap());
    let mut codigos = [rol.status.code(), baja.status.code()];
    codigos.sort_unstable();
    assert_eq!(
        codigos,
        [Some(0), Some(2)],
        "{}\n{}",
        todo(&rol),
        todo(&baja)
    );
    let quedan: i64 =
        sqlx::query_scalar("SELECT count(*) FROM accesos_efectivos WHERE rol_efectivo = 'admin'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(quedan, 1);
    assert_eq!(eventos(&pool).await.len(), 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_r12_el_operador_da_de_baja_y_reactiva_a_un_admin(pool: PgPool) {
    con_dos_admin(&pool, true, true, false).await;
    let rol: &str = "SELECT rol::text FROM tracker_acceso_por_clerk('user_2siete')";

    let baja = ["desactivar", "7", "--nota", "Dejó la empresa"];
    exigir(&pool, &baja, 0, "después: inactivo");
    exigir(&pool, &baja, 0, "sin cambios");
    assert_eq!(acceso(&pool, 7).await, (false, None));
    let sin_acceso: Option<Option<String>> =
        sqlx::query_scalar(rol).fetch_optional(&pool).await.unwrap();
    assert_eq!(sin_acceso.flatten(), None);

    exigir(&pool, &["reactivar", "7"], 0, "después: admin");
    exigir(&pool, &["reactivar", "7"], 0, "sin cambios");
    assert_eq!(acceso(&pool, 7).await, (true, Some("admin".to_owned())));
    let vinculo: String =
        sqlx::query_scalar("SELECT clerk_user_id FROM vinculos_clerk WHERE usuario_id = 7")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(vinculo, "user_2siete");
    assert_eq!(
        eventos(&pool).await,
        [
            evento(
                "usuario_desactivado",
                7,
                json!({"activo": true}),
                json!({"activo": false}),
                Some("Dejó la empresa"),
            ),
            evento(
                "usuario_reactivado",
                7,
                json!({"activo": false}),
                json!({"activo": true}),
                None,
            ),
        ]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_el_operador_solo_cambia_el_estado_de_un_admin(pool: PgPool) {
    con_dos_admin(&pool, true, true, false).await;
    for id in ["3", "4"] {
        for orden in ["desactivar", "reactivar"] {
            exigir(&pool, &[orden, id], 2, "no es admin");
        }
    }
    exigir(&pool, &["desactivar", "99"], 2, "no existe");
    assert_eq!(eventos(&pool).await, []);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_el_estado_de_un_admin_solo_cambia_con_la_escritura_encendida(pool: PgPool) {
    con_dos_admin(&pool, true, true, false).await;
    fase(&pool, false).await;
    for orden in ["desactivar", "reactivar"] {
        exigir(&pool, &[orden, "7"], 5, "solo lectura");
    }
    let mut cambio = pool.begin().await.unwrap();
    sqlx::query("SELECT tracker_cambiar_fase(true, 'prueba')")
        .execute(&mut *cambio)
        .await
        .unwrap();
    exigir(&pool, &["desactivar", "7"], 4, "cambio de fase en curso");
    cambio.rollback().await.unwrap();
    assert_eq!(acceso(&pool, 7).await, (true, Some("admin".to_owned())));
    assert_eq!(eventos(&pool).await, []);
}

#[test]
fn r9_argumentos_de_estado_invalidos_terminan_con_1_y_el_uso_sin_conectarse() {
    for argumentos in [
        vec!["accesos", "desactivar"],
        vec!["accesos", "desactivar", "7"],
        vec!["accesos", "desactivar", "0", "--por", "Ana"],
        vec!["accesos", "desactivar", "7", "--por", " "],
        vec!["accesos", "desactivar", "7", "admin", "--por", "Ana"],
        vec!["accesos", "reactivar", "siete", "--por", "Ana"],
        vec!["accesos", "reactivar", "7", "--por", "Ana", "--por", "Bea"],
    ] {
        let output = binario(&argumentos, &[], Duration::from_secs(10));
        let texto = todo(&output);
        assert_eq!(output.status.code(), Some(1), "{argumentos:?}: {texto}");
        assert!(texto.contains("uso:"), "{argumentos:?}: {texto}");
        assert!(!texto.contains("DATABASE_URL"), "{argumentos:?}: {texto}");
    }
}
