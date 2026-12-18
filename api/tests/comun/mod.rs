//! Ayudas compartidas por las pruebas: entorno, URL de la base de cada
//! prueba y el ejecutor de binario para los CLI de operador.

#![allow(dead_code, clippy::expect_used, clippy::unwrap_used)]

pub mod administracion;
pub mod clerk;
pub mod enlaces;
pub mod importar;
pub mod inventario;
pub mod lectura;
pub mod portal;
pub mod programar;

use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use sqlx::{AssertSqlSafe, PgPool};

/// La fecha ancla del escenario de paridad: 2026-12-11 12:00:00 -06:00, en
/// segundos Unix (la misma que fijan las fotografías).
pub const FECHA_ANCLA: i64 = 1_797_012_000;

pub fn variable(nombre: &str) -> String {
    std::env::var(nombre)
        .unwrap_or_else(|_| panic!("falta {nombre}: ver .env.example y .cargo/config.toml"))
}

/// `DATABASE_URL` que apunta a la base de un `#[sqlx::test]` (mismo servidor
/// y credenciales que `DATABASE_URL`, otra base).
pub fn url_postgres_de(pool: &PgPool) -> String {
    let base = pool
        .connect_options()
        .get_database()
        .expect("la base de prueba no tiene nombre")
        .to_owned();
    let servidor = variable("DATABASE_URL");
    let (sin_base, _) = servidor
        .rsplit_once('/')
        .expect("DATABASE_URL sin nombre de base");
    format!("{sin_base}/{base}")
}

// ── Procesos y conteos (antes en comun/importador.rs) ─────────────

/// terminaría nunca (R1).
pub fn binario(argumentos: &[&str], variables: &[(&str, &str)], limite: Duration) -> Output {
    let mut hijo = Command::new(env!("CARGO_BIN_EXE_tracker-api"))
        .args(argumentos)
        .env_clear()
        .envs(variables.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("no se pudo lanzar el binario tracker-api");
    let leer = |mut flujo: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let _ = flujo.read_to_end(&mut bytes);
            bytes
        })
    };
    let stdout = leer(Box::new(hijo.stdout.take().unwrap()));
    let stderr = leer(Box::new(hijo.stderr.take().unwrap()));
    let inicio = Instant::now();
    let status = loop {
        if let Some(status) = hijo.try_wait().unwrap() {
            break status;
        }
        if inicio.elapsed() > limite {
            let _ = hijo.kill();
            let _ = hijo.wait();
            panic!("tracker-api {argumentos:?} no terminó en {limite:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    Output {
        status,
        stdout: stdout.join().unwrap(),
        stderr: stderr.join().unwrap(),
    }
}

/// Salida estándar y de error juntas, como texto.
pub fn todo(salida: &Output) -> String {
    format!(
        "{}\n{}",
        String::from_utf8_lossy(&salida.stdout),
        String::from_utf8_lossy(&salida.stderr)
    )
}

/// Filas de una tabla de PostgreSQL.
pub async fn filas(pool: &PgPool, tabla: &str) -> i64 {
    sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM \"{tabla}\"")))
        .fetch_one(pool)
        .await
        .unwrap()
}
