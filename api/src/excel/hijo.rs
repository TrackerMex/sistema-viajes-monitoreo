//! El lado del proceso hijo: lee la orden y el libro por la entrada estándar,
//! contesta por la salida estándar y termina. No abre la base, la red ni
//! ningún archivo del usuario.

use std::io::{self, BufRead, Read, Write};
use std::process::ExitCode;

use super::{Orden, Rechazo, Salida, Tope, lectura};
use crate::domain::importaciones::MAXIMO_DE_BYTES;

/// Primer argumento con el que el programa arranca como hijo.
pub const MODO: &str = "leer-libro";

pub fn ejecutar() -> ExitCode {
    // Si falta memoria en el servidor, el sistema cierra primero a este
    // proceso y no a la API. Fuera de Linux no existe y no hace falta.
    let _ = std::fs::write("/proc/self/oom_score_adj", "1000");
    let mut entrada = io::stdin().lock();
    let mut orden = String::new();
    let mut libro = Vec::new();
    if entrada.read_line(&mut orden).is_err()
        || entrada
            .take(MAXIMO_DE_BYTES as u64 + 1)
            .read_to_end(&mut libro)
            .is_err()
    {
        return ExitCode::FAILURE;
    }
    let Ok(orden) = serde_json::from_str(&orden) else {
        return ExitCode::FAILURE;
    };
    let Ok(respuesta) = serde_json::to_vec(&leer(&orden, &libro)) else {
        return ExitCode::FAILURE;
    };
    let mut salida = io::stdout().lock();
    match salida.write_all(&respuesta).and_then(|()| salida.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

/// Lo que hace el hijo, sin el proceso.
pub fn leer(orden: &Orden, libro: &[u8]) -> Result<Salida, Rechazo> {
    if libro.len() > MAXIMO_DE_BYTES {
        return Err(Rechazo::Limite(Tope::Bytes));
    }
    lectura::leer(orden, libro)
}
