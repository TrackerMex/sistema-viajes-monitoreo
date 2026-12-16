//! Caso de uso: `tracker-api clerk vincular` (migracion-administracion, R8,
//! R16). Une una ficha nativa activa con la identidad de Clerk que indica el
//! operador. Que el correo coincida no basta para dar acceso: hace falta esta
//! acción explícita, y un vínculo en conflicto nunca se reasigna.

use serde_json::json;
use sqlx::{Connection, PgConnection};

use crate::casos::clerk::tramite::{
    Falla, Rechazo, Tramite, comprobar_instancia, exigir_correo, identidad, mismo_correo,
};
use crate::casos::clerk::{Linea, Resultado};
use crate::clerk::backend::ClienteClerk;
use crate::db::operador::{self, EventoDeOperador, Ficha};

pub async fn vincular_ficha(
    clerk: &ClienteClerk,
    conn: &mut PgConnection,
    tramite: &Tramite,
    clerk_id: &str,
) -> Result<Linea, Falla> {
    let id = tramite.usuario_id;
    let hecho = |resultado| Linea {
        usuario_id: id,
        clerk_id: Some(clerk_id.to_owned()),
        resultados: vec![resultado],
    };
    let ficha = match vinculable(conn, id, clerk_id).await? {
        Vinculable::Ya => return Ok(hecho(Resultado::SinCambios)),
        Vinculable::Pendiente(ficha) => ficha,
    };
    comprobar_instancia(clerk, conn, tramite).await?;

    let identidad = identidad(clerk, clerk_id).await?;
    // `external_id` lo pone `clerk importar` con el id de su usuario.
    if identidad
        .external_id
        .as_deref()
        .is_some_and(|externo| externo != id.to_string())
    {
        return Err(Rechazo::IdentidadDeOtraCuenta.into());
    }
    if identidad.baneado {
        return Err(Rechazo::IdentidadBloqueada.into());
    }
    exigir_correo(&identidad, &ficha.correo)?;

    // Mientras Clerk respondía, la ficha pudo cambiar: se vuelve a leer bajo el
    // bloqueo y solo entonces se guarda.
    let mut tx = conn.begin().await?;
    operador::bloquear_administracion(&mut tx).await?;
    match vinculable(&mut tx, id, clerk_id).await? {
        Vinculable::Ya => return Ok(hecho(Resultado::SinCambios)),
        Vinculable::Pendiente(actual) if !mismo_correo(&actual.correo, &ficha.correo) => {
            return Err(Rechazo::FichaCambio.into());
        }
        Vinculable::Pendiente(_) => {}
    }
    let correo = ficha.correo.trim().to_lowercase();
    operador::vincular(&mut tx, id, clerk_id, &correo)
        .await
        .map_err(|error| match error.as_database_error() {
            Some(base) if base.is_unique_violation() => Rechazo::IdentidadDeOtraCuenta.into(),
            _ => Falla::from(error),
        })?;
    let operacion = operador::nueva_operacion(&mut tx).await?;
    operador::registrar_evento(
        &mut tx,
        &EventoDeOperador {
            operacion: &operacion,
            operador: &tramite.por,
            accion: "usuario_vinculado",
            usuario_id: id,
            antes: Some(json!({ "clerk_user_id": null })),
            despues: Some(json!({ "clerk_user_id": clerk_id })),
            motivo: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(hecho(Resultado::Vinculado))
}

enum Vinculable {
    /// El par ya está vinculado.
    Ya,
    Pendiente(Ficha),
}

/// Si la ficha y la identidad se pueden unir, según lo guardado.
async fn vinculable(conn: &mut PgConnection, id: i64, clerk_id: &str) -> Result<Vinculable, Falla> {
    let ficha = operador::ficha(conn, id).await?.ok_or(Rechazo::NoExiste)?;
    if ficha.clerk_user_id.as_deref() == Some(clerk_id) {
        return Ok(Vinculable::Ya);
    }
    if ficha.clerk_user_id.is_some() {
        return Err(Rechazo::YaVinculada.into());
    }
    if operador::usuario_de_identidad(conn, clerk_id)
        .await?
        .is_some()
    {
        return Err(Rechazo::IdentidadDeOtraCuenta.into());
    }
    if !ficha.nativa {
        return Err(Rechazo::NoEsNativa.into());
    }
    if !ficha.activo {
        return Err(Rechazo::Inactiva.into());
    }
    Ok(Vinculable::Pendiente(ficha))
}
