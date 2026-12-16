//! R8: `docker compose -f compose.dev.yml up -d db legacy-db` deja PostgreSQL
//! 18 + PostGIS 3.7 con las migraciones aplicadas y MariaDB con el esquema y
//! el seed de legacy/bitacora, las dos sanas en su healthcheck.
//!
//! R15 de migracion-esquema-produccion: esa MariaDB es `mariadb:12.3.4`, la
//! versión de producción, y ningún compose ni workflow del repo usa otra.
//!
//! Necesita las bases de compose.dev.yml arriba (ver AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::process::Command;

use sqlx::{Connection, MySqlConnection, PgConnection};
use tracker_api::db::MIGRATOR;

fn variable(nombre: &str) -> String {
    std::env::var(nombre)
        .unwrap_or_else(|_| panic!("falta {nombre}: ver .env.example y .cargo/config.toml"))
}

#[tokio::test]
async fn r8_postgres_es_18_con_postgis_3_7_y_las_migraciones_de_db_migrations() {
    let mut conn = PgConnection::connect(&variable("DATABASE_URL"))
        .await
        .expect("PostgreSQL de compose.dev.yml (puerto 5433) no responde");

    let version: String = sqlx::query_scalar("SHOW server_version")
        .fetch_one(&mut conn)
        .await
        .expect("versión de PostgreSQL");
    assert!(
        version.starts_with("18."),
        "PostgreSQL {version}, se esperaba 18"
    );

    let postgis: Option<String> = sqlx::query_scalar(
        "SELECT default_version FROM pg_available_extensions WHERE name = 'postgis'",
    )
    .fetch_optional(&mut conn)
    .await
    .expect("extensiones disponibles");
    let postgis = postgis.expect("la imagen no trae PostGIS");
    assert!(
        postgis.starts_with("3.7"),
        "PostGIS {postgis}, se esperaba 3.7"
    );

    let aplicadas: Vec<(i64, Vec<u8>, bool)> =
        sqlx::query_as("SELECT version, checksum, success FROM _sqlx_migrations ORDER BY version")
            .fetch_all(&mut conn)
            .await
            .expect("la base no tiene _sqlx_migrations: no se aplicaron las migraciones");
    let esperadas: Vec<(i64, Vec<u8>, bool)> = MIGRATOR
        .iter()
        .map(|m| (m.version, m.checksum.to_vec(), true))
        .collect();
    assert_eq!(
        aplicadas, esperadas,
        "la base de desarrollo no tiene aplicadas exactamente las migraciones de db/migrations \
         (si se editó una ya aplicada: docker compose -f compose.dev.yml down -v)"
    );
}

/// La versión de MariaDB de producción (`u558294948_bitacora_dev` en
/// Hostinger, specs/migracion-esquema-produccion).
const VERSION_MARIADB: &str = "12.3.4";

/// Cambió con R15 de migracion-esquema-produccion: antes esperaba 11.8.6.
#[tokio::test]
async fn r8_mariadb_es_12_3_4_con_el_esquema_y_el_seed_de_bitacora() {
    let mut conn = MySqlConnection::connect(&variable("LEGACY_DATABASE_URL"))
        .await
        .expect("MariaDB de compose.dev.yml (puerto 3307) no responde");

    let version: String = sqlx::query_scalar("SELECT VERSION()")
        .fetch_one(&mut conn)
        .await
        .expect("versión de MariaDB");
    assert!(
        version.starts_with(VERSION_MARIADB),
        "MariaDB {version}, se esperaba {VERSION_MARIADB}"
    );

    let tablas: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = DATABASE()",
    )
    .fetch_one(&mut conn)
    .await
    .expect("tablas de la base legacy");
    assert_eq!(tablas, 28, "01_schema.sql crea 28 tablas");

    let viajes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM viajes")
        .fetch_one(&mut conn)
        .await
        .expect("viajes del seed");
    assert_eq!(viajes, 4, "02_seed.sql carga 4 viajes");
}

#[test]
fn r8_compose_reporta_sanas_db_y_legacy_db() {
    let compose = concat!(env!("CARGO_MANIFEST_DIR"), "/../compose.dev.yml");
    let salida = Command::new("docker")
        .args([
            "compose",
            "-f",
            compose,
            "ps",
            "--format",
            "{{.Service}} {{.Health}}",
        ])
        .output()
        .expect("no se pudo ejecutar docker compose");
    assert!(
        salida.status.success(),
        "docker compose ps falló: {}",
        String::from_utf8_lossy(&salida.stderr)
    );
    let estados = String::from_utf8_lossy(&salida.stdout);
    for servicio in ["db", "legacy-db"] {
        assert!(
            estados
                .lines()
                .any(|l| l.trim() == format!("{servicio} healthy")),
            "{servicio} no está sano según su healthcheck. docker compose ps:\n{estados}"
        );
    }
}

