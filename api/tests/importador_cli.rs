//! `tracker-api importar`: invocación, configuración, errores de conexión y
//! corridas simultáneas (R1, R2, R3, R24). Ejecutan el binario; R3 a media
//! corrida usa la función de biblioteca.
//!
//! Necesitan las bases de compose.dev.yml arriba (ver AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::net::TcpListener;
use std::time::Duration;

use comun::importador::{binario, correr, correr_bien, filas, todo};
use comun::maria::{self, BaseMaria};
use comun::url_postgres_de;
use sqlx::{Connection, PgConnection, PgPool};
use tracker_api::importador::{CLAVE_BLOQUEO, Modo, USO};

const LIMITE: Duration = Duration::from_secs(120);

/// Una contraseña que no debe aparecer en ninguna salida.
const CLAVE_MARCADA: &str = "clave-marcada-9x7";

/// Un puerto local que escucha pero no responde: si el binario se conectara,
/// quedaría una conexión pendiente en `accept`.
fn puerto_espia() -> (TcpListener, u16) {
    let espia = TcpListener::bind("127.0.0.1:0").unwrap();
    espia.set_nonblocking(true).unwrap();
    let puerto = espia.local_addr().unwrap().port();
    (espia, puerto)
}

fn sin_conexiones(espia: &TcpListener) {
    assert!(
        espia.accept().is_err(),
        "el binario se conectó a una base antes de validar la configuración"
    );
}

fn url_espia(esquema: &str, puerto: u16) -> String {
    maria::url(
        esquema,
        "usuario",
        CLAVE_MARCADA,
        "127.0.0.1",
        puerto,
        "base",
    )
}

/// Termina con 1, nombra `variable`, no repite la contraseña y no se conecta.
fn falla_por_variable(argumentos: &[&str], variables: &[(&str, &str)], variable: &str) {
    let salida = binario(argumentos, variables, LIMITE);
    let texto = todo(&salida);
    assert_eq!(salida.status.code(), Some(1), "{texto}");
    assert!(texto.contains(variable), "no nombra {variable}: {texto}");
    assert!(!texto.contains(CLAVE_MARCADA), "repite la URL: {texto}");
}

// ── R2 ──────────────────────────────────────────────────────────────────

#[test]
fn r2_sin_legacy_database_url_termina_con_1_sin_conectarse() {
    let (espia, puerto) = puerto_espia();
    let destino = url_espia("postgres", puerto);
    falla_por_variable(
        &["importar", "completo"],
        &[("DATABASE_URL", &destino)],
        "LEGACY_DATABASE_URL",
    );
    sin_conexiones(&espia);
}

#[test]
fn r2_sin_database_url_termina_con_1_sin_conectarse() {
    let (espia, puerto) = puerto_espia();
    let origen = url_espia("mysql", puerto);
    falla_por_variable(
        &["importar", "incremental"],
        &[("LEGACY_DATABASE_URL", &origen)],
        "DATABASE_URL",
    );
    sin_conexiones(&espia);
}

#[test]
fn r2_variables_vacias_cuentan_como_faltantes() {
    let (espia, puerto) = puerto_espia();
    let destino = url_espia("postgres", puerto);
    let origen = url_espia("mysql", puerto);
    falla_por_variable(
        &["importar", "completo"],
        &[("DATABASE_URL", &destino), ("LEGACY_DATABASE_URL", "   ")],
        "LEGACY_DATABASE_URL",
    );
    falla_por_variable(
        &["importar", "completo"],
        &[("DATABASE_URL", ""), ("LEGACY_DATABASE_URL", &origen)],
        "DATABASE_URL",
    );
    sin_conexiones(&espia);
}

#[test]
fn r2_url_con_esquema_equivocado_termina_con_1_sin_repetir_el_valor() {
    let (espia, puerto) = puerto_espia();
    let destino = url_espia("postgres", puerto);
    let origen = url_espia("mysql", puerto);
    // Las dos URL intercambiadas: cada una con el esquema de la otra base.
    falla_por_variable(
        &["importar", "completo"],
        &[
            ("DATABASE_URL", &destino),
            ("LEGACY_DATABASE_URL", &destino),
        ],
        "LEGACY_DATABASE_URL",
    );
    falla_por_variable(
        &["importar", "completo"],
        &[("DATABASE_URL", &origen), ("LEGACY_DATABASE_URL", &origen)],
        "DATABASE_URL",
    );
    sin_conexiones(&espia);
}

