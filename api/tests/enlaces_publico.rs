//! Vista pública del enlace (specs/enlace-publico-seguimiento, R7–R9):
//! filtrada por permisos, el mismo 404 para los cuatro casos de R8 y las
//! cabeceras de siempre, contra la tabla y la función de `0016_enlaces.sql`.

#![allow(clippy::unwrap_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};
use std::net::{IpAddr, SocketAddr};

use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{Method, Request};
use comun::lectura::{Api, MONITORISTA, escenario};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const TOKEN: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

async fn preparar(pool: &PgPool) -> Api {
    escenario(pool).await;
    Api::nueva(pool.clone()).await
}

/// Lo que enseña un enlace.
#[derive(Clone, Copy, Default)]
struct Permisos {
    operador: bool,
    horarios: bool,
    mapa: bool,
}

/// Siembra un enlace activo para el primer viaje del escenario.
async fn sembrar(pool: &PgPool, mostrar_operador: bool, mostrar_horarios: bool) -> i64 {
    let viaje: i64 = sqlx::query_scalar("SELECT id FROM viajes ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();
    let permisos = Permisos {
        operador: mostrar_operador,
        horarios: mostrar_horarios,
        mapa: true,
    };
    sembrar_en(pool, viaje, permisos).await;
    viaje
}

/// El enlace activo de `TOKEN`, para `viaje` y con esos permisos.
async fn sembrar_en(pool: &PgPool, viaje: i64, permisos: Permisos) {
    sqlx::query(
        "INSERT INTO enlaces (viaje_id, token_hash, token, mostrar_mapa, mostrar_horarios, \
         mostrar_operador, vence_el, creado_por) \
         VALUES ($1, encode(sha256($2::bytea), 'hex'), $2, $3, $4, $5, now() + interval '1 day', 1) \
         ON CONFLICT (token_hash) DO UPDATE SET viaje_id = EXCLUDED.viaje_id, \
         mostrar_mapa = EXCLUDED.mostrar_mapa, mostrar_operador = EXCLUDED.mostrar_operador, \
         mostrar_horarios = EXCLUDED.mostrar_horarios, revocado_en = NULL, \
         vence_el = now() + interval '1 day'",
    )
    .bind(viaje)
    .bind(TOKEN)
    .bind(permisos.mapa)
    .bind(permisos.horarios)
    .bind(permisos.operador)
    .execute(pool)
    .await
    .unwrap();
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

/// Las claves de cada nivel: `""` es la raíz, `tramos[].horarios` los horarios
/// de los tramos. Por nivel, una clave que se cuele donde no toca se ve aunque
/// exista en otro.
type Niveles = BTreeMap<String, BTreeSet<String>>;

fn claves(valor: &Value, nivel: &str, salida: &mut Niveles) {
    match valor {
        Value::Object(mapa) => {
            let vistas = salida.entry(nivel.to_owned()).or_default();
            vistas.extend(mapa.keys().cloned());
            for (clave, hijo) in mapa {
                let hijo_en = match nivel {
                    "" => clave.clone(),
                    _ => format!("{nivel}.{clave}"),
                };
                claves(hijo, &hijo_en, salida);
            }
        }
        Value::Array(elementos) => {
            for elemento in elementos {
                claves(elemento, &format!("{nivel}[]"), salida);
            }
        }
        _ => {}
    }
}

/// Lista cerrada de la vista (R7 y R12 del mapa): nada de ids, placas,
/// teléfonos, cliente, monitorista, incidencias ni token.
const RAIZ: &[&str] = &[
    "folio",
    "economico",
    "estado",
    "con_retraso",
    "operador",
    "mostrar_mapa",
    "tramo_en_curso",
    "tramos",
    "mapa",
];
const TRAMO: &[&str] = &["tramo_numero", "ruta", "origen", "lugar_carga", "destino"];
const TRAMO_CON_HORARIOS: &[&str] = &[
    "tramo_numero",
    "ruta",
    "origen",
    "lugar_carga",
    "destino",
    "horarios",
];
const HORARIOS: &[&str] = &[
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
/// Sin velocidad, rumbo, detenido ni recorrido.
const MAPA: &[&str] = &[
    "geocodificado",
    "aviso_ruta",
    "gps",
    "eta",
    "km_restantes",
    "avance_pct",
    "paradas",
];
const GPS: &[&str] = &["lat", "lng", "ts"];
const PARADA: &[&str] = &["tipo", "etiqueta", "lat", "lng"];

/// La vista del enlace y sus claves por nivel.
async fn vista(api: &Api) -> (Value, Niveles) {
    let respuesta = pedir(api, TOKEN).await;
    assert_eq!(respuesta.estado, 200, "{}", respuesta.texto);
    let cuerpo: Value = serde_json::from_str(&respuesta.texto).unwrap();
    let mut niveles = Niveles::new();
    claves(&cuerpo, "", &mut niveles);
    (cuerpo, niveles)
}

fn niveles(listas: &[(&str, &[&str])]) -> Niveles {
    listas
        .iter()
        .map(|(nivel, claves)| {
            let claves = claves.iter().map(|clave| (*clave).to_owned()).collect();
            ((*nivel).to_owned(), claves)
        })
        .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_vista_filtrada_por_permisos_y_lista_cerrada(pool: PgPool) {
    let api = preparar(&pool).await;
    // Sin operador y sin horarios: ni el nombre ni ningún horario sale.
    sembrar(&pool, false, false).await;
    let (cuerpo, vistas) = vista(&api).await;
    assert_eq!(cuerpo["operador"], Value::Null);
    assert!(cuerpo["tramos"][0]["origen"].is_string());
    assert_eq!(vistas, niveles(&[("", RAIZ), ("tramos[]", TRAMO)]));

    // Con ambos permisos: operador y horarios presentes, y nada de más.
    sembrar(&pool, true, true).await;
    let (cuerpo, vistas) = vista(&api).await;
    assert!(cuerpo["operador"].is_string(), "{cuerpo}");
    assert_eq!(
        vistas,
        niveles(&[
            ("", RAIZ),
            ("tramos[]", TRAMO_CON_HORARIOS),
            ("tramos[].horarios", HORARIOS),
        ])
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
    let (_, vistas) = vista(&api).await;
    assert_eq!(vistas, niveles(&[("", RAIZ), ("tramos[]", TRAMO)]));
}

/// Detalle C de la revisión de la 19: el permiso del mapa se respeta en la
/// función SQL y en la API, cada uno por su lado.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_el_permiso_del_mapa_sale_como_se_guardo(pool: PgPool) {
    let api = preparar(&pool).await;
    let viaje = sembrar(&pool, false, false).await;
    for mapa in [false, true] {
        let permisos = Permisos {
            mapa,
            ..Permisos::default()
        };
        sembrar_en(&pool, viaje, permisos).await;
        let en_sql: bool = sqlx::query_scalar(
            "SELECT mostrar_mapa FROM tracker_enlace_publico(encode(sha256($1::bytea), 'hex'))",
        )
        .bind(TOKEN)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(en_sql, mapa, "la función SQL");
        let (cuerpo, _) = vista(&api).await;
        assert_eq!(cuerpo["mostrar_mapa"], mapa, "la API");
    }
}

const CON_MAPA: Permisos = Permisos {
    operador: false,
    horarios: false,
    mapa: true,
};

/// Viaje 5 del escenario (LB-201, en curso desde las 08:05): su ruta, de un
/// grado de latitud, con coordenadas y dos posiciones del viaje y una de antes.
/// El reloj de la API está en las 12:00.
async fn viaje_en_el_mapa(pool: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO ubicaciones (texto_normalizado, etiqueta, punto) VALUES \
           ('patio leon', 'Interna: León', ST_MakePoint(-101, 21)::geography), \
           ('planta silao', 'Interna: Silao', ST_MakePoint(-101, 20.75)::geography), \
           ('patio queretaro', 'Interna: Qro', ST_MakePoint(-101, 20)::geography); \
         INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) VALUES \
           (3, 2, '2026-12-11 08:00-06', ST_MakePoint(-101, 25)::geography, 40, 180), \
           (3, 2, '2026-12-11 10:00-06', ST_MakePoint(-101, 20.75)::geography, 60, 180), \
           (3, 2, '2026-12-11 11:55-06', ST_MakePoint(-101, 20.5)::geography, 50, 180)",
    )
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_el_mapa_del_enlace_trae_lo_minimo(pool: PgPool) {
    let api = preparar(&pool).await;
    viaje_en_el_mapa(&pool).await;
    sembrar_en(&pool, 5, CON_MAPA).await;
    let (cuerpo, vistas) = vista(&api).await;
    assert_eq!(
        cuerpo["mapa"],
        json!({
            "geocodificado": true,
            "aviso_ruta": null,
            "gps": {"lat": 20.5, "lng": -101.0, "ts": "2026-12-11T11:55:00-06:00"},
            "eta": "2026-12-11T13:23:02-06:00",
            "km_restantes": 69.2,
            "avance_pct": 50,
            // El texto del viaje, no la etiqueta interna del lugar.
            "paradas": [
                {"tipo": "origen", "etiqueta": "Patio León", "lat": 21.0, "lng": -101.0},
                {"tipo": "parada", "etiqueta": "Planta Silao", "lat": 20.75, "lng": -101.0},
                {"tipo": "destino", "etiqueta": "Patio Querétaro", "lat": 20.0, "lng": -101.0}
            ]
        })
    );
    assert_eq!(cuerpo["operador"], Value::Null, "sin su permiso");
    assert_eq!(
        vistas,
        niveles(&[
            ("", RAIZ),
            ("tramos[]", TRAMO),
            ("mapa", MAPA),
            ("mapa.gps", GPS),
            ("mapa.paradas[]", PARADA),
        ])
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_sin_permiso_o_fuera_de_curso_no_hay_mapa(pool: PgPool) {
    let api = preparar(&pool).await;
    viaje_en_el_mapa(&pool).await;
    let sin_mapa = Permisos {
        operador: true,
        horarios: true,
        mapa: false,
    };
    sembrar_en(&pool, 5, sin_mapa).await;
    let (cuerpo, _) = vista(&api).await;
    assert_eq!(cuerpo["mapa"], Value::Null);
    assert!(cuerpo["operador"].is_string(), "lo demás sigue igual");

    sembrar_en(&pool, 5, CON_MAPA).await;
    assert!(vista(&api).await.0["mapa"].is_object());
    for estado in ["planificado", "completado", "cancelado"] {
        sqlx::query("UPDATE viajes SET estado = $1::text::viajes_estado WHERE id = 5")
            .bind(estado)
            .execute(&pool)
            .await
            .unwrap();
        let (cuerpo, _) = vista(&api).await;
        assert_eq!(cuerpo["estado"], estado);
        assert_eq!(cuerpo["mapa"], Value::Null, "{estado}");
        assert_eq!(cuerpo["mostrar_mapa"], true, "{estado}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_el_enlace_no_ensena_posiciones_de_otro_viaje_ni_de_otro_cliente(pool: PgPool) {
    let api = preparar(&pool).await;
    viaje_en_el_mapa(&pool).await;
    sembrar_en(&pool, 5, CON_MAPA).await;

    // Solo queda la de antes del viaje.
    sqlx::query("DELETE FROM posiciones_gps WHERE ts > '2026-12-11 08:05-06'")
        .execute(&pool)
        .await
        .unwrap();
    let (cuerpo, vistas) = vista(&api).await;
    for campo in ["gps", "eta", "km_restantes", "avance_pct"] {
        assert_eq!(cuerpo["mapa"][campo], Value::Null, "{campo}");
    }
    assert_eq!(cuerpo["mapa"]["geocodificado"], true);
    assert!(!vistas.contains_key("mapa.gps"));

    // Durante el viaje, pero de cuando la unidad era de otro cliente.
    sqlx::query(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         VALUES (3, 1, '2026-12-11 11:55-06', ST_MakePoint(-101, 20.5)::geography, 50, 180)",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(vista(&api).await.0["mapa"]["gps"], Value::Null);

    // Sin coordenadas de la ruta sale el aviso.
    sqlx::query("DELETE FROM ubicaciones WHERE texto_normalizado = 'patio leon'")
        .execute(&pool)
        .await
        .unwrap();
    let (cuerpo, _) = vista(&api).await;
    assert_eq!(cuerpo["mapa"]["geocodificado"], false);
    assert_eq!(
        cuerpo["mapa"]["aviso_ruta"],
        "Falta georreferenciar esta ruta personalizada."
    );
}

/// Antes del primer horario real la unidad puede ir en un traslado que no le
/// toca a quien abre el enlace: monitoreo ve la posición y el enlace no.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_antes_del_primer_real_el_enlace_no_ensena_la_posicion(pool: PgPool) {
    let api = preparar(&pool).await;
    viaje_en_el_mapa(&pool).await;
    sembrar_en(&pool, 5, CON_MAPA).await;
    assert_eq!(vista(&api).await.0["mapa"]["gps"]["lat"], 20.5);

    sqlx::query(
        "UPDATE viaje_tramos SET salida_patio_real = NULL, cita_carga_real = NULL, \
                salida_carga_real = NULL, descarga_real = NULL, vacio_real = NULL, \
                regreso_origen_real = NULL WHERE viaje_id = 5",
    )
    .execute(&pool)
    .await
    .unwrap();
    let de_monitoreo = api.ok("/api/v2/viajes/5/mapa", MONITORISTA).await;
    assert_eq!(de_monitoreo["estado_viaje"], "en_curso");
    assert_eq!(de_monitoreo["gps"]["lat"], 20.5);
    assert!(de_monitoreo["eta"].is_string());

    let (cuerpo, _) = vista(&api).await;
    assert_eq!(cuerpo["estado"], "en_curso");
    for campo in ["gps", "eta", "km_restantes", "avance_pct"] {
        assert_eq!(cuerpo["mapa"][campo], Value::Null, "{campo}");
    }
    assert_eq!(cuerpo["mapa"]["paradas"].as_array().unwrap().len(), 3);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_los_cuatro_casos_dan_el_mismo_404(pool: PgPool) {
    let api = preparar(&pool).await;
    sembrar(&pool, true, true).await;
    let esperado = r#"{"error":{"code":"no_encontrado","message":"Este enlace venció o no está disponible."}}"#;
    // 1) Formato malo (incluido no UTF-8, H1/R8), 2) bien formado pero inexistente.
    for token in ["abc", "%FF", "BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB"] {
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
        assert_eq!(
            respuesta.cabeceras.get("referrer-policy").unwrap(),
            "no-referrer"
        );
    }
    let despues: i64 = sqlx::query_scalar("SELECT count(*) FROM bitacora_eventos")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(antes, despues, "las lecturas anónimas no dejan evento");
}

/// Servidor completo como en `main`: router de la API + capa global de
/// cabeceras + servidor de la web con un build mínimo temporal.
async fn servidor_completo(pool: PgPool) -> (axum::Router, std::path::PathBuf) {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use tracker_api::routes::web::Web;

    use crate::comun::clerk::{JwksLocal, RelojDePrueba, estado};
    use tracker_api::routes::{cabeceras, router, web};

    static N: AtomicUsize = AtomicUsize::new(1);
    let raiz = std::env::temp_dir().join(format!(
        "tracker-enlace-web-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&raiz).unwrap();
    std::fs::write(
        raiz.join("index.html"),
        r#"<!doctype html><html><head><meta property="csp-nonce" nonce="__TRACKER_CSP_NONCE__"></head><body><script type="module" nonce="__TRACKER_CSP_NONCE__"></script></body></html>"#,
    )
    .unwrap();
    let web = Web::desde(
        Some(raiz.clone().into_os_string()),
        "https://cuentas.example",
    )
    .unwrap();
    let jwks = JwksLocal::con_la_principal().await;
    let app = router(estado(pool, jwks.verificador(RelojDePrueba::nuevo())));
    (cabeceras::aplicar(web::montar(app, web)), raiz)
}

async fn pedir_completo(
    app: &axum::Router,
    uri: &str,
    conexion: IpAddr,
) -> (u16, axum::http::HeaderMap, String) {
    let mut peticion = Request::builder().method(Method::GET).uri(uri.to_owned());
    peticion = peticion.header("accept-encoding", "identity");
    let mut peticion = peticion.body(Body::empty()).unwrap();
    peticion
        .extensions_mut()
        .insert(ConnectInfo(SocketAddr::new(conexion, 443)));
    let respuesta = app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status().as_u16();
    let cabeceras = respuesta.headers().clone();
    let cuerpo = to_bytes(respuesta.into_body(), 4 * 1024 * 1024)
        .await
        .unwrap();
    (
        estado,
        cabeceras,
        String::from_utf8(cuerpo.to_vec()).unwrap(),
    )
}

fn afirmar_cabeceras_publicas(cabeceras: &axum::http::HeaderMap) {
    assert_eq!(cabeceras.get("referrer-policy").unwrap(), "no-referrer");
    assert_eq!(cabeceras.get("x-robots-tag").unwrap(), "noindex, nofollow");
    assert_eq!(cabeceras.get("cache-control").unwrap(), "no-store");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_servidor_completo_fija_referrer_y_robots_en_api_y_html(pool: PgPool) {
    preparar(&pool).await;
    sembrar(&pool, true, true).await;
    let (app, raiz) = servidor_completo(pool.clone()).await;
    let cliente: IpAddr = "203.0.113.30".parse().unwrap();

    // API pública: 200 y 404 con el valor exacto, sobre el servidor completo.
    let (estado, cabeceras, _) = pedir_completo(&app, &format!("/api/v2/s/{TOKEN}"), cliente).await;
    assert_eq!(estado, 200);
    afirmar_cabeceras_publicas(&cabeceras);
    let (estado, cabeceras, _) = pedir_completo(&app, "/api/v2/s/abc", cliente).await;
    assert_eq!(estado, 404);
    afirmar_cabeceras_publicas(&cabeceras);

    // HTML de /s/*: la primera respuesta ya trae ambas cabeceras.
    let (estado, cabeceras, texto) = pedir_completo(&app, &format!("/s/{TOKEN}"), cliente).await;
    assert_eq!(estado, 200, "{texto}");
    assert_eq!(cabeceras.get("referrer-policy").unwrap(), "no-referrer");
    assert_eq!(cabeceras.get("x-robots-tag").unwrap(), "noindex, nofollow");

    // Las demás rutas conservan la cabecera global de siempre.
    let (estado, cabeceras, _) = pedir_completo(&app, "/api/v2/salud", cliente).await;
    assert_eq!(estado, 200);
    assert_eq!(
        cabeceras.get("referrer-policy").unwrap(),
        "strict-origin-when-cross-origin"
    );

    // 429 en el servidor completo: misma IP tras 120 peticiones.
    for _ in 0..118 {
        pedir_completo(&app, "/api/v2/s/abc", cliente).await;
    }
    let (estado, cabeceras, texto) = pedir_completo(&app, "/api/v2/s/abc", cliente).await;
    assert_eq!(estado, 429, "{texto}");
    afirmar_cabeceras_publicas(&cabeceras);
    assert!(cabeceras.get("retry-after").is_some(), "{cabeceras:?}");
    let _ = std::fs::remove_dir_all(&raiz);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_servidor_completo_con_la_base_caida_responde_503_con_las_cabeceras(pool: PgPool) {
    use crate::comun::clerk::{JwksLocal, RelojDePrueba, estado, pool_sin_base};
    use tracker_api::routes::{cabeceras, router, web};

    let _ = pool;
    let pool_cerrado = pool_sin_base();
    pool_cerrado.close().await;
    let jwks = JwksLocal::con_la_principal().await;
    let app = router(estado(
        pool_cerrado,
        jwks.verificador(RelojDePrueba::nuevo()),
    ));
    let app = cabeceras::aplicar(web::montar(app, None));
    let cliente: IpAddr = "203.0.113.31".parse().unwrap();
    let (estado, cabeceras, texto) =
        pedir_completo(&app, &format!("/api/v2/s/{TOKEN}"), cliente).await;
    assert_eq!(estado, 503, "{texto}");
    afirmar_cabeceras_publicas(&cabeceras);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_la_funcion_publica_deja_pg_temp_al_final_del_search_path(pool: PgPool) {
    // H11b: sin `pg_temp` al final, una tabla temporal del llamante podría
    // taparle el paso a la función de servicio y leer otro `viajes`.
    let configuracion: Option<String> = sqlx::query_scalar(
        "SELECT proconfig::text FROM pg_proc WHERE proname = 'tracker_enlace_publico'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let configuracion = configuracion.unwrap_or_default();
    // `proconfig` se imprime como arreglo: la primera entrada va entre
    // comillas porque ella misma lleva comas.
    let inicio = configuracion
        .find("search_path=")
        .unwrap_or_else(|| panic!("sin search_path en {configuracion}"))
        + "search_path=".len();
    let resto = &configuracion[inicio..];
    let fin = resto.find("\",").unwrap_or(resto.len());
    let valor = resto[..fin].trim_matches('"');
    let partes: Vec<&str> = valor.split(',').map(str::trim).collect();
    assert_eq!(partes.last(), Some(&"pg_temp"), "{configuracion}");
    assert_eq!(
        partes,
        ["pg_catalog", "public", "pg_temp"],
        "{configuracion}"
    );
}
