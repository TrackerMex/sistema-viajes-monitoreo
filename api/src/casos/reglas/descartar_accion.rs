//! Descartar una acción propuesta (motor-reglas, R14): la marca descartada
//! con su motivo opcional (≤ 500) y cierra su alerta por decisión; la
//! condición no vuelve a disparar hasta limpiarse y reaparecer (el job solo
//! crea alertas nuevas cuando no hay una activa del mismo alcance).

use serde_json::json;
use sqlx::PgPool;

use crate::db::{
    alertas,
    eventos::{EventoConRegla, registrar_con_regla},
    fase,
    recibos::nueva_operacion,
    sesion::transaccion_de_usuario,
};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn descartar_accion(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    version: i64,
    motivo: Option<&str>,
) -> Result<alertas::AccionFila, AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let motivo = motivo.map(str::trim).filter(|m| !m.is_empty());
    if motivo.is_some_and(|m| m.chars().count() > 500) {
        return Err(AppError::datos(
            "motivo",
            "el motivo puede tener hasta 500 caracteres",
        ));
    }

    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    let detalle = alertas::detalle_para_decidir(&mut tx, id)
        .await?
        .ok_or(AppError::NoEncontrado)?;
    if detalle.accion.estado != "pendiente" || detalle.accion.version != version {
        return Err(AppError::ConflictoDelPortal);
    }
    if !alertas::decidir(&mut tx, id, "descartada", motivo).await? {
        return Err(AppError::ConflictoDelPortal);
    }
    alertas::resolver_por_decision(&mut tx, detalle.accion.alerta_id).await?;
    let operacion = nueva_operacion(&mut tx).await?;
    registrar_con_regla(
        &mut tx,
        &operacion,
        &EventoConRegla {
            accion: "accion_descartada".to_owned(),
            entidad: "accion".to_owned(),
            entidad_id: id,
            viaje_id: detalle.accion.viaje_id,
            tramo_numero: detalle
                .accion
                .tramo_numero
                .and_then(|n| i32::try_from(n).ok()),
            antes: Some(json!({"estado": "pendiente"})),
            despues: Some(json!({"estado": "descartada", "tipo": detalle.accion.tipo})),
            motivo: motivo.map(str::to_owned),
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
