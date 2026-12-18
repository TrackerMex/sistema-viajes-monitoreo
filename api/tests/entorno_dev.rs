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
