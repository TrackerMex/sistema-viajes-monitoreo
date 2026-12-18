//! Medición de las rutas de lectura con el volumen sintético (R25 de
//! `migracion-lectura-viajes`; método de `docs/stack.md` §6.3 nota 2, el mismo
//! que `scripts/linea-base-php medir`). No es parte de la API: es una
//! herramienta de desarrollo.
//!
//! ```text
//! cargo run --release --manifest-path api/Cargo.toml --example medir_lectura -- \
//!   [--dia 2026-12-11] [--peticiones 200]
//! ```
//!
//! Se niega a correr si `DATABASE_URL` no apunta a la base `tracker_volumen`
//! en la máquina local: esa base es la única que este ejemplo toca (prepara el
//! vínculo y la decisión `admin` del admin del seed, sin repetirlos). Levanta
//! el router en `127.0.0.1:0` en este mismo proceso, con un JWKS local de
//! llaves efímeras (nunca se guardan ni se imprimen), firma un token con
//! segundo factor por petición y mide con un cliente HTTP real sobre TCP
//! (`hyper-util`): una petición de calentamiento y N secuenciales, con p50 y
//! p95 por rango más cercano. Imprime el bloque para `docs/stack.md` §6.3 y
//! sale con error si algún p95 no baja del umbral de R25.

use std::process::ExitCode;
use std::str::FromStr;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::body::Bytes;
use axum::http::{Request, StatusCode, header};
use http_body_util::{BodyExt, Full, Limited};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;
use serde_json::Value;
use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tracker_api::routes::{AppState, router};

// El reloj de las pruebas de paridad depende de la fecha de MariaDB. Este
// ejemplo solo usa el reloj de tokens y no abre conexiones al origen.
#[allow(dead_code, clippy::expect_used, clippy::unwrap_used)]
#[path = "../tests/comun/maria.rs"]
mod maria;

fn variable(nombre: &str) -> String {
    std::env::var(nombre).unwrap_or_else(|_| panic!("falta {nombre}"))
}

#[allow(dead_code, clippy::expect_used, clippy::unwrap_used)]
#[path = "../tests/comun/clerk.rs"]
mod clerk_comun;

use clerk_comun::{JwksLocal, RelojDePrueba, RelojFijo, llave_principal, reclamos};
use tracker_api::domain::fechas::Fecha;

/// El `sub` con el que se firma el token de la medición (es el que se vincula).
const SUB_MEDICION: &str = "user_medicionR25";
/// Dónde lee la medición: solo esta base, solo en local.
const BASE_PERMITIDA: &str = "tracker_volumen";
/// Cuerpo máximo de una respuesta medida (el listado del día, con tramos).
const MAX_CUERPO: usize = 64 * 1024 * 1024;

#[tokio::main]
async fn main() -> ExitCode {
    match medir().await {
        Ok(codigo) => ExitCode::from(codigo),
        Err(error) => {
            eprintln!("medir_lectura: {error}");
            ExitCode::FAILURE
        }
    }
}

struct Opciones {
    dia: String,
    peticiones: usize,
}

fn opciones_desde_argumentos() -> Result<Opciones, String> {
    let mut dia = String::from("2026-12-11");
    let mut peticiones = 200_usize;
    let mut argumentos = std::env::args().skip(1);
    while let Some(opcion) = argumentos.next() {
        let valor = argumentos.next().ok_or_else(uso)?;
        match opcion.as_str() {
            "--dia" => dia = valor,
            "--peticiones" => {
                peticiones = valor.parse().map_err(|_| uso())?;
                if !(1..=500).contains(&peticiones) {
                    return Err(uso());
                }
            }
            _ => return Err(uso()),
        }
    }
    Fecha::desde_texto(&dia).ok_or_else(uso)?;
    Ok(Opciones { dia, peticiones })
}

/// Solo `tracker_volumen` en la máquina local: el ejemplo crea el vínculo y la
/// decisión de rol en esa base, así que ninguna otra es aceptable.
fn base_permitida(opciones: &PgConnectOptions) -> bool {
    opciones.get_database() == Some(BASE_PERMITIDA)
        && matches!(opciones.get_host(), "localhost" | "127.0.0.1" | "::1")
}

/// Percentil por rango más cercano (`docs/stack.md` §6.3, nota 2), como el del
/// PHP: con n datos, el rango es `ceil(p/100 · n)` y vale ese dato ordenado.
fn percentil(mut datos: Vec<Duration>, p: f64) -> Option<Duration> {
    if datos.is_empty() || !(0.0..=100.0).contains(&p) {
        return None;
    }
    datos.sort();
    let rango = ((p / 100.0) * datos.len() as f64).ceil() as usize;
    let indice = rango.max(1).min(datos.len()) - 1;
    datos.get(indice).copied()
}

