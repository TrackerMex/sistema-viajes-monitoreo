//! Caso de uso: `tracker-api clerk reconciliar` (migracion-administracion,
//! R12). La baja o la reactivación ya valen en Tracker desde que se guardan;
//! esto lleva a Clerk el baneo que le corresponde. Manda el estado de
//! PostgreSQL, y se puede repetir después de un error.

use sqlx::{Connection, PgConnection};

use crate::casos::clerk::tramite::{Falla, Rechazo, Tramite, comprobar_instancia, identidad};
use crate::casos::clerk::{Linea, Resultado};
use crate::clerk::backend::ClienteClerk;
use crate::db::operador;

/// Cuántas veces se vuelve a empezar si la ficha cambia mientras Clerk
/// responde.
const VUELTAS: usize = 5;

pub async fn reconciliar_baneo(
    clerk: &ClienteClerk,
    conn: &mut PgConnection,
    tramite: &Tramite,
) -> Result<Linea, Falla> {
    let id = tramite.usuario_id;
    let mut ficha = operador::ficha(conn, id).await?.ok_or(Rechazo::NoExiste)?;
    let clerk_id = ficha.clerk_user_id.clone().ok_or(Rechazo::SinVinculo)?;
    comprobar_instancia(clerk, conn, tramite).await?;

    let mut resultados = Vec::new();
    for _ in 0..VUELTAS {
        let debe = !ficha.activo;
        let observado = identidad(clerk, &clerk_id).await?.baneado;
        if observado != debe {
            let hecho = if debe {
                clerk.banear(&clerk_id).await
            } else {
                clerk.quitar_baneo(&clerk_id).await
            };
            hecho?;
            resultados.push(if debe {
                Resultado::Baneado
            } else {
                Resultado::Reactivado
            });
        }

        // Lo que quedó en Clerk se anota aunque el estado haya cambiado
        // entretanto: entonces se da otra vuelta con el nuevo.
        let mut tx = conn.begin().await?;
        operador::bloquear_administracion(&mut tx).await?;
        let actual = operador::ficha(&mut tx, id)
            .await?
            .ok_or(Rechazo::NoExiste)?;
        if actual.clerk_user_id.as_deref() != Some(clerk_id.as_str()) {
            return Err(Rechazo::FichaCambio.into());
        }
        if actual.baneado != debe {
            operador::guardar_baneo(&mut tx, id, debe).await?;
        }
        tx.commit().await?;
        tracing::info!(
            operador = tramite.por,
            usuario_id = id,
            clerk_user_id = clerk_id,
            observado,
            confirmado = debe,
            "baneo reconciliado con Clerk"
        );

        if actual.activo == ficha.activo {
            if resultados.is_empty() {
                resultados.push(Resultado::SinCambios);
            }
            return Ok(Linea {
                usuario_id: id,
                clerk_id: Some(clerk_id),
                resultados,
            });
        }
        ficha = actual;
    }
    Err(Rechazo::EstadoInestable.into())
}
