//! Consultas del cálculo de periodo (migracion-importar-informes, R17–R20):
//! un solo conjunto de filas tipadas para la vista, el guardado y las
//! descargas, dentro de la transacción de lectura de la persona. La
//! visibilidad sigue a la de la 5 (cliente y unidad activos, papelera fuera
//! vía `eliminado_at`); el recorte temporal es el de design §7.

use sqlx::{FromRow, Postgres, QueryBuilder};

use crate::casos::informes::periodo::FiltrosDePeriodo;
use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::informes::TramoParaClasificar;
use crate::domain::viajes::{FiltroDeCliente, FiltrosDeViajes};

/// Una fila cruda de la selección del periodo, tal como salió de la base.
/// La clasificación y la validación GPS se resuelven en el dominio.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct FilaDelPeriodo {
    pub viaje_id: i64,
    pub folio: String,
    pub economico: String,
    pub cliente_id: i64,
    pub cliente: String,
    pub estado_viaje: String,
    pub tramo_id: i64,
    pub tramo_numero: i64,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
    pub estado_tramo: String,
    pub salida_patio_seg: Option<i64>,
    pub salida_patio_real_seg: Option<i64>,
    pub cita_carga_seg: Option<i64>,
    pub cita_carga_real_seg: Option<i64>,
    pub salida_carga_seg: Option<i64>,
    pub salida_carga_real_seg: Option<i64>,
    pub descarga_programada_seg: Option<i64>,
    pub descarga_real_seg: Option<i64>,
    pub requiere_regreso_origen: bool,
    pub regreso_origen_programado_seg: Option<i64>,
    pub regreso_origen_real_seg: Option<i64>,
    pub gps_estado: Option<String>,
    pub gps_timestamp_seg: Option<i64>,
}

/// Los tipos crudos de las incidencias no anuladas de la selección:
/// (tramo_id, tipo tal como se guardó).
pub type FilaDeIncidencia = (i64, Option<String>);

impl FilaDelPeriodo {
    /// Los datos puros para clasificar este tramo (R18).
    pub fn para_clasificar(&self) -> TramoParaClasificar {
        TramoParaClasificar {
            estado: self.estado_tramo.clone(),
            estado_viaje: self.estado_viaje.clone(),
            descarga_real: self.descarga_real_seg,
            descarga_programada: self.descarga_programada_seg,
            regreso_real: self.regreso_origen_real_seg,
            regreso_programado: self.regreso_origen_programado_seg,
            requiere_regreso: self.requiere_regreso_origen,
        }
    }
}

fn con_reloj(ahora: f64) -> QueryBuilder<Postgres> {
    let mut consulta = QueryBuilder::new("WITH reloj AS (SELECT to_timestamp(");
    consulta.push_bind(ahora);
    consulta.push("::float8) AS ahora) ");
    consulta
}

fn de_los_clientes(consulta: &mut QueryBuilder<Postgres>, clientes: &FiltroDeCliente) {
    if let FiltroDeCliente::Clientes(ids) = clientes {
        consulta.push(" AND v.cliente_id = ANY(");
        consulta.push_bind(ids.clone());
        consulta.push(")");
    }
}

/// Las filas de la selección del periodo, en orden reciente de la 5 y luego
/// número de tramo e id ascendente. En KPI el viaje entra si su intervalo
/// cruza el periodo inclusivo; en ejecutivo el tramo entra solo si su salida
/// de patio programada (fecha local) cae dentro, y sin salida queda fuera.
pub async fn filas_del_periodo(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    filtros: &FiltrosDePeriodo,
    clientes: &FiltroDeCliente,
) -> Result<Vec<FilaDelPeriodo>, sqlx::Error> {
    let mut sql = con_reloj(ahora);
    sql.push(
        "SELECT v.id AS viaje_id, v.folio, u.economico, v.cliente_id, \
         c.nombre AS cliente, v.estado::text AS estado_viaje, \
         t.id AS tramo_id, t.tramo_numero, t.ruta, t.origen, t.lugar_carga, \
         t.destino, t.estado::text AS estado_tramo, \
         CAST(extract(epoch FROM t.salida_patio) AS bigint) AS salida_patio_seg, \
         CAST(extract(epoch FROM t.salida_patio_real) AS bigint) AS salida_patio_real_seg, \
         CAST(extract(epoch FROM t.cita_carga) AS bigint) AS cita_carga_seg, \
         CAST(extract(epoch FROM t.cita_carga_real) AS bigint) AS cita_carga_real_seg, \
         CAST(extract(epoch FROM t.salida_carga) AS bigint) AS salida_carga_seg, \
         CAST(extract(epoch FROM t.salida_carga_real) AS bigint) AS salida_carga_real_seg, \
         CAST(extract(epoch FROM t.descarga_programada) AS bigint) AS descarga_programada_seg, \
         CAST(extract(epoch FROM t.descarga_real) AS bigint) AS descarga_real_seg, \
         t.requiere_regreso_origen, \
         CAST(extract(epoch FROM t.regreso_origen_programado) AS bigint) AS regreso_origen_programado_seg, \
         CAST(extract(epoch FROM t.regreso_origen_real) AS bigint) AS regreso_origen_real_seg, \
         t.gps_estado, \
         CAST(extract(epoch FROM t.gps_timestamp) AS bigint) AS gps_timestamp_seg \
         FROM viajes v CROSS JOIN reloj r \
         JOIN clientes c ON c.id = v.cliente_id AND c.activo \
         JOIN unidades u ON u.id = v.unidad_id AND u.cliente_id = v.cliente_id AND u.activo \
         JOIN viaje_tramos t ON t.viaje_id = v.id AND t.eliminado_at IS NULL \
         WHERE v.eliminado_at IS NULL",
    );
    de_los_clientes(&mut sql, clientes);
    if let Some(unidad) = filtros.unidad {
        sql.push(" AND v.unidad_id = ");
        sql.push_bind(unidad);
    }
    if let Some(estado) = &filtros.estado_viaje {
        sql.push(" AND v.estado = ");
        sql.push_bind(estado.clone());
        sql.push("::viajes_estado");
    }
    match filtros.vista {
        crate::casos::informes::periodo::VistaInforme::Ejecutivo => {
            sql.push(
                " AND t.salida_patio IS NOT NULL \
                 AND (t.salida_patio AT TIME ZONE 'America/Mexico_City')::date BETWEEN ",
            );
            sql.push_bind(filtros.desde.to_string());
            sql.push("::date AND ");
            sql.push_bind(filtros.hasta.to_string());
            sql.push("::date");
        }
        crate::casos::informes::periodo::VistaInforme::Kpis => {
            sql.push(" AND v.fecha_inicio <= ");
            sql.push_bind(filtros.hasta.to_string());
            sql.push("::date AND coalesce(v.fecha_fin, v.fecha_inicio) >= ");
            sql.push_bind(filtros.desde.to_string());
            sql.push("::date");
        }
    }
    sql.push(
        " ORDER BY v.fecha_inicio DESC, v.created_at DESC, v.id DESC, t.tramo_numero ASC, t.id ASC",
    );
    sql.build_query_as::<FilaDelPeriodo>()
        .fetch_all(tx.conexion())
        .await
}