#[test]
fn r2_acepta_mariadb_y_postgresql_como_esquemas() {
    use tracker_api::config::ConfigImportador;
    let variables = [
        (
            "DATABASE_URL",
            maria::url("postgresql", "u", "c", "localhost", 5433, "b"),
        ),
        (
            "LEGACY_DATABASE_URL",
            maria::url("mariadb", "u", "c", "localhost", 3307, "b"),
        ),
    ];
    let leer = |nombre: &str| {
        variables
            .iter()
            .find(|(clave, _)| *clave == nombre)
            .map(|(_, valor)| valor.clone())
    };
    assert!(ConfigImportador::desde(leer).is_ok());
}

#[test]
fn r2_modo_u_opcion_invalidos_muestran_el_uso_y_terminan_con_1() {
    let (espia, puerto) = puerto_espia();
    let destino = url_espia("postgres", puerto);
    let origen = url_espia("mysql", puerto);
    let variables = [
        ("DATABASE_URL", destino.as_str()),
        ("LEGACY_DATABASE_URL", origen.as_str()),
    ];
    let casos: [&[&str]; 7] = [
        &["importar"],
        &["importar", "todo"],
        &["importar", "completo", "incremental"],
        &["importar", "completo", "--reporte"],
        &[
            "importar",
            "completo",
            "--reporte",
            "/no/existe/esta/carpeta/r.json",
        ],
        &["importar", "completo", "--rapido"],
        &["exportar"],
    ];
    for argumentos in casos {
        let salida = binario(argumentos, &variables, LIMITE);
        let texto = todo(&salida);
        assert_eq!(salida.status.code(), Some(1), "{argumentos:?}: {texto}");
        assert!(
            texto.contains(USO),
            "{argumentos:?} no muestra el uso: {texto}"
        );
        assert!(!texto.contains(CLAVE_MARCADA), "{texto}");
    }
    sin_conexiones(&espia);
}

