//! El mensaje que propone una regla y aprueba monitoreo (R9). Es el punto de
//! extensión de `motor-reglas`: ninguna ruta lo llama todavía.

use sqlx::{Postgres, Transaction};

use super::{db, rechazo};
use crate::db::fase;
use crate::domain::mensajes::{MENSAJE_MAXIMO, texto_valido};
use crate::error::AppError;

#[derive(Debug, Clone, Copy)]
pub struct AvisoDeRegla<'a> {
    pub viaje: i64,
    /// Clave de la regla. Queda en `regla_proponente`.
    pub regla: &'a str,
    /// Nombre visible de la regla. Queda como autor del mensaje.
    pub nombre: &'a str,
    pub cuerpo: &'a str,
}

/// Corre en la transacción de quien llama, con el rol de servicio: no la abre
/// ni la confirma, así que si el motor la revierte no queda el mensaje ni su
/// evento. Devuelve el id del mensaje.
pub async fn publicar_aviso_regla(
    tx: &mut Transaction<'_, Postgres>,
    aviso: &AvisoDeRegla<'_>,
) -> Result<i64, AppError> {
    let regla = texto("regla", aviso.regla)?;
    let nombre = texto("nombre", aviso.nombre)?;
    let cuerpo = texto("cuerpo", aviso.cuerpo)?;
    fase::confirmar_escritura(tx).await?;
    db::publicar_de_regla(tx, aviso.viaje, regla, nombre, cuerpo)
        .await
        .map_err(rechazo)?
        .ok_or(AppError::NoEncontrado)
}

fn texto<'a>(campo: &str, valor: &'a str) -> Result<&'a str, AppError> {
    texto_valido(valor, MENSAJE_MAXIMO)
        .ok_or_else(|| AppError::datos(campo, "escribe de 1 a 2000 caracteres"))
}
