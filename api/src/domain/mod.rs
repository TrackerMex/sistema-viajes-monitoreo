//! DOMAIN: reglas de negocio puras (roles, estados, horarios, motor de
//! reglas). Sin `sqlx`, `axum` ni `tokio`: se prueban sin base de datos.

pub mod administracion;
pub mod ciclo;
pub mod corte;
pub mod enlaces;
pub mod estados;
pub mod eta;
pub mod fechas;
pub mod gps;
pub mod horarios;
pub mod importaciones;
pub mod incidencias;
pub mod informes;
pub mod informes_heredados;
pub mod mapa;
pub mod mensajes;
pub mod notificaciones;
pub mod paginacion;
pub mod programacion;
pub mod refresco;
pub mod reglas;
pub mod roles;
pub mod viajes;
