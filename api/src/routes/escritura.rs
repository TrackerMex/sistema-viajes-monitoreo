//! R12. Orden de los extractores: sesión y rol, EscrituraNativa, Json.
//! La ruta vuelve a comprobar la fase con db::fase::confirmar_escritura
//! dentro de la transacción. La guarda no conserva la fase en memoria.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::db::fase;
use crate::error::AppError;
use crate::routes::AppState;

pub struct EscrituraNativa<const NOTIFICACIONES: bool = false>;

/// Solo para las tres rutas de marcas de lectura de notificaciones (R9).
pub type EscrituraDeNotificaciones = EscrituraNativa<true>;

impl<const NOTIFICACIONES: bool> FromRequestParts<AppState> for EscrituraNativa<NOTIFICACIONES> {
    type Rejection = AppError;

    async fn from_request_parts(_: &mut Parts, estado: &AppState) -> Result<Self, AppError> {
        fase::comprobar_escritura(&estado.pool)
            .await
            .map_err(|error| {
                if NOTIFICACIONES {
                    error.para_notificaciones()
                } else {
                    error
                }
            })?;
        Ok(Self)
    }
}
