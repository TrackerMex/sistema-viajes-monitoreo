//! `GET /api/v2/seguimiento-vivo` y `GET /api/v2/viajes/{id}/mapa`
//! (specs/mapa-en-vivo, R4 y R5): datos, aislamiento por cliente y coste de
//! la lectura. El reloj de la API es el de la fecha ancla: 2026-12-11 12:00.

#![allow(clippy::unwrap_used)]

mod comun;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::http::{Method, StatusCode, header};
use comun::lectura::{
    ADMIN, Api, BAJIO, LECTOR_BAJIO, LECTOR_DOS_CLIENTES, LECTOR_NORTE, MONITORISTA, NORTE,
    SIN_CLIENTES, escenario,
};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool};
use tracker_api::casos::mapa::{seguimiento_vivo, viaje_mapa};
use tracker_api::db::mapa;
use tracker_api::db::sesion::{TransaccionDeUsuario, transaccion_de_lectura};
use tracker_api::domain::gps::{ReporteGps, ReporteGpsCrudo};
use tracker_api::domain::roles::{Rol, Usuario};
use tracker_api::domain::viajes::FiltroDeCliente;
use tracker_api::error::AppError;
use tracker_api::gps::ingesta;

const EN_VIVO: &str = "/api/v2/seguimiento-vivo";
const AVISO: &str = "Falta georreferenciar esta ruta personalizada.";

/// Unidades del escenario: TN-101 (cliente 1) y LB-201 y LB-202 (cliente 2).
const TN_101: i64 = 1;
const LB_201: i64 = 3;

/// LB-201, en curso: Patio León → Planta Silao → Patio Querétaro, con su
/// primer real a las 08:05.
const EN_CURSO: i64 = 5;
/// LB-202, planificado: Patio León → Planta Silao → Almacén Aguascalientes.
const PLANIFICADO: i64 = 6;
const EN_LA_PAPELERA: i64 = 7;
/// TN-102 (cliente 1), ayer de 05:10 a 11:50.
const COMPLETADO: i64 = 10;

/// Todo está en el meridiano -101: medio grado de latitud son 55.35 km en
/// línea recta y 69.2 por carretera.
const LNG: f64 = -101.0;

fn mapa_de(viaje: i64) -> String {
    format!("/api/v2/viajes/{viaje}/mapa")
}

async fn posicion(pool: &PgPool, unidad: i64, cliente: i64, ts: &str, lat: f64, velocidad: f64) {
    sqlx::query(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         VALUES ($1, $2, $3::text::timestamptz, ST_MakePoint($4, $5)::geography, $6, 180)",
    )
    .bind(unidad)
    .bind(cliente)
    .bind(ts)
    .bind(LNG)
    .bind(lat)
    .bind(velocidad)
    .execute(pool)
    .await
    .unwrap();
}

async fn lugar(pool: &PgPool, texto: &str, lat: f64) {
    sqlx::query(
        "INSERT INTO ubicaciones (texto_normalizado, etiqueta, punto) \
         VALUES (tracker_normalizar_lugar($1), 'Interna: ' || $1, ST_MakePoint($2, $3)::geography)",
    )
    .bind(texto)
    .bind(LNG)
    .bind(lat)
    .execute(pool)
    .await
    .unwrap();
}

/// La ruta del viaje en curso: 1 grado de latitud de origen a destino.
async fn lugares_de_la_ruta(pool: &PgPool) {
    lugar(pool, "PATIO  LEON", 21.0).await;
    lugar(pool, "Planta Silao", 20.75).await;
    lugar(pool, "Patio Querétaro", 20.0).await;
}

async fn ejecutar(pool: &PgPool, sql: &'static str) {
    sqlx::raw_sql(sql).execute(pool).await.unwrap();
}

fn usuario(id: i64, rol: Rol, clientes: &[i64]) -> Usuario {
    Usuario {
        id,
        rol,
        clientes: clientes.to_vec(),
    }
}

/// Segundos Unix de la fecha ancla a las 12:00.
const ANCLA: f64 = 1_797_012_000.0;

fn en(segundos: f64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs_f64(segundos)
}

fn unidad<'a>(cuerpo: &'a Value, economico: &str) -> &'a Value {
    cuerpo["unidades"]
        .as_array()
        .unwrap()
        .iter()
        .find(|unidad| unidad["economico"] == economico)
        .unwrap_or_else(|| panic!("falta {economico} en {cuerpo}"))
}

