//! Casos de uso de `tracker-api clerk` (specs/migracion-auth-roles,
//! R19–R24): llevar a Clerk los usuarios de PostgreSQL, uno por uno, y
//! guardar su vínculo en cuanto Clerk responde bien.
//!
//! A Clerk solo viajan `external_id`, el correo y el hash (R19, R20): ni el
//! rol, ni los clientes, ni el nombre.
//!
//! Y los trámites de operador de migracion-administracion (R8, R9, R12), que
//! son de la app nueva y no comparten nada con la importación: `tramite` tiene
//! lo común, y hay un archivo por trámite.

pub mod cambiar_correo;
pub mod importar_usuario;
pub mod invitar_ficha;
mod reconciliar;
pub mod reconciliar_baneo;
pub mod sincronizar_usuarios;
pub mod tramite;
pub mod vincular_ficha;

use std::fmt;

/// Lo que se hizo (o se haría, al simular) con un usuario (R20).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resultado {
    Creado,
    Vinculado,
    Reactivado,
    CorreoActualizado,
    ClaveActualizada,
    Baneado,
    /// Clerk mandó la invitación.
    Invitado,
    /// Ya había una invitación sin usar: no se mandó otra.
    InvitacionPendiente,
    SinCambios,
    /// `error <estado> <code>`, `error clave_no_importable` o `error
    /// vinculo_no_encontrado` (R21, R24).
    Error(String),
}

impl Resultado {
    /// La clave de los conteos: `error` para todos los errores.
    pub fn clave(&self) -> &'static str {
        match self {
            Self::Creado => "creado",
            Self::Vinculado => "vinculado",
            Self::Reactivado => "reactivado",
            Self::CorreoActualizado => "correo_actualizado",
            Self::ClaveActualizada => "clave_actualizada",
            Self::Baneado => "baneado",
            Self::Invitado => "invitado",
            Self::InvitacionPendiente => "invitacion_pendiente",
            Self::SinCambios => "sin_cambios",
            Self::Error(_) => "error",
        }
    }
}

impl fmt::Display for Resultado {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Error(detalle) => write!(f, "error {detalle}"),
            otro => f.write_str(otro.clave()),
        }
    }
}

/// Una línea de la salida: el usuario, su id de Clerk y sus resultados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linea {
    pub usuario_id: i64,
    pub clerk_id: Option<String>,
    pub resultados: Vec<Resultado>,
}

impl Linea {
    pub fn tiene_error(&self) -> bool {
        self.resultados
            .iter()
            .any(|resultado| matches!(resultado, Resultado::Error(_)))
    }
}

/// Por qué se detiene una corrida a la mitad (código 1).
#[derive(Debug)]
pub enum Detencion {
    /// Clerk no respondió: conexión rechazada o 10 s sin respuesta (R24).
    ClerkNoResponde(String),
    Base(sqlx::Error),
}

impl From<sqlx::Error> for Detencion {
    fn from(error: sqlx::Error) -> Self {
        Self::Base(error)
    }
}
