//! La campana de mensajes y sus marcas de lectura (R7, R8).

use sqlx::PgPool;

use super::{exigir_rol, exigir_viaje, rechazo};
use crate::db::mensajes::Conversacion;
use crate::db::sesion::{transaccion_de_lectura, transaccion_de_usuario};
use crate::db::{estado_copia, fase, mensajes_lecturas as db};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub struct SinLeer {
    pub conversaciones: Vec<Conversacion>,
    pub solo_lectura: bool,
}

pub enum Marca {
    Una(i64, i64),
    Todas(i64),
}

pub async fn listar_sin_leer(pool: &PgPool, usuario: &Usuario) -> Result<SinLeer, AppError> {
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    exigir_rol(&mut tx, usuario).await?;
    let conversaciones = db::sin_leer(&mut tx, usuario).await?;
    // En la misma foto que la lista, como en la 12. Si la fase no se puede
    // leer, la respuesta dice «solo lectura» en vez de fallar.
    let solo_lectura = match estado_copia::para_usuario(&mut tx).await {
        Ok((encendida, _, _)) => {
            tx.commit().await?;
            !encendida
        }
        Err(_) => {
            tracing::warn!("no se pudo leer la fase de escritura al listar mensajes sin leer");
            true
        }
    };
    Ok(SinLeer {
        conversaciones,
        solo_lectura,
    })
}

pub async fn marcar_leidos(
    pool: &PgPool,
    usuario: &Usuario,
    marca: Marca,
) -> Result<SinLeer, AppError> {
    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    exigir_rol(&mut tx, usuario).await?;
    fase::confirmar_escritura(&mut tx)
        .await
        .map_err(AppError::para_notificaciones)?;
    let (viaje, hasta) = match marca {
        Marca::Una(viaje, hasta) => {
            exigir_viaje(&mut tx, usuario, viaje).await?;
            (Some(viaje), hasta)
        }
        Marca::Todas(hasta) => (None, hasta),
    };
    db::marcar(&mut tx, usuario, viaje, hasta)
        .await
        .map_err(rechazo)?;
    let conversaciones = db::sin_leer(&mut tx, usuario).await?;
    tx.commit().await?;
    Ok(SinLeer {
        conversaciones,
        solo_lectura: false,
    })
}
