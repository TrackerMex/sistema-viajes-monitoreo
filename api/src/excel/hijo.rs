//! El lado del proceso hijo: lee la orden y el libro por la entrada estándar,
//! contesta por la salida estándar y termina. No abre la base, la red ni
//! ningún archivo del usuario.

use std::io::{self, BufRead, Read, Write};
use std::process::ExitCode;
use std::time::Duration;

use super::{Orden, Rechazo, Salida, Tope, lectura, proceso};
use crate::domain::importaciones::MAXIMO_DE_BYTES;

/// Primer argumento con el que el programa arranca como hijo.
pub const MODO: &str = "leer-libro";

/// Margen sobre el límite común de tiempo antes de que el hijo se termine a
/// sí mismo (H8): el padre mata a los 15 s; si el padre ya no está, este
/// margen corto es lo que queda entre un huérfano y un proceso eterno.
pub const MARGEN_DE_TIEMPO: Duration = Duration::from_secs(2);

/// Código con el que el hijo se cierra al vencerse su propio plazo,
/// reconocible como 128 + SIGKILL sin que nadie lo haya matado.
pub const CODIGO_SIN_PLAZO: i32 = 137;

pub fn ejecutar() -> ExitCode {
    // Autovigilancia: un hilo propio termina el proceso si la lectura no
    // acaba dentro del límite común más el margen, aunque el padre haya
    // muerto y nadie recoja la salida. Sin unsafe ni dependencias: dormir
    // y salir es todo lo que el hilo necesita.
    let plazo = proceso::Limites::COMUNES.tiempo + MARGEN_DE_TIEMPO;
    std::thread::spawn(move || {
        std::thread::sleep(plazo);
        std::process::exit(CODIGO_SIN_PLAZO);
    });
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
