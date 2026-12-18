//! Editar los parámetros de una acción pendiente (motor-reglas, R13):
//! valida según el tipo, guarda con la `version` en 1 más y deja el evento
//! con actor y regla. Versión vieja o acción no pendiente → 409 sin «viaje».

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::db::{
    alertas,
    eventos::{EventoConRegla, registrar_con_regla},
    fase,
    recibos::nueva_operacion,
    sesion::transaccion_de_usuario,
};
use crate::domain::mensajes::{MENSAJE_MAXIMO, texto_valido};
use crate::domain::reglas::monitorista_saturado::GEOS;
use crate::domain::roles::Usuario;
use crate::error::AppError;

fn conflicto() -> AppError {
    AppError::ConflictoDelPortal
}

/// Fusiona lo editado sobre los parámetros guardados y lo valida por tipo.
fn fusionar(tipo: &str, guardados: &Value, editados: &Value) -> Result<Value, AppError> {
    let mut fusion = guardados
        .as_object()
        .cloned()
        .ok_or_else(|| AppError::datos("parametros", "debe ser un objeto JSON"))?;
    let obj = |campo: &str| -> Result<Value, AppError> {
        editados
            .get(campo)
            .cloned()
            .ok_or_else(|| AppError::datos(campo, "falta en los parámetros"))
    };
    match tipo {
        "avisar_cliente" => {
            let mensaje = obj("mensaje")?;
            let texto = mensaje
                .as_str()
                .and_then(|m| texto_valido(m, MENSAJE_MAXIMO))
                .ok_or_else(|| AppError::datos("mensaje", "escribe de 1 a 2000 caracteres"))?;
            fusion.insert("mensaje".to_owned(), json!(texto));
            if let Some(detalle) = editados.get("incluir_detalle") {
                let detalle = detalle
                    .as_bool()
                    .ok_or_else(|| AppError::datos("incluir_detalle", "debe ser sí o no"))?;
                fusion.insert("incluir_detalle".to_owned(), json!(detalle));
            }
        }
        "abrir_incidencia" => {
            if let Some(severidad) = editados.get("severidad") {
                let severidad = severidad
                    .as_str()
                    .filter(|s| matches!(*s, "alta" | "media" | "baja"))
                    .ok_or_else(|| AppError::datos("severidad", "debe ser alta, media o baja"))?;
                fusion.insert("severidad".to_owned(), json!(severidad));
            }
            if let Some(notas) = editados.get("notas") {
                let notas = notas
                    .as_str()
                    .filter(|s| s.chars().count() <= 4000)
                    .ok_or_else(|| {
                        AppError::datos("notas", "debe ser texto de hasta 4000 caracteres")
                    })?;
                fusion.insert("notas".to_owned(), json!(notas));
            }
        }
        "reasignar_monitorista" => {
            let destino = obj("a")?;
            let destino = destino
                .as_str()
                .filter(|destino| {
                    GEOS.contains(destino)
                        && guardados.get("de").and_then(Value::as_str) != Some(*destino)
                })
                .ok_or_else(|| {
                    AppError::datos("a", "el GEO destino debe ser válido y distinto del actual")
                })?;
            fusion.insert("a".to_owned(), json!(destino));
            if let Some(ids) = editados.get("tramo_ids") {
                if !ids.is_array() {
                    return Err(AppError::datos("tramo_ids", "debe ser una lista de tramos"));
                }
                fusion.insert("tramo_ids".to_owned(), ids.clone());
            }
        }
        "tarea" => {
            let texto = obj("texto")?;
            let texto = texto
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty() && s.chars().count() <= 500)
                .ok_or_else(|| AppError::datos("texto", "escribe de 1 a 500 caracteres"))?;
            fusion.insert("texto".to_owned(), json!(texto));
        }
        _ => return Err(AppError::datos("tipo", "tipo de acción desconocido")),
    }
    Ok(Value::Object(fusion))
}

pub async fn editar_accion(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    version: i64,
    parametros_editados: &Value,
) -> Result<alertas::AccionFila, AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    let detalle = alertas::detalle_para_decidir(&mut tx, id)
        .await?
        .ok_or(AppError::NoEncontrado)?;
    if detalle.accion.estado != "pendiente" || detalle.accion.version != version {
        return Err(conflicto());
    }
    let fusionados = fusionar(
        &detalle.accion.tipo,
        &detalle.accion.parametros,
        parametros_editados,
    )?;
    if !alertas::guardar_parametros(&mut tx, id, version, &fusionados).await? {
        return Err(conflicto());
    }
    let operacion = nueva_operacion(&mut tx).await?;
    registrar_con_regla(
        &mut tx,
        &operacion,
        &EventoConRegla {
            accion: "accion_editada".to_owned(),
            entidad: "accion".to_owned(),
            entidad_id: id,
            viaje_id: detalle.accion.viaje_id,
            tramo_numero: detalle
                .accion
                .tramo_numero
                .and_then(|n| i32::try_from(n).ok()),
            antes: Some(detalle.accion.parametros.clone()),
            despues: Some(fusionados),
            motivo: None,
            regla: Some(detalle.accion.regla.clone()),
        },
    )
    .await?;
    let fila = alertas::accion_por_id(&mut tx, id)
        .await?
        .ok_or(AppError::Interno)?;
    tx.commit().await?;
    Ok(fila)
}
