//! Aprobar una acción propuesta (motor-reglas, R12/R15): una sola
//! transacción revalida estado, papelera y versión, ejecuta la escritura
//! del tipo reusando los casos de sesión, marca aprobada y resuelve su
//! alerta por decisión, con el evento con actor y regla. El recibo de la 13
//! hace idempotente el `Idempotency-Key` UUID.

use std::time::SystemTime;

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::casos::{incidencias, monitoreo};
use crate::db::{
    alertas::{self, DetalleAccion},
    eventos::{EventoConRegla, registrar, registrar_con_regla},
    fase,
    recibos::{Recibo, nueva_operacion},
    sesion::transaccion_de_usuario,
};
use crate::domain::mensajes::texto_valido;
use crate::domain::roles::Usuario;
use crate::error::AppError;

fn conflicto() -> AppError {
    AppError::ConflictoDelPortal
}

fn parametros(detalle: &DetalleAccion) -> &Value {
    &detalle.accion.parametros
}

fn texto<'a>(valor: &'a Value, campo: &str) -> Result<&'a str, AppError> {
    valor
        .get(campo)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty() && s.chars().count() <= 4000)
        .ok_or_else(|| AppError::datos(campo, "falta o no es válido en la propuesta"))
}

async fn ejecutar(
    tx: &mut crate::db::sesion::TransaccionDeUsuario,
    operacion: &str,
    usuario: &Usuario,
    detalle: &DetalleAccion,
    _ahora: SystemTime,
) -> Result<(), AppError> {
    let parametros = parametros(detalle);
    match detalle.accion.tipo.as_str() {
        "abrir_incidencia" => {
            let viaje = detalle
                .accion
                .viaje_id
                .filter(|_| !detalle.viaje_borrado)
                .ok_or_else(conflicto)?;
            let tramo = detalle.tramo_id.ok_or_else(conflicto)?;
            let severidad = parametros
                .get("severidad")
                .and_then(Value::as_str)
                .filter(|s| matches!(*s, "alta" | "media" | "baja"))
                .ok_or_else(|| AppError::datos("severidad", "debe ser alta, media o baja"))?;
            let fecha: String = sqlx::query_scalar(
                "SELECT to_char(clock_timestamp() AT TIME ZONE 'America/Mexico_City', \
                    'YYYY-MM-DD\"T\"HH24:MI:SS') || '-06:00'",
            )
            .fetch_one(tx.conexion())
            .await?;
            let evento = incidencias::alta(
                tx,
                viaje,
                tramo,
                &json!({
                    "tipo": texto(parametros, "tipo")?,
                    "severidad": severidad,
                    "fecha": fecha,
                    "notas": parametros.get("notas").and_then(Value::as_str),
                }),
            )
            .await?;
            registrar(tx, operacion, &evento).await?;
            Ok(())
        }
        "reasignar_monitorista" => {
            let de = parametros
                .get("de")
                .and_then(Value::as_str)
                .ok_or_else(|| AppError::datos("de", "falta el GEO actual en la propuesta"))?;
            let a = parametros
                .get("a")
                .and_then(Value::as_str)
                .filter(|destino| {
                    crate::domain::reglas::monitorista_saturado::GEOS.contains(destino)
                        && *destino != de
                })
                .ok_or_else(|| AppError::datos("a", "el GEO destino no es válido"))?;
            let tramo_ids = parametros
                .get("tramo_ids")
                .and_then(Value::as_array)
                .ok_or_else(|| AppError::datos("tramo_ids", "faltan los tramos elegibles"))?;
            for tramo_valor in tramo_ids {
                let tramo_id = tramo_valor
                    .as_i64()
                    .ok_or_else(|| AppError::datos("tramo_ids", "un tramo no es válido"))?;
                let (viaje_id, geo_actual, activo) = alertas::tramo_para_reasignar(tx, tramo_id)
                    .await?
                    .ok_or_else(conflicto)?;
                if !activo || geo_actual.as_deref() != Some(de) {
                    return Err(conflicto());
                }
                let eventos = monitoreo::aplicar(
                    tx,
                    viaje_id,
                    Some(tramo_id),
                    "seguimiento",
                    &json!({"operador_monitoreo": a}),
                )
                .await?;
                for evento in eventos {
                    registrar(tx, operacion, &evento).await?;
                }
            }
            let _ = usuario;
            Ok(())
        }
        "avisar_cliente" => {
            let mensaje = parametros
                .get("mensaje")
                .and_then(Value::as_str)
                .and_then(|m| texto_valido(m, crate::domain::mensajes::MENSAJE_MAXIMO))
                .ok_or_else(|| AppError::datos("mensaje", "escribe de 1 a 2000 caracteres"))?;
            let publicado = alertas::publicar_aviso_de_accion(tx, detalle.accion.id, mensaje)
                .await
                .map_err(|error| {
                    if error
                        .as_database_error()
                        .and_then(|base| base.code())
                        .is_some_and(|codigo| codigo == "42501")
                    {
                        AppError::ConflictoDelPortal
                    } else {
                        error.into()
                    }
                })?;
            if publicado.is_none() {
                return Err(conflicto());
            }
            Ok(())
        }
        "tarea" => {
            let _ = texto(parametros, "texto")?;
            Ok(())
        }
        _ => Err(AppError::datos("tipo", "tipo de acción desconocido")),
    }
}

pub async fn aprobar_accion(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    clave_uuid: &str,
    ahora: SystemTime,
) -> Result<alertas::AccionFila, AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    let operacion_recurso = format!("POST /acciones/{id}/aprobar");
    let recibo = Recibo::nuevo(
        usuario.id,
        clave_uuid.to_owned(),
        &operacion_recurso,
        "",
        &json!({"id": id}),
    );
    recibo.reservar(&mut tx).await?;
    if let Some((_, contenido)) = recibo.anterior(&mut tx).await? {
        let fila: alertas::AccionFila =
            serde_json::from_str(&contenido).map_err(|_| AppError::Interno)?;
        tx.commit().await?;
        return Ok(fila);
    }

    let detalle = alertas::detalle_para_decidir(&mut tx, id)
        .await?
        .ok_or(AppError::NoEncontrado)?;
    if detalle.accion.estado != "pendiente" || detalle.viaje_borrado {
        return Err(conflicto());
    }

    let operacion = nueva_operacion(&mut tx).await?;
    ejecutar(&mut tx, &operacion, usuario, &detalle, ahora).await?;

    if !alertas::decidir(&mut tx, id, "aprobada", None).await? {
        return Err(conflicto());
    }
    alertas::resolver_por_decision(&mut tx, detalle.accion.alerta_id).await?;
    registrar_con_regla(
        &mut tx,
        &operacion,
        &EventoConRegla {
            accion: "accion_aprobada".to_owned(),
            entidad: "accion".to_owned(),
            entidad_id: id,
            viaje_id: detalle.accion.viaje_id,
            tramo_numero: detalle
                .accion
                .tramo_numero
                .and_then(|n| i32::try_from(n).ok()),
            antes: Some(json!({"estado": "pendiente"})),
            despues: Some(json!({"estado": "aprobada", "tipo": detalle.accion.tipo})),
            motivo: None,
            regla: Some(detalle.accion.regla.clone()),
        },
    )
    .await?;

    let fila = alertas::accion_por_id(&mut tx, id)
        .await?
        .ok_or(AppError::Interno)?;
    recibo
        .confirmar(
            &mut tx,
            200,
            &serde_json::to_string(&fila).map_err(|_| AppError::Interno)?,
        )
        .await?;
    tx.commit().await?;
    Ok(fila)
}
