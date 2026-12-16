//! Caso de uso: las unidades activas de un cliente (specs/migracion-lectura-viajes,
//! R14).

use sqlx::PgPool;

use crate::db;
use crate::db::sesion::transaccion_de_lectura;
use crate::db::unidades::FilaUnidad;
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;

/// Vacío si el cliente no existe o el usuario no puede verlo (R19).
pub async fn listar_unidades(
    pool: &PgPool,
    usuario: &Usuario,
    cliente: i64,
) -> Result<Vec<FilaUnidad>, sqlx::Error> {
    let clientes = FiltroDeCliente::de_un_cliente(usuario, cliente);
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let unidades = db::unidades::activas_del_cliente(&mut tx, cliente, &clientes).await?;
    tx.commit().await?;
    Ok(unidades)
}
