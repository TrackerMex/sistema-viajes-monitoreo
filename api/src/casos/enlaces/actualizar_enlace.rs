//! Cambiar los permisos o la vigencia del enlace activo (R3). El token y la
//! fecha de creación no cambian.

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Envio, recibos};
use crate::db::enlaces::{self as db, Enlace};
use crate::domain::enlaces::CambioDeEnlace;
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub async fn actualizar_enlace(
    pool: &PgPool,
    usuario: &Usuario,
    viaje: i64,
    clave: String,
    cambio: CambioDeEnlace,
) -> Result<Enlace, AppError> {
    let cuerpo = json!({
        "mostrar_mapa": cambio.mostrar_mapa,
        "mostrar_horarios": cambio.mostrar_horarios,
        "mostrar_operador": cambio.mostrar_operador,
        "vigencia": cambio.vigencia.map(|vigencia| vigencia.como_texto()),
    });
    let mut envio = Envio::abrir(pool, usuario, viaje, clave, "PATCH", &cuerpo).await?;
    if let Some(enlace) = envio.repetido(viaje).await? {
        return Ok(enlace);
    }
    let antes = db::activo(&mut envio.tx, viaje)
        .await?
        .ok_or(AppError::NoEncontrado)?;
    let enlace = db::actualizar(&mut envio.tx, antes.id, &cambio)
        .await?
        .ok_or_else(|| {
            AppError::datos(
                "vigencia",
                "ese plazo ya pasó desde que se creó el enlace; elige uno más largo",
            )
        })?;
    if let Some((antes, despues)) = diferencia(antes.para_evento(), enlace.para_evento()) {
        let operacion = recibos::nueva_operacion(&mut envio.tx).await?;
        db::registrar(
            &mut envio.tx,
            &operacion,
            "enlace_actualizado",
            enlace.id,
            Some(&antes),
            Some(&despues),
        )
        .await?;
    }
    envio.confirmar(200, &enlace).await?;
    Ok(enlace)
}

/// Solo los campos que cambiaron, antes y después. `None` si no cambió nada.
fn diferencia(antes: Value, despues: Value) -> Option<(Value, Value)> {
    let (Value::Object(mut antes), Value::Object(mut despues)) = (antes, despues) else {
        return None;
    };
    let iguales: Vec<String> = antes
        .iter()
        .filter(|(campo, valor)| despues.get(*campo) == Some(*valor))
        .map(|(campo, _)| campo.clone())
        .collect();
    for campo in &iguales {
        antes.remove(campo);
        despues.remove(campo);
    }
    (!despues.is_empty()).then_some((Value::Object(antes), Value::Object(despues)))
}
