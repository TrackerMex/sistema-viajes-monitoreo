//! Conversación de un viaje, aviso al operador y campana de mensajes
//! (mensajes-viaje, R1–R9). Un caso de uso por archivo.

pub mod avisar_operador;
pub mod enviar_mensaje;
mod envio;
pub mod listar_mensajes;
pub mod notificaciones_mensajes;
pub mod publicar_aviso_regla;

use sqlx::PgPool;

use crate::db::enlaces::cliente_del_viaje;
use crate::db::mensajes as db;
use crate::db::sesion::{TransaccionDeUsuario, transaccion_de_lectura};
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::AppError;

/// El acceso pudo cambiar entre la sesión y esta transacción. Sin esta
/// comprobación la RLS lo detiene igual, pero como un fallo interno.
async fn exigir_rol(tx: &mut TransaccionDeUsuario, usuario: &Usuario) -> Result<(), AppError> {
    match db::rol_actual(tx).await? {
        Some(rol) if rol == usuario.rol => Ok(()),
        Some(_) => Err(AppError::SinPermiso),
        None => Err(AppError::SinAcceso),
    }
}

/// El cliente de un viaje a la vista del usuario, con la misma visibilidad que
/// su detalle. Uno ajeno, en la papelera o inexistente da el mismo 404.
async fn exigir_viaje(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    viaje: i64,
) -> Result<i64, AppError> {
    exigir_rol(tx, usuario).await?;
    cliente_del_viaje(tx, viaje, &FiltroDeCliente::para(usuario, None))
        .await?
        .ok_or(AppError::NoEncontrado)
}

/// Comprueba el viaje antes de leer el cuerpo de un envío: el 404 va antes que
/// cualquier error del contenido (R3). Es una lectura aparte para no retener
/// bloqueos mientras llega el cuerpo; quien escribe lo comprueba otra vez.
pub async fn comprobar_viaje(pool: &PgPool, usuario: &Usuario, viaje: i64) -> Result<(), AppError> {
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    exigir_viaje(&mut tx, usuario, viaje).await?;
    tx.commit().await?;
    Ok(())
}

/// El error de una escritura. Si la RLS la rechaza (`42501`) o un
/// `INSERT … SELECT` ya no encuentra el viaje que se acaba de comprobar, quien
/// escribe perdió su acceso a media petición: es un 403, no un fallo interno.
fn rechazo(error: sqlx::Error) -> AppError {
    let codigo = error.as_database_error().and_then(|base| base.code());
    if codigo.as_deref() == Some("42501") || matches!(error, sqlx::Error::RowNotFound) {
        tracing::warn!("la base rechazó una escritura de mensajes por falta de acceso");
        AppError::SinPermiso
    } else {
        error.into()
    }
}
