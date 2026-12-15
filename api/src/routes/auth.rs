//! Sesión de las rutas (migracion-auth-roles): el token de Clerk se
//! verifica como extractor de Axum. Una ruta que pide `SesionClerk` en su
//! firma no se ejecuta sin un token válido: 401 `sin_sesion` (R2) o 503
//! `autenticacion_no_disponible` (R4).

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::clerk::verificador::{ErrorDeVerificacion, SesionClerk};
use crate::error::AppError;
use crate::routes::AppState;

impl FromRequestParts<AppState> for SesionClerk {
    type Rejection = AppError;

    async fn from_request_parts(partes: &mut Parts, estado: &AppState) -> Result<Self, AppError> {
        estado
            .verificador
            .verificar(&partes.headers)
            .await
            .map_err(|error| match error {
                ErrorDeVerificacion::Invalido(_) => AppError::SinSesion,
                ErrorDeVerificacion::NoDisponible => AppError::AutenticacionNoDisponible,
            })
    }
}
