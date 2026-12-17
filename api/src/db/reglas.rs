//! Lectura de las reglas del motor (motor-reglas, R4). La escritura de
//! umbral/activa llega con la parte 2 (solo `admin`, R2).

use sqlx::PgExecutor;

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
