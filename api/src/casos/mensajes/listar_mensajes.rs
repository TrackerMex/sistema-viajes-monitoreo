//! La conversación de un viaje, de lo más reciente hacia atrás (R2).

use sqlx::PgPool;

use super::{db, exigir_viaje};
use crate::db::mensajes::Mensaje;
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub struct Pagina {
    /// En orden cronológico.
    pub mensajes: Vec<Mensaje>,
    pub total: i64,
    pub hay_anteriores: bool,
    pub limite: i64,
}

pub async fn listar_mensajes(
    pool: &PgPool,
    usuario: &Usuario,
    viaje: i64,
    limite: i64,
    antes_de: Option<i64>,
) -> Result<Pagina, AppError> {
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let cliente = exigir_viaje(&mut tx, usuario, viaje).await?;
    if let Some(id) = antes_de
        && !db::es_del_viaje(&mut tx, viaje, cliente, id).await?
    {
        return Err(AppError::invalido(
            "antes_de",
            "debe ser un mensaje de este viaje",
        ));
    }
    let total = db::total(&mut tx, viaje, cliente).await?;
    // Uno de más dice si quedan anteriores.
    let mut mensajes = db::recientes(&mut tx, viaje, cliente, limite + 1, antes_de).await?;
    tx.commit().await?;
    let pedidos = usize::try_from(limite).unwrap_or(usize::MAX);
    let hay_anteriores = mensajes.len() > pedidos;
    mensajes.truncate(pedidos);
    mensajes.reverse();
    Ok(Pagina {
        mensajes,
        total,
        hay_anteriores,
        limite,
    })
}
