//! INFRASTRUCTURE: unidades de un cliente (specs/migracion-lectura-viajes,
//! R14; specs/migracion-portal-cliente, R33–R37).
//!
//! Toda consulta lleva el filtro explícito de cliente, además de RLS (R47).
//! Los teléfonos nunca van a la traza.

use sqlx::{FromRow, Postgres, QueryBuilder};

use crate::db::formato::{solo_de, version};
use crate::db::programacion::{bloquear_asesor, clave_unidad};
use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::AppError;

#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct FilaUnidad {
    pub id: i64,
    pub cliente_id: i64,
    pub economico: String,
    pub placas: Option<String>,
    pub operador: Option<String>,
    pub telefonos: Option<String>,
    pub equipos: Option<String>,
    /// El operador activo del catálogo del cliente; nulo si no tiene uno,
    /// aunque `operador` conserve un nombre heredado.
    pub operador_id: Option<i64>,
    /// `unidades.operador_id` tal cual, también el de un operador dado de
    /// baja: es el que bloquean y conservan las escrituras.
    pub operador_asignado: Option<i64>,
    pub activo: bool,
    /// Cambia también al reasignar o renombrar su operador (R36).
    pub version: String,
}

/// Los datos de una unidad que escribe el portal.
#[derive(Clone, PartialEq, Eq)]
pub struct DatosDeUnidad {
    pub economico: String,
    pub placas: Option<String>,
    pub operador_id: Option<i64>,
    /// Copia del nombre del operador (R33, R37).
    pub operador: Option<String>,
    pub telefonos: Option<String>,
    pub equipos: Option<String>,
}

fn consulta() -> QueryBuilder<Postgres> {
    QueryBuilder::new(format!(
        "SELECT u.id, u.cliente_id, u.economico, u.placas, u.operador, u.telefonos, u.equipos, \
                CASE WHEN o.activo THEN o.id END AS operador_id, \
                u.operador_id AS operador_asignado, u.activo, {} AS version \
         FROM unidades u \
         LEFT JOIN operadores o ON o.id = u.operador_id AND o.cliente_id = u.cliente_id \
         WHERE ",
        version("u, o.nombre, o.activo"),
    ))
}

/// Las unidades activas de `cliente`, por `economico` e `id`, si `cliente` es
/// de `clientes`.
pub async fn activas_del_cliente(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    clientes: &FiltroDeCliente,
) -> Result<Vec<FilaUnidad>, sqlx::Error> {
    let mut sql = consulta();
    sql.push("u.activo AND u.cliente_id = ");
    sql.push_bind(cliente);
    solo_de(&mut sql, "u.cliente_id", clientes);
    sql.push(" ORDER BY u.economico, u.id");
    sql.build_query_as().fetch_all(tx.conexion()).await
}

/// La unidad `id`, también dada de baja: quien llama decide si la acepta.
pub async fn leer(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    clientes: &FiltroDeCliente,
) -> Result<Option<FilaUnidad>, sqlx::Error> {
    let mut sql = consulta();
    sql.push("u.id = ");
    sql.push_bind(id);
    solo_de(&mut sql, "u.cliente_id", clientes);
    sql.build_query_as().fetch_optional(tx.conexion()).await
}

/// La unidad del cliente con ese económico, activa o dada de baja, sin
/// distinguir mayúsculas, acentos ni espacios a los lados (R35, R37), salvo
/// `excepto`.
pub async fn con_economico(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    economico: &str,
    excepto: Option<i64>,
    clientes: &FiltroDeCliente,
) -> Result<Option<FilaUnidad>, sqlx::Error> {
    let mut sql = consulta();
    sql.push("u.cliente_id = ");
    sql.push_bind(cliente);
    sql.push(" AND btrim(u.economico) COLLATE ci_ai = btrim(");
    sql.push_bind(economico);
    sql.push("::text) AND u.id IS DISTINCT FROM ");
    sql.push_bind(excepto);
    solo_de(&mut sql, "u.cliente_id", clientes);
    // Dos filas solo si un dato heredado trae espacios: primero la activa.
    sql.push(" ORDER BY u.activo DESC, u.id LIMIT 1");
    sql.build_query_as().fetch_optional(tx.conexion()).await
}

