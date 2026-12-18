//! INFRASTRUCTURE: acceso a PostgreSQL con SQLx.

pub mod accesos;
pub mod administracion;
pub mod alertas;
pub mod avisos_operador;
pub mod clientes;
pub mod comando;
pub mod contactos;
pub mod corte;
pub mod despachos;
pub mod enlaces;
pub mod estado_copia;
pub mod eventos;
pub mod fase;
pub mod formato;
pub mod importaciones;
pub mod importaciones_alta;
pub mod importaciones_plantillas;
pub mod incidencias;
pub mod informes_guardados;
pub mod informes_periodo;
pub mod mapa;
pub mod mensajes;
pub mod mensajes_lecturas;
pub mod monitoreo;
pub mod notificaciones;
pub mod operador;
pub mod operadores;
pub mod origen_destino;
pub mod papelera;
pub mod programacion;
pub mod recibos;
pub mod refresco;
pub mod reglas;
pub mod rutas;
pub mod salud;
pub mod seguimiento;
pub mod seguimiento_publico;
pub mod sesion;
pub mod solicitudes;
pub mod ubicaciones;
pub mod unidades;
pub mod usuarios;
pub mod version;
pub mod viajes;
pub mod viajes_del_portal;
pub mod vinculos;

use sqlx::migrate::Migrator;

/// Migraciones de `db/migrations/`, incrustadas al compilar. Las usan las
/// pruebas (`#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]`) y
/// comprueban que la base de desarrollo tenga exactamente estas aplicadas.
pub static MIGRATOR: Migrator = sqlx::migrate!("../db/migrations");
