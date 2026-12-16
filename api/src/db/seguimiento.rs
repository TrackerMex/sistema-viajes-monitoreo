//! INFRASTRUCTURE: lectura del seguimiento legacy (specs/migracion-lectura-viajes,
//! R17). El cliente de una fila es su `cliente_id` o, si no tiene, el de su
//! despacho, como `obtener_seguimiento.php`.

use sqlx::{FromRow, Postgres, QueryBuilder};

use crate::db::formato::{fecha, instante};
use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::fechas::Fecha;
use crate::domain::paginacion::Paginacion;
use crate::domain::viajes::FiltroDeCliente;

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct FilaSeguimiento {
    pub id: i64,
    pub cliente_id: Option<i64>,
    pub despacho_id: Option<i64>,
    pub tramo_numero: Option<i64>,
    pub folio: String,
    pub unidad: String,
    pub fecha_programada: String,
    pub operador_monitoreo: Option<String>,
    pub gps_estado: Option<String>,
    pub gps_timestamp: Option<String>,
    pub real_salida_unidad: Option<String>,
    pub real_carga: Option<String>,
    pub real_salida: Option<String>,
    pub real_descarga: Option<String>,
    pub real_vacio: Option<String>,
    pub requiere_regreso_origen: bool,
    pub regreso_origen_programado: Option<String>,
    pub regreso_origen_real: Option<String>,
    pub cita_salida_unidad: Option<String>,
    pub cita_carga: Option<String>,
    pub cita_salida: Option<String>,
    pub cita_descarga: Option<String>,
    pub confirmacion_entrega: Option<String>,
    pub estatus: Option<String>,
    pub estatus_especial: Option<String>,
    pub observaciones: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct FilaIncidenciaDeSeguimiento {
    pub estado: String,
    pub importada: bool,
    pub version: String,
    pub id: i64,
    pub seguimiento_id: i64,
    pub tipo: String,
    pub severidad: Option<String>,
    pub fecha: Option<String>,
    pub direccion: Option<String>,
}

/// Los filtros de R17, ya validados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FiltrosDeSeguimiento {
    pub clientes: FiltroDeCliente,
    pub despachos: Option<Vec<i64>>,
    pub desde: Option<Fecha>,
    pub hasta: Option<Fecha>,
    /// Para un rol cliente (E2): el despacho solo se asocia si es de un
    /// cliente de `clientes` y del mismo cliente que la fila, cuando la fila
    /// tiene uno; si no, `despacho_id` y `tramo_numero` salen nulos y
    /// `despachos` no lo encuentra. Monitoreo ve el vínculo tal cual.
    pub solo_despachos_del_cliente: bool,
}

/// `FROM … WHERE …` de las filas que cumplen los filtros, con `d` el
/// despacho asociado (E2) y `despacho_id` su id para el usuario.
fn filtrar(sql: &mut QueryBuilder<Postgres>, filtros: &FiltrosDeSeguimiento) {
    sql.push(" FROM seguimiento_despacho s LEFT JOIN despachos d ON d.id = s.despacho_id");
    match (&filtros.clientes, filtros.solo_despachos_del_cliente) {
        (FiltroDeCliente::Clientes(ids), true) => {
            sql.push(
                " AND (s.cliente_id IS NULL OR d.cliente_id = s.cliente_id) \
                 AND d.cliente_id = ANY(",
            );
            sql.push_bind(ids.clone());
            sql.push(")");
        }
        (FiltroDeCliente::Todos, true) => {
            sql.push(" AND (s.cliente_id IS NULL OR d.cliente_id = s.cliente_id)");
        }
        (_, false) => {}
    }
    sql.push(" WHERE true");
    if let FiltroDeCliente::Clientes(ids) = &filtros.clientes {
        sql.push(" AND COALESCE(s.cliente_id, d.cliente_id) = ANY(");
        sql.push_bind(ids.clone());
        sql.push(")");
    }
    if let Some(despachos) = &filtros.despachos {
        sql.push(format!(" AND {} = ANY(", despacho_id(filtros)));
        sql.push_bind(despachos.clone());
        sql.push(")");
    }
    if let Some(desde) = filtros.desde {
        sql.push(" AND s.fecha_programada >= ");
        sql.push_bind(desde.to_string());
        sql.push("::date");
    }
    if let Some(hasta) = filtros.hasta {
        sql.push(" AND s.fecha_programada <= ");
        sql.push_bind(hasta.to_string());
        sql.push("::date");
    }
}

