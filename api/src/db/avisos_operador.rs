//! Avisos al operador (`viaje_avisos_operador`, mensajes-viaje, R6). El
//! teléfono solo vive en esa tabla, que ningún rol cliente lee.

use sqlx::FromRow;

use super::formato::instante;
use super::mensajes::Aviso;
use super::sesion::TransaccionDeUsuario;

/// A quién se avisa. Sin `Debug`: lleva teléfonos.
#[derive(FromRow)]
pub struct Destino {
    pub operador: Option<String>,
    pub telefonos_del_operador: Option<String>,
    pub telefonos_de_la_unidad: Option<String>,
}

pub struct AvisoNuevo<'a> {
    pub viaje: i64,
    pub tramo: Option<i64>,
    pub cliente: i64,
    pub operador: Option<&'a str>,
    pub telefono: &'a str,
    pub mensaje: &'a str,
}

fn columnas() -> String {
    format!(
        "id, viaje_id, tramo_id, operador, telefono, mensaje, {} AS created_at",
        instante("created_at")
    )
}

/// La cadena viaje → unidad → operador asignado. Sin él, el nombre escrito en
/// la unidad.
pub async fn destino_del_viaje(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
) -> Result<Option<Destino>, sqlx::Error> {
    sqlx::query_as(
        "SELECT coalesce(nullif(btrim(o.nombre::text), ''), nullif(btrim(u.operador::text), '')) \
                    AS operador, \
                o.telefonos AS telefonos_del_operador, u.telefonos AS telefonos_de_la_unidad \
           FROM viajes v \
           JOIN unidades u ON u.id = v.unidad_id AND u.cliente_id = v.cliente_id \
           LEFT JOIN operadores o ON o.id = u.operador_id AND o.cliente_id = u.cliente_id \
          WHERE v.id = $1",
    )
    .bind(viaje)
    .fetch_optional(tx.conexion())
    .await
}

/// El número de un tramo de ese viaje fuera de la papelera.
pub async fn numero_de_tramo(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    tramo: i64,
) -> Result<Option<i32>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT tramo_numero::int4 FROM viaje_tramos \
          WHERE id = $1 AND viaje_id = $2 AND eliminado_at IS NULL",
    )
    .bind(tramo)
    .bind(viaje)
    .fetch_optional(tx.conexion())
    .await
}

/// Firma con el usuario de la transacción. La hora la pone la base.
pub async fn insertar(
    tx: &mut TransaccionDeUsuario,
    nuevo: &AvisoNuevo<'_>,
) -> Result<Aviso, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "INSERT INTO viaje_avisos_operador \
             (viaje_id, tramo_id, cliente_id, actor_id, operador, telefono, mensaje) \
         VALUES ($1, $2, $3, tracker_usuario_actual(), $4, $5, $6) RETURNING {}",
        columnas()
    )))
    .bind(nuevo.viaje)
    .bind(nuevo.tramo)
    .bind(nuevo.cliente)
    .bind(nuevo.operador)
    .bind(nuevo.telefono)
    .bind(nuevo.mensaje)
    .fetch_one(tx.conexion())
    .await
}

pub async fn por_id(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    aviso: i64,
) -> Result<Option<Aviso>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {} FROM viaje_avisos_operador WHERE id = $1 AND viaje_id = $2",
        columnas()
    )))
    .bind(aviso)
    .bind(viaje)
    .fetch_optional(tx.conexion())
    .await
}
