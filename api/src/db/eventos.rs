//! Eventos de negocio de monitoreo (R6, R8). Un evento por entidad dentro
//! de la misma transacción que la mutación y su recibo de idempotencia.

use serde_json::Value;

use crate::db::sesion::TransaccionDeUsuario;

/// El caso de uso construye la proyección de campos modificados, nunca el
/// cuerpo HTTP ni una fila completa. No recibe identidad, folio ni cliente.
pub struct Evento {
    pub accion: String,
    pub entidad: String,
    pub entidad_id: i64,
    pub viaje_id: i64,
    pub tramo_numero: Option<i32>,
    pub antes: Option<Value>,
    pub despues: Option<Value>,
    pub motivo: Option<String>,
}

// Defensa adicional ante una proyección accidental de campos reservados.
// No se silencian cambios: si falla el evento debe revertirse la operación.
fn contiene_datos_reservados(valor: &Value) -> bool {
    match valor {
        Value::Array(elementos) => elementos.iter().any(contiene_datos_reservados),
        Value::Object(campos) => campos.iter().any(|(nombre, valor)| {
            let nombre = nombre.to_lowercase();
            nombre.split('_').any(|parte| {
                matches!(
                    parte,
                    "authorization"
                        | "cookie"
                        | "password"
                        | "clave"
                        | "token"
                        | "url"
                        | "enlace"
                        | "telefono"
                        | "telefonos"
                        | "teléfono"
                        | "teléfonos"
                )
            }) || contiene_datos_reservados(valor)
        }),
        _ => false,
    }
}

/// El llamador ya confirmó la fase y bloqueó el viaje. Un error, incluida
/// la ausencia del viaje o del actor, obliga al llamador a descartar la tx.
pub async fn registrar(
    tx: &mut TransaccionDeUsuario,
    operacion: &str,
    evento: &Evento,
) -> Result<i64, sqlx::Error> {
    if evento.antes.as_ref().is_some_and(contiene_datos_reservados)
        || evento
            .despues
            .as_ref()
            .is_some_and(contiene_datos_reservados)
    {
        return Err(sqlx::Error::Protocol("Campo reservado en el evento".into()));
    }

    sqlx::query_scalar(
        "INSERT INTO bitacora_eventos
            (operacion_id, actor_id, actor_nombre, accion, entidad, entidad_id,
             cliente_id, viaje_id, folio, tramo_numero, antes, despues, motivo)
         SELECT $1::text::uuid, u.id, u.nombre, $2, $3, $4,
                v.cliente_id, v.id, v.folio, $6, $7::text::jsonb, $8::text::jsonb, $9
           FROM viajes v
           JOIN usuarios u ON u.id = tracker_usuario_actual()
          WHERE v.id = $5 AND (tracker_es_monitoreo()
                OR v.cliente_id = ANY(tracker_clientes_del_usuario()))
         RETURNING id",
    )
    .bind(operacion)
    .bind(&evento.accion)
    .bind(&evento.entidad)
    .bind(evento.entidad_id)
    .bind(evento.viaje_id)
    .bind(evento.tramo_numero)
    .bind(evento.antes.as_ref().map(Value::to_string))
    .bind(evento.despues.as_ref().map(Value::to_string))
    .bind(&evento.motivo)
    .fetch_one(tx.conexion())
    .await
}

/// El histórico de seguimiento puede carecer de cliente o despacho.
/// Nunca se deduce un viaje por coincidencias del folio.
pub async fn registrar_en_seguimiento(
    tx: &mut TransaccionDeUsuario,
    operacion: &str,
    id: i64,
    accion: &str,
    antes: &Value,
    despues: &Value,
    motivo: Option<&str>,
) -> Result<i64, sqlx::Error> {
    if contiene_datos_reservados(antes) || contiene_datos_reservados(despues) {
        return Err(sqlx::Error::Protocol("Campo reservado en el evento".into()));
    }
    sqlx::query_scalar(
        "INSERT INTO bitacora_eventos (operacion_id,actor_id,actor_nombre,accion,entidad,entidad_id,
            cliente_id,folio,tramo_numero,antes,despues,motivo)
         SELECT $1::text::uuid,u.id,u.nombre,$2,'incidencia_seguimiento',i.id,
                COALESCE(s.cliente_id, d.cliente_id),s.folio,d.tramo_numero,
                $4::text::jsonb, $5::text::jsonb, $6
         FROM seguimiento_incidencias i JOIN seguimiento_despacho s ON s.id=i.seguimiento_id
         JOIN usuarios u ON u.id=tracker_usuario_actual()
         LEFT JOIN despachos d ON d.id=s.despacho_id
         WHERE i.id=$3 AND d.eliminado_at IS NULL AND tracker_es_monitoreo() RETURNING id",
    )
    .bind(operacion)
    .bind(accion)
    .bind(id)
    .bind(antes.to_string())
    .bind(despues.to_string())
    .bind(motivo)
    .fetch_one(tx.conexion())
    .await
}