/// PostgreSQL resuelve el desfase de México para el día de la muestra.
async fn instante_del_dia(pool: &PgPool, dia: &str) -> Result<SystemTime, String> {
    let segundos: i64 = sqlx::query_scalar(
        "SELECT extract(epoch FROM (($1::text::date + time '12:00') AT TIME ZONE 'America/Mexico_City'))::bigint",
    ).bind(dia).fetch_one(pool).await.map_err(|_| String::from("no se pudo calcular la hora de la muestra"))?;
    Ok(UNIX_EPOCH + Duration::from_secs(u64::try_from(segundos).map_err(|_| uso())?))
}

async fn medir() -> Result<u8, String> {
    let opciones = opciones_desde_argumentos()?;
    let url = std::env::var("DATABASE_URL")
        .map_err(|_| String::from("falta DATABASE_URL en el entorno"))?;
    let opciones_base = PgConnectOptions::from_str(&url)
        .map_err(|_| String::from("DATABASE_URL no se pudo leer"))?;
    if !base_permitida(&opciones_base) {
        return Err(format!(
            "se niega a correr: DATABASE_URL debe apuntar a la base {BASE_PERMITIDA} en localhost"
        ));
    }
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect_with(opciones_base)
        .await
        .map_err(|_| String::from("no se pudo conectar a PostgreSQL"))?;

    // Vínculo y decisión del admin del seed, sin repetirlos si ya existen.
    preparar_admin(&pool).await?;

    // JWKS local con llaves efímeras y el router en 127.0.0.1:0, en proceso.
    let jwks = JwksLocal::con_la_principal().await;
    let reloj_tokens = RelojDePrueba::nuevo();
    let verificador = jwks.verificador(reloj_tokens.clone());
    let instante = instante_del_dia(&pool, &opciones.dia).await?;
    let estado = AppState {
        pool,
        verificador,
        reloj: std::sync::Arc::new(RelojFijo(instante)),
        gps: std::sync::Arc::new(tracker_api::gps::ConfigGpsRuntime::apagado()),
        eventos: tokio::sync::broadcast::channel(16).0,
    };
    let escucha = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|_| String::from("no se pudo escuchar en 127.0.0.1:0"))?;
    let direccion = escucha
        .local_addr()
        .map_err(|_| String::from("no se pudo leer la dirección local"))?;
    tokio::spawn(async move { axum::serve(escucha, router(estado)).await });
    let base_url = format!("http://{direccion}");

    let cliente: Client<HttpConnector, Full<Bytes>> =
        Client::builder(TokioExecutor::new()).build_http();
    let firmador = Firmador {
        emisor: jwks.emisor.clone(),
        reloj: reloj_tokens,
    };

    // Calentamiento: una petición al listado y una al detalle, sin medir.
    let ruta_listado = format!(
        "/api/v2/viajes?desde={}&hasta={}&incluir_resumen=true&limite=50",
        opciones.dia, opciones.dia
    );
    let (estado_w, _) = pedir(&cliente, &base_url, &ruta_listado, &firmador.firmar()).await?;
    if estado_w != StatusCode::OK {
        return Err(format!("el calentamiento del listado respondió {estado_w}"));
    }
    let ids = ids_del_dia(&cliente, &base_url, &opciones, &firmador).await?;
    let (estado_w, _) = pedir(
        &cliente,
        &base_url,
        &format!("/api/v2/viajes/{}", ids[0]),
        &firmador.firmar(),
    )
    .await?;
    if estado_w != StatusCode::OK {
        return Err(format!("el calentamiento del detalle respondió {estado_w}"));
    }

    // Las dos mediciones, secuenciales y con token nuevo por petición.
    let (p50_listado, p95_listado) =
        medir_ruta(&cliente, &base_url, &firmador, &ruta_listado, &opciones).await?;
    let (p50_detalle, p95_detalle) = medir_detalle(&cliente, &base_url, &firmador, &ids).await?;

    let umbral_listado = Duration::from_millis(122);
    let umbral_detalle = Duration::from_millis(4);
    println!(
        "- en `GET /api/v2/viajes?desde={}&hasta={}&incluir_resumen=true&limite=50` (con \
         tramos) como `admin`: p50 {} ms y p95 {} ms ({} peticiones secuenciales)",
        opciones.dia,
        opciones.dia,
        milisegundos(p50_listado),
        milisegundos(p95_listado),
        opciones.peticiones,
    );
    println!(
        "- en `GET /api/v2/viajes/{{id}}` sobre {} viajes distintos del {}: p50 {} ms y \
         p95 {} ms",
        ids.len(),
        opciones.dia,
        milisegundos(p50_detalle),
        milisegundos(p95_detalle),
    );
    let cumple = p95_listado < umbral_listado && p95_detalle < umbral_detalle;
    println!(
        "umbral R25: listado < 122 ms: {}; detalle < 4 ms: {}",
        si_no(p95_listado < umbral_listado),
        si_no(p95_detalle < umbral_detalle),
    );
    eprintln!(
        "medir_lectura: base {BASE_PERMITIDA} en local, día {}",
        opciones.dia
    );
    Ok(if cumple { 0 } else { 1 })
}

