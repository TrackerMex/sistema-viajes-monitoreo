//! Ayudas para correr el importador en las pruebas: como función de
//! biblioteca contra una base MariaDB y un PostgreSQL por prueba, o como
//! binario (códigos de salida y mensajes).

use std::collections::BTreeMap;
use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use sqlx::{AssertSqlSafe, PgPool};
use tracker_api::importador::catalogo::TABLAS;
use tracker_api::importador::{self, Modo, Opciones, Reporte};

use super::maria::BaseMaria;

/// Opciones para correr el importador de `base` (con su usuario de solo
/// `SELECT`) hacia la base PostgreSQL de `pool`.
pub fn opciones(modo: Modo, pool: &PgPool, base: &BaseMaria) -> Opciones {
    Opciones {
        modo,
        destino: (*pool.connect_options()).clone(),
        origen: base.lector(),
        secretos: Vec::new(),
    }
}

/// Una corrida con la función de biblioteca.
pub async fn correr(modo: Modo, pool: &PgPool, base: &BaseMaria) -> Reporte {
    importador::correr(&opciones(modo, pool, base)).await
}

/// Una corrida que se espera correcta (código 0).
pub async fn correr_bien(modo: Modo, pool: &PgPool, base: &BaseMaria) -> Reporte {
    let reporte = correr(modo, pool, base).await;
    assert_eq!(
        reporte.codigo_salida,
        0,
        "la corrida {modo:?} debía terminar con 0: {}\n{}\nesquema: {:?}\nproblemas: {:?}",
        reporte.mensaje,
        reporte.texto(),
        reporte.esquema,
        reporte.problemas.iter().take(20).collect::<Vec<_>>()
    );
    reporte
}

/// Filas de una tabla de PostgreSQL.
pub async fn filas(pool: &PgPool, tabla: &str) -> i64 {
    sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM \"{tabla}\"")))
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Ejecuta el binario con solo las variables indicadas. Si no termina en
/// `limite`, lo mata y falla: un importador que abriera el servidor HTTP no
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

/// Estado de la secuencia de cada identidad del catálogo: `(last_value,
/// is_called)`, que juntos dicen qué id recibe el siguiente `INSERT` (R10,
/// R18).
pub async fn identidades(pool: &PgPool) -> BTreeMap<String, (i64, bool)> {
    let secuencias: Vec<(String, String)> = sqlx::query_as(
        "SELECT table_name::text, pg_get_serial_sequence(format('public.%I', table_name), column_name) \
           FROM information_schema.columns \
          WHERE table_schema = 'public' AND is_identity = 'YES'",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let mut estado = BTreeMap::new();
    for (tabla, secuencia) in secuencias {
        if !TABLAS.contains(&tabla.as_str()) {
            continue;
        }
        let valor: (i64, bool) = sqlx::query_as(AssertSqlSafe(format!(
            "SELECT last_value, is_called FROM {secuencia}"
        )))
        .fetch_one(pool)
        .await
        .unwrap();
        estado.insert(tabla, valor);
    }
    estado
}

/// Lleva cada identidad del catálogo a un valor que ninguna corrida pondría
/// (`desde` más un número por tabla), para ver si una corrida la movió.
pub async fn mover_identidades(pool: &PgPool, desde: i64) {
    let columnas: Vec<(String, String)> = sqlx::query_as(
        "SELECT table_name::text, column_name::text FROM information_schema.columns \
          WHERE table_schema = 'public' AND is_identity = 'YES' ORDER BY table_name",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    for (i, (tabla, columna)) in columnas.iter().enumerate() {
        if !TABLAS.contains(&tabla.as_str()) {
            continue;
        }
        let valor = desde + i64::try_from(i).unwrap();
        sqlx::query(AssertSqlSafe(format!(
            "ALTER TABLE public.\"{tabla}\" ALTER COLUMN \"{columna}\" RESTART WITH {valor}"
        )))
        .execute(pool)
        .await
        .unwrap();
    }
}
