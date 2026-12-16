//! El catálogo de clientes (R2), con la capacidad de escritura de la misma foto.

use sqlx::PgPool;

use crate::db::administracion::{self as db, Cliente};
use crate::db::estado_copia;
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::roles::Usuario;

pub async fn listar_clientes(
    pool: &PgPool,
    usuario: &Usuario,
) -> Result<(Vec<Cliente>, bool), sqlx::Error> {
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let clientes = db::clientes(&mut tx, None).await?;
    let (escritura_nativa, ..) = estado_copia::para_usuario(&mut tx).await?;
    tx.commit().await?;
    Ok((clientes, escritura_nativa))
}
