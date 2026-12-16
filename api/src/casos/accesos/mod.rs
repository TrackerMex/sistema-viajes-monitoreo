//! Casos de uso de `tracker-api accesos` (specs/migracion-auth-roles, R9 y
//! R10): revisar quién tiene acceso y decidir el rol nuevo de un usuario. Y el
//! estado de una cuenta `admin`, que la web no cambia (migracion-administracion,
//! R9 y R12).

pub mod asignar_rol;
pub mod cambiar_estado;
pub mod listar_accesos;
