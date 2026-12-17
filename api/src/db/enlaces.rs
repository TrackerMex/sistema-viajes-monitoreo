//! El enlace público de un viaje (enlace-publico-seguimiento): consultas de
//! `enlaces` con la transacción de quien comparte. La lectura sin sesión está
//! en `db::seguimiento_publico`.
//!
//! La vigencia se mide con `now()` de PostgreSQL, el mismo reloj con el que
//! `tracker_enlace_publico` decide si el enlace abre.

use serde_json::{Value, json};
use sqlx::FromRow;

use super::formato::instante;
use super::programacion::bloquear_asesor;
use super::sesion::TransaccionDeUsuario;
use crate::domain::enlaces::{CambioDeEnlace, EnlaceNuevo, Token};
use crate::domain::viajes::FiltroDeCliente;
use crate::error::AppError;

/// Un enlace sin revocar. Sin `Debug`: lleva el token.
#[derive(FromRow)]
pub struct Enlace {
    pub id: i64,
    token: String,
    pub mostrar_mapa: bool,
    pub mostrar_horarios: bool,
    pub mostrar_operador: bool,
    pub vence_el: String,
}

impl Enlace {
    /// Ruta relativa: la web la completa con su origen.
    pub fn url(&self) -> String {
        format!("/s/{}", self.token)
    }

    /// Lo que un evento puede decir del enlace: nunca su token ni su URL.
    pub fn para_evento(&self) -> Value {
        json!({
            "mostrar_mapa": self.mostrar_mapa,
            "mostrar_horarios": self.mostrar_horarios,
            "mostrar_operador": self.mostrar_operador,
            "vence_el": self.vence_el,
        })
    }
}

fn columnas() -> String {
    format!(
        "id, token, mostrar_mapa, mostrar_horarios, mostrar_operador, {} AS vence_el",
        instante("vence_el")
    )
}

/// El mismo bloqueo por viaje que toman la papelera y las demás escrituras.
pub async fn bloquear_viaje(tx: &mut TransaccionDeUsuario, viaje: i64) -> Result<(), AppError> {
    bloquear_asesor(tx, &format!("viaje:{viaje}")).await
}

/// El cliente de un viaje que se puede compartir: visible para el usuario y
/// con la misma visibilidad que `tracker_enlace_publico`.
pub async fn cliente_del_viaje(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    clientes: &FiltroDeCliente,
) -> Result<Option<i64>, sqlx::Error> {
    let clientes = match clientes {
        FiltroDeCliente::Todos => None,
        FiltroDeCliente::Clientes(ids) => Some(ids.as_slice()),
    };
    sqlx::query_scalar(
        "SELECT v.cliente_id FROM viajes v \
           JOIN clientes c ON c.id = v.cliente_id AND c.activo \
           JOIN unidades u ON u.id = v.unidad_id AND u.cliente_id = v.cliente_id AND u.activo \
          WHERE v.id = $1 AND v.eliminado_at IS NULL \
            AND ($2::bigint[] IS NULL OR v.cliente_id = ANY($2)) \
            AND EXISTS (SELECT FROM viaje_tramos t WHERE t.viaje_id = v.id \
                AND t.eliminado_at IS NULL \
                AND (t.estado <> 'cancelado' OR v.estado = 'cancelado'))",
    )
    .bind(viaje)
    .bind(clientes)
    .fetch_optional(tx.conexion())
    .await
}

/// El enlace activo del viaje: ni revocado ni vencido.
pub async fn activo(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
) -> Result<Option<Enlace>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {} FROM enlaces WHERE viaje_id = $1 AND revocado_en IS NULL AND vence_el > now()",
        columnas()
    )))
    .bind(viaje)
    .fetch_optional(tx.conexion())
    .await
}

pub async fn insertar(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    nuevo: &EnlaceNuevo,
    token: &Token,
) -> Result<Enlace, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "INSERT INTO enlaces (viaje_id, token_hash, token, mostrar_mapa, mostrar_horarios, \
                              mostrar_operador, vence_el, creado_por) \
         VALUES ($1, $2, $3, $4, $5, $6, now() + make_interval(hours => $7), \
                 tracker_usuario_actual()) RETURNING {}",
        columnas()
    )))
    .bind(viaje)
    .bind(token.huella())
    .bind(token.como_texto())
    .bind(nuevo.mostrar_mapa)
    .bind(nuevo.mostrar_horarios)
    .bind(nuevo.mostrar_operador)
    .bind(nuevo.vigencia.horas())
    .fetch_one(tx.conexion())
    .await
}

/// `None` si, contada desde la creación, la vigencia pedida ya pasó.
pub async fn actualizar(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    cambio: &CambioDeEnlace,
) -> Result<Option<Enlace>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "UPDATE enlaces SET mostrar_mapa = coalesce($2, mostrar_mapa), \
                            mostrar_horarios = coalesce($3, mostrar_horarios), \
                            mostrar_operador = coalesce($4, mostrar_operador), \
                            vence_el = coalesce(creado_en + make_interval(hours => $5), vence_el) \
          WHERE id = $1 AND coalesce(creado_en + make_interval(hours => $5), vence_el) > now() \
         RETURNING {}",
        columnas()
    )))
    .bind(id)
    .bind(cambio.mostrar_mapa)
    .bind(cambio.mostrar_horarios)
    .bind(cambio.mostrar_operador)
    .bind(cambio.vigencia.map(|vigencia| vigencia.horas()))
    .fetch_optional(tx.conexion())
    .await
}

/// Apaga lo que el viaje tenga sin revocar y borra su token. Un enlace vencido
/// también se cierra: ocupa el único lugar del viaje.
pub async fn revocar(tx: &mut TransaccionDeUsuario, viaje: i64) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE enlaces SET revocado_en = now(), token = NULL \
          WHERE viaje_id = $1 AND revocado_en IS NULL",
    )
    .bind(viaje)
    .execute(tx.conexion())
    .await?;
    Ok(())
}

/// Deja el evento de un enlace. Va aparte de `eventos::registrar` porque un
/// `cliente_editor` puede escribirlo, pero no leer la bitácora: un `RETURNING`
/// fallaría por RLS.
pub async fn registrar(
    tx: &mut TransaccionDeUsuario,
    operacion: &str,
    accion: &str,
    enlace: i64,
    antes: Option<&Value>,
    despues: Option<&Value>,
) -> Result<(), AppError> {
    let filas = sqlx::query(
        "INSERT INTO bitacora_eventos (operacion_id, actor_id, actor_nombre, accion, entidad, \
                entidad_id, cliente_id, viaje_id, folio, antes, despues) \
         SELECT $1::text::uuid, u.id, u.nombre, $2, 'enlace', e.id, v.cliente_id, v.id, v.folio, \
                $4::text::jsonb, $5::text::jsonb \
           FROM enlaces e JOIN viajes v ON v.id = e.viaje_id \
           JOIN usuarios u ON u.id = tracker_usuario_actual() \
          WHERE e.id = $3",
    )
    .bind(operacion)
    .bind(accion)
    .bind(enlace)
    .bind(antes.map(Value::to_string))
    .bind(despues.map(Value::to_string))
    .execute(tx.conexion())
    .await?
    .rows_affected();
    if filas == 1 {
        Ok(())
    } else {
        tracing::error!("un cambio de enlace se quedó sin su evento");
        Err(AppError::Interno)
    }
}
