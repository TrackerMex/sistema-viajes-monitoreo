//! INFRASTRUCTURE: lectura de unidades (specs/migracion-lectura-viajes, R14).

use sqlx::{FromRow, Postgres, QueryBuilder};

use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::viajes::FiltroDeCliente;

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct FilaUnidad {
    pub id: i64,
    pub economico: String,
    pub placas: Option<String>,
    pub operador: Option<String>,
    pub telefonos: Option<String>,
    pub equipos: Option<String>,
}

/// Las unidades activas de `cliente`, por `economico` e `id`, si `cliente` es
/// de `clientes`.
pub async fn activas_del_cliente(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    clientes: &FiltroDeCliente,
) -> Result<Vec<FilaUnidad>, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new(
        "SELECT u.id, u.economico, u.placas, u.operador, u.telefonos, u.equipos \
         FROM unidades u WHERE u.activo AND u.cliente_id = ",
    );
    sql.push_bind(cliente);
    if let FiltroDeCliente::Clientes(ids) = clientes {
        sql.push(" AND u.cliente_id = ANY(");
        sql.push_bind(ids.clone());
        sql.push(")");
    }
    sql.push(" ORDER BY u.economico, u.id");
    sql.build_query_as::<FilaUnidad>()
        .fetch_all(tx.conexion())
        .await
}
