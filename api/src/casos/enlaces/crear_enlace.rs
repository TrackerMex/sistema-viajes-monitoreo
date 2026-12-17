//! Crear el enlace de un viaje (R1). Reemplaza al que estuviera activo.

use serde_json::json;
use sqlx::PgPool;

use super::{Envio, apagar, recibos};
use crate::db::enlaces::{self as db, Enlace};
use crate::domain::enlaces::{EnlaceNuevo, Token};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn crear_enlace(
    pool: &PgPool,
    usuario: &Usuario,
    viaje: i64,
    clave: String,
    nuevo: EnlaceNuevo,
) -> Result<Enlace, AppError> {
    let cuerpo = json!({
        "mostrar_mapa": nuevo.mostrar_mapa,
        "mostrar_horarios": nuevo.mostrar_horarios,
        "mostrar_operador": nuevo.mostrar_operador,
        "vigencia": nuevo.vigencia.como_texto(),
    });
    let mut envio = Envio::abrir(pool, usuario, viaje, clave, "POST", &cuerpo).await?;
    if let Some(enlace) = envio.repetido(viaje).await? {
        return Ok(enlace);
    }
    let token = Token::nuevo().ok_or_else(|| {
        tracing::error!("el sistema no dio bytes aleatorios");
        AppError::Interno
    })?;
    let operacion = recibos::nueva_operacion(&mut envio.tx).await?;
    apagar(&mut envio.tx, &operacion, viaje).await?;
    let enlace = db::insertar(&mut envio.tx, viaje, &nuevo, &token).await?;
    db::registrar(
        &mut envio.tx,
        &operacion,
        "enlace_creado",
        enlace.id,
        None,
        Some(&enlace.para_evento()),
    )
    .await?;
    envio.confirmar(201, &enlace).await?;
    Ok(enlace)
}
