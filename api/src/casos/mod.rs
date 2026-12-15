//! APPLICATION: casos de uso, uno por archivo (`casos/<recurso>/<verbo>_<objeto>.rs`).
//! Validan con `domain`, leen y escriben con `db`.

pub mod accesos;
pub mod auth;
pub mod clerk;
pub mod salud;
