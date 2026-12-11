//! Arranque de la API: configuración, trazas y servidor HTTP.

use std::process::ExitCode;

use axum::Router;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;
use tracker_api::config::Config;

#[tokio::main]
async fn main() -> ExitCode {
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

    let app = Router::new();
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
