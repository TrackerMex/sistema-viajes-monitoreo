//! INFRASTRUCTURE: `AppError`, el único tipo de error que llega al cliente.
//!
//! Se serializa como `{ "error": { "code": "<codigo_estable>", "message":
//! "<texto para el usuario>" } }` (docs/conventions.md, «Manejo de errores»).
//! El mensaje nunca lleva detalles internos: esos van a `tracing` donde se
//! produce el error.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppError {
    /// PostgreSQL no respondió a tiempo o rechazó la conexión.
    BaseNoDisponible,
    /// Sin token de Clerk válido (migracion-auth-roles, R2).
    SinSesion,
    /// Sin llaves de Clerk de menos de 24 h para verificar el token (R4).
    AutenticacionNoDisponible,
    /// Token válido, pero sin vínculo, usuario activo o rol efectivo (R6).
    SinAcceso,
    /// Rol de monitoreo sin el segundo factor verificado en la sesión (R11).
    DobleFactorRequerido,
    /// El rol no está en la lista de la guarda de la ruta (R12).
    SinPermiso,
    /// Un error que no es culpa del usuario; el detalle va a la traza.
    Interno,
}

impl AppError {
    pub fn estado(self) -> StatusCode {
        match self {
            Self::BaseNoDisponible | Self::AutenticacionNoDisponible => {
                StatusCode::SERVICE_UNAVAILABLE
            }
            Self::SinSesion => StatusCode::UNAUTHORIZED,
            Self::SinAcceso | Self::DobleFactorRequerido | Self::SinPermiso => {
                StatusCode::FORBIDDEN
            }
            Self::Interno => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn codigo(self) -> &'static str {
        match self {
            Self::BaseNoDisponible => "base_no_disponible",
            Self::SinSesion => "sin_sesion",
            Self::AutenticacionNoDisponible => "autenticacion_no_disponible",
            Self::SinAcceso => "sin_acceso",
            Self::DobleFactorRequerido => "doble_factor_requerido",
            Self::SinPermiso => "sin_permiso",
            Self::Interno => "error_interno",
        }
    }

    pub fn mensaje(self) -> &'static str {
        match self {
            Self::BaseNoDisponible => "La base de datos no responde.",
            Self::SinSesion => "Tu sesión no es válida o ya venció. Vuelve a iniciar sesión.",
            Self::AutenticacionNoDisponible => {
                "No se pudo comprobar tu sesión. Vuelve a intentarlo en unos minutos."
            }
            Self::SinAcceso => {
                "Tu cuenta no tiene acceso a Tracker. Pide a un administrador de monitoreo que \
                 la revise."
            }
            Self::DobleFactorRequerido => {
                "Para entrar como monitoreo activa el doble factor en tu cuenta."
            }
            Self::SinPermiso => "Tu rol no tiene permiso para esta sección.",
            Self::Interno => "Ocurrió un error inesperado. Vuelve a intentarlo.",
        }
    }
}

#[derive(Serialize)]
struct Cuerpo {
    error: Detalle,
}

#[derive(Serialize)]
struct Detalle {
    code: &'static str,
    message: &'static str,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let cuerpo = Cuerpo {
            error: Detalle {
                code: self.codigo(),
                message: self.mensaje(),
            },
        };
        (self.estado(), Json(cuerpo)).into_response()
    }
}

impl AppError {
    /// Un error de SQLx: `BaseNoDisponible` si PostgreSQL no responde,
    /// `Interno` en otro caso. El detalle va a la traza, no al cliente.
    pub fn de_la_base(error: &sqlx::Error) -> Self {
        match error {
            sqlx::Error::PoolTimedOut | sqlx::Error::Io(_) | sqlx::Error::Tls(_) => {
                tracing::warn!(%error, "PostgreSQL no responde");
                Self::BaseNoDisponible
            }
            _ => {
                tracing::error!(%error, "error de PostgreSQL");
                Self::Interno
            }
        }
    }
}
