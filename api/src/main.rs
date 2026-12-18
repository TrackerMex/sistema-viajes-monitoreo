//! Arranque de la API: configuración, trazas, pool de PostgreSQL y servidor
//! HTTP. Con un subcomando como primer argumento, en vez del servidor corre
//! un comando de operador: `importar` (`tracker_api::importador`),
//! `accesos` (`tracker_api::cli::accesos`), `clerk`
//! (`tracker_api::cli::clerk`) u `openapi` (el contrato de `/api/v2` en la
//! salida estándar, sin leer el entorno ni conectarse a nada).

use std::process::ExitCode;
use std::time::{Duration, SystemTime};

use std::sync::Arc;

use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;
use tracker_api::alertas;
use tracker_api::clerk::backend::ClienteClerk;
use tracker_api::clerk::http::ClienteHttp;
use tracker_api::clerk::verificador::{RelojDelSistema, Verificador};
use tracker_api::cli::{accesos, clerk, gps, refrescar, reversa};
use tracker_api::config::{Config, ConfigClerkCli, ConfigImportador, base_de_operador};
use tracker_api::importador::{self, Opciones, USO};
use tracker_api::routes::eventos::relevar;
use tracker_api::routes::openapi::documento_en_json;
use tracker_api::routes::{AppState, router};

/// El lector de libros (migracion-importar-informes, R9) es este mismo programa
/// en otro proceso: empieza antes que todo lo demás y no lee el entorno.
fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some(tracker_api::excel::hijo::MODO) {
        return tracker_api::excel::hijo::ejecutar();
    }
    iniciar()
}

#[tokio::main]
async fn iniciar() -> ExitCode {
    let argumentos: Vec<String> = std::env::args().skip(1).collect();
    match argumentos.split_first() {
        None => servidor().await,
        Some((subcomando, resto)) if subcomando == "refrescar" => {
            tracing_subscriber::fmt()
                .with_writer(std::io::stderr)
                .with_env_filter(EnvFilter::new("tracker_api=info"))
                .init();
            refrescar::ejecutar(resto).await
        }
        Some((subcomando, [])) if subcomando == "salud" => {
            tracker_api::cli::salud::ejecutar().await
        }
        Some((subcomando, resto)) if subcomando == "importar" => importar(resto).await,
        Some((subcomando, resto)) if subcomando == "accesos" => accesos(resto).await,
        Some((subcomando, resto)) if subcomando == "gps" => gps(resto).await,
        Some((subcomando, resto)) if subcomando == "clerk" => clerk(resto).await,
        Some((subcomando, resto)) if subcomando == "reversa" => reversa_cmd(resto).await,
        Some((subcomando, resto)) if subcomando == "openapi" && resto.is_empty() => {
            match documento_en_json() {
                Ok(documento) => {
                    print!("{documento}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("tracker-api openapi: {}", error.mensaje());
                    ExitCode::FAILURE
                }
            }
        }
        Some(_) => {
            eprintln!(
                "tracker-api: argumento no válido\nuso: tracker-api | {USO}\n       {}\n       \
                 {}\n       tracker-api openapi\n       tracker-api salud\n       {}\n       {}\n       {}",
                accesos::USO,
                clerk::USO,
                refrescar::USO,
                gps::USO,
                reversa::USO
            );
            ExitCode::FAILURE
        }
    }
}

/// `tracker-api clerk …` (R19–R25): argumentos, entorno, y solo entonces la
/// base y Clerk. Las trazas van a la salida de error, sin las de hyper,
/// rustls ni sqlx por debajo de warn: nada de cabeceras ni sentencias (R23).
async fn clerk(argumentos: &[String]) -> ExitCode {
    let orden = match clerk::leer_argumentos(argumentos) {
        Ok(orden) => orden,
        Err(error) => {
            eprintln!("tracker-api clerk: {error}\nuso: {}", clerk::USO);
            return ExitCode::FAILURE;
        }
    };
    let config = match ConfigClerkCli::desde(|variable| std::env::var(variable).ok()) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("tracker-api clerk: {error}");
            return ExitCode::FAILURE;
        }
    };

    let mut filtro = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    for directiva in [
        "hyper=warn",
        "hyper_util=warn",
        "rustls=warn",
        "sqlx=warn",
        "h2=warn",
    ] {
        if let Ok(directiva) = directiva.parse() {
            filtro = filtro.add_directive(directiva);
        }
    }
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(filtro)
        .init();

    let http = match ClienteHttp::nuevo() {
        Ok(http) => http,
        Err(error) => {
            eprintln!("tracker-api clerk: {error}");
            return ExitCode::FAILURE;
        }
    };
    let backend = ClienteClerk::nuevo(config.url_api.clone(), config.clave_secreta.clone(), http);
    let resultado = clerk::correr(orden, &config, &backend).await;
    if !resultado.error.is_empty() {
        eprintln!("tracker-api clerk: {}", resultado.error);
    }
    ExitCode::from(resultado.codigo)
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

