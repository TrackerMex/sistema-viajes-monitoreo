//! El catálogo de cuentas (R3), con la capacidad de escritura de la misma foto.

use sqlx::PgPool;

use crate::db::administracion::{self as db, Cuenta};
use crate::db::estado_copia;
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::roles::Usuario;

pub async fn listar_usuarios(
    pool: &PgPool,
    usuario: &Usuario,
) -> Result<(Vec<Cuenta>, bool), sqlx::Error> {
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let cuentas = db::cuentas(&mut tx, None).await?;
    let (escritura_nativa, ..) = estado_copia::para_usuario(&mut tx).await?;
    tx.commit().await?;
    Ok((cuentas, escritura_nativa))
}
