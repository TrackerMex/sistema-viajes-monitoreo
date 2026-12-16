//! INFRASTRUCTURE: catálogo de operadores de un cliente
//! (specs/migracion-portal-cliente, R31–R34).
//!
//! Toda consulta lleva el filtro explícito de cliente, además de RLS (R47).
//! Los teléfonos nunca van a la traza.

use sqlx::{FromRow, Postgres, QueryBuilder};

use crate::db::formato::{instante, solo_de, version};
use crate::db::programacion::{bloquear_asesor, clave_operador};
use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::AppError;

#[derive(Clone, PartialEq, Eq, FromRow)]
pub struct FilaOperador {
    pub id: i64,
    pub cliente_id: i64,
    pub nombre: String,
    pub telefonos: Option<String>,
    pub activo: bool,
    /// También cambia con la baja, porque incluye `activo`.
    pub version: String,
    pub created_at: String,
    pub updated_at: String,
}

fn consulta() -> QueryBuilder<Postgres> {
    QueryBuilder::new(format!(
        "SELECT o.id, o.cliente_id, o.nombre, o.telefonos, o.activo, {} AS version, \
                {} AS created_at, {} AS updated_at \
         FROM operadores o WHERE ",
        version("o"),
        instante("o.created_at"),
        instante("o.updated_at"),
    ))
}

/// Los operadores activos de `cliente`, por `nombre` e `id` (R31).
pub async fn activos_del_cliente(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    clientes: &FiltroDeCliente,
) -> Result<Vec<FilaOperador>, sqlx::Error> {
    let mut sql = consulta();
    sql.push("o.activo AND o.cliente_id = ");
    sql.push_bind(cliente);
    solo_de(&mut sql, "o.cliente_id", clientes);
    sql.push(" ORDER BY o.nombre, o.id");
    sql.build_query_as().fetch_all(tx.conexion()).await
}

/// El operador `id`, también dado de baja: quien llama decide si lo acepta.
pub async fn leer(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    clientes: &FiltroDeCliente,
) -> Result<Option<FilaOperador>, sqlx::Error> {
    let mut sql = consulta();
    sql.push("o.id = ");
    sql.push_bind(id);
    solo_de(&mut sql, "o.cliente_id", clientes);
    sql.build_query_as().fetch_optional(tx.conexion()).await
}

/// Bloqueos por operador de `db/programacion.rs`, en orden. Van después de los
/// de económico y unidad.
pub async fn bloquear(tx: &mut TransaccionDeUsuario, ids: &[i64]) -> Result<(), AppError> {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    for id in ids {
        bloquear_asesor(tx, &clave_operador(id)).await?;
    }
    Ok(())
}

/// Hay otro operador activo del cliente con ese nombre, sin distinguir
/// mayúsculas, acentos ni espacios a los lados (R32).
pub async fn nombre_en_uso(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    nombre: &str,
    excepto: Option<i64>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM operadores o \
         WHERE o.cliente_id = $1 AND o.activo AND o.id IS DISTINCT FROM $3 \
           AND btrim(o.nombre) COLLATE ci_ai = btrim($2::text))",
    )
    .bind(cliente)
    .bind(nombre)
    .bind(excepto)
    .fetch_one(tx.conexion())
    .await
}

pub async fn insertar(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    nombre: &str,
    telefonos: Option<&str>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO operadores (cliente_id, nombre, telefonos) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(cliente)
    .bind(nombre)
    .bind(telefonos)
    .fetch_one(tx.conexion())
    .await
}

/// Guarda el nombre y los teléfonos de un operador activo. Da las filas que
/// cambió.
pub async fn actualizar(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    clientes: &FiltroDeCliente,
    nombre: &str,
    telefonos: Option<&str>,
) -> Result<u64, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new("UPDATE operadores o SET nombre = ");
    sql.push_bind(nombre);
    sql.push(", telefonos = ");
    sql.push_bind(telefonos);
    sql.push(" WHERE o.activo AND o.id = ");
    sql.push_bind(id);
    solo_de(&mut sql, "o.cliente_id", clientes);
    Ok(sql.build().execute(tx.conexion()).await?.rows_affected())
}

pub async fn dar_de_baja(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    clientes: &FiltroDeCliente,
) -> Result<u64, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new(
        "UPDATE operadores o SET activo = false WHERE o.activo AND o.id = ",
    );
    sql.push_bind(id);
    solo_de(&mut sql, "o.cliente_id", clientes);
    Ok(sql.build().execute(tx.conexion()).await?.rows_affected())
}
