//! INFRASTRUCTURE: ubicaciones fijas (mapa-en-vivo, R6).
//! Toda consulta corre dentro de `TransaccionDeUsuario` con RLS de monitoreo.

use serde::Serialize;
use serde_json::{Value, json};
use sqlx::FromRow;
use utoipa::ToSchema;

use super::sesion::TransaccionDeUsuario;
use crate::error::AppError;

#[derive(Debug, Clone, FromRow, Serialize, ToSchema)]
pub struct Ubicacion {
    pub id: i64,
    pub texto_normalizado: String,
    pub etiqueta: String,
    pub lat: f64,
    pub lng: f64,
    pub fuente: String,
    pub verificado: bool,
}

impl Ubicacion {
    pub fn para_evento(&self) -> Value {
        json!({
            "etiqueta": self.etiqueta,
            "lat": self.lat,
            "lng": self.lng,
            "verificado": self.verificado,
        })
    }
}

pub async fn listar(tx: &mut TransaccionDeUsuario) -> Result<Vec<Ubicacion>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, texto_normalizado, etiqueta, \
                ST_Y(punto::geometry) AS lat, ST_X(punto::geometry) AS lng, \
                fuente, verificado \
           FROM ubicaciones \
          ORDER BY verificado ASC, id ASC",
    )
    .fetch_all(tx.conexion())
    .await
}

pub async fn obtener(
    tx: &mut TransaccionDeUsuario,
    id: i64,
) -> Result<Option<Ubicacion>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, texto_normalizado, etiqueta, \
                ST_Y(punto::geometry) AS lat, ST_X(punto::geometry) AS lng, \
                fuente, verificado \
           FROM ubicaciones \
          WHERE id = $1 \
            FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(tx.conexion())
    .await
}

pub async fn actualizar(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    lat: f64,
    lng: f64,
    etiqueta: &str,
    verificado: bool,
) -> Result<Option<Ubicacion>, sqlx::Error> {
    sqlx::query_as(
        "UPDATE ubicaciones \
            SET punto = ST_SetSRID(ST_MakePoint($2, $3), 4326)::geography, \
                etiqueta = $4, \
                verificado = $5 \
          WHERE id = $1 \
      RETURNING id, texto_normalizado, etiqueta, \
                ST_Y(punto::geometry) AS lat, ST_X(punto::geometry) AS lng, \
                fuente, verificado",
    )
    .bind(id)
    .bind(lng)
    .bind(lat)
    .bind(etiqueta)
    .bind(verificado)
    .fetch_optional(tx.conexion())
    .await
}

pub async fn registrar_evento(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    antes: &Value,
    despues: &Value,
) -> Result<(), AppError> {
    let filas = sqlx::query(
        "INSERT INTO bitacora_eventos \
            (operacion_id, actor_id, actor_nombre, accion, entidad, entidad_id, antes, despues) \
         SELECT gen_random_uuid(), u.id, u.nombre, 'ubicacion_actualizada', 'ubicacion', $1, \
                $2::text::jsonb, $3::text::jsonb \
           FROM usuarios u \
          WHERE u.id = tracker_usuario_actual()",
    )
    .bind(id)
    .bind(antes.to_string())
    .bind(despues.to_string())
    .execute(tx.conexion())
    .await
    .map_err(sin_permiso_si_lo_dice_la_rls)?
    .rows_affected();

    // Sin la fila propia en `usuarios` la cuenta ya no tiene acceso.
    if filas == 1 {
        Ok(())
    } else {
        Err(AppError::SinAcceso)
    }
}

/// El rol se perdió entre el cambio y su evento: la política del evento lo
/// rechaza (`42501`) y es un 403, no un error interno.
fn sin_permiso_si_lo_dice_la_rls(error: sqlx::Error) -> AppError {
    let codigo = error.as_database_error().and_then(|error| error.code());
    if codigo.as_deref() == Some("42501") {
        AppError::SinPermiso
    } else {
        AppError::de_la_base(&error)
    }
}
