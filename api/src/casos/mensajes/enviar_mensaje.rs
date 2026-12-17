//! Enviar un mensaje a la conversación de un viaje (R3).

use serde_json::{Value, json};
use sqlx::PgPool;

use super::envio::{Envio, Huella, campos};
use super::{db, rechazo};
use crate::db::mensajes::{Mensaje, MensajeNuevo};
use crate::domain::mensajes::{MENSAJE_MAXIMO, texto_valido};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn enviar_mensaje(
    pool: &PgPool,
    usuario: &Usuario,
    viaje: i64,
    clave: String,
    cuerpo: &Value,
) -> Result<Mensaje, AppError> {
    let mut envio = Envio::abrir(pool, usuario, viaje, clave, "mensajes", cuerpo).await?;
    let texto = leer(cuerpo)?;
    let cliente = envio.cliente;
    if let Some(id) = envio.repetido().await? {
        return db::por_id(&mut envio.tx, viaje, cliente, id)
            .await?
            .ok_or(AppError::Interno);
    }
    let origen = if usuario.rol.es_monitoreo() {
        "monitoreo"
    } else {
        "cliente"
    };
    let nuevo = MensajeNuevo {
        viaje,
        cliente,
        origen,
        cuerpo: texto,
    };
    let mensaje = db::insertar(&mut envio.tx, &nuevo).await.map_err(rechazo)?;
    envio
        .confirmar(Huella {
            accion: "mensaje_enviado",
            entidad: "mensaje",
            id: mensaje.id,
            tramo_numero: None,
            despues: Some(json!({ "origen": origen })),
        })
        .await?;
    Ok(mensaje)
}

fn leer(cuerpo: &Value) -> Result<&str, AppError> {
    campos(cuerpo, &["cuerpo"])?
        .get("cuerpo")
        .and_then(Value::as_str)
        .and_then(|texto| texto_valido(texto, MENSAJE_MAXIMO))
        .ok_or_else(|| AppError::datos("cuerpo", "escribe de 1 a 2000 caracteres"))
}
