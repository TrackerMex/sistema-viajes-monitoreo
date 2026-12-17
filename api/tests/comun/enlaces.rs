//! Peticiones de las pruebas del enlace público (enlace-publico-seguimiento).

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{Method, Request, header};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

use super::administracion::{Con, comprobar, enviar_crudo};
use super::lectura::{Api, Respuesta, escenario};

/// Viajes del escenario: dos de Bajío (cliente 2) y uno del Norte (cliente 1).
pub const DE_BAJIO: i64 = 5;
pub const OTRO_DE_BAJIO: i64 = 6;
pub const DEL_NORTE: i64 = 9;

/// El escenario con la escritura encendida.
pub async fn preparar(pool: &PgPool) -> Api {
    escenario(pool).await;
    sqlx::query("SELECT tracker_cambiar_fase(true, 'prueba del enlace público')")
        .execute(pool)
        .await
        .unwrap();
    Api::nueva(pool.clone()).await
}

pub fn ruta(viaje: i64) -> String {
    format!("/api/v2/viajes/{viaje}/enlaces")
}

pub async fn post(api: &Api, usuario: i64, viaje: i64, clave: u32, cuerpo: Value) -> Respuesta {
    let cuerpo = cuerpo.to_string();
    enviar_crudo(
        api,
        usuario,
        Method::POST,
        &ruta(viaje),
        Con::Clave(clave),
        cuerpo,
    )
    .await
}

pub async fn patch(api: &Api, usuario: i64, viaje: i64, clave: u32, cuerpo: Value) -> Respuesta {
    let cuerpo = cuerpo.to_string();
    enviar_crudo(
        api,
        usuario,
        Method::PATCH,
        &ruta(viaje),
        Con::Clave(clave),
        cuerpo,
    )
    .await
}

/// `DELETE` como lo manda la web: sin clave, sin cuerpo y sin `Content-Type`.
pub async fn delete(api: &Api, usuario: i64, viaje: i64) -> Respuesta {
    let token = api.token_de(usuario, true);
    api.pedir(Method::DELETE, &ruta(viaje), Some(&token)).await
}

/// Crea un enlace y devuelve su objeto `enlace`.
pub async fn crear(api: &Api, usuario: i64, viaje: i64, clave: u32, cuerpo: Value) -> Value {
    comprobar(&post(api, usuario, viaje, clave, cuerpo).await, 201)["enlace"].take()
}

/// El token de la URL de un enlace.
pub fn token(enlace: &Value) -> &str {
    enlace["url"].as_str().unwrap().strip_prefix("/s/").unwrap()
}

/// Abre el enlace como cualquiera que tenga la URL.
pub async fn abrir(api: &Api, token: &str) -> Respuesta {
    let mut peticion = Request::builder()
        .uri(format!("/api/v2/s/{token}"))
        .header(header::ACCEPT, "application/json")
        .body(Body::empty())
        .unwrap();
    let conexion = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10)), 443);
    peticion.extensions_mut().insert(ConnectInfo(conexion));
    let (partes, cuerpo) = api
        .app
        .clone()
        .oneshot(peticion)
        .await
        .unwrap()
        .into_parts();
    let cuerpo = to_bytes(cuerpo, usize::MAX).await.unwrap();
    Respuesta {
        estado: partes.status,
        cabeceras: partes.headers,
        texto: String::from_utf8(cuerpo.to_vec()).unwrap(),
    }
}

/// Envejece los enlaces: los deja creados hace `horas` horas, con la misma
/// vigencia.
pub async fn envejecer(pool: &PgPool, horas: i32) {
    sqlx::query(
        "UPDATE enlaces SET creado_en = creado_en - make_interval(hours => $1), \
                            vence_el = vence_el - make_interval(hours => $1)",
    )
    .bind(horas)
    .execute(pool)
    .await
    .unwrap();
}

/// Los eventos de enlaces en orden: (acción, actor, antes, después).
pub async fn eventos(pool: &PgPool) -> Vec<(String, i64, Option<Value>, Option<Value>)> {
    sqlx::query_as::<_, (String, i64, Option<Value>, Option<Value>)>(
        "SELECT accion, actor_id, antes, despues FROM bitacora_eventos \
          WHERE entidad = 'enlace' ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Solo las acciones de [`eventos`].
pub async fn acciones(pool: &PgPool) -> Vec<String> {
    eventos(pool).await.into_iter().map(|e| e.0).collect()
}
