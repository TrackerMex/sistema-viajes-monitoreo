//! Lectura y edición de las reglas del motor (motor-reglas, R1/R2). La
//! edición es solo de `admin`: la RLS de la 0019 lo exige, y la ruta pone la
//! guarda antes que el cuerpo.

use sqlx::PgExecutor;

use super::sesion::TransaccionDeUsuario;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ReglaFila {
    pub id: i64,
    pub clave: String,
    pub nombre: String,
    pub descripcion: String,
    pub condicion: String,
    pub umbral: i64,
    pub unidad: String,
    pub activa: bool,
    pub severidad: String,
}

/// Las reglas en el orden en que se sembraron (id ascendente).
pub async fn listar<'e>(ejecutor: impl PgExecutor<'e>) -> Result<Vec<ReglaFila>, sqlx::Error> {
    sqlx::query_as::<_, ReglaFila>(
        "SELECT id, clave, nombre, descripcion, condicion, umbral, unidad, activa, severidad \
           FROM reglas ORDER BY id",
    )
    .fetch_all(ejecutor)
    .await
}

pub async fn por_clave<'e>(
    ejecutor: impl PgExecutor<'e>,
    clave: &str,
) -> Result<Option<ReglaFila>, sqlx::Error> {
    sqlx::query_as::<_, ReglaFila>(
        "SELECT id, clave, nombre, descripcion, condicion, umbral, unidad, activa, severidad \
           FROM reglas WHERE clave = $1",
    )
    .bind(clave)
    .fetch_optional(ejecutor)
    .await
}

/// Aplica el umbral y/o la activa editados (R2); `None` conserva el valor.
pub async fn actualizar(
    tx: &mut TransaccionDeUsuario,
    clave: &str,
    umbral: Option<i64>,
    activa: Option<bool>,
) -> Result<Option<ReglaFila>, sqlx::Error> {
    sqlx::query_as::<_, ReglaFila>(
        "UPDATE reglas SET umbral = COALESCE($2, umbral), activa = COALESCE($3, activa), \
            updated_at = clock_timestamp() \
          WHERE clave = $1 \
        RETURNING id, clave, nombre, descripcion, condicion, umbral, unidad, activa, severidad",
    )
    .bind(clave)
    .bind(umbral)
    .bind(activa)
    .fetch_optional(tx.conexion())
    .await
}
