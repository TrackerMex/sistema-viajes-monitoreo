//! Conversación de un viaje, avisos al operador y lecturas (mensajes-viaje).

use sqlx::FromRow;

/// Un mensaje de la conversación (R2).
#[derive(Debug, FromRow)]
pub struct Mensaje {
    pub id: i64,
    pub viaje_id: i64,
    pub autor_nombre: String,
    pub origen: String,
    pub cuerpo: String,
    pub regla_proponente: Option<String>,
    pub created_at: String,
}

/// Un aviso al operador. Sin `Debug`: lleva su teléfono.
#[derive(FromRow)]
pub struct Aviso {
    pub id: i64,
    pub viaje_id: i64,
    pub tramo_id: Option<i64>,
    pub operador: Option<String>,
    pub telefono: String,
    pub mensaje: String,
    pub created_at: String,
}

/// Un viaje con mensajes sin leer, con el último de la otra parte (R7).
#[derive(Debug, FromRow)]
pub struct Conversacion {
    pub viaje_id: i64,
    pub folio: String,
    pub cliente: String,
    pub no_leidos: i64,
    /// Sin leer en todas las conversaciones, también las que no caben.
    pub total_no_leidos: i64,
    pub mensaje_id: i64,
    pub autor_nombre: String,
    pub origen: String,
    pub cuerpo: String,
    pub created_at: String,
}
