//! DOMAIN: los roles de la app nueva y el usuario de una sesión
//! (specs/migracion-auth-roles, R7, R8, R11 y R12).
//!
//! El rol efectivo lo calcula PostgreSQL (vista `accesos_efectivos`, R8),
//! porque RLS lo necesita dentro de la base. Aquí viven sus valores, sus
//! grupos y qué pide cada uno. Las columnas que puede escribir cada rol
//! (regla de oro) llegan con las features que escriben.

use std::fmt;
use std::str::FromStr;

/// Rol efectivo de un usuario (R8). Mismo texto que el enum `rol_usuario`
/// de PostgreSQL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rol {
    Admin,
    Monitorista,
    ClienteEditor,
    ClienteLector,
}

impl Rol {
    /// Los cuatro, en el orden del enum de PostgreSQL.
    pub const TODOS: [Rol; 4] = [
        Rol::Admin,
        Rol::Monitorista,
        Rol::ClienteEditor,
        Rol::ClienteLector,
    ];

    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Monitorista => "monitorista",
            Self::ClienteEditor => "cliente_editor",
            Self::ClienteLector => "cliente_lector",
        }
    }

    /// Monitoreo: ve todos los clientes (no se filtra por cliente).
    pub fn es_monitoreo(self) -> bool {
        matches!(self, Self::Admin | Self::Monitorista)
    }

    /// Rol cliente: solo ve sus clientes.
    pub fn es_cliente(self) -> bool {
        matches!(self, Self::ClienteEditor | Self::ClienteLector)
    }

    /// Monitoreo necesita el segundo factor verificado en la sesión (R11):
    /// ve los datos de todos los clientes.
    pub fn requiere_doble_factor(self) -> bool {
        self.es_monitoreo()
    }
}

impl fmt::Display for Rol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.como_texto())
    }
}

/// El texto no es uno de los cuatro roles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RolDesconocido;

impl FromStr for Rol {
    type Err = RolDesconocido;

    fn from_str(texto: &str) -> Result<Self, Self::Err> {
        Self::TODOS
            .into_iter()
            .find(|rol| rol.como_texto() == texto)
            .ok_or(RolDesconocido)
    }
}

/// El usuario de una petición con sesión (`docs/conventions.md`): lo entrega
/// el extractor de `routes/auth.rs` (R7). Una ruta con sesión no lee el
/// usuario ni el rol de otro lugar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Usuario {
    /// `usuarios.id`.
    pub id: i64,
    /// Rol efectivo (R8).
    pub rol: Rol,
    /// Ids de los clientes activos del usuario; vacío para monitoreo.
    pub clientes: Vec<i64>,
}
/// Regla de oro: lo que solo registra monitoreo. Un cuerpo del portal del
/// cliente que lo trae se rechaza con 403 (migracion-portal-cliente, R4).
pub fn campo_reservado_a_monitoreo(campo: &str) -> bool {
    campo.ends_with("_real")
        || campo.starts_with("gps_")
        || campo.starts_with("eliminado_")
        || matches!(
            campo,
            "operador_monitoreo" | "estado" | "notas" | "incidencias" | "created_by_usuario_id"
        )
}
