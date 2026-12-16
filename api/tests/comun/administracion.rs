//! Peticiones y escenario de las pruebas de `/api/v2/admin`
//! (migracion-administracion).

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, header};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use super::lectura::{ADMIN, Api, Respuesta, escenario};

pub const RESUMEN: &str = "/api/v2/admin/resumen";
pub const CLIENTES: &str = "/api/v2/admin/clientes";
pub const USUARIOS: &str = "/api/v2/admin/usuarios";
pub const COMBINADA: &str = "/api/v2/admin/cliente-usuario";

/// El escenario con la escritura encendida. `escenario` inserta al usuario 8
/// con su id, así que la secuencia se adelanta como lo haría el importador.
pub async fn preparar(pool: &PgPool) -> Api {
    escenario(pool).await;
    sql(
        pool,
        "SELECT setval(pg_get_serial_sequence('usuarios', 'id'), 100); \
         SELECT tracker_cambiar_fase(true, 'prueba de administración');",
    )
    .await;
    Api::nueva(pool.clone()).await
}

pub async fn sql(pool: &PgPool, texto: &'static str) {
    sqlx::raw_sql(texto).execute(pool).await.unwrap();
}

/// Un número de la base, para comprobar efectos.
pub async fn contar(pool: &PgPool, consulta: &'static str) -> i64 {
    sqlx::query_scalar(consulta).fetch_one(pool).await.unwrap()
}

/// La cabecera propia de cada escritura.
#[derive(Clone, Copy)]
pub enum Con<'a> {
    /// `Idempotency-Key`: el UUID número `n`.
    Clave(u32),
    /// `If-Match` con la versión de la ficha.
    Version(&'a str),
    Nada,
}

pub async fn enviar_crudo(
    api: &Api,
    usuario: i64,
    metodo: Method,
    ruta: &str,
    con: Con<'_>,
    cuerpo: String,
) -> Respuesta {
    let mut peticion = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(usuario, true)),
        )
        .header(header::CONTENT_TYPE, "application/json");
    peticion = match con {
        Con::Clave(n) => peticion.header(
            "Idempotency-Key",
            format!("f90dc550-2379-48db-8b8c-{n:012}"),
        ),
        Con::Version(version) => peticion.header(header::IF_MATCH, format!("\"{version}\"")),
        Con::Nada => peticion,
    };
    let (partes, contenido) = api
        .app
        .clone()
        .oneshot(peticion.body(Body::from(cuerpo)).unwrap())
        .await
        .unwrap()
        .into_parts();
    let contenido = to_bytes(contenido, usize::MAX).await.unwrap();
    Respuesta {
        estado: partes.status,
        cabeceras: partes.headers,
        texto: String::from_utf8(contenido.to_vec()).unwrap(),
    }
}

pub async fn enviar(
    api: &Api,
    metodo: Method,
    ruta: &str,
    con: Con<'_>,
    cuerpo: Value,
) -> Respuesta {
    enviar_crudo(api, ADMIN, metodo, ruta, con, cuerpo.to_string()).await
}

/// El cuerpo de una respuesta con el estado esperado.
pub fn comprobar(respuesta: &Respuesta, estado: u16) -> Value {
    assert_eq!(respuesta.estado, estado, "{}", respuesta.texto);
    respuesta.json()
}

/// Comprueba el estado y el `code` de un error.
pub fn rechazada(respuesta: &Respuesta, estado: u16, codigo: &str) {
    assert_eq!(respuesta.estado, estado, "{}", respuesta.texto);
    assert_eq!(respuesta.error().0, codigo, "{}", respuesta.texto);
}

/// La ficha de `id` en un catálogo.
pub async fn ficha(api: &Api, ruta: &str, id: i64) -> Value {
    let lista = if ruta == CLIENTES {
        "clientes"
    } else {
        "usuarios"
    };
    api.ok(ruta, ADMIN).await[lista]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == id)
        .unwrap_or_else(|| panic!("falta {id} en {ruta}"))
        .clone()
}

/// Envía un cambio a la ficha `id` con su versión vigente.
pub async fn cambiar(api: &Api, ruta: &str, id: i64, cuerpo: Value) -> Respuesta {
    let actual = ficha(api, ruta, id).await;
    let version = actual["version"].as_str().unwrap();
    enviar(
        api,
        Method::PATCH,
        &format!("{ruta}/{id}"),
        Con::Version(version),
        cuerpo,
    )
    .await
}

/// Reemplaza los clientes de `id` con su versión vigente.
pub async fn asignar(api: &Api, id: i64, clientes: &[i64]) -> Respuesta {
    let actual = ficha(api, USUARIOS, id).await;
    enviar(
        api,
        Method::PUT,
        &format!("{USUARIOS}/{id}/clientes"),
        Con::Version(actual["version"].as_str().unwrap()),
        json!({ "cliente_ids": clientes }),
    )
    .await
}

/// Acción, entidad, id, antes y después de un evento. SQLx va sin `json`: los
/// dos últimos se leen como texto.
type Evento<T> = (String, String, i64, T, T);

/// Los eventos administrativos en orden.
pub async fn eventos(pool: &PgPool) -> Vec<Evento<Value>> {
    let filas: Vec<Evento<Option<String>>> = sqlx::query_as(
        "SELECT accion, entidad, entidad_id, antes::text, despues::text FROM bitacora_eventos \
          WHERE entidad IN ('cliente', 'usuario') ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let valor =
        |texto: Option<String>| texto.map_or(Value::Null, |t| serde_json::from_str(&t).unwrap());
    filas
        .into_iter()
        .map(|(accion, entidad, id, antes, despues)| {
            (accion, entidad, id, valor(antes), valor(despues))
        })
        .collect()
}
