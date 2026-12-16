//! DOMAIN: reglas de negocio puras (roles, estados, horarios, motor de
//! reglas). Sin `sqlx`, `axum` ni `tokio`: se prueban sin base de datos.

pub mod fechas;
pub mod paginacion;
pub mod roles;
pub mod viajes;
