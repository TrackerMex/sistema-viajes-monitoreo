//! INFRASTRUCTURE: acceso a PostgreSQL con SQLx.

pub mod accesos;
pub mod clientes;
pub mod comando;
pub mod despachos;
pub mod estado_copia;
pub mod fase;
pub mod formato;
pub mod origen_destino;
pub mod refresco;
pub mod salud;
pub mod seguimiento;
pub mod sesion;
pub mod unidades;
pub mod usuarios;
pub mod viajes;
pub mod vinculos;

use sqlx::migrate::Migrator;

/// Migraciones de `db/migrations/`, incrustadas al compilar. Las usan las
/// pruebas (`#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]`) y
/// comprueban que la base de desarrollo tenga exactamente estas aplicadas.
pub static MIGRATOR: Migrator = sqlx::migrate!("../db/migrations");