/// El `despacho_id` que ve el usuario (E2).
fn despacho_id(filtros: &FiltrosDeSeguimiento) -> &'static str {
    if filtros.solo_despachos_del_cliente {
        "d.id"
    } else {
        "s.despacho_id"
    }
}

/// Una página, por `fecha_programada` desc, `unidad` e `id` desc.
pub async fn pagina(
    tx: &mut TransaccionDeUsuario,
    filtros: &FiltrosDeSeguimiento,
    paginacion: Paginacion,
) -> Result<Vec<FilaSeguimiento>, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new(format!(
        "SELECT s.id, COALESCE(s.cliente_id, d.cliente_id) AS cliente_id, {} AS despacho_id, \
           d.tramo_numero, s.folio, s.unidad, {} AS fecha_programada, \
           s.operador_monitoreo, s.gps_estado, {} AS gps_timestamp, \
           {} AS real_salida_unidad, {} AS real_carga, {} AS real_salida, \
           {} AS real_descarga, {} AS real_vacio, s.requiere_regreso_origen, \
           {} AS regreso_origen_programado, {} AS regreso_origen_real, \
           {} AS cita_salida_unidad, {} AS cita_carga, {} AS cita_salida, \
           {} AS cita_descarga, s.confirmacion_entrega, s.estatus, s.estatus_especial, \
           s.observaciones",
        despacho_id(filtros),
        fecha("s.fecha_programada"),
        instante("s.gps_timestamp"),
        instante("s.real_salida_unidad"),
        instante("s.real_carga"),
        instante("s.real_salida"),
        instante("s.real_descarga"),
        instante("s.real_vacio"),
        instante("s.regreso_origen_programado"),
        instante("s.regreso_origen_real"),
        instante("s.cita_salida_unidad"),
        instante("s.cita_carga"),
        instante("s.cita_salida"),
        instante("s.cita_descarga"),
    ));
    filtrar(&mut sql, filtros);
    sql.push(" ORDER BY s.fecha_programada DESC, s.unidad, s.id DESC LIMIT ");
    sql.push_bind(paginacion.limite);
    sql.push(" OFFSET ");
    sql.push_bind(paginacion.desplazamiento());
    sql.build_query_as::<FilaSeguimiento>()
        .fetch_all(tx.conexion())
        .await
}

/// Cuántas filas cumplen los filtros.
pub async fn total(
    tx: &mut TransaccionDeUsuario,
    filtros: &FiltrosDeSeguimiento,
) -> Result<i64, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new("SELECT count(*)");
    filtrar(&mut sql, filtros);
    sql.build_query_scalar::<i64>()
        .fetch_one(tx.conexion())
        .await
}

/// Las incidencias de las filas de `seguimientos` que cumplen los filtros
/// (los mismos de la página: la barrera del cliente también aquí), por
/// fila, `fecha` e `id`.
pub async fn incidencias_de(
    tx: &mut TransaccionDeUsuario,
    seguimientos: &[i64],
    filtros: &FiltrosDeSeguimiento,
) -> Result<Vec<FilaIncidenciaDeSeguimiento>, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new(format!(
        "SELECT COALESCE(e.estado, 'abierta') AS estado, COALESCE(e.importada, true) AS importada, \
           {} AS version, i.id, i.seguimiento_id, i.tipo, i.severidad, {} AS fecha, i.direccion \
         FROM seguimiento_incidencias i \
         LEFT JOIN estados_incidencia e ON e.origen = 'seguimiento' AND e.incidencia_id = i.id \
         WHERE e.anulada IS NOT TRUE AND i.seguimiento_id = ANY(",
        super::version::incidencia("seguimiento", "i"),
        instante("i.fecha"),
    ));
    sql.push_bind(seguimientos.to_vec());
    sql.push(") AND i.seguimiento_id IN (SELECT s.id");
    filtrar(&mut sql, filtros);
    sql.push(") ORDER BY i.seguimiento_id, i.fecha, i.id");
    sql.build_query_as::<FilaIncidenciaDeSeguimiento>()
        .fetch_all(tx.conexion())
        .await
}
