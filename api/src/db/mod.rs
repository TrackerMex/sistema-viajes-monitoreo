//! INFRASTRUCTURE: acceso a PostgreSQL con SQLx.

pub mod accesos;
pub mod clientes;
pub mod salud;
pub mod sesion;
pub mod usuarios;
pub mod vinculos;

use sqlx::migrate::Migrator;

/// Migraciones de `db/migrations/`, incrustadas al compilar. Las usan las
/// pruebas (`#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]`) y
/// comprueban que la base de desarrollo tenga exactamente estas aplicadas.
pub static MIGRATOR: Migrator = sqlx::migrate!("../db/migrations");
