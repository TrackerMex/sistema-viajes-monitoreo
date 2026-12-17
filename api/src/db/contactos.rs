//! INFRASTRUCTURE: contactos de emergencia de un cliente
//! (`directorio_monitoreo`) y números de emergencia por estado
//! (specs/migracion-portal-cliente, R38–R41).
//!
//! Toda consulta del directorio lleva el filtro explícito de cliente, además
//! de RLS (R47). Teléfonos y correos nunca van a la traza.

use sqlx::{FromRow, Postgres, QueryBuilder};

use crate::db::formato::{solo_de, version};
use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::viajes::FiltroDeCliente;

#[derive(Clone, PartialEq, Eq, FromRow)]
pub struct FilaContacto {
    pub id: i64,
    pub cliente_id: i64,
    pub cliente: String,
    pub nombre: String,
    pub cargo: Option<String>,
    pub area: Option<String>,
    pub prioridad: Option<String>,
    /// Como se guardan: varios en un texto, separados.
    pub telefonos: Option<String>,
    pub correos: Option<String>,
    pub acciones: Option<String>,
    pub observaciones: Option<String>,
    pub activo: bool,
    pub version: String,
}

/// Los datos de un contacto que escribe el portal.
#[derive(Clone, PartialEq, Eq)]
pub struct DatosDeContacto {
    pub nombre: String,
    pub cargo: Option<String>,
    pub area: Option<String>,
    pub prioridad: Option<String>,
    pub telefonos: Option<String>,
    pub correos: Option<String>,
    pub acciones: Option<String>,
    pub observaciones: Option<String>,
}

fn consulta() -> QueryBuilder<Postgres> {
    QueryBuilder::new(format!(
        "SELECT d.id, d.cliente_id, c.nombre::text AS cliente, d.nombre, d.cargo, d.area, \
                d.prioridad, d.telefonos, d.correos, d.acciones, d.observaciones, d.activo, \
                {} AS version \
         FROM directorio_monitoreo d JOIN clientes c ON c.id = d.cliente_id WHERE ",
        version("d"),
    ))
}

/// Los contactos activos de `cliente`, o de todos los clientes del filtro,
/// por `nombre` (como la collation del PHP) e `id` (R38).
pub async fn activos(
    tx: &mut TransaccionDeUsuario,
    cliente: Option<i64>,
    clientes: &FiltroDeCliente,
) -> Result<Vec<FilaContacto>, sqlx::Error> {
    let mut sql = consulta();
    sql.push("d.activo");
    if let Some(cliente) = cliente {
        sql.push(" AND d.cliente_id = ");
        sql.push_bind(cliente);
    }
    solo_de(&mut sql, "d.cliente_id", clientes);
    sql.push(" ORDER BY d.nombre COLLATE ci_ai, d.id");
    sql.build_query_as().fetch_all(tx.conexion()).await
}

/// El contacto `id`, también dado de baja: quien llama decide si lo acepta.
pub async fn leer(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    clientes: &FiltroDeCliente,
) -> Result<Option<FilaContacto>, sqlx::Error> {
    let mut sql = consulta();
    sql.push("d.id = ");
    sql.push_bind(id);
    solo_de(&mut sql, "d.cliente_id", clientes);
    sql.build_query_as().fetch_optional(tx.conexion()).await
}

/// Serializa los cambios de un contacto hasta el final de la transacción. No
/// dice si existe: quien llama lo relee después con su filtro.
pub async fn bloquear(tx: &mut TransaccionDeUsuario, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('contacto:' || $1::text, 0))")
        .bind(id)
        .execute(tx.conexion())
        .await?;
    Ok(())
}

pub async fn insertar(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    datos: &DatosDeContacto,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO directorio_monitoreo \
             (cliente_id, nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id",
    )
    .bind(cliente)
    .bind(&datos.nombre)
    .bind(&datos.cargo)
    .bind(&datos.area)
    .bind(&datos.prioridad)
    .bind(&datos.telefonos)
    .bind(&datos.correos)
    .bind(&datos.acciones)
    .bind(&datos.observaciones)
    .fetch_one(tx.conexion())
    .await
}

/// Guarda los datos de un contacto activo. Da las filas que cambió.
pub async fn actualizar(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    clientes: &FiltroDeCliente,
    datos: &DatosDeContacto,
) -> Result<u64, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new("UPDATE directorio_monitoreo d SET nombre = ");
    sql.push_bind(&datos.nombre);
    for (columna, valor) in [
        ("cargo", &datos.cargo),
        ("area", &datos.area),
        ("prioridad", &datos.prioridad),
        ("telefonos", &datos.telefonos),
        ("correos", &datos.correos),
        ("acciones", &datos.acciones),
        ("observaciones", &datos.observaciones),
    ] {
        sql.push(format!(", {columna} = "));
        sql.push_bind(valor);
    }
    sql.push(" WHERE d.activo AND d.id = ");
    sql.push_bind(id);
    solo_de(&mut sql, "d.cliente_id", clientes);
    Ok(sql.build().execute(tx.conexion()).await?.rows_affected())
}

pub async fn dar_de_baja(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    clientes: &FiltroDeCliente,
) -> Result<u64, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new(
        "UPDATE directorio_monitoreo d SET activo = false WHERE d.activo AND d.id = ",
    );
    sql.push_bind(id);
    solo_de(&mut sql, "d.cliente_id", clientes);
    Ok(sql.build().execute(tx.conexion()).await?.rows_affected())
}

/// `(estado, municipio, numero)` como se guardan, en el orden de
/// `obtener_numeros_emergencia.php` (R41). Sin cliente: la ruta solo deja
/// pasar a monitoreo.
pub async fn numeros_de_emergencia(
    tx: &mut TransaccionDeUsuario,
) -> Result<Vec<(Option<String>, Option<String>, Option<String>)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT estado, municipio, numero FROM numeros_emergencia_estado \
         ORDER BY estado COLLATE ci_ai NULLS FIRST, municipio COLLATE ci_ai NULLS FIRST, id",
    )
    .fetch_all(tx.conexion())
    .await
}
