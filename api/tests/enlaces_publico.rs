//! Vista pública del enlace (specs/enlace-publico-seguimiento, R7–R9):
//! filtrada por permisos, el mismo 404 para los cuatro casos de R8 y las
//! cabeceras de siempre, contra la tabla y la función de `0016_enlaces.sql`.

#![allow(clippy::unwrap_used)]

mod comun;

use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};

use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{Method, Request};
use comun::lectura::{Api, escenario};
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

const TOKEN: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

async fn preparar(pool: &PgPool) -> Api {
    escenario(pool).await;
    Api::nueva(pool.clone()).await
}

/// Siembra un enlace activo para el primer viaje del escenario.
async fn sembrar(pool: &PgPool, mostrar_operador: bool, mostrar_horarios: bool) -> i64 {
    let viaje: i64 = sqlx::query_scalar("SELECT id FROM viajes ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO enlaces (viaje_id, token_hash, token, mostrar_mapa, mostrar_horarios, \
         mostrar_operador, vence_el, creado_por) \
         VALUES ($1, encode(sha256($2::bytea), 'hex'), $2, true, $3, $4, now() + interval '1 day', 1) \
         ON CONFLICT (token_hash) DO UPDATE SET mostrar_operador = EXCLUDED.mostrar_operador, \
         mostrar_horarios = EXCLUDED.mostrar_horarios, revocado_en = NULL, \
         vence_el = now() + interval '1 day'",
    )
    .bind(viaje)
    .bind(TOKEN)
    .bind(mostrar_horarios)
    .bind(mostrar_operador)
    .execute(pool)
    .await
    .unwrap();
    viaje
}

struct RespuestaPublica {
    estado: u16,
    cabeceras: axum::http::HeaderMap,
    texto: String,
}

async fn pedir(api: &Api, token: &str) -> RespuestaPublica {
    pedir_desde(api, token, "203.0.113.10".parse::<IpAddr>().unwrap(), None).await
}

async fn pedir_desde(
    api: &Api,
    token: &str,
    conexion: IpAddr,
    xff: Option<&str>,
) -> RespuestaPublica {
    let mut peticion = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v2/s/{token}"));
    if let Some(xff) = xff {
        peticion = peticion.header("x-forwarded-for", xff);
    }
    let mut peticion = peticion.body(Body::empty()).unwrap();
    peticion
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::new(conexion, 443)));
    let respuesta = api
        .app
        .clone()
        .oneshot(peticion)
        .await
        .expect("la API no respondió");
    let estado = respuesta.status().as_u16();
    let cabeceras = respuesta.headers().clone();
    let cuerpo = to_bytes(respuesta.into_body(), 4 * 1024 * 1024)
        .await
        .unwrap();
    RespuestaPublica {
        estado,
        cabeceras,
        texto: String::from_utf8(cuerpo.to_vec()).unwrap(),
    }
}

fn claves(valor: &Value, salida: &mut BTreeSet<String>) {
    match valor {
        Value::Object(mapa) => {
            for (clave, hijo) in mapa {
                salida.insert(clave.clone());
                claves(hijo, salida);
            }
        }
        Value::Array(elementos) => {
            for elemento in elementos {
                claves(elemento, salida);
            }
        }
        _ => {}
    }
}

/// Las claves de la vista sin permisos (R7). La lista es cerrada: nada de ids,
/// placas, teléfonos, monitorista, incidencias, horarios, mapa ni token.
const CLAVES_SIN_PERMISOS: [&str; 11] = [
    "folio",
    "economico",
    "estado",
    "con_retraso",
    "operador",
    "tramos",
    "tramo_numero",
    "ruta",
    "origen",
    "lugar_carga",
    "destino",
];

/// Lo que añade `mostrar_horarios`.
const CLAVES_DE_HORARIOS: [&str; 13] = [
    "horarios",
    "salida_patio",
    "cita_carga",
    "salida_carga",
    "descarga_programada",
    "salida_patio_real",
    "cita_carga_real",
    "salida_carga_real",
    "descarga_real",
    "requiere_regreso_origen",
    "regreso_origen_programado",
    "regreso_origen_real",
    "diferencia_descarga_minutos",
];

/// La vista del enlace y todas sus claves, a cualquier nivel.
async fn vista(api: &Api) -> (Value, BTreeSet<String>) {
    let respuesta = pedir(api, TOKEN).await;
    assert_eq!(respuesta.estado, 200, "{}", respuesta.texto);
    let cuerpo: Value = serde_json::from_str(&respuesta.texto).unwrap();
    let mut todas = BTreeSet::new();
    claves(&cuerpo, &mut todas);
    (cuerpo, todas)
}

