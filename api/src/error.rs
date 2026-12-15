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
}

impl AppError {
    pub fn estado(self) -> StatusCode {
        match self {
            Self::BaseNoDisponible | Self::AutenticacionNoDisponible => {
                StatusCode::SERVICE_UNAVAILABLE
            }
            Self::SinSesion => StatusCode::UNAUTHORIZED,
        }
    }

    pub fn codigo(self) -> &'static str {
        match self {
            Self::BaseNoDisponible => "base_no_disponible",
            Self::SinSesion => "sin_sesion",
            Self::AutenticacionNoDisponible => "autenticacion_no_disponible",
        }
    }

    pub fn mensaje(self) -> &'static str {
        match self {
            Self::BaseNoDisponible => "La base de datos no responde.",
            Self::SinSesion => "Tu sesión no es válida o ya venció. Vuelve a iniciar sesión.",
            Self::AutenticacionNoDisponible => {
                "No se pudo comprobar tu sesión. Vuelve a intentarlo en unos minutos."
            }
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
