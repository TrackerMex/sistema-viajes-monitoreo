//! Caso de uso: origen-destino (specs/migracion-lectura-viajes, R18).

use sqlx::PgPool;

use crate::db;
use crate::db::origen_destino::FilaOrigenDestino;
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::paginacion::Paginacion;
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;

/// Un rol cliente solo ve los registros con un despacho de sus clientes.
pub async fn listar_origen_destino(
    pool: &PgPool,
    usuario: &Usuario,
    paginacion: Paginacion,
) -> Result<(Vec<FilaOrigenDestino>, i64), sqlx::Error> {
    let clientes = FiltroDeCliente::para(usuario, None);
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let registros = db::origen_destino::pagina(&mut tx, &clientes, paginacion).await?;
    let total = db::origen_destino::total(&mut tx, &clientes).await?;
    tx.commit().await?;
    Ok((registros, total))
}