/// `tracker-api gps …` (R2, enmienda del 2026-12-17): primero los
/// argumentos, luego el entorno y al final la base.
async fn gps(argumentos: &[String]) -> ExitCode {
    let orden = match gps::leer_argumentos(argumentos) {
        Ok(orden) => orden,
        Err(error) => {
            eprintln!("tracker-api gps: {error}\nuso: {}", gps::USO);
            return ExitCode::FAILURE;
        }
    };
    let opciones = match base_de_operador(|variable| std::env::var(variable).ok()) {
        Ok(opciones) => opciones,
        Err(error) => {
            eprintln!("tracker-api gps: {error}");
            return ExitCode::FAILURE;
        }
    };
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(10))
        .connect_lazy_with(opciones);
    let resultado = gps::correr(orden, &pool).await;
    print!("{}", resultado.salida);
    if !resultado.error.is_empty() {
        eprintln!("tracker-api gps: {}", resultado.error);
    }
    pool.close().await;
    ExitCode::from(resultado.codigo)
}

/// `tracker-api reversa …` (migracion-corte, R10, R31–R35): primero los
/// argumentos, luego el entorno y al final la base.
async fn reversa_cmd(argumentos: &[String]) -> ExitCode {
    let orden = match reversa::leer_argumentos(argumentos) {
        Ok(orden) => orden,
        Err(error) => {
            eprintln!("tracker-api reversa: {error}\nuso: {}", reversa::USO);
            return ExitCode::FAILURE;
        }
    };
    let opciones = match base_de_operador(|variable| std::env::var(variable).ok()) {
        Ok(opciones) => opciones,
        Err(error) => {
            eprintln!("tracker-api reversa: {error}");
            return ExitCode::FAILURE;
        }
    };
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(10))
        .connect_lazy_with(opciones);
    let resultado = reversa::correr(orden, &pool).await;
    print!("{}", resultado.salida);
    if !resultado.error.is_empty() {
        eprintln!("tracker-api reversa: {}", resultado.error);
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
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = match ConfigImportador::desde_entorno() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("tracker-api importar: {error}");
            return ExitCode::FAILURE;
        }
    };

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
    // El proveedor falso `.falso` es solo para pruebas: nunca en producción.
    if config.gps.modo == tracker_api::config::ModoProveedorGps::Falso {
        eprintln!("tracker-api no arrancó: GPS_PROVEEDOR=falso solo sirve en pruebas");
        return ExitCode::FAILURE;
    }

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let web = match tracker_api::routes::web::Web::desde(
        std::env::var_os("WEB_DIR"),
        &config.clerk.emisor,
    ) {
        Ok(web) => web,
        Err(error) => {
            eprintln!("tracker-api no arrancó: {error}");
            return ExitCode::FAILURE;
        }
    };
    let guardia = match alertas::iniciar() {
        Ok(guardia) => guardia,
        Err(error) => {
            tracing::error!(error, "configuración de alertas no válida");
            return ExitCode::FAILURE;
        }
    };
    std::panic::set_hook(Box::new(|_| {
        tracing::error!("pánico en el proceso de la API")
    }));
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
    let vigia = tokio::spawn(alertas::vigilar(
        pool.clone(),
        guardia.emisor.clone(),
        Arc::new(RelojDelSistema),
    ));
    let detector = tokio::spawn({
        let pool = pool.clone();
        async move {
            let mut intervalo = tokio::time::interval(Duration::from_secs(30));
            intervalo.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                intervalo.tick().await;
                tracker_api::casos::notificaciones::pasada_periodica(&pool, SystemTime::now())
                    .await;
            }
        }
    });
    // Retención de posiciones GPS (R3): corre siempre, también en convivencia.
    let retencion = tracker_api::gps::retencion::lanzar(pool.clone());
    // Motor de reglas (motor-reglas, R4): pasada cada minuto como el
    // detector de planificaciones; el canal SSE vive en el estado.
    let motor = tokio::spawn({
        let pool = pool.clone();
        async move {
            let mut intervalo = tokio::time::interval(Duration::from_secs(60));
            intervalo.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                intervalo.tick().await;
                tracker_api::casos::reglas::pasada_periodica(&pool, SystemTime::now()).await;
            }
        }
    });
    let (canal_eventos, _receptor_inicial) = tokio::sync::broadcast::channel(256);
    // Relevo NOTIFY → broadcast para que el SSE vea eventos de todas las
    // réplicas (R17); si la escucha falla, el servidor sigue sin SSE.
    let relevo_eventos = tokio::spawn(relevar(pool.clone(), canal_eventos.clone()));
    let app = router(AppState {
        pool,
        verificador,
        reloj: Arc::new(RelojDelSistema),
        gps: Arc::new(tracker_api::gps::ConfigGpsRuntime::desde_config(
            &config.gps,
        )),
        eventos: canal_eventos,
    });
    let app = tracker_api::routes::web::montar(app, web);
    let app = alertas::proteger(app, guardia.emisor.clone());
    let app = tracker_api::routes::cabeceras::aplicar(app);
    let resultado = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(senal_de_apagado())
    .await;
    retencion.abort();
    detector.abort();
    motor.abort();
    relevo_eventos.abort();

    vigia.abort();
    guardia.cerrar().await;
    if let Err(error) = resultado {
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
