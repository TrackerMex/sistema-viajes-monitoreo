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
}

fn filtrar(sql: &mut QueryBuilder<Postgres>, filtros: &FiltrosDeSeguimiento) {
    sql.push(
        " FROM seguimiento_despacho s LEFT JOIN despachos d ON d.id = s.despacho_id \
         WHERE true",
    );
    if let FiltroDeCliente::Clientes(ids) = &filtros.clientes {
        sql.push(" AND COALESCE(s.cliente_id, d.cliente_id) = ANY(");
        sql.push_bind(ids.clone());
        sql.push(")");
    }
    if let Some(despachos) = &filtros.despachos {
        sql.push(" AND s.despacho_id = ANY(");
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

/// Una página, por `fecha_programada` desc, `unidad` e `id` desc.
pub async fn pagina(
    tx: &mut TransaccionDeUsuario,
    filtros: &FiltrosDeSeguimiento,
    paginacion: Paginacion,
) -> Result<Vec<FilaSeguimiento>, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new(format!(
        "SELECT s.id, COALESCE(s.cliente_id, d.cliente_id) AS cliente_id, s.despacho_id, \
           d.tramo_numero, s.folio, s.unidad, {} AS fecha_programada, \
           s.operador_monitoreo, s.gps_estado, {} AS gps_timestamp, \
           {} AS real_salida_unidad, {} AS real_carga, {} AS real_salida, \
           {} AS real_descarga, {} AS real_vacio, s.requiere_regreso_origen, \
           {} AS regreso_origen_programado, {} AS regreso_origen_real, \
           {} AS cita_salida_unidad, {} AS cita_carga, {} AS cita_salida, \
           {} AS cita_descarga, s.confirmacion_entrega, s.estatus, s.estatus_especial, \
           s.observaciones",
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

/// Las incidencias de las filas de `seguimientos`, por fila, `fecha` e `id`.
pub async fn incidencias_de(
    tx: &mut TransaccionDeUsuario,
    seguimientos: &[i64],
) -> Result<Vec<FilaIncidenciaDeSeguimiento>, sqlx::Error> {
    sqlx::query_as::<_, FilaIncidenciaDeSeguimiento>(sqlx::AssertSqlSafe(format!(
        "SELECT i.seguimiento_id, i.tipo, i.severidad, {} AS fecha, i.direccion \
         FROM seguimiento_incidencias i WHERE i.seguimiento_id = ANY($1) \
         ORDER BY i.seguimiento_id, i.fecha, i.id",
        instante("i.fecha"),
    )))
    .bind(seguimientos)
    .fetch_all(tx.conexion())
    .await
}