/// Bloqueos por unidad de `db/programacion.rs`, en orden. Van después del de
/// económico y antes de los de operador.
pub async fn bloquear(tx: &mut TransaccionDeUsuario, ids: &[i64]) -> Result<(), AppError> {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    for id in ids {
        bloquear_asesor(tx, &clave_unidad(id)).await?;
    }
    Ok(())
}

/// Las unidades con ese operador asignado, por `id`; con `solo_activas`, sin
/// las dadas de baja (R33, R34).
pub async fn del_operador(
    tx: &mut TransaccionDeUsuario,
    operador: i64,
    solo_activas: bool,
    clientes: &FiltroDeCliente,
) -> Result<Vec<FilaUnidad>, sqlx::Error> {
    let mut sql = consulta();
    sql.push("u.operador_id = ");
    sql.push_bind(operador);
    if solo_activas {
        sql.push(" AND u.activo");
    }
    solo_de(&mut sql, "u.cliente_id", clientes);
    sql.push(" ORDER BY u.id");
    sql.build_query_as().fetch_all(tx.conexion()).await
}

/// Tiene un viaje activo (Términos, «Viaje activo»).
pub async fn con_viajes_activos(
    tx: &mut TransaccionDeUsuario,
    unidad: i64,
    clientes: &FiltroDeCliente,
) -> Result<bool, sqlx::Error> {
    let mut sql = QueryBuilder::new("SELECT EXISTS (SELECT FROM viajes v WHERE v.unidad_id = ");
    sql.push_bind(unidad);
    solo_de(&mut sql, "v.cliente_id", clientes);
    sql.push(
        " AND v.eliminado_at IS NULL AND v.estado IN ('planificado', 'en_curso') \
           AND EXISTS (SELECT FROM viaje_tramos t WHERE t.viaje_id = v.id \
               AND t.eliminado_at IS NULL AND t.estado <> 'cancelado'))",
    );
    sql.build_query_scalar().fetch_one(tx.conexion()).await
}

pub async fn insertar(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    datos: &DatosDeUnidad,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO unidades (cliente_id, economico, placas, operador_id, operador, telefonos, \
                               equipos) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(cliente)
    .bind(&datos.economico)
    .bind(&datos.placas)
    .bind(datos.operador_id)
    .bind(&datos.operador)
    .bind(&datos.telefonos)
    .bind(&datos.equipos)
    .fetch_one(tx.conexion())
    .await
}

/// Guarda los datos y deja la unidad activa: con la de una unidad dada de
/// baja, la reactiva (R35). Da las filas que cambió.
pub async fn guardar(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    clientes: &FiltroDeCliente,
    datos: &DatosDeUnidad,
) -> Result<u64, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new("UPDATE unidades u SET activo = true");
    for (columna, valor) in [
        ("economico", Some(&datos.economico)),
        ("placas", datos.placas.as_ref()),
        ("operador", datos.operador.as_ref()),
        ("telefonos", datos.telefonos.as_ref()),
        ("equipos", datos.equipos.as_ref()),
    ] {
        sql.push(format!(", {columna} = "));
        sql.push_bind(valor);
    }
    sql.push(", operador_id = ");
    sql.push_bind(datos.operador_id);
    sql.push(" WHERE u.id = ");
    sql.push_bind(id);
    solo_de(&mut sql, "u.cliente_id", clientes);
    Ok(sql.build().execute(tx.conexion()).await?.rows_affected())
}

/// Copia el nombre nuevo de un operador a una de sus unidades (R33).
pub async fn copiar_nombre_del_operador(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    clientes: &FiltroDeCliente,
    nombre: &str,
) -> Result<u64, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new("UPDATE unidades u SET operador = ");
    sql.push_bind(nombre);
    sql.push(" WHERE u.id = ");
    sql.push_bind(id);
    solo_de(&mut sql, "u.cliente_id", clientes);
    Ok(sql.build().execute(tx.conexion()).await?.rows_affected())
}
