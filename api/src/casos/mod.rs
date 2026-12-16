//! APPLICATION: casos de uso, uno por archivo (`casos/<recurso>/<verbo>_<objeto>.rs`).
//! Validan con `domain`, leen y escriben con `db`.

pub mod accesos;
pub mod auth;
pub mod clerk;
pub mod consultar_fase;
pub mod despachos;
pub mod kpis;
pub mod origen_destino;
pub mod refrescar;
pub mod salud;
pub mod seguimiento;
pub mod unidades;
pub mod viajes;