#[test]
fn r2_el_servidor_sin_subcomando_no_pide_legacy_database_url() {
    let puerto = {
        let libre = TcpListener::bind("127.0.0.1:0").unwrap();
        libre.local_addr().unwrap().port()
    };
    let direccion = format!("127.0.0.1:{puerto}");
    // Desde migracion-auth-roles (R5) el servidor no arranca sin las dos
    // variables de Clerk; el JWKS no se pide al arrancar, así que el emisor
    // no tiene que existir.
    let mut servidor = std::process::Command::new(env!("CARGO_BIN_EXE_tracker-api"))
        .env_clear()
        .env("DATABASE_URL", std::env::var("DATABASE_URL").unwrap())
        .env("CLERK_ISSUER", "https://clerk.example.com")
        .env("CLERK_AUTHORIZED_PARTIES", "http://localhost:5173")
        .env("API_ADDR", &direccion)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut escucha = false;
    for _ in 0..100 {
        if std::net::TcpStream::connect(&direccion).is_ok() {
            escucha = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = servidor.kill();
    let _ = servidor.wait();
    assert!(escucha, "el servidor no arrancó sin LEGACY_DATABASE_URL");
}

// ── R1 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_importar_completo_e_incremental_terminan_con_0_sin_abrir_el_servidor(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let destino = url_postgres_de(&pool);
    let origen = base.url_lector();
    let variables = [
        ("DATABASE_URL", destino.as_str()),
        ("LEGACY_DATABASE_URL", origen.as_str()),
    ];

    for modo in ["completo", "incremental"] {
        // `binario` falla si el proceso no termina solo: el servidor HTTP no
        // termina nunca.
        let salida = binario(&["importar", modo], &variables, LIMITE);
        let texto = todo(&salida);
        assert_eq!(salida.status.code(), Some(0), "{modo}: {texto}");
        let stdout = String::from_utf8_lossy(&salida.stdout);
        assert!(stdout.contains("resultado: código 0"), "{stdout}");
        assert!(
            stdout.lines().any(|l| l.starts_with("viaje_tramos ")),
            "falta la línea por tabla: {stdout}"
        );
        assert!(
            !texto.contains("tracker-api escuchando"),
            "abrió el servidor: {texto}"
        );
    }
    assert_eq!(filas(&pool, "viajes").await, 4);
}

// ── R3 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_mariadb_que_rechaza_la_conexion_termina_con_1_y_nombra_la_base(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let lector = base.lector();
    let origen = maria::url(
        "mysql",
        &base.usuario,
        CLAVE_MARCADA,
        lector.get_host(),
        lector.get_port(),
        &base.nombre,
    );
    let destino = url_postgres_de(&pool);
    let salida = binario(
        &["importar", "completo"],
        &[
            ("DATABASE_URL", &destino),
            ("LEGACY_DATABASE_URL", &origen),
            ("RUST_LOG", "trace"),
        ],
        LIMITE,
    );
    let texto = todo(&salida);
    assert_eq!(salida.status.code(), Some(1), "{texto}");
    assert!(texto.contains("MariaDB de origen"), "{texto}");
    assert!(
        !texto.contains(CLAVE_MARCADA),
        "salió la contraseña: {texto}"
    );
    assert_eq!(filas(&pool, "clientes").await, 0);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_postgres_que_rechaza_la_conexion_termina_con_1_y_nombra_la_base(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let opciones = pool.connect_options();
    let destino = maria::url(
        "postgres",
        opciones.get_username(),
        CLAVE_MARCADA,
        opciones.get_host(),
        opciones.get_port(),
        opciones.get_database().unwrap(),
    );
    let origen = base.url_lector();
    let salida = binario(
        &["importar", "completo"],
        &[
            ("DATABASE_URL", &destino),
            ("LEGACY_DATABASE_URL", &origen),
            ("RUST_LOG", "trace"),
        ],
        LIMITE,
    );
    let texto = todo(&salida);
    assert_eq!(salida.status.code(), Some(1), "{texto}");
    assert!(texto.contains("PostgreSQL de destino"), "{texto}");
    assert!(
        !texto.contains(CLAVE_MARCADA),
        "salió la contraseña: {texto}"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_base_que_no_escucha_termina_con_1_y_nombra_la_base(pool: PgPool) {
    let (espia, puerto) = puerto_espia();
    drop(espia);
    let origen = url_espia("mysql", puerto);
    let destino = url_postgres_de(&pool);
    let salida = binario(
        &["importar", "completo"],
        &[("DATABASE_URL", &destino), ("LEGACY_DATABASE_URL", &origen)],
        LIMITE,
    );
    let texto = todo(&salida);
    assert_eq!(salida.status.code(), Some(1), "{texto}");
    assert!(texto.contains("MariaDB de origen"), "{texto}");
    assert!(!texto.contains(CLAVE_MARCADA), "{texto}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_consulta_que_falla_a_media_corrida_revierte_todo_y_termina_con_1(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    let antes = (
        filas(&pool, "clientes").await,
        filas(&pool, "viajes").await,
        filas(&pool, "viaje_tramos").await,
    );

    // En el origen cambia un viaje; en el destino, escribir viaje_tramos falla.
    base.ejecutar("UPDATE viajes SET folio = 'R3-NUEVO' WHERE id = 1;")
        .await;
    sqlx::raw_sql(
        "CREATE FUNCTION r3_fallar() RETURNS trigger LANGUAGE plpgsql AS $$ \
         BEGIN RAISE EXCEPTION 'falla de prueba'; END; $$; \
         CREATE TRIGGER r3_fallar BEFORE INSERT ON viaje_tramos \
         FOR EACH ROW EXECUTE FUNCTION r3_fallar();",
    )
    .execute(&pool)
    .await
    .unwrap();

    let reporte = correr(Modo::Completo, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 1, "{}", reporte.texto());
    assert!(
        reporte.mensaje.contains("PostgreSQL de destino"),
        "{}",
        reporte.mensaje
    );
    let despues = (
        filas(&pool, "clientes").await,
        filas(&pool, "viajes").await,
        filas(&pool, "viaje_tramos").await,
    );
    assert_eq!(antes, despues, "no revirtió");
    let folio: String = sqlx::query_scalar("SELECT folio FROM viajes WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_ne!(
        folio, "R3-NUEVO",
        "quedó escrito un cambio de la corrida fallida"
    );
}

// ── R24 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_con_otra_corrida_en_curso_termina_con_4_sin_tocar_nada(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let destino = url_postgres_de(&pool);
    let origen = base.url_lector();

    // Otra «corrida» tiene el bloqueo de esta base.
    let mut otra = PgConnection::connect(&destino).await.unwrap();
    sqlx::query("SELECT pg_advisory_lock($1)")
        .bind(CLAVE_BLOQUEO)
        .execute(&mut otra)
        .await
        .unwrap();

    let salida = binario(
        &["importar", "completo"],
        &[("DATABASE_URL", &destino), ("LEGACY_DATABASE_URL", &origen)],
        LIMITE,
    );
    let texto = todo(&salida);
    assert_eq!(salida.status.code(), Some(4), "{texto}");
    assert!(texto.contains("otra corrida"), "{texto}");
    assert_eq!(filas(&pool, "clientes").await, 0);
    assert_eq!(filas(&pool, "importador_corridas").await, 0);

    // Al soltarse el bloqueo, la siguiente corrida funciona.
    otra.close().await.unwrap();
    let salida = binario(
        &["importar", "completo"],
        &[("DATABASE_URL", &destino), ("LEGACY_DATABASE_URL", &origen)],
        LIMITE,
    );
    assert_eq!(salida.status.code(), Some(0), "{}", todo(&salida));
}
