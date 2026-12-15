//! Caso de uso: `tracker-api clerk sincronizar` (R20, R22, R24). Compara
//! `usuarios` con `vinculos_clerk` y hace en Clerk, usuario por usuario,
//! solo lo que cambió.

use sqlx::PgConnection;

use crate::casos::clerk::reconciliar::reconciliar;
use crate::casos::clerk::{Detencion, Linea};
use crate::clerk::backend::ClienteClerk;
use crate::db;

pub enum Sincronizacion {
    /// Todos los usuarios recorridos.
    Hecha(Vec<Linea>),
    /// `vinculos_clerk` está vacía: primero se importa y prueba uno (R20).
    SinVinculos,
    /// Se detuvo a la mitad; las líneas terminadas quedaron guardadas.
    Detenida(Vec<Linea>, Detencion),
}

/// `al_terminar` recibe cada línea en cuanto termina su usuario.
pub async fn sincronizar_usuarios(
    clerk: &ClienteClerk,
    conn: &mut PgConnection,
    simular: bool,
    mut al_terminar: impl FnMut(&Linea),
) -> Result<Sincronizacion, sqlx::Error> {
    if !db::vinculos::hay_vinculos(conn).await? {
        return Ok(Sincronizacion::SinVinculos);
    }
    let usuarios = db::vinculos::para_sincronizar(conn).await?;
    let mut lineas = Vec::with_capacity(usuarios.len());
    for usuario in &usuarios {
        match reconciliar(clerk, conn, usuario, simular).await {
            Ok(linea) => {
                al_terminar(&linea);
                lineas.push(linea);
            }
            Err(detencion) => return Ok(Sincronizacion::Detenida(lineas, detencion)),
        }
    }
    Ok(Sincronizacion::Hecha(lineas))
}
