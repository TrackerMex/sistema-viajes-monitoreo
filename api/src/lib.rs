//! API de Tracker: bitácora y planificador de flotas unificados.
//!
//! Capas (docs/architecture.md): `domain` (reglas puras), `casos` (casos de
//! uso), `db` (consultas SQLx) y `routes` (HTTP con Axum). `importador` es
//! la copia temporal de la MariaDB legacy a PostgreSQL (subcomando
//! `tracker-api importar`; se elimina en `migracion-limpieza`). `cli` son los
//! argumentos y la salida de los comandos de operador (`tracker-api accesos`).
//! `clerk` verifica el token de sesión de Clerk y habla con su API.

pub mod alertas;
pub mod casos;
pub mod clerk;
pub mod cli;
pub mod config;
pub mod db;
pub mod domain;
pub mod error;
pub mod excel;
pub mod gps;
pub mod importador;
pub mod limite;
pub mod pdf;
pub mod plaza;
pub mod routes;