fn conjunto(listas: &[&[&str]]) -> BTreeSet<String> {
    listas.concat().into_iter().map(str::to_owned).collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_vista_filtrada_por_permisos_y_lista_cerrada(pool: PgPool) {
    let api = preparar(&pool).await;
    // Sin operador y sin horarios: ni el nombre ni ningún horario sale.
    sembrar(&pool, false, false).await;
    let (cuerpo, todas) = vista(&api).await;
    assert_eq!(cuerpo["operador"], Value::Null);
    assert!(cuerpo["tramos"][0]["origen"].is_string());
    assert_eq!(todas, conjunto(&[&CLAVES_SIN_PERMISOS]));

    // Con ambos permisos: operador y horarios presentes, y nada de más.
    sembrar(&pool, true, true).await;
    let (cuerpo, todas) = vista(&api).await;
    assert!(cuerpo["operador"].is_string(), "{cuerpo}");
    assert_eq!(
        todas,
        conjunto(&[&CLAVES_SIN_PERMISOS, &CLAVES_DE_HORARIOS])
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_el_regreso_real_sale_solo_con_horarios(pool: PgPool) {
    let api = preparar(&pool).await;
    let viaje = sembrar(&pool, false, true).await;
    sqlx::query(
        "UPDATE viaje_tramos SET requiere_regreso_origen = true, \
                regreso_origen_programado = '2026-12-11 20:00:00-06', \
                regreso_origen_real = '2026-12-11 20:25:00-06' WHERE viaje_id = $1",
    )
    .bind(viaje)
    .execute(&pool)
    .await
    .unwrap();
    let (cuerpo, _) = vista(&api).await;
    let horarios = &cuerpo["tramos"][0]["horarios"];
    assert_eq!(horarios["requiere_regreso_origen"], true);
    assert_eq!(
        horarios["regreso_origen_programado"],
        "2026-12-11T20:00:00-06:00"
    );
    assert_eq!(horarios["regreso_origen_real"], "2026-12-11T20:25:00-06:00");

    sembrar(&pool, false, false).await;
    let (_, todas) = vista(&api).await;
    assert_eq!(todas, conjunto(&[&CLAVES_SIN_PERMISOS]));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_los_cuatro_casos_dan_el_mismo_404(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar(&pool, true, true).await;
    let esperado = r#"{"error":{"code":"no_encontrado","message":"Este enlace venció o no está disponible."}}"#;
    // 1) Formato malo, 2) bien formado pero inexistente.
    for token in ["abc", "BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB"] {
        let respuesta = pedir(&api, token).await;
        assert_eq!(respuesta.estado, 404, "{token}: {}", respuesta.texto);
        assert_eq!(respuesta.texto, esperado, "{token}");
    }
    // 3) Revocado.
    sqlx::query(
        "UPDATE enlaces SET revocado_en = now(), token = NULL \
          WHERE token_hash = encode(sha256($1::bytea),'hex')",
    )
    .bind(TOKEN)
    .execute(&pool)
    .await
    .unwrap();
    let respuesta = pedir(&api, TOKEN).await;
    assert_eq!(
        (respuesta.estado, respuesta.texto.as_str()),
        (404, esperado)
    );
    // 4) Vencido.
    sqlx::query(
        "UPDATE enlaces SET revocado_en = NULL, token = $1, \
                creado_en = now() - interval '2 hours', vence_el = now() - interval '1 hour' \
          WHERE token_hash = encode(sha256($1::bytea),'hex')",
    )
    .bind(TOKEN)
    .execute(&pool)
    .await
    .unwrap();
    let respuesta = pedir(&api, TOKEN).await;
    assert_eq!(
        (respuesta.estado, respuesta.texto.as_str()),
        (404, esperado)
    );
    // Vigente otra vez: abre, así que los 404 que siguen no son del enlace.
    let viaje = sembrar(&pool, true, true).await;
    assert_eq!(pedir(&api, TOKEN).await.estado, 200);
    // 5) El viaje está en la papelera, aunque nadie haya revocado el enlace.
    sqlx::query("UPDATE viajes SET eliminado_at = now() WHERE id = $1")
        .bind(viaje)
        .execute(&pool)
        .await
        .unwrap();
    let respuesta = pedir(&api, TOKEN).await;
    assert_eq!(
        (respuesta.estado, respuesta.texto.as_str()),
        (404, esperado)
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_cabeceras_en_200_y_404_y_sin_bitacora(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar(&pool, true, true).await;
    let antes: i64 = sqlx::query_scalar("SELECT count(*) FROM bitacora_eventos")
        .fetch_one(&pool)
        .await
        .unwrap();
    for (token, estado) in [(TOKEN, 200), ("abc", 404)] {
        let respuesta = pedir(&api, token).await;
        assert_eq!(respuesta.estado, estado, "{}", respuesta.texto);
        assert_eq!(
            respuesta.cabeceras.get("x-robots-tag").unwrap(),
            "noindex, nofollow"
        );
        assert_eq!(
            respuesta.cabeceras.get("cache-control").unwrap(),
            "no-store"
        );
        assert!(respuesta.cabeceras.get("referrer-policy").is_some());
    }
    let despues: i64 = sqlx::query_scalar("SELECT count(*) FROM bitacora_eventos")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(antes, despues, "las lecturas anónimas no dejan evento");
}
