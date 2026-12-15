//! Arranque de la API: configuración, trazas, pool de PostgreSQL y servidor
//! HTTP. Con un subcomando como primer argumento, en vez del servidor corre
//! un comando de operador: `importar` (`tracker_api::importador`) o
//! `accesos` (`tracker_api::cli::accesos`).

use std::process::ExitCode;
use std::time::Duration;

use std::sync::Arc;

use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;
use tracker_api::clerk::http::ClienteHttp;
use tracker_api::clerk::verificador::{RelojDelSistema, Verificador};
use tracker_api::cli::accesos;
use tracker_api::config::{Config, ConfigImportador, base_de_operador};
use tracker_api::importador::{self, Opciones, USO};
use tracker_api::routes::{AppState, router};

#[tokio::main]
async fn main() -> ExitCode {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    match argumentos.split_first() {
        None => servidor().await,
        Some((subcomando, resto)) if subcomando == "importar" => importar(resto).await,
        Some((subcomando, resto)) if subcomando == "accesos" => accesos(resto).await,
        Some(_) => {
            eprintln!(
                "tracker-api: argumento no válido\nuso: tracker-api | {USO}\n       {}",
                accesos::USO
            );
            ExitCode::FAILURE
        }
    }
}

/// `tracker-api accesos …` (R9, R10): primero los argumentos, luego el
/// entorno y al final la base.
async fn accesos(argumentos: &[String]) -> ExitCode {
    let orden = match accesos::leer_argumentos(argumentos) {
        Ok(orden) => orden,
        Err(error) => {
            eprintln!("tracker-api accesos: {error}\nuso: {}", accesos::USO);
            return ExitCode::FAILURE;
        }
    };
    let opciones = match base_de_operador(|variable| std::env::var(variable).ok()) {
        Ok(opciones) => opciones,
        Err(error) => {
            eprintln!("tracker-api accesos: {error}");
            return ExitCode::FAILURE;
        }
    };
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(10))
        .connect_lazy_with(opciones);
    let resultado = accesos::correr(orden, &pool).await;
    print!("{}", resultado.salida);
    if !resultado.error.is_empty() {
        eprintln!("tracker-api accesos: {}", resultado.error);
    }
    pool.close().await;
    ExitCode::from(resultado.codigo)
}

/// `tracker-api importar …`: una corrida del importador (R1–R3). La salida
/// estándar lleva el resumen; las trazas van a la de error.
async fn importar(argumentos: &[String]) -> ExitCode {
    // Antes de conectarse a nada (R2): primero los argumentos, luego el entorno.
    let orden = match importador::leer_argumentos(argumentos) {
        Ok(orden) => orden,
        Err(error) => {
            eprintln!("tracker-api importar: {error}\nuso: {USO}");
            return ExitCode::FAILURE;
        }
    };
    let config = match ConfigImportador::desde_entorno() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("tracker-api importar: {error}");
            return ExitCode::FAILURE;
        }
    };

    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let opciones = Opciones {
        modo: orden.modo,
        destino: config.destino,
        origen: config.origen,
        secretos: config.secretos,
    };
    let reporte = importador::correr(&opciones).await;
    print!("{}", reporte.texto());
    let mut codigo = reporte.codigo_salida;
    if let Some(ruta) = orden.reporte {
        let escrito = serde_json::to_string_pretty(&reporte)
            .map_err(std::io::Error::other)
            .and_then(|json| std::fs::write(&ruta, json + "\n"));
        if let Err(error) = escrito {
            eprintln!(
                "tracker-api importar: no se pudo escribir el reporte en {}: {error}",
                ruta.display()
            );
            // La corrida ya terminó; si fue correcta, el reporte en disco falta.
            if codigo == 0 {
                codigo = 1;
            }
        }
    }
    ExitCode::from(codigo)
}

async fn servidor() -> ExitCode {
    // Antes que nada: sin configuración válida no se arranca (R11).
    let config = match Config::desde_entorno() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("tracker-api no arrancó: {error}");
            return ExitCode::FAILURE;
        }
    };

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let listener = match TcpListener::bind(config.direccion).await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(%error, direccion = %config.direccion, "no se pudo abrir el puerto");
            return ExitCode::FAILURE;
        }
    };
    tracing::info!(direccion = %config.direccion, "tracker-api escuchando");

    // Conexión perezosa: la API arranca aunque PostgreSQL esté caído, y la
    // salud lo reporta con 503 (R10) en vez de no arrancar.
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect_lazy_with(config.base);
    // El JWKS de Clerk se pide con la primera petición con sesión, no aquí:
    // la API arranca aunque Clerk no responda (R4).
    let http = match ClienteHttp::nuevo() {
        Ok(http) => http,
        Err(error) => {
            tracing::error!(%error, "no se pudo preparar el cliente HTTPS hacia Clerk");
            return ExitCode::FAILURE;
        }
    };
    let verificador = Arc::new(Verificador::nuevo(
        config.clerk,
        http,
        Arc::new(RelojDelSistema),
    ));
    let app = router(AppState { pool, verificador });
    if let Err(error) = axum::serve(listener, app)
        .with_graceful_shutdown(senal_de_apagado())
        .await
    {
        tracing::error!(%error, "el servidor HTTP se detuvo con error");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Termina limpio con Ctrl+C o con SIGTERM (lo que envía Docker al parar).
async fn senal_de_apagado() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "no se pudo escuchar Ctrl+C");
            std::future::pending::<()>().await;
        }
    };
    let sigterm = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut senal) => {
                senal.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "no se pudo escuchar SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    tokio::select! {
        () = ctrl_c => {}
        () = sigterm => {}
    }
    tracing::info!("apagando tracker-api");
}
