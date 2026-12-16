//! Caso de uso: `tracker-api clerk invitar` (migracion-administracion, R8).
//! Pide a Clerk que invite al correo de una ficha nativa pendiente de vincular.
//! Clerk manda el correo y aloja el registro; aquí no se guarda nada: la ficha
//! sigue sin acceso hasta que el operador la vincula.

use sqlx::PgConnection;

use crate::casos::clerk::tramite::{Falla, Rechazo, Tramite, comprobar_instancia};
use crate::casos::clerk::{Linea, Resultado};
use crate::clerk::backend::ClienteClerk;
use crate::db::operador;

pub async fn invitar_ficha(
    clerk: &ClienteClerk,
    conn: &mut PgConnection,
    tramite: &Tramite,
) -> Result<Linea, Falla> {
    let ficha = operador::ficha(conn, tramite.usuario_id)
        .await?
        .ok_or(Rechazo::NoExiste)?;
    if !ficha.nativa {
        return Err(Rechazo::NoEsNativa.into());
    }
    if ficha.clerk_user_id.is_some() {
        return Err(Rechazo::YaVinculada.into());
    }
    if !ficha.activo {
        return Err(Rechazo::Inactiva.into());
    }
    comprobar_instancia(clerk, conn, tramite).await?;

    let correo = ficha.correo.trim().to_lowercase();
    let resultado = if clerk.hay_invitacion_pendiente(&correo).await? {
        Resultado::InvitacionPendiente
    } else {
        match clerk.invitar(&correo).await {
            Ok(()) => Resultado::Invitado,
            // Otra invitación entró entre la consulta y el envío.
            Err(error) if error.tiene_code("duplicate_record") => Resultado::InvitacionPendiente,
            Err(error) if error.tiene_code("form_identifier_exists") => {
                return Err(Rechazo::CorreoConCuenta.into());
            }
            Err(error) => return Err(error.into()),
        }
    };
    tracing::info!(
        operador = tramite.por,
        usuario_id = tramite.usuario_id,
        %resultado,
        "invitación de Clerk"
    );
    Ok(Linea {
        usuario_id: tramite.usuario_id,
        clerk_id: None,
        resultados: vec![resultado],
    })
}
