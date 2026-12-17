//! Las escrituras del portal del cliente en las pruebas
//! (migracion-portal-cliente): el escenario de las fotografías con la
//! escritura encendida, el envío con sus cabeceras y los eventos que deja.

use std::sync::atomic::{AtomicU64, Ordering};

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, header};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use super::lectura::{Api, EDITOR_BAJIO, Respuesta, escenario};

/// Importa el escenario y enciende la escritura (R2).
pub async fn preparar(pool: &PgPool) -> Api {
    escenario(pool).await;
    sqlx::query("SELECT tracker_cambiar_fase(true, 'Prueba del portal')")
        .execute(pool)
        .await
        .expect("no se pudo encender la escritura");
    Api::nueva(pool.clone()).await
}

/// Un UUID que ninguna otra petición de la prueba usa.
pub fn clave_nueva() -> String {
    static SIGUIENTE: AtomicU64 = AtomicU64::new(1);
    format!(
        "00000000-0000-4000-8000-{:012x}",
        SIGUIENTE.fetch_add(1, Ordering::Relaxed)
    )
}

/// Un envío a `/api/v2/{ruta}` como el editor de Bajío, salvo que se cambie.
pub struct Envio<'a> {
    pub metodo: Method,
    pub ruta: &'a str,
    pub usuario: i64,
    pub clave: String,
    pub version: Option<&'a str>,
    pub cuerpo: Option<Value>,
}

impl<'a> Envio<'a> {
    pub fn alta(ruta: &'a str, cuerpo: Value) -> Self {
        Self {
            metodo: Method::POST,
            ruta,
            usuario: EDITOR_BAJIO,
            clave: clave_nueva(),
            version: None,
            cuerpo: Some(cuerpo),
        }
    }

    pub fn cambio(ruta: &'a str, version: &'a str, cuerpo: Value) -> Self {
        Self {
            metodo: Method::PATCH,
            version: Some(version),
            ..Self::alta(ruta, cuerpo)
        }
    }

    pub fn baja(ruta: &'a str, version: &'a str) -> Self {
        Self {
            metodo: Method::DELETE,
            version: Some(version),
            cuerpo: None,
            ..Self::alta(ruta, Value::Null)
        }
    }

    pub fn como(self, usuario: i64) -> Self {
        Self { usuario, ..self }
    }

    pub fn con_clave(self, clave: &str) -> Self {
        Self {
            clave: clave.to_owned(),
            ..self
        }
    }
}

pub async fn mandar(api: &Api, envio: Envio<'_>) -> Respuesta {
    let cuerpo = envio.cuerpo.as_ref().map(Value::to_string);
    mandar_texto(api, envio, cuerpo).await
}

/// Como [`mandar`], con el cuerpo escrito tal cual en vez del de `envio`.
pub async fn mandar_texto(api: &Api, envio: Envio<'_>, cuerpo: Option<String>) -> Respuesta {
    let mut peticion = Request::builder()
        .method(envio.metodo)
        .uri(format!("/api/v2/{}", envio.ruta))
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(envio.usuario, true)),
        )
        .header("Idempotency-Key", envio.clave);
    if let Some(version) = envio.version {
        peticion = peticion.header(header::IF_MATCH, format!("\"{version}\""));
    }
    let cuerpo = match cuerpo {
        Some(cuerpo) => {
            peticion = peticion.header(header::CONTENT_TYPE, "application/json");
            Body::from(cuerpo)
        }
        None => Body::empty(),
    };
    let respuesta = api
        .app
        .clone()
        .oneshot(peticion.body(cuerpo).expect("la petición no es válida"))
        .await
        .expect("la API no respondió");
    let estado = respuesta.status();
    let cabeceras = respuesta.headers().clone();
    let cuerpo = to_bytes(respuesta.into_body(), 16 * 1024 * 1024)
        .await
        .expect("no se pudo leer la respuesta");
    Respuesta {
        estado,
        cabeceras,
        texto: String::from_utf8(cuerpo.to_vec()).expect("la respuesta no es UTF-8"),
    }
}

/// Manda y espera `estado`; devuelve el JSON, o nulo si no trae cuerpo.
pub async fn esperar(api: &Api, envio: Envio<'_>, estado: u16) -> Value {
    let ruta = format!("{} {}", envio.metodo, envio.ruta);
    let respuesta = mandar(api, envio).await;
    assert_eq!(respuesta.estado, estado, "{ruta}: {}", respuesta.texto);
    if respuesta.texto.is_empty() {
        Value::Null
    } else {
        respuesta.json()
    }
}

/// Como [`esperar`], con un error; devuelve su código y su mensaje.
pub async fn rechazo(api: &Api, envio: Envio<'_>, estado: u16) -> (String, String) {
    let cuerpo = esperar(api, envio, estado).await;
    let texto = |campo: &str| {
        cuerpo["error"][campo]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    (texto("code"), texto("message"))
}

/// Los eventos guardados, en orden, sin las columnas que cambian cada vez.
pub async fn eventos(pool: &PgPool) -> Vec<Value> {
    sqlx::query_scalar::<_, String>(
        "SELECT (to_jsonb(e) - 'id' - 'operacion_id' - 'instante')::text \
           FROM bitacora_eventos e ORDER BY e.id",
    )
    .fetch_all(pool)
    .await
    .expect("no se pudieron leer los eventos")
    .iter()
    .map(|texto| serde_json::from_str(texto).expect("un evento no es JSON"))
    .collect()
}

/// Lo que dice un evento: acción, entidad, id, cliente, `antes` y `despues`.
pub fn resumen(evento: &Value) -> Value {
    json!([
        evento["accion"],
        evento["entidad"],
        evento["entidad_id"],
        evento["cliente_id"],
        evento["antes"],
        evento["despues"]
    ])
}

/// El elemento con ese `id`.
pub fn con_id(lista: &Value, id: i64) -> Value {
    lista
        .as_array()
        .and_then(|lista| lista.iter().find(|elemento| elemento["id"] == id))
        .cloned()
        .unwrap_or_else(|| panic!("no está el id {id}"))
}

pub fn version(elemento: &Value) -> String {
    elemento["version"]
        .as_str()
        .filter(|version| !version.is_empty())
        .expect("falta la versión")
        .to_owned()
}
