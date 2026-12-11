//! API de Tracker: bitácora y planificador de flotas unificados.
//!
//! Capas (docs/architecture.md): `domain` (reglas puras), `casos` (casos de
//! uso), `db` (consultas SQLx) y `routes` (HTTP con Axum).

pub mod config;
pub mod db;
