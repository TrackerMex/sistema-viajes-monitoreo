//! El lado de la API: inicia el proceso hijo, lo vigila y lo cierra.
//!
//! Un tope de memoria del sistema (`setrlimit`) pide código `unsafe` o una
//! dependencia más, y la imagen no trae shell. Por eso la API mide la memoria
//! del hijo mientras trabaja y lo cierra si se pasa.

use std::path::PathBuf;
use std::process::Stdio;
use std::sync::OnceLock;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, Command};

use super::{FilasLeidas, HojaLeida, Orden, Rechazo, Salida, Seleccion, Tope, hijo};
use crate::error::AppError;

/// Las filas elegidas caben en 16 MiB; en JSON, un texto hecho de caracteres
/// de control ocupa hasta seis veces más.
const MAXIMO_DE_RESPUESTA: u64 = 128 * 1024 * 1024;
const REVISAR_MEMORIA_CADA: Duration = Duration::from_millis(20);

#[derive(Debug, Clone, Copy)]
pub struct Limites {
    pub tiempo: Duration,
    /// Bytes de memoria física.
    pub memoria: u64,
}

impl Limites {
    pub const COMUNES: Self = Self {
        tiempo: Duration::from_secs(15),
        // El libro permitido más pesado midió ~128 MiB de pico repetido
        // y una lectura aislada de 312 MiB sin explicar (encargos
        // memoria, 2026-12-17): 384 MiB cubre ambos con margen.
        memoria: 384 * 1024 * 1024,
    };
}

static PROGRAMA: OnceLock<PathBuf> = OnceLock::new();

/// El programa que hace de hijo. Por omisión, este mismo. Las pruebas, que son
/// otro ejecutable, indican el de la API.
pub fn usar_programa(ruta: PathBuf) {
    let _ = PROGRAMA.set(ruta);
}

pub async fn hojas(
    hoja: Option<String>,
    fila_encabezado: Option<u32>,
    libro: &[u8],
) -> Result<Vec<HojaLeida>, AppError> {
    let orden = Orden::Hojas {
        hoja,
        fila_encabezado,
    };
    match leer(&orden, libro, Limites::COMUNES).await? {
        Salida::Hojas(hojas) => Ok(hojas),
        Salida::Filas(_) => Err(AppError::Interno),
    }
}

pub async fn filas(seleccion: Seleccion, libro: &[u8]) -> Result<FilasLeidas, AppError> {
    match leer(&Orden::Filas(seleccion), libro, Limites::COMUNES).await? {
        Salida::Filas(filas) => Ok(filas),
        Salida::Hojas(_) => Err(AppError::Interno),
    }
}

/// Al soltar este futuro, p. ej. porque se cortó la conexión, el hijo se
/// cierra con él.
pub async fn leer(orden: &Orden, libro: &[u8], limites: Limites) -> Result<Salida, AppError> {
    let mut linea = serde_json::to_vec(orden).map_err(|_| AppError::Interno)?;
    linea.push(b'\n');
    let programa = match PROGRAMA.get() {
        Some(ruta) => ruta.clone(),
        None => std::env::current_exe().map_err(|error| interno("sin ejecutable", &error))?,
    };
    let mut hijo = Command::new(programa)
        .arg(hijo::MODO)
        .env_clear()
        .current_dir("/")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|error| interno("no se pudo iniciar el lector de libros", &error))?;
    let pid = hijo.id();
    let resultado = tokio::select! {
        resultado = conversar(&mut hijo, &linea, libro) => resultado,
        () = vigilar(pid, limites.memoria) => Err(Rechazo::Limite(Tope::Memoria).into()),
        () = tokio::time::sleep(limites.tiempo) => Err(Rechazo::invalido(
            "El libro tardó demasiado en leerse. Copia los datos a un libro nuevo.",
        ).into()),
    };
    // Espera a que termine: no queda ningún proceso después de responder.
    if let Err(error) = hijo.kill().await {
        tracing::warn!(%error, "no se pudo cerrar el lector de libros");
    }
    resultado
}

async fn conversar(hijo: &mut Child, linea: &[u8], libro: &[u8]) -> Result<Salida, AppError> {
    let (Some(mut entrada), Some(salida)) = (hijo.stdin.take(), hijo.stdout.take()) else {
        return Err(AppError::Interno);
    };
    // Si el hijo se cerró antes de leer todo, lo dice su salida vacía.
    let _ = async {
        entrada.write_all(linea).await?;
        entrada.write_all(libro).await?;
        entrada.shutdown().await
    }
    .await;
    drop(entrada);
    let mut respuesta = Vec::new();
    let leido = salida
        .take(MAXIMO_DE_RESPUESTA)
        .read_to_end(&mut respuesta)
        .await;
    if leido.is_err() || !hijo.wait().await.is_ok_and(|estado| estado.success()) {
        // Un libro que hace fallar al lector no se puede leer.
        tracing::warn!(bytes = libro.len(), "el lector de libros terminó mal");
        return Err(Rechazo::danado().into());
    }
    serde_json::from_slice::<Result<Salida, Rechazo>>(&respuesta)
        .map_err(|error| interno("respuesta ilegible del lector de libros", &error))?
        .map_err(AppError::from)
}

/// Termina cuando el hijo pasa del tope. `VmHWM` es su máximo desde que
/// empezó: un pico entre dos revisiones también cuenta.
async fn vigilar(pid: Option<u32>, memoria: u64) {
    let Some(pid) = pid else {
        return std::future::pending().await;
    };
    let ruta = format!("/proc/{pid}/status");
    loop {
        tokio::time::sleep(REVISAR_MEMORIA_CADA).await;
        let estado = tokio::fs::read_to_string(&ruta).await.unwrap_or_default();
        let maximo = estado
            .lines()
            .find_map(|linea| linea.strip_prefix("VmHWM:"))
            .and_then(|valor| valor.trim().strip_suffix("kB")?.trim().parse::<u64>().ok());
        if maximo.is_some_and(|kib| kib * 1024 > memoria) {
            return;
        }
    }
}

fn interno(que: &'static str, error: &dyn std::fmt::Display) -> AppError {
    tracing::error!(%error, "{que}");
    AppError::Interno
}
