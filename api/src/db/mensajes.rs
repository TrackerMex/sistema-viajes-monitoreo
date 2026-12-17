//! Conversación de un viaje, avisos al operador y lecturas (mensajes-viaje).

use sqlx::{FromRow, Postgres, Transaction};

use super::formato::instante;
use super::sesion::TransaccionDeUsuario;
use crate::domain::roles::Rol;

/// Un mensaje de la conversación (R2).
#[derive(Debug, FromRow)]
pub struct Mensaje {
    pub id: i64,
    pub viaje_id: i64,
    pub autor_nombre: String,
    pub origen: String,
    pub cuerpo: String,
    pub regla_proponente: Option<String>,
    pub created_at: String,
}

/// Un aviso al operador. Sin `Debug`: lleva su teléfono.
#[derive(FromRow)]
pub struct Aviso {
    pub id: i64,
    pub viaje_id: i64,
    pub tramo_id: Option<i64>,
    pub operador: Option<String>,
    pub telefono: String,
    pub mensaje: String,
    pub created_at: String,
}

/// Un viaje con mensajes sin leer, con el último de la otra parte (R7).
#[derive(Debug, FromRow)]
pub struct Conversacion {
    pub viaje_id: i64,
    pub folio: String,
    pub cliente: String,
    pub no_leidos: i64,
    /// Sin leer en todas las conversaciones, también las que no caben.
    pub total_no_leidos: i64,
    pub mensaje_id: i64,
    pub autor_nombre: String,
    pub origen: String,
    pub cuerpo: String,
    pub created_at: String,
}

fn columnas() -> String {
    format!(
        "id, viaje_id, autor_nombre, origen, cuerpo, regla_proponente, {} AS created_at",
        instante("created_at")
    )
}

/// El rol efectivo del usuario de la transacción, o `None` si ya no tiene.
pub async fn rol_actual(tx: &mut TransaccionDeUsuario) -> Result<Option<Rol>, sqlx::Error> {
    let rol: Option<String> = sqlx::query_scalar("SELECT tracker_rol_actual()::text")
        .fetch_one(tx.conexion())
        .await?;
    Ok(rol.and_then(|rol| rol.parse().ok()))
}

pub async fn es_del_viaje(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    cliente: i64,
    mensaje: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM viaje_mensajes \
                         WHERE id = $1 AND viaje_id = $2 AND cliente_id = $3)",
    )
    .bind(mensaje)
    .bind(viaje)
    .bind(cliente)
    .fetch_one(tx.conexion())
    .await
}

pub async fn total(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    cliente: i64,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM viaje_mensajes WHERE viaje_id = $1 AND cliente_id = $2",
    )
    .bind(viaje)
    .bind(cliente)
    .fetch_one(tx.conexion())
    .await
}

/// Los mensajes más recientes del viaje, del último al primero; con
/// `antes_de`, los más recientes anteriores a ese mensaje.
pub async fn recientes(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    cliente: i64,
    cuantos: i64,
    antes_de: Option<i64>,
) -> Result<Vec<Mensaje>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {} FROM viaje_mensajes m WHERE m.viaje_id = $1 AND m.cliente_id = $2 \
            AND ($4::bigint IS NULL OR (m.created_at, m.id) < \
                (SELECT c.created_at, c.id FROM viaje_mensajes c WHERE c.id = $4)) \
          ORDER BY m.created_at DESC, m.id DESC LIMIT $3",
        columnas()
    )))
    .bind(viaje)
    .bind(cliente)
    .bind(cuantos)
    .bind(antes_de)
    .fetch_all(tx.conexion())
    .await
}

pub struct MensajeNuevo<'a> {
    pub viaje: i64,
    pub cliente: i64,
    pub origen: &'a str,
    pub cuerpo: &'a str,
}

/// Firma con el usuario de la transacción. La hora la pone la base.
pub async fn insertar(
    tx: &mut TransaccionDeUsuario,
    nuevo: &MensajeNuevo<'_>,
) -> Result<Mensaje, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "INSERT INTO viaje_mensajes (viaje_id, cliente_id, autor_id, autor_nombre, origen, cuerpo) \
         VALUES ($1, $2, tracker_usuario_actual(), \
                 (SELECT u.nombre FROM usuarios u WHERE u.id = tracker_usuario_actual()), $3, $4) \
         RETURNING {}",
        columnas()
    )))
    .bind(nuevo.viaje)
    .bind(nuevo.cliente)
    .bind(nuevo.origen)
    .bind(nuevo.cuerpo)
    .fetch_one(tx.conexion())
    .await
}

pub async fn por_id(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    cliente: i64,
    mensaje: i64,
) -> Result<Option<Mensaje>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {} FROM viaje_mensajes WHERE id = $1 AND viaje_id = $2 AND cliente_id = $3",
        columnas()
    )))
    .bind(mensaje)
    .bind(viaje)
    .bind(cliente)
    .fetch_optional(tx.conexion())
    .await
}

/// Escribe el mensaje de una regla y su evento con el rol de servicio (0018).
/// `None` si el viaje no está a la vista del cliente.
pub async fn publicar_de_regla(
    tx: &mut Transaction<'_, Postgres>,
    viaje: i64,
    regla: &str,
    nombre: &str,
    cuerpo: &str,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_publicar_aviso_regla($1, $2, $3, $4)")
        .bind(viaje)
        .bind(regla)
        .bind(nombre)
        .bind(cuerpo)
        .fetch_one(&mut **tx)
        .await
}
