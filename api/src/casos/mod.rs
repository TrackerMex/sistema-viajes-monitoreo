//! APPLICATION: casos de uso, uno por archivo (`casos/<recurso>/<verbo>_<objeto>.rs`).
//! Validan con `domain`, leen y escriben con `db`.

pub mod accesos;
pub mod administracion;
pub mod auth;
pub mod bitacora;
pub mod catalogos;
pub mod clerk;
pub mod consultar_empalmes;
pub mod consultar_fase;
pub mod corte;
pub mod despachos;
pub mod enlaces;
pub mod guardar_viaje;
pub mod importaciones;
pub mod incidencias;
pub mod informes;
pub mod kpis;
pub mod mapa;
pub mod mensajes;
pub mod monitoreo;
pub mod notificaciones;
pub mod origen_destino;
pub mod papelera;
pub mod refrescar;
pub mod reglas;
pub mod salud;
pub mod seguimiento;
pub mod seguimiento_publico;
pub mod solicitudes;
pub mod unidades;
pub mod viajes;
