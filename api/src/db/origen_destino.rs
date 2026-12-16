//! INFRASTRUCTURE: lectura de origen-destino (specs/migracion-lectura-viajes,
//! R18).

use sqlx::{FromRow, Postgres, QueryBuilder};

use crate::db::formato::fecha;
use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::paginacion::Paginacion;
use crate::domain::viajes::FiltroDeCliente;

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct FilaOrigenDestino {
    pub id: i64,
    pub folio: String,
    pub unidad: String,
    pub fecha_programada: String,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
}

/// Con `Clientes`, solo los registros con un despacho de esos clientes con
/// el mismo folio, la misma fecha programada y una unidad con ese económico
/// (el `EXISTS` de `obtener_origen_destino.php`, sin mirar la papelera).
fn filtrar(sql: &mut QueryBuilder<Postgres>, clientes: &FiltroDeCliente) {
    sql.push(" FROM despacho_origen_destino o");
    if let FiltroDeCliente::Clientes(ids) = clientes {
        sql.push(
            " WHERE EXISTS (SELECT 1 FROM despachos d JOIN unidades u ON u.id = d.unidad_id \
              WHERE d.folio = o.folio AND u.economico = o.unidad \
              AND d.fecha_programada = o.fecha_programada AND d.cliente_id = ANY(",
        );
        sql.push_bind(ids.clone());
        sql.push("))");
    }
}

/// Una página, por `fecha_programada` desc, `unidad` e `id`.
pub async fn pagina(
    tx: &mut TransaccionDeUsuario,
    clientes: &FiltroDeCliente,
    paginacion: Paginacion,
) -> Result<Vec<FilaOrigenDestino>, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new(format!(
        "SELECT o.id, o.folio, o.unidad, {} AS fecha_programada, o.origen, o.lugar_carga, \
         o.destino",
        fecha("o.fecha_programada"),
    ));
    filtrar(&mut sql, clientes);
    sql.push(" ORDER BY o.fecha_programada DESC, o.unidad, o.id LIMIT ");
    sql.push_bind(paginacion.limite);
    sql.push(" OFFSET ");
    sql.push_bind(paginacion.desplazamiento());
    sql.build_query_as::<FilaOrigenDestino>()
        .fetch_all(tx.conexion())
        .await
}

/// Cuántos registros ve el usuario.
pub async fn total(
    tx: &mut TransaccionDeUsuario,
    clientes: &FiltroDeCliente,
) -> Result<i64, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new("SELECT count(*)");
    filtrar(&mut sql, clientes);
    sql.build_query_scalar::<i64>()
        .fetch_one(tx.conexion())
        .await
}
