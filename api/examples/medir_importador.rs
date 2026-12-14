//! Duración y memoria máxima de una corrida del importador con el volumen
//! sintético (línea base de `docs/stack.md` §6.3; `scripts/linea-base-php
//! importador`). No es parte de la API: es una herramienta de desarrollo.
//!
//! ```text
//! cargo run --release --manifest-path api/Cargo.toml --example medir_importador -- \
//!   <completo|incremental> [--base bitacora_volumen] [--destino tracker_volumen]
//! ```
//!
//! Toma `DATABASE_URL` y `LEGACY_DATABASE_URL` del entorno (en desarrollo,
//! `.cargo/config.toml`) y cambia solo el nombre de cada base: lee la MariaDB
//! `--base` y escribe en la base PostgreSQL `--destino`, que crea y migra si
//! falta. Corre el importador en este mismo proceso, así que la memoria máxima
//! (`VmHWM` de `/proc/self/status`) es la de una corrida: córrelo una vez por
//! medición.

use std::process::ExitCode;
use std::time::Instant;

use sqlx::{AssertSqlSafe, Connection, PgConnection};
use tracker_api::config::ConfigImportador;
use tracker_api::db::MIGRATOR;
use tracker_api::importador::{self, Modo, Opciones};

#[tokio::main]
async fn main() -> ExitCode {
    match medir().await {
        Ok(codigo) => ExitCode::from(codigo),
        Err(error) => {
            eprintln!("medir_importador: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn medir() -> Result<u8, String> {
    let mut argumentos = std::env::args().skip(1);
    let nombre_modo = argumentos.next().unwrap_or_default();
    let modo = match nombre_modo.as_str() {
        "completo" => Modo::Completo,
        "incremental" => Modo::Incremental,
        _ => return Err(uso()),
    };
    let mut base = String::from("bitacora_volumen");
    let mut destino = String::from("tracker_volumen");
    while let Some(opcion) = argumentos.next() {
        let valor = argumentos.next().ok_or_else(uso)?;
        if !valor.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(format!("{opcion} solo admite letras, dígitos y _"));
        }
        match opcion.as_str() {
            "--base" => base = valor,
            "--destino" => destino = valor,
            _ => return Err(uso()),
        }
    }

    let config = ConfigImportador::desde_entorno().map_err(|e| e.to_string())?;
    let mut admin = PgConnection::connect_with(&config.destino)
        .await
        .map_err(|e| format!("no se pudo conectar a PostgreSQL: {e}"))?;
    let existe: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_database WHERE datname = $1)")
            .bind(&destino)
            .fetch_one(&mut admin)
            .await
            .map_err(|e| e.to_string())?;
    if !existe {
        sqlx::query(AssertSqlSafe(format!("CREATE DATABASE \"{destino}\"")))
            .execute(&mut admin)
            .await
            .map_err(|e| e.to_string())?;
    }
    let destino_opciones = config.destino.clone().database(&destino);
    let mut migrar = PgConnection::connect_with(&destino_opciones)
        .await
        .map_err(|e| e.to_string())?;
    MIGRATOR
        .run(&mut migrar)
        .await
        .map_err(|e| format!("no se pudieron aplicar las migraciones en {destino}: {e}"))?;

    let opciones = Opciones {
        modo,
        destino: destino_opciones,
        origen: config.origen.clone().database(&base),
        secretos: config.secretos,
    };
    let inicio = Instant::now();
    let reporte = importador::correr(&opciones).await;
    let segundos = inicio.elapsed().as_secs_f64();
    eprint!("{}", reporte.texto());

    let memoria = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|estado| {
            estado
                .lines()
                .find_map(|linea| linea.strip_prefix("VmHWM:"))
                .and_then(|valor| valor.trim().trim_end_matches(" kB").parse::<f64>().ok())
        })
        .map_or_else(
            || String::from("sin dato"),
            |kb| format!("{:.0} MiB", kb / 1024.0),
        );
    println!(
        "importador {nombre_modo} de {base} a {destino}: código {} en {segundos:.1} s, memoria máxima {memoria}",
        reporte.codigo_salida
    );
    Ok(reporte.codigo_salida)
}

fn uso() -> String {
    String::from(
        "uso: medir_importador <completo|incremental> [--base bitacora_volumen] [--destino tracker_volumen]",
    )
}
