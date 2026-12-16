//! `tracker-api refrescar` valida todo antes de abrir conexiones (R14).
//! SIGTERM cancela también un ciclo iniciado, sin esperar al intervalo (R18).
use std::{process::ExitCode, time::Duration};

use sqlx::postgres::PgPoolOptions;
use tokio::signal::unix::{SignalKind, signal};

use crate::alertas;
use crate::casos::refrescar::Refresco;
use crate::clerk::{backend::ClienteClerk, http::ClienteHttp};
use crate::config::{ConfigClerkCli, ConfigImportador};

pub const USO: &str = "tracker-api refrescar [--cada <minutos>]";

fn intervalo(argumentos: &[String]) -> Result<Option<Duration>, &'static str> {
    match argumentos {
        [] => Ok(None),
        [opcion, valor] if opcion == "--cada" && valor.bytes().all(|b| b.is_ascii_digit()) => valor
            .parse::<u64>()
            .ok()
            .filter(|n| (1..=60).contains(n))
            .map(|n| Some(Duration::from_secs(n * 60)))
            .ok_or(USO),
        _ => Err(USO),
    }
}

fn preparar() -> Result<Refresco, String> {
    let config = ConfigImportador::desde_entorno().map_err(|e| e.to_string())?;
    let clerk = ConfigClerkCli::desde(|variable| std::env::var(variable).ok())
        .map_err(|e| e.to_string())?;
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .acquire_timeout(Duration::from_secs(10))
        .connect_lazy_with(config.destino.clone());
    let http = ClienteHttp::nuevo().map_err(|_| "no se pudo preparar el cliente HTTPS de Clerk")?;
    let clerk = ClienteClerk::nuevo(clerk.url_api, clerk.clave_secreta, http);
    Ok(Refresco {
        config,
        pool,
        clerk,
    })
}

pub async fn ejecutar(argumentos: &[String]) -> ExitCode {
    match correr(argumentos).await {
        Ok(codigo) => ExitCode::from(codigo),
        Err(error) => {
            eprintln!("tracker-api refrescar: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn correr(argumentos: &[String]) -> Result<u8, String> {
    let cada = intervalo(argumentos).map_err(|uso| format!("uso: {uso}"))?;
    let refresco = preparar()?;
    let mut sigterm = signal(SignalKind::terminate()).map_err(|_| "no se pudo escuchar SIGTERM")?;
    let guardia = alertas::iniciar()?;
    let codigo = tokio::select! {
        biased;
        _ = sigterm.recv() => 0,
        _ = tokio::signal::ctrl_c() => 0,
        codigo = refresco.ejecutar(cada, alertas::emitir_ciclo) => codigo,
    };
    guardia.cerrar().await;
    Ok(codigo)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn r14_con_cada_entre_1_y_60_minutos_sin_cada_una_vez() {
        assert_eq!(intervalo(&[]), Ok(None));
        for n in 1..=60 {
            assert_eq!(
                intervalo(&["--cada".into(), n.to_string()]),
                Ok(Some(Duration::from_secs(n * 60)))
            );
        }
        for invalido in [
            "+5",
            "10 ",
            "0",
            "-1",
            "61",
            "",
            "10000000000000000000000000",
        ] {
            assert_eq!(intervalo(&["--cada".into(), invalido.into()]), Err(USO));
        }
    }
}