/// Los tipos crudos de las incidencias no anuladas de los tramos dados
/// (R20). El histórico de seguimiento por despacho no se mezcla aquí: solo
/// cuentan `viaje_incidencias` de la selección.
pub async fn incidencias_del_periodo(
    tx: &mut TransaccionDeUsuario,
    tramo_ids: &[i64],
) -> Result<Vec<FilaDeIncidencia>, sqlx::Error> {
    if tramo_ids.is_empty() {
        return Ok(Vec::new());
    }
    sqlx::query_as::<_, FilaDeIncidencia>(
        "SELECT vi.tramo_id, vi.tipo FROM viaje_incidencias vi \
         LEFT JOIN estados_incidencia e \
           ON e.origen = 'viaje' AND e.incidencia_id = vi.id \
         WHERE vi.tramo_id = ANY($1) AND e.anulada IS NOT TRUE \
         ORDER BY vi.tramo_id, vi.id",
    )
    .bind(tramo_ids)
    .fetch_all(tx.conexion())
    .await
}

/// Una fila de `facetas.clientes`: clientes activos con viajes en la
/// selección, con su conteo de viajes.
#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct FacetaCliente {
    pub cliente_id: i64,
    pub nombre: String,
    pub viajes: i64,
}

/// Clientes activos con viajes que cumplen los filtros del listado **sin**
/// el filtro de clientes (R17): las opciones de los informes salen de aquí,
/// no de la ruta solo-admin de la 14.
pub async fn facetas_de_clientes(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    filtros: &FiltrosDeViajes,
    clientes: &FiltroDeCliente,
) -> Result<Vec<FacetaCliente>, sqlx::Error> {
    let mut sql = con_reloj(ahora);
    sql.push(
        "SELECT c.id AS cliente_id, c.nombre, count(*) AS viajes \
         FROM viajes v CROSS JOIN reloj r \
         JOIN clientes c ON c.id = v.cliente_id AND c.activo \
         JOIN unidades u ON u.id = v.unidad_id AND u.cliente_id = v.cliente_id AND u.activo \
         WHERE v.eliminado_at IS NULL \
           AND EXISTS (SELECT 1 FROM viaje_tramos tv \
                       WHERE tv.viaje_id = v.id AND tv.eliminado_at IS NULL",
    );
    // Sin excluir cancelados (2j/9): la selección del KPI los incluye, y un
    // cliente con solo cancelados en el periodo sí aparece en las opciones.
    sql.push(")");
    de_los_clientes(&mut sql, clientes);
    if let Some(unidad) = filtros.unidad {
        sql.push(" AND v.unidad_id = ");
        sql.push_bind(unidad);
    }
    if let Some(desde) = filtros.desde {
        sql.push(" AND (v.fecha_fin >= ");
        sql.push_bind(desde.to_string());
        sql.push("::date OR (v.fecha_fin IS NULL AND v.fecha_inicio >= ");
        sql.push_bind(desde.to_string());
        sql.push("::date))");
    }
    if let Some(hasta) = filtros.hasta {
        sql.push(" AND v.fecha_inicio <= ");
        sql.push_bind(hasta.to_string());
        sql.push("::date");
    }
    if let Some(estado) = &filtros.estado {
        sql.push(" AND v.estado = ");
        sql.push_bind(estado.como_texto());
        sql.push("::viajes_estado");
    }
    sql.push(" GROUP BY c.id, c.nombre ORDER BY c.nombre, c.id LIMIT ");
    sql.push_bind(2_000_i64);
    sql.build_query_as::<FacetaCliente>()
        .fetch_all(tx.conexion())
        .await
}
