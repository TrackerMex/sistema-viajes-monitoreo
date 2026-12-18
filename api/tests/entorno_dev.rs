//! R8: `docker compose -f compose.dev.yml up -d db` deja PostgreSQL 18 +
//! PostGIS 3.7 con las migraciones aplicadas y sano en su healthcheck.
//! (La MariaDB legacy se retiró en migracion-limpieza.)
//!
//! Necesita las bases de compose.dev.yml arriba (ver AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::process::Command;

use sqlx::{Connection, PgConnection};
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

#[test]
fn r8_compose_reporta_sana_db() {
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
    assert!(
        estados.lines().any(|l| l.trim() == "db healthy"),
        "db no está sano según su healthcheck. docker compose ps:\n{estados}"
    );
}

#[test]
fn r8_la_base_solo_se_publica_en_127_0_0_1() {
    // Las credenciales son de desarrollo, pero tracker es superusuario: no
    // se exponen a la red local.
    let compose = concat!(env!("CARGO_MANIFEST_DIR"), "/../compose.dev.yml");
    let salida = Command::new("docker")
        .args(["compose", "-f", compose, "port", "db", "5432"])
        .output()
        .expect("no se pudo ejecutar docker compose");
    let puertos = String::from_utf8_lossy(&salida.stdout);
    assert!(salida.status.success(), "docker compose port db falló");
    assert_eq!(
        puertos.lines().collect::<Vec<_>>(),
        ["127.0.0.1:5433"],
        "db debe publicarse solo en 127.0.0.1:5433"
    );
}