fn si_no(cumple: bool) -> &'static str {
    if cumple { "sí" } else { "no" }
}

fn milisegundos(duracion: Duration) -> String {
    format!("{:.2}", duracion.as_secs_f64() * 1000.0)
}

/// Firma un token con segundo factor por petición. La firma y el verificador
/// comparten el reloj de prueba. El reloj de los viajes corresponde al día elegido.
struct Firmador {
    emisor: String,
    reloj: std::sync::Arc<RelojDePrueba>,
}

impl Firmador {
    fn firmar(&self) -> String {
        let mut reclamos = reclamos(&self.emisor, &self.reloj);
        reclamos["sub"] = serde_json::json!(SUB_MEDICION);
        llave_principal().firmar(&reclamos)
    }
}

async fn pedir(
    cliente: &Client<HttpConnector, Full<Bytes>>,
    base_url: &str,
    ruta: &str,
    token: &str,
) -> Result<(StatusCode, Bytes), String> {
    let peticion = Request::builder()
        .uri(format!("{base_url}{ruta}"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Full::new(Bytes::new()))
        .map_err(|_| String::from("no se pudo armar la petición"))?;
    let respuesta = cliente
        .request(peticion)
        .await
        .map_err(|error| format!("la petición no tuvo respuesta: {error}"))?;
    let estado = respuesta.status();
    let cuerpo = Limited::new(respuesta.into_body(), MAX_CUERPO)
        .collect()
        .await
        .map_err(|_| String::from("la respuesta no se pudo leer entera"))?
        .to_bytes();
    Ok((estado, cuerpo))
}

async fn medir_ruta(
    cliente: &Client<HttpConnector, Full<Bytes>>,
    base_url: &str,
    firmador: &Firmador,
    ruta: &str,
    opciones: &Opciones,
) -> Result<(Duration, Duration), String> {
    let mut duraciones = Vec::with_capacity(opciones.peticiones);
    for _ in 0..opciones.peticiones {
        let token = firmador.firmar();
        let inicio = Instant::now();
        let (estado, _) = pedir(cliente, base_url, ruta, &token).await?;
        duraciones.push(inicio.elapsed());
        if estado != StatusCode::OK {
            return Err(format!("el listado respondió {estado} al medir"));
        }
    }
    Ok((
        percentil(duraciones.clone(), 50.0).unwrap_or_default(),
        percentil(duraciones, 95.0).unwrap_or_default(),
    ))
}

async fn medir_detalle(
    cliente: &Client<HttpConnector, Full<Bytes>>,
    base_url: &str,
    firmador: &Firmador,
    ids: &[i64],
) -> Result<(Duration, Duration), String> {
    let mut duraciones = Vec::with_capacity(ids.len());
    for id in ids {
        let token = firmador.firmar();
        let inicio = Instant::now();
        let (estado, _) = pedir(cliente, base_url, &format!("/api/v2/viajes/{id}"), &token).await?;
        duraciones.push(inicio.elapsed());
        if estado != StatusCode::OK {
            return Err(format!("el detalle respondió {estado} al medir"));
        }
    }
    Ok((
        percentil(duraciones.clone(), 50.0).unwrap_or_default(),
        percentil(duraciones, 95.0).unwrap_or_default(),
    ))
}

/// Los ids de los viajes del día, en una sola página amplia sin tramos: sobre
/// ellos se mide el detalle (200 distintos si el día los tiene).
async fn ids_del_dia(
    cliente: &Client<HttpConnector, Full<Bytes>>,
    base_url: &str,
    opciones: &Opciones,
    firmador: &Firmador,
) -> Result<Vec<i64>, String> {
    let ruta = format!(
        "/api/v2/viajes?desde={}&hasta={}&limite=500&con_tramos=false",
        opciones.dia, opciones.dia
    );
    let (estado, cuerpo) = pedir(cliente, base_url, &ruta, &firmador.firmar()).await?;
    if estado != StatusCode::OK {
        return Err(format!("el listado de ids respondió {estado}"));
    }
    let valor: Value = serde_json::from_slice(&cuerpo)
        .map_err(|_| String::from("la respuesta de ids no era JSON"))?;
    let mut ids: Vec<i64> = valor["viajes"]
        .as_array()
        .map(|viajes| {
            viajes
                .iter()
                .filter_map(|viaje| viaje["id"].as_i64())
                .collect()
        })
        .unwrap_or_default();
    let mut vistos = std::collections::HashSet::new();
    ids.retain(|id| vistos.insert(*id));
    if ids.len() < opciones.peticiones {
        return Err(format!(
            "solo hay {} viajes distintos el {}",
            ids.len(),
            opciones.dia
        ));
    }
    ids.truncate(opciones.peticiones);
    Ok(ids)
}

/// El vínculo y la decisión `admin` del admin del seed, sin repetirlos si ya
/// existen. Nunca imprime el valor de la conexión ni datos del admin.
async fn preparar_admin(pool: &PgPool) -> Result<(), String> {
    let admin: Option<(i64, String)> = sqlx::query_as(
        "SELECT id, role::text FROM usuarios WHERE role = 'admin' AND activo ORDER BY id LIMIT 1",
    )
    .fetch_optional(pool)
    .await
    .map_err(|_| String::from("no se pudo buscar al admin del seed"))?;
    let (admin_id, rol_legacy) =
        admin.ok_or_else(|| String::from("no hay un usuario admin activo en la base"))?;
    sqlx::query(
        "INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) VALUES ($1, $2) \
         ON CONFLICT DO NOTHING",
    )
    .bind(admin_id)
    .bind(SUB_MEDICION)
    .execute(pool)
    .await
    .map_err(|_| String::from("no se pudo guardar el vínculo de la medición"))?;
    sqlx::query(
        "INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
         VALUES ($1, 'admin'::rol_usuario, $2::usuarios_role, 'medicion R25') \
         ON CONFLICT (usuario_id) DO NOTHING",
    )
    .bind(admin_id)
    .bind(&rol_legacy)
    .execute(pool)
    .await
    .map_err(|_| String::from("no se pudo guardar la decisión de rol de la medición"))?;
    Ok(())
}

fn uso() -> String {
    String::from("uso: medir_lectura [--dia 2026-12-11] [--peticiones 200]")
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod pruebas {
    use super::*;

    fn opciones(url: &str) -> PgConnectOptions {
        PgConnectOptions::from_str(url).expect("url de prueba válida")
    }

    #[test]
    fn r25_guardia_solo_acepta_tracker_volumen_en_local() {
        assert!(base_permitida(&opciones(
            "postgres://usuario:x@127.0.0.1:5432/tracker_volumen"
        )));
        assert!(base_permitida(&opciones(
            "postgres://usuario:x@localhost/tracker_volumen"
        )));
        assert!(!base_permitida(&opciones(
            "postgres://usuario:x@127.0.0.1:5432/otra_base"
        )));
        assert!(!base_permitida(&opciones(
            "postgres://usuario:x@127.0.0.1:5432/tracker_volumen2"
        )));
        assert!(!base_permitida(&opciones(
            "postgres://usuario:x@db.example.com:5432/tracker_volumen"
        )));
        assert!(!base_permitida(&opciones(
            "postgres://usuario:x@10.0.0.5:5432/tracker_volumen"
        )));
    }

    #[test]
    fn r25_percentiles_por_rango_mas_cercano() {
        let datos: Vec<Duration> = (1..=200).map(Duration::from_millis).collect();
        assert_eq!(
            percentil(datos.clone(), 50.0),
            Some(Duration::from_millis(100))
        );
        assert_eq!(percentil(datos, 95.0), Some(Duration::from_millis(190)));
        assert_eq!(
            percentil(vec![Duration::from_millis(7)], 95.0),
            Some(Duration::from_millis(7))
        );
        assert_eq!(percentil(vec![], 95.0), None);
        let veinte: Vec<Duration> = (1..=20).map(Duration::from_millis).collect();
        assert_eq!(percentil(veinte, 95.0), Some(Duration::from_millis(19)));
    }
}
