//! Registrar un aviso al operador para abrirlo en WhatsApp (R5, R6). Tracker no
//! envía nada: la ruta arma el enlace con el teléfono y el texto del aviso.

use serde_json::Value;
use sqlx::PgPool;

use super::envio::{Envio, Huella, campos};
use super::rechazo;
use crate::db::avisos_operador::{self as db, AvisoNuevo};
use crate::db::mensajes::Aviso;
use crate::domain::mensajes::{
    AVISO_MAXIMO, telefono_de_whatsapp, telefonos_para_avisar, texto_valido,
};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn avisar_operador(
    pool: &PgPool,
    usuario: &Usuario,
    viaje: i64,
    clave: String,
    cuerpo: &Value,
) -> Result<Aviso, AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let mut envio = Envio::abrir(pool, usuario, viaje, clave, "avisos-operador", cuerpo).await?;
    let (mensaje, tramo) = leer(cuerpo)?;
    if let Some(id) = envio.repetido().await? {
        return db::por_id(&mut envio.tx, viaje, id)
            .await?
            .ok_or(AppError::Interno);
    }
    let tramo_numero = match tramo {
        Some(tramo) => Some(
            db::numero_de_tramo(&mut envio.tx, viaje, tramo)
                .await?
                .ok_or(AppError::NoEncontrado)?,
        ),
        None => None,
    };
    let destino = db::destino_del_viaje(&mut envio.tx, viaje)
        .await?
        .ok_or(AppError::NoEncontrado)?;
    let telefono = telefonos_para_avisar(
        destino.telefonos_del_operador.as_deref(),
        destino.telefonos_de_la_unidad.as_deref(),
    )
    .and_then(telefono_de_whatsapp)
    .ok_or_else(|| {
        AppError::datos(
            "teléfono del operador",
            "captura uno de 10 a 15 dígitos en su ficha o en la de la unidad",
        )
    })?;
    let nuevo = AvisoNuevo {
        viaje,
        tramo,
        cliente: envio.cliente,
        operador: destino.operador.as_deref(),
        telefono: &telefono,
        mensaje,
    };
    let aviso = db::insertar(&mut envio.tx, &nuevo).await.map_err(rechazo)?;
    envio
        .confirmar(Huella {
            accion: "aviso_operador_whatsapp",
            entidad: "aviso_operador",
            id: aviso.id,
            tramo_numero,
            despues: None,
        })
        .await?;
    Ok(aviso)
}

fn leer(cuerpo: &Value) -> Result<(&str, Option<i64>), AppError> {
    let campos = campos(cuerpo, &["mensaje", "tramo_id"])?;
    let mensaje = campos
        .get("mensaje")
        .and_then(Value::as_str)
        .and_then(|texto| texto_valido(texto, AVISO_MAXIMO))
        .ok_or_else(|| AppError::datos("mensaje", "escribe de 1 a 1000 caracteres"))?;
    let tramo = campos
        .get("tramo_id")
        .map(|valor| {
            valor
                .as_i64()
                .filter(|id| *id > 0)
                .ok_or_else(|| AppError::datos("tramo_id", "debe ser un entero positivo"))
        })
        .transpose()?;
    Ok((mensaje, tramo))
}