fn economicos(cuerpo: &Value) -> Vec<&str> {
    cuerpo["unidades"]
        .as_array()
        .unwrap()
        .iter()
        .map(|unidad| unidad["economico"].as_str().unwrap())
        .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_seguimiento_vivo_da_las_unidades_activas_con_su_ultima_posicion(pool: PgPool) {
    escenario(&pool).await;
    lugares_de_la_ruta(&pool).await;
    posicion(&pool, LB_201, BAJIO, "2026-12-11 11:55-06", 20.5, 50.0).await;
    posicion(&pool, LB_201, BAJIO, "2026-12-11 11:20-06", 20.9, 0.0).await;
    // Un reporte del futuro no es la última posición.
    posicion(&pool, LB_201, BAJIO, "2026-12-11 12:06-06", 10.0, 0.0).await;

    let api = Api::nueva(pool.clone()).await;
    let respuesta = api.get(EN_VIVO, MONITORISTA).await;
    assert_eq!(respuesta.estado, StatusCode::OK, "{}", respuesta.texto);
    assert_eq!(respuesta.cabecera(header::CACHE_CONTROL), "no-store");
    let cuerpo = respuesta.json();
    assert_eq!(cuerpo["actualizado_at"], "2026-12-11T12:00:00-06:00");
    assert_eq!(
        economicos(&cuerpo),
        ["LB-201", "LB-202", "TN-101", "TN-102"],
        "las activas, por económico; LB-209 está inactiva"
    );
    let operador: Option<String> = sqlx::query_scalar("SELECT operador FROM unidades WHERE id = 3")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        unidad(&cuerpo, "LB-201"),
        &json!({
            "unidad_id": LB_201,
            "economico": "LB-201",
            "viaje_id": EN_CURSO,
            "folio": "LB-0202",
            "cliente_id": BAJIO,
            "cliente": "Logística Bajío",
            "operador": operador.unwrap(),
            "estado_viaje": "en_curso",
            "con_retraso": true,
            "gps": {
                "lat": 20.5, "lng": -101.0, "velocidad": 50.0, "rumbo": 180.0,
                "detenido": false, "ts": "2026-12-11T11:55:00-06:00"
            },
            "eta": "2026-12-11T13:23:02-06:00",
            "km_restantes": 69.2,
            "avance_pct": 50
        })
    );

    // Sin viaje en curso y sin reportes: la unidad sale, con todo en `null`.
    let sin_viaje = unidad(&cuerpo, "LB-202");
    for campo in [
        "viaje_id",
        "folio",
        "estado_viaje",
        "gps",
        "eta",
        "km_restantes",
        "avance_pct",
    ] {
        assert_eq!(sin_viaje[campo], Value::Null, "{campo}");
    }
    assert_eq!(sin_viaje["con_retraso"], false);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_detenida_vieja_y_sin_georreferenciar(pool: PgPool) {
    escenario(&pool).await;
    lugares_de_la_ruta(&pool).await;
    let api = Api::nueva(pool.clone()).await;

    // Detenida: 2 km/h con un reporte de 30 minutos justos. La ETA usa 60 km/h.
    posicion(&pool, LB_201, BAJIO, "2026-12-11 11:30-06", 20.5, 2.0).await;
    let lb = unidad(&api.ok(EN_VIVO, MONITORISTA).await, "LB-201").clone();
    assert_eq!(lb["gps"]["detenido"], true);
    assert_eq!(lb["eta"], "2026-12-11T13:09:12-06:00");

    // Más de 30 minutos: sale con su hora, sin ETA y sin afirmar que está detenida.
    ejecutar(
        &pool,
        "UPDATE posiciones_gps SET ts = '2026-12-11 11:29:59-06'",
    )
    .await;
    let lb = unidad(&api.ok(EN_VIVO, MONITORISTA).await, "LB-201").clone();
    assert_eq!(lb["gps"]["ts"], "2026-12-11T11:29:59-06:00");
    assert_eq!(lb["gps"]["detenido"], false);
    assert_eq!(lb["eta"], Value::Null);
    assert_eq!(lb["km_restantes"], 69.2, "es de este viaje");

    // De antes del viaje (empezó a las 08:05): no mide lo que le falta.
    ejecutar(
        &pool,
        "UPDATE posiciones_gps SET ts = '2026-12-11 08:04:59-06'",
    )
    .await;
    let lb = unidad(&api.ok(EN_VIVO, MONITORISTA).await, "LB-201").clone();
    assert_eq!(lb["gps"]["ts"], "2026-12-11T08:04:59-06:00");
    assert_eq!(lb["km_restantes"], Value::Null);
    assert_eq!(lb["avance_pct"], Value::Null);

    // Sin las coordenadas del destino, nada se inventa.
    ejecutar(
        &pool,
        "UPDATE posiciones_gps SET ts = '2026-12-11 11:55-06'; \
         DELETE FROM ubicaciones WHERE texto_normalizado = 'patio queretaro'",
    )
    .await;
    let lb = unidad(&api.ok(EN_VIVO, MONITORISTA).await, "LB-201").clone();
    assert_eq!(lb["gps"]["velocidad"], 2.0);
    for campo in ["eta", "km_restantes", "avance_pct"] {
        assert_eq!(lb[campo], Value::Null, "{campo}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_cada_cliente_ve_solo_sus_unidades_y_sus_posiciones(pool: PgPool) {
    escenario(&pool).await;
    posicion(&pool, LB_201, BAJIO, "2026-12-11 11:55-06", 20.5, 50.0).await;
    posicion(&pool, TN_101, NORTE, "2026-12-11 11:55-06", 19.5, 50.0).await;
    let api = Api::nueva(pool.clone()).await;

    let bajio = api.ok(EN_VIVO, LECTOR_BAJIO).await;
    assert_eq!(economicos(&bajio), ["LB-201", "LB-202"]);
    assert_eq!(unidad(&bajio, "LB-201")["gps"]["lat"], 20.5);
    let norte = api.ok(EN_VIVO, LECTOR_NORTE).await;
    assert_eq!(economicos(&norte), ["TN-101", "TN-102"]);
    assert_eq!(unidad(&norte, "TN-101")["gps"]["lat"], 19.5);
    assert!(!norte.to_string().contains("LB-0202"), "{norte}");
    let dos = api.ok(EN_VIVO, LECTOR_DOS_CLIENTES).await;
    assert_eq!(economicos(&dos), ["LB-201", "LB-202", "TN-101", "TN-102"]);

    // La unidad cambia de cliente: el nuevo no recibe dónde estuvo con el anterior.
    ejecutar(
        &pool,
        "UPDATE viajes SET cliente_id = 1 WHERE unidad_id = 3; \
         UPDATE unidades SET cliente_id = 1 WHERE id = 3",
    )
    .await;
    for quien in [LECTOR_NORTE, MONITORISTA] {
        let cuerpo = api.ok(EN_VIVO, quien).await;
        assert_eq!(unidad(&cuerpo, "LB-201")["gps"], Value::Null, "{quien}");
        let mapa = api.ok(&mapa_de(EN_CURSO), quien).await;
        assert_eq!(mapa["gps"], Value::Null, "{quien}");
        assert_eq!(mapa["traza_real"], json!([]), "{quien}");
    }
    assert_eq!(
        economicos(&api.ok(EN_VIVO, LECTOR_BAJIO).await),
        ["LB-202"],
        "el anterior deja de verla"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_el_operador_de_la_unidad_y_las_de_un_cliente_inactivo(pool: PgPool) {
    escenario(&pool).await;
    // Sin nombre escrito en la unidad sale el de su operador asignado.
    ejecutar(
        &pool,
        "INSERT INTO operadores (id, cliente_id, nombre) OVERRIDING SYSTEM VALUE \
           VALUES (900, 2, 'Rosa Asignada'); \
         UPDATE unidades SET operador = ' ', operador_id = 900 WHERE id = 3",
    )
    .await;
    let api = Api::nueva(pool.clone()).await;
    let cuerpo = api.ok(EN_VIVO, LECTOR_BAJIO).await;
    assert_eq!(unidad(&cuerpo, "LB-201")["operador"], "Rosa Asignada");

    ejecutar(&pool, "UPDATE clientes SET activo = false WHERE id = 1").await;
    let cuerpo = api.ok(EN_VIVO, MONITORISTA).await;
    assert_eq!(economicos(&cuerpo), ["LB-201", "LB-202"]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_con_dos_viajes_en_curso_sale_el_que_empezo_despues(pool: PgPool) {
    escenario(&pool).await;
    // El viaje 7, de ayer y de la misma unidad, sale de la papelera y sigue en curso.
    ejecutar(
        &pool,
        "UPDATE viajes SET eliminado_at = NULL, eliminado_por_usuario_id = NULL, \
                eliminado_motivo = NULL, estado = 'en_curso' WHERE id = 7",
    )
    .await;
    let api = Api::nueva(pool.clone()).await;
    let cuerpo = api.ok(EN_VIVO, LECTOR_BAJIO).await;
    assert_eq!(unidad(&cuerpo, "LB-201")["viaje_id"], EN_CURSO);
    assert_eq!(economicos(&cuerpo), ["LB-201", "LB-202"], "sin repetirla");

    // Los que están en la papelera no cuentan.
    ejecutar(&pool, "UPDATE viajes SET eliminado_at = now() WHERE id = 5").await;
    let cuerpo = api.ok(EN_VIVO, LECTOR_BAJIO).await;
    assert_eq!(unidad(&cuerpo, "LB-201")["viaje_id"], EN_LA_PAPELERA);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_el_mapa_del_viaje_trae_posicion_paradas_y_recorrido(pool: PgPool) {
    escenario(&pool).await;
    lugares_de_la_ruta(&pool).await;
    // Antes del primer real (08:05) la unidad andaba en otra cosa.
    posicion(&pool, LB_201, BAJIO, "2026-12-11 08:00-06", 25.0, 40.0).await;
    posicion(&pool, LB_201, BAJIO, "2026-12-11 08:05-06", 21.0, 10.0).await;
    posicion(&pool, LB_201, BAJIO, "2026-12-11 11:55-06", 20.5, 50.0).await;
    posicion(&pool, LB_201, BAJIO, "2026-12-11 10:00-06", 20.75, 60.0).await;

    let api = Api::nueva(pool).await;
    let respuesta = api.get(&mapa_de(EN_CURSO), LECTOR_BAJIO).await;
    assert_eq!(respuesta.estado, StatusCode::OK, "{}", respuesta.texto);
    assert_eq!(respuesta.cabecera(header::CACHE_CONTROL), "no-store");
    assert_eq!(
        respuesta.json(),
        json!({
            "viaje_id": EN_CURSO,
            "folio": "LB-0202",
            "economico": "LB-201",
            "estado_viaje": "en_curso",
            "con_retraso": true,
            "geocodificado": true,
            "aviso_ruta": null,
            "gps": {
                "lat": 20.5, "lng": -101.0, "velocidad": 50.0, "rumbo": 180.0,
                "detenido": false, "ts": "2026-12-11T11:55:00-06:00"
            },
            "eta": "2026-12-11T13:23:02-06:00",
            "km_restantes": 69.2,
            "avance_pct": 50,
            // El texto del viaje, no la etiqueta interna del lugar.
            "paradas": [
                {"tipo": "origen", "etiqueta": "Patio León", "lat": 21.0, "lng": -101.0},
                {"tipo": "parada", "etiqueta": "Planta Silao", "lat": 20.75, "lng": -101.0},
                {"tipo": "destino", "etiqueta": "Patio Querétaro", "lat": 20.0, "lng": -101.0}
            ],
            "traza_real": [[-101.0, 21.0], [-101.0, 20.75], [-101.0, 20.5]],
            "tramo_programado": [[-101.0, 20.5], [-101.0, 20.0]]
        })
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_sin_georreferenciar_sale_el_aviso_y_la_posicion(pool: PgPool) {
    escenario(&pool).await;
    lugar(&pool, "Patio León", 21.0).await;
    posicion(&pool, LB_201, BAJIO, "2026-12-11 11:55-06", 20.5, 50.0).await;
    let api = Api::nueva(pool).await;
    let mapa = api.ok(&mapa_de(EN_CURSO), LECTOR_BAJIO).await;
    assert_eq!(mapa["geocodificado"], false);
    assert_eq!(mapa["aviso_ruta"], AVISO);
    assert_eq!(mapa["gps"]["lat"], 20.5);
    assert_eq!(mapa["paradas"].as_array().unwrap().len(), 1);
    assert_eq!(mapa["tramo_programado"], json!([]));
    for campo in ["eta", "km_restantes", "avance_pct"] {
        assert_eq!(mapa[campo], Value::Null, "{campo}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_fuera_de_curso_no_hay_posicion_ni_eta(pool: PgPool) {
    escenario(&pool).await;
    lugares_de_la_ruta(&pool).await;
    lugar(&pool, "Almacén Aguascalientes", 22.0).await;
    lugar(&pool, "Bodega Celaya", 20.25).await;
    // Las dos unidades reportan ahora; la de ayer, también durante su viaje.
    posicion(&pool, 4, BAJIO, "2026-12-11 11:55-06", 20.5, 50.0).await;
    posicion(&pool, 2, NORTE, "2026-12-11 11:55-06", 20.5, 50.0).await;
    posicion(&pool, 2, NORTE, "2026-12-10 06:00-06", 20.1, 50.0).await;
    posicion(&pool, 2, NORTE, "2026-12-10 11:50-06", 20.2, 50.0).await;
    posicion(&pool, 2, NORTE, "2026-12-10 11:51-06", 20.3, 50.0).await;
    let api = Api::nueva(pool).await;

    let planificado = api.ok(&mapa_de(PLANIFICADO), MONITORISTA).await;
    assert_eq!(planificado["estado_viaje"], "planificado");
    assert_eq!(planificado["traza_real"], json!([]));
    assert_eq!(
        planificado["tramo_programado"],
        json!([[-101.0, 21.0], [-101.0, 22.0]]),
        "del origen al destino"
    );
    let completado = api.ok(&mapa_de(COMPLETADO), MONITORISTA).await;
    assert_eq!(completado["estado_viaje"], "completado");
    assert_eq!(
        completado["traza_real"],
        json!([[-101.0, 20.1], [-101.0, 20.2]]),
        "del primer real al último"
    );
    assert_eq!(completado["geocodificado"], true);
    assert_eq!(
        completado["tramo_programado"],
        json!([]),
        "ya no falta nada"
    );
    for mapa in [planificado, completado] {
        for campo in ["gps", "eta", "km_restantes", "avance_pct"] {
            assert_eq!(mapa[campo], Value::Null, "{campo} en {mapa}");
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_la_traza_cabe_en_500_puntos_de_principio_a_fin(pool: PgPool) {
    escenario(&pool).await;
    // Un punto cada 10 segundos de 08:05 a 11:55, y dos horas de antes.
    ejecutar(
        &pool,
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         SELECT 3, 2, ts, ST_MakePoint(-101, 21 - extract(epoch FROM ts \
                - '2026-12-11 08:05-06'::timestamptz)::float8 / 20000)::geography, 50, 180 \
           FROM generate_series('2026-12-11 06:05-06'::timestamptz, \
                                '2026-12-11 11:55-06'::timestamptz, '10 seconds') ts",
    )
    .await;
    let api = Api::nueva(pool.clone()).await;
    let latitudes = |mapa: Value| -> Vec<f64> {
        mapa["traza_real"]
            .as_array()
            .unwrap()
            .iter()
            .map(|punto| punto[1].as_f64().unwrap())
            .collect()
    };
    let traza = latitudes(api.ok(&mapa_de(EN_CURSO), LECTOR_BAJIO).await);
    assert!(
        (400..=500).contains(&traza.len()),
        "{} puntos de 1381",
        traza.len()
    );
    assert_eq!(traza[0], 21.0, "el primero del viaje");
    assert!((traza[traza.len() - 1] - 20.31).abs() < 1e-9, "el último");
    let mayor_salto = traza
        .windows(2)
        .map(|par| par[0] - par[1])
        .inspect(|salto| assert!(*salto > 0.0, "en orden y sin repetir"))
        .fold(0.0, f64::max);
    assert!(
        mayor_salto < 0.0026,
        "repartidos en el viaje: {mayor_salto}"
    );

    // Con 500 justos salen todos.
    ejecutar(
        &pool,
        "DELETE FROM posiciones_gps \
          WHERE ts >= '2026-12-11 08:05-06'::timestamptz + interval '5000 seconds'",
    )
    .await;
    let traza = latitudes(api.ok(&mapa_de(EN_CURSO), LECTOR_BAJIO).await);
    assert_eq!(traza.len(), 500);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_el_mapa_de_un_viaje_que_no_se_ve_es_404(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    for (viaje, quien) in [
        (EN_CURSO, LECTOR_NORTE),
        (COMPLETADO, LECTOR_BAJIO),
        (EN_LA_PAPELERA, MONITORISTA),
        (99_999, ADMIN),
    ] {
        let respuesta = api.get(&mapa_de(viaje), quien).await;
        assert_eq!(respuesta.estado, StatusCode::NOT_FOUND, "{viaje}");
        assert_eq!(respuesta.error().0, "no_encontrado", "{viaje}");
        assert_eq!(respuesta.cabecera(header::CACHE_CONTROL), "no-store");
    }
    for ruta in [
        "/api/v2/viajes/abc/mapa",
        "/api/v2/viajes/-5/mapa",
        "/api/v2/viajes/%FF/mapa",
        "/api/v2/viajes/99999999999999999999/mapa",
    ] {
        let respuesta = api.get(ruta, ADMIN).await;
        assert_eq!(respuesta.estado, StatusCode::NOT_FOUND, "{ruta}");
        assert_eq!(respuesta.error().0, "no_encontrado", "{ruta}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_piden_sesion_segundo_factor_y_rol(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    for ruta in [EN_VIVO.to_owned(), mapa_de(EN_CURSO)] {
        let sin_token = api.pedir(Method::GET, &ruta, None).await;
        assert_eq!(sin_token.estado, StatusCode::UNAUTHORIZED, "{ruta}");
        assert_eq!(sin_token.error().0, "sin_sesion", "{ruta}");

        for quien in [ADMIN, MONITORISTA] {
            let token = api.token_de(quien, false);
            let respuesta = api.pedir(Method::GET, &ruta, Some(&token)).await;
            assert_eq!(respuesta.estado, StatusCode::FORBIDDEN, "{ruta}");
            assert_eq!(respuesta.error().0, "doble_factor_requerido", "{ruta}");
        }
        let token = api.token_de(LECTOR_BAJIO, false);
        let respuesta = api.pedir(Method::GET, &ruta, Some(&token)).await;
        assert_eq!(
            respuesta.estado,
            StatusCode::OK,
            "a un cliente no se le pide"
        );

        let respuesta = api.get(&ruta, SIN_CLIENTES).await;
        assert_eq!(respuesta.estado, StatusCode::FORBIDDEN, "{ruta}");
        assert_eq!(respuesta.error().0, "sin_acceso", "{ruta}");

        let con_parametro = api.get(&format!("{ruta}?cliente_id=1"), LECTOR_BAJIO).await;
        assert_eq!(con_parametro.estado, StatusCode::BAD_REQUEST, "{ruta}");
        assert_eq!(con_parametro.error().0, "datos_invalidos", "{ruta}");

        let token = api.token_de(ADMIN, true);
        let respuesta = api.pedir(Method::POST, &ruta, Some(&token)).await;
        assert_eq!(respuesta.estado, StatusCode::METHOD_NOT_ALLOWED, "{ruta}");
        assert_eq!(respuesta.error().0, "metodo_no_permitido", "{ruta}");
    }
}

/// Cada barrera por su lado: sin el filtro de la consulta queda la RLS, y sin
/// la RLS (monitoreo lo ve todo) queda el filtro.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_la_rls_y_el_filtro_de_cliente_bastan_cada_uno(pool: PgPool) {
    escenario(&pool).await;
    posicion(&pool, LB_201, BAJIO, "2026-12-11 11:55-06", 20.5, 50.0).await;
    posicion(&pool, TN_101, NORTE, "2026-12-11 11:55-06", 19.5, 50.0).await;
    let norte = usuario(LECTOR_NORTE, Rol::ClienteLector, &[NORTE]);
    let monitoreo = usuario(MONITORISTA, Rol::Monitorista, &[]);
    for (quien, filtro) in [
        (&norte, FiltroDeCliente::Todos),
        (&monitoreo, FiltroDeCliente::Clientes(vec![NORTE])),
    ] {
        let mut tx = transaccion_de_lectura(&pool, quien).await.unwrap();
        let unidades = mapa::unidades(&mut tx, ANCLA, &filtro).await.unwrap();
        let economicos: Vec<&str> = unidades.iter().map(|u| u.economico.as_str()).collect();
        assert_eq!(economicos, ["TN-101", "TN-102"], "{filtro:?}");
        let ajeno = mapa::viaje(&mut tx, ANCLA, EN_CURSO, &filtro).await;
        assert_eq!(ajeno.unwrap(), None, "{filtro:?}");
        let traza = mapa::traza(&mut tx, ANCLA, EN_CURSO, &filtro).await;
        assert_eq!(traza.unwrap(), vec![], "{filtro:?}");
        tx.rollback().await.unwrap();
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_perder_el_acceso_a_media_peticion_da_403_y_perder_el_cliente_404(pool: PgPool) {
    escenario(&pool).await;
    let lector = usuario(LECTOR_BAJIO, Rol::ClienteLector, &[BAJIO]);
    let monitorista = usuario(MONITORISTA, Rol::Monitorista, &[]);
    assert!(
        viaje_mapa::leer(&pool, &lector, EN_CURSO, en(ANCLA))
            .await
            .is_ok()
    );

    // La sesión ya se comprobó (los usuarios de arriba); la base cambió después.
    ejecutar(
        &pool,
        "UPDATE usuario_clientes SET cliente_id = 1 WHERE usuario_id = 4; \
         UPDATE usuarios SET activo = false WHERE id = 2",
    )
    .await;
    let vista = seguimiento_vivo::leer(&pool, &lector, en(ANCLA)).await;
    assert_eq!(vista.unwrap().unidades, vec![]);
    let mapa = viaje_mapa::leer(&pool, &lector, EN_CURSO, en(ANCLA)).await;
    assert!(matches!(mapa, Err(AppError::NoEncontrado)), "{mapa:?}");

    let vista = seguimiento_vivo::leer(&pool, &monitorista, en(ANCLA)).await;
    assert!(matches!(vista, Err(AppError::SinAcceso)), "{vista:?}");
    let mapa = viaje_mapa::leer(&pool, &monitorista, EN_CURSO, en(ANCLA)).await;
    assert!(matches!(mapa, Err(AppError::SinAcceso)), "{mapa:?}");
}

/// De punta a punta: lo que guarda el receptor es lo que enseñan las dos
/// lecturas, también en el límite de los 30 minutos. El receptor usa la hora
/// de la base, así que aquí «ahora» es la hora real.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_lo_que_recibe_el_receptor_sale_con_su_antiguedad_kilometros_y_eta(pool: PgPool) {
    escenario(&pool).await;
    lugares_de_la_ruta(&pool).await;
    let (recibido, texto): (i64, String) = sqlx::query_as(
        "SELECT s, to_char(to_timestamp(s) AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') \
           FROM (SELECT extract(epoch FROM now())::bigint AS s) ahora",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET salida_patio_real = now() - interval '3 hours', \
                cita_carga_real = NULL, salida_carga_real = NULL WHERE id = 12",
    )
    .await;
    let crudo = ReporteGpsCrudo {
        economico_o_equipo: " lb-201 ".to_owned(),
        lat: 20.5,
        lng: LNG,
        velocidad: 2.0,
        rumbo: 180.0,
        ts: texto,
    };
    let reporte = ReporteGps::validar(crudo, recibido).unwrap();
    ingesta::registrar(&pool, &reporte).await.unwrap();

    let lector = usuario(LECTOR_BAJIO, Rol::ClienteLector, &[BAJIO]);
    let recibido = recibido as f64;
    for (segundos_despues, reciente) in [(0.0, true), (1_800.0, true), (1_800.5, false)] {
        let ahora = en(recibido + segundos_despues);
        let vista = seguimiento_vivo::leer(&pool, &lector, ahora).await.unwrap();
        let en_lista = vista
            .unidades
            .into_iter()
            .find(|unidad| unidad.id == LB_201)
            .unwrap();
        let mapa = viaje_mapa::leer(&pool, &lector, EN_CURSO, ahora)
            .await
            .unwrap();
        for recorrido in [&en_lista.recorrido, &mapa.recorrido] {
            let posicion = recorrido.posicion.as_ref().unwrap();
            assert_eq!(posicion.segundos, recibido);
            assert_eq!((posicion.lat, posicion.lng), (20.5, LNG));
            assert_eq!((posicion.velocidad, posicion.rumbo), (2.0, 180.0));
            assert_eq!(recorrido.km_restantes, Some(69.2));
            assert_eq!(recorrido.avance_pct, Some(50));
            assert_eq!(recorrido.detenido, reciente, "a los {segundos_despues} s");
            let eta = recorrido.eta_segundos;
            let esperada = (recibido + segundos_despues) as i64 + 4_152;
            assert_eq!(
                eta,
                reciente.then_some(esperada),
                "a los {segundos_despues} s"
            );
        }
        assert_eq!(en_lista.eta.is_some(), reciente);
        assert_eq!(mapa.eta, en_lista.eta);
    }
}

/// Filas de `posiciones_gps` que leyó la última consulta preparada en `tx`
/// que la nombra, con su plan real como `tracker_app`.
async fn posiciones_leidas(tx: &mut TransaccionDeUsuario, parametros: &str) -> (f64, String) {
    let rol: String = sqlx::query_scalar("SELECT current_user::text")
        .fetch_one(tx.conexion())
        .await
        .unwrap();
    assert_eq!(rol, "tracker_app", "el plan con RLS, no el del dueño");
    let nombre: String = sqlx::query_scalar(
        "SELECT name FROM pg_prepared_statements \
          WHERE statement LIKE 'WITH reloj%posiciones_gps%' \
          ORDER BY prepare_time DESC LIMIT 1",
    )
    .fetch_one(tx.conexion())
    .await
    .unwrap();
    let sql = format!("EXPLAIN (ANALYZE, FORMAT JSON) EXECUTE {nombre}({parametros})");
    let plan: Value = sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_one(tx.conexion())
        .await
        .unwrap();
    let mut filas = 0.0;
    sumar_posiciones(&plan[0]["Plan"], &mut filas);
    (filas, plan.to_string())
}

fn sumar_posiciones(nodo: &Value, filas: &mut f64) {
    let numero = |campo: &str| nodo[campo].as_f64().unwrap_or(0.0);
    if nodo["Relation Name"] == "posiciones_gps" {
        let descartadas =
            numero("Rows Removed by Filter") + numero("Rows Removed by Index Recheck");
        *filas += (numero("Actual Rows") + descartadas) * numero("Actual Loops");
    }
    for hijo in nodo["Plans"].as_array().into_iter().flatten() {
        sumar_posiciones(hijo, filas);
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_leer_la_ultima_posicion_y_la_traza_no_recorre_el_historial(pool: PgPool) {
    escenario(&pool).await;
    // 30 000 posiciones por unidad: 25 días a una cada 72 segundos. El viaje en
    // curso empezó hace 20 días.
    ejecutar(
        &pool,
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         SELECT u.id, u.cliente_id, '2026-12-11 12:00-06'::timestamptz - n * interval '72 seconds', \
                ST_MakePoint(-101, 20.5)::geography, 50, 180 \
           FROM unidades u CROSS JOIN generate_series(0, 29999) n WHERE u.id BETWEEN 1 AND 4; \
         UPDATE viaje_tramos SET salida_patio_real = '2026-11-21 12:00-06' WHERE id = 12; \
         ANALYZE",
    )
    .await;
    let lector = usuario(LECTOR_DOS_CLIENTES, Rol::ClienteLector, &[NORTE, BAJIO]);
    let clientes = FiltroDeCliente::para(&lector, None);

    let mut tx = transaccion_de_lectura(&pool, &lector).await.unwrap();
    let unidades = mapa::unidades(&mut tx, ANCLA, &clientes).await.unwrap();
    assert_eq!(unidades.len(), 4);
    assert!(unidades.iter().all(|u| u.medidas.gps_ts.is_some()));
    let parametros = format!("{ANCLA}, '{{1,2}}', '{{1,2}}'");
    let (filas, plan) = posiciones_leidas(&mut tx, &parametros).await;
    assert!(
        filas <= 4.0,
        "leyó {filas} posiciones para 4 unidades: {plan}"
    );
    tx.rollback().await.unwrap();

    let mut tx = transaccion_de_lectura(&pool, &lector).await.unwrap();
    let traza = mapa::traza(&mut tx, ANCLA, EN_CURSO, &clientes)
        .await
        .unwrap();
    assert_eq!(traza.len(), 500);
    let parametros = format!("{ANCLA}, '{{1,2}}', {EN_CURSO}");
    let (filas, plan) = posiciones_leidas(&mut tx, &parametros).await;
    assert!(
        filas <= 1_001.0,
        "leyó {filas} de 24 001 posiciones: {plan}"
    );
    tx.rollback().await.unwrap();
}