#[test]
fn r8_las_bases_solo_se_publican_en_127_0_0_1() {
    // Las credenciales son de desarrollo, pero tracker es superusuario y
    // MariaDB usa root/root: no se exponen a la red local.
    let compose = concat!(env!("CARGO_MANIFEST_DIR"), "/../compose.dev.yml");
    for (servicio, interno, publicado) in [
        ("db", "5432", "127.0.0.1:5433"),
        ("legacy-db", "3306", "127.0.0.1:3307"),
    ] {
        let salida = Command::new("docker")
            .args(["compose", "-f", compose, "port", servicio, interno])
            .output()
            .expect("no se pudo ejecutar docker compose");
        let puertos = String::from_utf8_lossy(&salida.stdout);
        assert!(
            salida.status.success(),
            "docker compose port {servicio} falló"
        );
        assert_eq!(
            puertos.lines().collect::<Vec<_>>(),
            [publicado],
            "{servicio} debe publicarse solo en {publicado}"
        );
    }
}

// ── R15 (migracion-esquema-produccion) ──────────────────────────────────

#[tokio::test]
async fn r15_legacy_db_corre_la_version_de_produccion() {
    let mut conn = MySqlConnection::connect(&variable("LEGACY_DATABASE_URL"))
        .await
        .expect("MariaDB de compose.dev.yml (puerto 3307) no responde");
    let version: String = sqlx::query_scalar("SELECT VERSION()")
        .fetch_one(&mut conn)
        .await
        .expect("versión de MariaDB");
    assert!(
        version.starts_with(VERSION_MARIADB),
        "MariaDB {version}, se esperaba {VERSION_MARIADB} (docker compose -f compose.dev.yml \
         down -v y vuelve a levantar las bases)"
    );
}

/// Etiquetas de cada `mariadb:<etiqueta>` del texto. Salta las URL
/// (`mariadb://…`), las claves YAML y las rutas de volúmenes.
fn imagenes_mariadb(texto: &str) -> Vec<String> {
    let mut etiquetas = Vec::new();
    let mut resto = texto;
    while let Some(inicio) = resto.find("mariadb:") {
        let prefijo = resto[..inicio]
            .rsplit('\n')
            .next()
            .unwrap_or_default()
            .trim();
        resto = &resto[inicio + "mariadb:".len()..];
        let clave = resto.is_empty() || resto.starts_with(char::is_whitespace);
        if resto.starts_with('/') || (clave && !prefijo.ends_with("image:")) {
            continue;
        }
        let fin = resto
            .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ')' | ','))
            .unwrap_or(resto.len());
        etiquetas.push(resto[..fin].to_owned());
    }
    etiquetas
}

#[test]
fn r15_separa_imagenes_de_servicios_volumenes_y_urls() {
    let texto = "  mariadb:
        image: mariadb:12.3.4
        volumes:
          - datos_mariadb:/var/lib/mysql
        url: mariadb://localhost/prueba
        depends_on:
          mariadb:
        image: 'mariadb:latest'
        image: mariadb:
        run: docker pull mariadb:11.8";
    assert_eq!(imagenes_mariadb(texto), ["12.3.4", "latest", "", "11.8"]);
}

#[test]
fn r15_ningun_compose_ni_workflow_usa_otra_imagen_de_mariadb() {
    let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let salida = Command::new("git")
        .arg("-C")
        .arg(&raiz)
        .args(["ls-files", "-z"])
        .output()
        .expect("no se pudo ejecutar git ls-files");
    assert!(salida.status.success(), "git ls-files falló");
    let archivos: Vec<String> = String::from_utf8_lossy(&salida.stdout)
        .split('\0')
        .filter(|ruta| !ruta.is_empty() && !ruta.starts_with("legacy/"))
        .filter(|ruta| {
            let nombre = ruta.rsplit('/').next().unwrap_or(ruta);
            let yaml = nombre.ends_with(".yml") || nombre.ends_with(".yaml");
            yaml && (nombre.contains("compose") || ruta.starts_with(".github/workflows/"))
        })
        .map(str::to_owned)
        .collect();
    assert!(
        archivos.iter().any(|a| a == "compose.dev.yml"),
        "no encontré compose.dev.yml entre {archivos:?}"
    );

    let mut otras = Vec::new();
    let mut en_dev = 0;
    for archivo in &archivos {
        let texto = std::fs::read_to_string(raiz.join(archivo))
            .unwrap_or_else(|_| panic!("no se pudo leer {archivo}"));
        for etiqueta in imagenes_mariadb(&texto) {
            if etiqueta == VERSION_MARIADB {
                en_dev += usize::from(archivo == "compose.dev.yml");
            } else {
                otras.push(format!("{archivo}: mariadb:{etiqueta}"));
            }
        }
    }
    assert!(
        otras.is_empty(),
        "imágenes de MariaDB distintas de {VERSION_MARIADB}:\n{}",
        otras.join("\n")
    );
    assert_eq!(
        en_dev, 1,
        "legacy-db de compose.dev.yml usa mariadb:{VERSION_MARIADB}"
    );
}
