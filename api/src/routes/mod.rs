//! INFRASTRUCTURE: rutas HTTP con Axum. Un módulo por recurso; los handlers
//! no escriben SQL: llaman a `casos`.

pub mod acciones;
pub mod administracion;
pub mod alertas;
mod archivo;
pub mod auth;
pub mod bitacora;
pub mod cabeceras;
mod captura;
pub mod contactos;
pub mod despachos;
pub mod empalmes;
pub mod enlaces;
mod envio;
pub mod escritura;
pub mod eventos;
pub mod fase;
pub mod gps;
pub mod importaciones;
pub mod incidencias;
pub mod informes;
pub mod kpis;
pub mod mapa;
pub mod mensajes;
pub mod monitoreo;
pub mod notificaciones;
pub mod numeros_emergencia;
pub mod openapi;
pub mod operadores;
pub mod origen_destino;
pub mod papelera;
pub mod parametros;
pub mod programacion;
pub mod reglas;
pub mod respuestas;
pub mod rutas_frecuentes;
pub mod salud;
pub mod seguimiento;
pub mod seguimiento_publico;
pub mod solicitudes;
pub mod ubicaciones;
pub mod unidades;
pub mod viajes;
pub mod web;

use std::sync::Arc;

use axum::middleware;
use axum::routing::{get, patch, post};
use axum::{Extension, Router};
use sqlx::PgPool;

use self::envio::{LimiteDelCuerpo, SinCamposDeMonitoreo};
use self::respuestas::solo;
use crate::clerk::verificador::{Reloj, Verificador};
use crate::plaza::Plaza;

/// Estado compartido que Axum entrega a los handlers con `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    /// Verifica el token de Clerk de las rutas con sesión (migracion-auth-roles).
    pub verificador: Arc<Verificador>,
    /// «Ahora» de las rutas de lectura (retrasos y hoy): el del sistema en
    /// producción, uno fijo en las pruebas (migracion-lectura-viajes, R10).
    pub reloj: Arc<dyn Reloj>,
    /// El receptor de GPS: modo, secreto y límite (mapa-en-vivo, R2).
    pub gps: Arc<crate::gps::ConfigGpsRuntime>,
    /// Canal de invalidación del motor (motor-reglas, R17): en las pruebas
    /// se construye vacío, sin envíos.
    pub eventos: eventos::CanalEventos,
}

/// Todas las rutas de la API, bajo `/api/v2`.
pub fn router(state: AppState) -> Router {
    // Rutas de lectura (migracion-lectura-viajes): solo GET (405 a lo demás)
    // y toda respuesta con `Cache-Control: no-store` (R1).
    let lectura = Router::new()
        .route("/api/v2/bitacora", get(bitacora::listar))
        .route("/api/v2/incidencias", get(incidencias::listar))
        .route("/api/v2/viajes/{id}/mapa", get(mapa::del_viaje))
        .route("/api/v2/seguimiento-vivo", get(mapa::en_vivo))
        .route("/api/v2/empalmes", get(empalmes::listar))
        .route(
            "/api/v2/numeros-emergencia",
            get(numeros_emergencia::listar),
        )
        .route("/api/v2/rutas-frecuentes", get(rutas_frecuentes::listar))
        .route("/api/v2/kpis/hoy", get(kpis::de_hoy))
        .route("/api/v2/fase", get(fase::fase))
        .route("/api/v2/despachos", get(despachos::listar))
        .route("/api/v2/seguimiento", get(seguimiento::listar))
        .route("/api/v2/origen-destino", get(origen_destino::listar))
        .route("/api/v2/openapi.json", get(openapi::documento))
        .layer(middleware::from_fn(respuestas::solo_get))
        .layer(middleware::map_response(respuestas::sin_cache));
    Router::new()
        .route("/api/v2/salud", get(salud::salud))
        .route("/api/v2/auth/yo", get(auth::yo))
        .merge(lectura)
        .merge(portal())
        .merge(monitoreo::rutas())
        .merge(notificaciones::rutas())
        .merge(solicitudes::rutas())
        .merge(papelera::rutas())
        .merge(incidencias::rutas())
        .merge(administracion::rutas())
        .merge(enlaces::rutas())
        .merge(mensajes::rutas())
        .merge(seguimiento_publico::rutas())
        .merge(importaciones::rutas())
        .merge(informes::rutas())
        .merge(reglas::rutas())
        .merge(alertas::rutas())
        .merge(acciones::rutas())
        .merge(eventos::rutas())
        // Una sola reserva para leer libros y generar archivos.
        .layer(Extension(Plaza::default()))
        .merge(ubicaciones::rutas())
        .merge(gps::rutas())
        .with_state(state)
}

/// Viajes y catálogos del portal del cliente (migracion-portal-cliente): 405
/// con `Allow` a todo método que la ruta no declara, ningún cuerpo admite
/// campos de monitoreo y todas las respuestas llevan `Cache-Control: no-store`.
fn portal() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/viajes",
            solo(
                "GET, POST",
                get(viajes::listar).post(programacion::programar),
            )
            .layer(Extension(LimiteDelCuerpo::VIAJE_COMPLETO)),
        )
        .route(
            "/api/v2/viajes/{id}",
            solo(
                "GET, PATCH",
                get(viajes::obtener).patch(programacion::corregir),
            )
            .layer(Extension(LimiteDelCuerpo::VIAJE_COMPLETO)),
        )
        .route(
            "/api/v2/viajes/{id}/tramos",
            solo("POST", post(programacion::agregar)),
        )
        .route(
            "/api/v2/unidades",
            solo("GET, POST", get(unidades::listar).post(unidades::crear)),
        )
        .route(
            "/api/v2/unidades/{id}",
            solo("PATCH", patch(unidades::cambiar)),
        )
        .route(
            "/api/v2/operadores",
            solo("GET, POST", get(operadores::listar).post(operadores::crear)),
        )
        .route(
            "/api/v2/operadores/{id}",
            solo(
                "PATCH, DELETE",
                patch(operadores::cambiar).delete(operadores::dar_de_baja),
            ),
        )
        .route(
            "/api/v2/contactos",
            solo("GET, POST", get(contactos::listar).post(contactos::crear)),
        )
        .route(
            "/api/v2/contactos/{id}",
            solo(
                "PATCH, DELETE",
                patch(contactos::cambiar).delete(contactos::dar_de_baja),
            ),
        )
        .route(
            "/api/v2/rutas-frecuentes/ocultar",
            solo("POST", post(rutas_frecuentes::ocultar)),
        )
        .layer(Extension(SinCamposDeMonitoreo))
        .layer(middleware::map_response(respuestas::sin_cache))
}
