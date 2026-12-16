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

/// Con `Clientes` (un rol cliente), solo los registros de esos clientes
/// (R18 con la enmienda E1–E2):
/// - con `cliente_id`, el suyo, y con un despacho de ese cliente con el mismo
///   folio, la misma fecha programada y una unidad suya con ese económico
///   (el `EXISTS` de `obtener_origen_destino.php`, sin mirar la papelera);
/// - sin `cliente_id`, si todos los clientes con un despacho así son de la
///   lista (`tracker_clientes_de_origen_destino`, de 0005; la misma regla que
///   la política RLS).
fn filtrar(sql: &mut QueryBuilder<Postgres>, clientes: &FiltroDeCliente) {
    sql.push(" FROM despacho_origen_destino o");
    if let FiltroDeCliente::Clientes(ids) = clientes {
        sql.push(
            " WHERE CASE WHEN o.cliente_id IS NULL THEN \
               (SELECT cardinality(c.ids) > 0 AND c.ids <@ ",
        );
        sql.push_bind(ids.clone());
        sql.push(
            "::bigint[] FROM (SELECT tracker_clientes_de_origen_destino( \
                 o.folio, o.unidad, o.fecha_programada) AS ids) c) \
             ELSE o.cliente_id = ANY(",
        );
        sql.push_bind(ids.clone());
        sql.push(
            ") AND EXISTS (SELECT 1 FROM despachos d \
                 JOIN unidades u ON u.id = d.unidad_id AND u.cliente_id = d.cliente_id \
                 WHERE d.cliente_id = o.cliente_id AND d.folio = o.folio \
                 AND d.fecha_programada = o.fecha_programada AND u.economico = o.unidad) END",
        );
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
