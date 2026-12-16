//! Caso de uso: `tracker-api clerk correo` (migracion-administracion, R9,
//! R16). La persona cambia primero su correo en Clerk; el operador lo lleva a
//! su ficha después de comprobar que es el principal verificado de la **misma**
//! identidad. Aquí no se cambia nada en Clerk, y el vínculo se conserva.

use sqlx::{Connection, PgConnection};

use crate::casos::clerk::tramite::{
    Falla, Rechazo, Tramite, comprobar_instancia, exigir_correo, identidad,
};
use crate::casos::clerk::{Linea, Resultado};
use crate::clerk::backend::ClienteClerk;
use crate::db::operador::{self, EventoDeOperador, Ficha};

/// `correo`: el nuevo, ya normalizado.
pub async fn cambiar_correo(
    clerk: &ClienteClerk,
    conn: &mut PgConnection,
    tramite: &Tramite,
    correo: &str,
) -> Result<Linea, Falla> {
    let id = tramite.usuario_id;
    let (ficha, clerk_id) = vinculada(conn, id).await?;
    let hecho = |resultado| Linea {
        usuario_id: id,
        clerk_id: Some(clerk_id.clone()),
        resultados: vec![resultado],
    };
    if ficha.correo == correo {
        return Ok(hecho(Resultado::SinCambios));
    }
    comprobar_instancia(clerk, conn, tramite).await?;
    let identidad = identidad(clerk, &clerk_id).await?;
    if identidad.baneado {
        return Err(Rechazo::IdentidadBloqueada.into());
    }
    exigir_correo(&identidad, correo)?;

    let mut tx = conn.begin().await?;
    operador::bloquear_administracion(&mut tx).await?;
    let (actual, clerk_actual) = vinculada(&mut tx, id).await?;
    if clerk_actual != clerk_id || actual.correo != ficha.correo {
        return Err(Rechazo::FichaCambio.into());
    }
    operador::guardar_correo(&mut tx, id, correo)
        .await
        .map_err(|error| match error.as_database_error() {
            Some(base) if base.is_unique_violation() => Rechazo::CorreoDeOtraFicha.into(),
            _ => Falla::from(error),
        })?;
    let operacion = operador::nueva_operacion(&mut tx).await?;
    // La bitácora dice qué cuenta cambió y quién lo hizo, nunca los correos.
    operador::registrar_evento(
        &mut tx,
        &EventoDeOperador {
            operacion: &operacion,
            operador: &tramite.por,
            accion: "correo_cambiado",
            usuario_id: id,
            antes: None,
            despues: None,
            motivo: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(hecho(Resultado::CorreoActualizado))
}

/// La ficha activa y su identidad.
async fn vinculada(conn: &mut PgConnection, id: i64) -> Result<(Ficha, String), Falla> {
    let ficha = operador::ficha(conn, id).await?.ok_or(Rechazo::NoExiste)?;
    if !ficha.activo {
        return Err(Rechazo::Inactiva.into());
    }
    let clerk_id = ficha.clerk_user_id.clone().ok_or(Rechazo::SinVinculo)?;
    Ok((ficha, clerk_id))
}
