//! INFRASTRUCTURE: lectura de despachos (specs/migracion-lectura-viajes, R16).

use sqlx::{FromRow, Postgres, QueryBuilder};

use crate::db::formato::{fecha, instante};
use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::fechas::Fecha;
use crate::domain::paginacion::Paginacion;
use crate::domain::viajes::FiltroDeCliente;

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct FilaDespacho {
    pub id: i64,
    pub cliente_id: i64,
    pub cliente_nombre: String,
    pub unidad_id: i64,
    pub economico: String,
    pub placas: Option<String>,
    pub equipos: Option<String>,
    pub operador: Option<String>,
    pub telefonos: Option<String>,
    pub folio: String,
    pub fecha_programada: String,
    pub tramo_numero: i64,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
    pub instrucciones: Option<String>,
    pub salida_patio_programada: Option<String>,
    pub cita_carga: Option<String>,
    pub salida_carga_programada: Option<String>,
    pub descarga_programada: Option<String>,
    pub lectores: Vec<String>,
}

/// Los filtros de R16, ya validados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FiltrosDeDespachos {
    pub clientes: FiltroDeCliente,
    pub desde: Option<Fecha>,
    pub hasta: Option<Fecha>,
    /// Despachos con este lector (sin distinguir mayúsculas).
    pub lector: Option<String>,
}

/// La unidad solo se asocia si es del mismo cliente que el despacho (E2).
const DESDE_DESPACHOS: &str = " FROM despachos d \
    JOIN clientes c ON c.id = d.cliente_id \
    JOIN unidades u ON u.id = d.unidad_id AND u.cliente_id = d.cliente_id \
    WHERE d.eliminado_at IS NULL AND c.activo AND u.activo";

fn filtrar(sql: &mut QueryBuilder<Postgres>, filtros: &FiltrosDeDespachos) {
    sql.push(DESDE_DESPACHOS);
    if let FiltroDeCliente::Clientes(ids) = &filtros.clientes {
        sql.push(" AND d.cliente_id = ANY(");
        sql.push_bind(ids.clone());
        sql.push(")");
    }
    if let Some(desde) = filtros.desde {
        sql.push(" AND d.fecha_programada >= ");
        sql.push_bind(desde.to_string());
        sql.push("::date");
    }
    if let Some(hasta) = filtros.hasta {
        sql.push(" AND d.fecha_programada <= ");
        sql.push_bind(hasta.to_string());
        sql.push("::date");
    }
    if let Some(lector) = &filtros.lector {
        // usuarios.email es ci_ai: sin distinguir mayúsculas (ni acentos),
        // como LOWER(email) = ? en utf8mb4_unicode_ci del PHP.
        sql.push(
            " AND EXISTS (SELECT 1 FROM despacho_lectores dlf \
              JOIN usuarios uf ON uf.id = dlf.usuario_id \
              WHERE dlf.despacho_id = d.id AND uf.email = ",
        );
        sql.push_bind(lector.clone());
        sql.push(")");
    }
}

/// Una página de despachos. Con `solo_el_lector`, `lectores` trae solo el
/// correo de ese usuario (un rol cliente, pregunta 2 de la spec).
pub async fn pagina(
    tx: &mut TransaccionDeUsuario,
    filtros: &FiltrosDeDespachos,
    solo_el_lector: Option<i64>,
    paginacion: Paginacion,
) -> Result<Vec<FilaDespacho>, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new(format!(
        "SELECT d.id, d.cliente_id, c.nombre AS cliente_nombre, d.unidad_id, u.economico, \
           u.placas, u.equipos, u.operador, u.telefonos, d.folio, \
           {} AS fecha_programada, d.tramo_numero, d.ruta, d.origen, d.lugar_carga, \
           d.destino, d.instrucciones, \
           {} AS salida_patio_programada, {} AS cita_carga, \
           {} AS salida_carga_programada, {} AS descarga_programada, \
           ARRAY(SELECT lu.email::text FROM despacho_lectores dl \
             JOIN usuarios lu ON lu.id = dl.usuario_id \
             WHERE dl.despacho_id = d.id",
        fecha("d.fecha_programada"),
        instante("d.salida_patio_programada"),
        instante("d.cita_carga"),
        instante("d.salida_carga_programada"),
        instante("d.descarga_programada"),
    ));
    if let Some(usuario) = solo_el_lector {
        sql.push(" AND lu.id = ");
        sql.push_bind(usuario);
    }
    sql.push(" ORDER BY lu.email, lu.id) AS lectores");
    filtrar(&mut sql, filtros);
    sql.push(
        " ORDER BY d.fecha_programada DESC, c.nombre, u.economico, d.tramo_numero, d.id \
         LIMIT ",
    );
    sql.push_bind(paginacion.limite);
    sql.push(" OFFSET ");
    sql.push_bind(paginacion.desplazamiento());
    sql.build_query_as::<FilaDespacho>()
        .fetch_all(tx.conexion())
        .await
}

/// Cuántos despachos cumplen los filtros.
pub async fn total(
    tx: &mut TransaccionDeUsuario,
    filtros: &FiltrosDeDespachos,
) -> Result<i64, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new("SELECT count(*)");
    filtrar(&mut sql, filtros);
    sql.build_query_scalar::<i64>()
        .fetch_one(tx.conexion())
        .await
}
