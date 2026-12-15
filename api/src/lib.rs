//! API de Tracker: bitácora y planificador de flotas unificados.
//!
//! Capas (docs/architecture.md): `domain` (reglas puras), `casos` (casos de
//! uso), `db` (consultas SQLx) y `routes` (HTTP con Axum). `importador` es
//! la copia temporal de la MariaDB legacy a PostgreSQL (subcomando
//! `tracker-api importar`; se elimina en `migracion-limpieza`). `cli` son los
//! argumentos y la salida de los comandos de operador (`tracker-api accesos`).

pub mod casos;
pub mod cli;
pub mod config;
pub mod db;
pub mod domain;
pub mod error;
pub mod importador;
pub mod routes;
