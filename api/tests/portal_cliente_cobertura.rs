//! Partes de los requisitos del portal que las demás pruebas no cubren
//! (specs/migracion-portal-cliente, R1, R2, R5, R10, R15, R21, R23, R28, R35
//! y R48).
#![allow(clippy::unwrap_used)]

mod comun;

use std::future::Future;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, header};
use comun::clerk::RespuestaJwks;
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, MONITORISTA, Respuesta};
use comun::portal::{Envio, clave_nueva, esperar, eventos, mandar, version};
use comun::programar::{
    ANA, HOY, JUAN, OTRA_UNIDAD, UNIDAD, con, ejecutar, filas, foto, heredado, jornada, montar,
    tramo, viaje,
};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Connection, PgConnection, PgPool, Postgres, Transaction};
use tower::ServiceExt;

// ── Ayudantes propios (comun/ no se toca) ────────────────────────────────

/// Una petición tal cual, para cabeceras y consultas que `Envio` no manda.
async fn crudo(
    api: &Api,
    metodo: Method,
    uri: &str,
    token: Option<String>,
    cabeceras: &[(&str, &str)],
    cuerpo: &str,
) -> (u16, Value) {
    let mut peticion = Request::builder()
        .method(metodo)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        peticion = peticion.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    for (nombre, valor) in cabeceras {
        peticion = peticion.header(*nombre, *valor);
    }
    let respuesta = api
        .app
        .clone()
        .oneshot(peticion.body(Body::from(cuerpo.to_owned())).unwrap())
        .await
        .unwrap();
    let estado = respuesta.status().as_u16();
    let bytes = to_bytes(respuesta.into_body(), 1024 * 1024).await.unwrap();
    let valor: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (estado, valor)
}

fn error_de(cuerpo: &Value) -> (String, String) {
    (
        cuerpo["error"]["code"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        cuerpo["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
    )
}

async fn conexion_aparte(pool: &PgPool) -> PgConnection {
    PgConnection::connect_with(&pool.connect_options())
        .await
        .unwrap_or_else(|_| panic!("no se pudo abrir otra conexión"))
}

/// Tipos de bloqueo que esperan sesiones de esta base, en espera.
async fn esperando(pool: &PgPool, cuantas: usize) -> Vec<String> {
    let mut conexion = conexion_aparte(pool).await;
    let detenidas = async {
        loop {
            let tipos: Vec<String> = sqlx::query_scalar(
                "SELECT l.locktype FROM pg_locks l JOIN pg_stat_activity a ON a.pid = l.pid \
                 WHERE NOT l.granted AND a.datname = current_database() ORDER BY 1",
            )
            .fetch_all(&mut conexion)
            .await
            .unwrap();
            if tipos.len() == cuantas {
                return tipos;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(30), detenidas)
        .await
        .unwrap_or_else(|_| panic!("no llegaron a esperar {cuantas} sesiones"))
}

/// Dos escrituras a la vez: la primera se detiene al insertar su evento con
/// el bloqueo del recurso ya tomado; la segunda tiene que esperarla.
async fn intercalar<T>(
    pool: &PgPool,
    primera: impl Future<Output = T>,
    segunda: impl Future<Output = T>,
) -> [T; 2] {
    let mut freno = conexion_aparte(pool).await;
    let mut freno = freno.begin().await.unwrap();
    sqlx::query("LOCK TABLE bitacora_eventos IN SHARE MODE")
        .execute(&mut *freno)
        .await
        .unwrap();
    let despues = async {
        assert_eq!(esperando(pool, 1).await, ["relation"]);
        segunda.await
    };
    let control = async {
        let tipos = esperando(pool, 2).await;
        freno.commit().await.unwrap();
        tipos
    };
    let (primera, segunda, tipos) = tokio::join!(primera, despues, control);
    assert_eq!(
        tipos,
        ["advisory", "relation"],
        "la segunda escritura no esperó el bloqueo del recurso"
    );
    [primera, segunda]
}

/// La tx de usuario que abre la API para ese usuario (como en permisos).
async fn como(pool: &PgPool, usuario: i64) -> Transaction<'static, Postgres> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("SELECT set_config('tracker.usuario_id', $1, true)")
        .bind(usuario.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    tx
}

/// Ejecuta `sql` en una savepoint y revierte: filas tocadas o código de error.
async fn intentar(tx: &mut Transaction<'_, Postgres>, sql: &str) -> Result<u64, String> {
    sqlx::query("SAVEPOINT antes")
        .execute(&mut **tx)
        .await
        .unwrap();
    let resultado = sqlx::query(AssertSqlSafe(sql))
        .execute(&mut **tx)
        .await
        .map(|hecho| hecho.rows_affected())
        .map_err(|error| {
            let codigo = error.as_database_error().and_then(|e| e.code());
            codigo.map_or_else(|| error.to_string(), |codigo| codigo.into_owned())
        });
    sqlx::query("ROLLBACK TO SAVEPOINT antes")
        .execute(&mut **tx)
        .await
        .unwrap();
    resultado
}

async fn leer_viaje(api: &Api, id: i64) -> Value {
    api.ok(&format!("/api/v2/viajes/{id}"), EDITOR_BAJIO).await["viaje"].take()
}

/// Agrega un tramo con la versión vigente del viaje.
async fn agregar(api: &Api, id: i64, tramo: Value) -> Respuesta {
    let vigente = version(&leer_viaje(api, id).await);
    let ruta = format!("viajes/{id}/tramos");
    let envio = Envio {
        version: Some(&vigente),
        ..Envio::alta(&ruta, tramo)
    };
    mandar(api, envio).await
}

// ── R1: sesión completa en las rutas del portal ──────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_sin_segundo_factor_es_doble_factor_requerido_antes_que_el_rol(pool: PgPool) {
    let api = montar(&pool).await;
    let antes = foto(&pool).await;
    let cuerpo = viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)]).to_string();
    for usuario in [MONITORISTA, ADMIN] {
        let (estado, valor) = crudo(
            &api,
            Method::POST,
            "/api/v2/viajes",
            Some(api.token_de(usuario, false)),
            &[("Idempotency-Key", &clave_nueva())],
            &cuerpo,
        )
        .await;
        assert_eq!(estado, 403, "{usuario}");
        assert_eq!(
            error_de(&valor),
            (
                "doble_factor_requerido".to_owned(),
                "Para entrar como monitoreo activa el doble factor en tu cuenta.".to_owned()
            ),
            "{usuario}"
        );
    }
    assert_eq!(foto(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_clerk_caido_es_503_autenticacion_no_disponible(pool: PgPool) {
    let api = montar(&pool).await;
    let antes = foto(&pool).await;
    api.jwks.responder(RespuestaJwks::Estado(503));
    let cuerpo = viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)]).to_string();
    let (estado, valor) = crudo(
        &api,
        Method::POST,
        "/api/v2/viajes",
        Some(api.token_de(EDITOR_BAJIO, true)),
        &[("Idempotency-Key", &clave_nueva())],
        &cuerpo,
    )
    .await;
    assert_eq!(estado, 503);
    assert_eq!(error_de(&valor).0, "autenticacion_no_disponible");
    assert_eq!(foto(&pool).await, antes);
}

// ── R5: parámetro de URL y cabecera repetida en rutas de escritura ───────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_query_y_cabecera_repetida_en_escritura_son_400(pool: PgPool) {
    let api = montar(&pool).await;
    let antes = foto(&pool).await;
    let cuerpo = viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)]).to_string();
    let clave = clave_nueva();
    let (estado, valor) = crudo(
        &api,
        Method::POST,
        "/api/v2/viajes?color=rojo",
        Some(api.token_de(EDITOR_BAJIO, true)),
        &[("Idempotency-Key", &clave)],
        &cuerpo,
    )
    .await;
    assert_eq!(estado, 400);
    assert_eq!(
        error_de(&valor),
        (
            "datos_invalidos".to_owned(),
            "Revisa «URL»: no admite parámetros.".to_owned()
        )
    );
    let (estado, valor) = crudo(
        &api,
        Method::POST,
        "/api/v2/viajes",
        Some(api.token_de(EDITOR_BAJIO, true)),
        &[("Idempotency-Key", &clave), ("Idempotency-Key", &clave)],
        &cuerpo,
    )
    .await;
    assert_eq!(estado, 400);
    assert_eq!(
        error_de(&valor),
        (
            "datos_invalidos".to_owned(),
            "Revisa «idempotency-key»: se requiere una sola cabecera.".to_owned()
        )
    );
    assert_eq!(foto(&pool).await, antes);
}

// ── R2: la fase se apaga entre la guarda y la confirmación ───────────────

/// Retiene el lado exclusivo del bloqueo de fase, deja que la petición pase
/// la guarda (que lee sin bloqueo) y se detenga a confirmarla, apaga la
/// escritura y suelta: la petición tiene que ver la fase ya apagada.
async fn fase_apagada_mientras<A>(pool: &PgPool, peticion: impl Future<Output = A>) -> A {
    // CLAVE_FASE de db/fase.rs («trackfas»).
    const CLAVE_FASE: i64 = 0x7472_6163_6b66_6173;
    let mut conexion = conexion_aparte(pool).await;
    sqlx::query("BEGIN").execute(&mut conexion).await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(CLAVE_FASE)
        .execute(&mut conexion)
        .await
        .unwrap();
    let (respuesta, ()) = tokio::join!(peticion, async {
        assert_eq!(esperando(pool, 1).await, ["advisory"]);
        sqlx::query("UPDATE capacidad_escritura SET encendida = false WHERE unica")
            .execute(&mut conexion)
            .await
            .unwrap();
        sqlx::query("COMMIT").execute(&mut conexion).await.unwrap();
    });
    respuesta
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_programar_con_la_fase_apagada_a_mitad_responde_503_y_no_guarda(pool: PgPool) {
    let api = montar(&pool).await;
    let antes = foto(&pool).await;
    let envio = Envio::alta("viajes", viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)]));
    let respuesta = fase_apagada_mientras(&pool, mandar(&api, envio)).await;
    assert_eq!(respuesta.estado, 503, "{}", respuesta.texto);
    assert_eq!(respuesta.error().0, "solo_lectura");
    assert_eq!(foto(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_corregir_con_la_fase_apagada_a_mitad_responde_503_y_no_guarda(pool: PgPool) {
    let api = montar(&pool).await;
    esperar(
        &api,
        Envio::alta("viajes", viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)])),
        201,
    )
    .await;
    let antes = foto(&pool).await;
    let vigente = version(&leer_viaje(&api, 1000).await);
    let envio = Envio::cambio(
        "viajes/1000",
        &vigente,
        json!({ "tramos": [{ "id": 2000, "destino": "Silao" }] }),
    );
    let respuesta = fase_apagada_mientras(&pool, mandar(&api, envio)).await;
    assert_eq!(respuesta.estado, 503, "{}", respuesta.texto);
    assert_eq!(respuesta.error().0, "solo_lectura");
    assert_eq!(foto(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_un_catalogo_con_la_fase_apagada_a_mitad_responde_503_y_no_guarda(pool: PgPool) {
    let api = montar(&pool).await;
    let antes = foto(&pool).await;
    let envio = Envio::alta(
        "operadores",
        json!({ "cliente_id": 2, "nombre": "Operador Nuevo" }),
    );
    let respuesta = fase_apagada_mientras(&pool, mandar(&api, envio)).await;
    assert_eq!(respuesta.estado, 503, "{}", respuesta.texto);
    assert_eq!(respuesta.error().0, "solo_lectura");
    assert_eq!(foto(&pool).await, antes);
}

// ── R10/R35: dos altas de unidad a la vez con el mismo económico ─────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_r35_dos_altas_de_unidad_a_la_vez_solo_confirman_una(pool: PgPool) {
    let api = montar(&pool).await;
    let alta = |economico: &str| {
        Envio::alta(
            "unidades",
            json!({ "cliente_id": 2, "economico": economico }),
        )
    };
    let [primera, segunda] = intercalar(
        &pool,
        mandar(&api, alta("LB-300")),
        mandar(&api, alta("  lb-300 ")),
    )
    .await;
    assert_eq!(primera.estado, 201, "{}", primera.texto);
    assert_eq!(segunda.estado, 409, "{}", segunda.texto);
    assert_eq!(segunda.error().0, "unidad_repetida");
    assert_eq!(
        filas(
            &pool,
            "SELECT count(*) FROM unidades \
             WHERE cliente_id = 2 AND btrim(economico) COLLATE ci_ai = btrim('LB-300'::text)",
        )
        .await,
        [json!({ "count": 1 })]
    );
    assert_eq!(eventos(&pool).await.len(), 1);
}

// ── R48: el editor no usa la entrada de monitoreo de la 13 ───────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r48_el_editor_no_usa_la_entrada_de_monitoreo(pool: PgPool) {
    let api = montar(&pool).await;
    esperar(
        &api,
        Envio::alta("viajes", viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)])),
        201,
    )
    .await;
    ejecutar(
        &pool,
        "INSERT INTO solicitudes_edicion_tramo (id, despacho_id, cliente_id, motivo, \
            campos_solicitados, valores_actuales) VALUES (1, 3000, 2, 'Prueba', '{}', '{}')",
    )
    .await;
    let antes = foto(&pool).await;
    // Las mismas dos llamadas, que al admin sí le sirven: resolver una
    // solicitud y calcular la huella de la papelera.
    for (usuario, puede) in [(ADMIN, true), (EDITOR_BAJIO, false)] {
        let mut tx = como(&pool, usuario).await;
        let resuelta: bool = sqlx::query_scalar(
            "SELECT tracker_resolver_solicitud(1, 'rechazada', 'x', gen_random_uuid())",
        )
        .fetch_one(&mut *tx)
        .await
        .unwrap();
        assert_eq!(resuelta, puede, "{usuario}");
        let huella: Option<String> = sqlx::query_scalar(
            "SELECT tracker_huella_papelera(1000, true, ARRAY[2000], ARRAY[3000])",
        )
        .fetch_one(&mut *tx)
        .await
        .unwrap();
        assert_eq!(huella.is_some(), puede, "{usuario}");
    }
    let mut tx = como(&pool, EDITOR_BAJIO).await;
    // El evento de edición solo lo firma el rol de solicitudes.
    let evento = "SELECT tracker_evento_edicion(gen_random_uuid(), 3000, 'folio_corregido', \
                  'despacho', 3000, '{}', '{}', NULL)";
    assert_eq!(
        intentar(&mut tx, evento).await,
        Err("42501".to_owned()),
        "{evento}"
    );
    drop(tx);
    assert_eq!(foto(&pool).await, antes);
}

// ── R15: la ocupación sin hora de regreso termina en la descarga ─────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r15_sin_hora_de_regreso_la_ocupacion_termina_en_la_descarga(pool: PgPool) {
    let api = montar(&pool).await;
    // Con regreso pedido pero sin hora: ocupa hasta la descarga (18:00).
    let con_regreso_sin_hora = con(jornada(HOY), json!({ "requiere_regreso_origen": true }));
    esperar(
        &api,
        Envio::alta(
            "viajes",
            viaje("F-A", UNIDAD, JUAN, vec![con_regreso_sin_hora]),
        ),
        201,
    )
    .await;
    // Pegado a las 18:00 no empalma.
    let al_lado = tramo(HOY, ["18:00", "19:00", "20:00", "21:00"]);
    let respuesta = mandar(
        &api,
        Envio::alta("viajes", viaje("F-B", UNIDAD, JUAN, vec![al_lado])),
    )
    .await;
    assert_eq!(respuesta.estado, 201, "{}", respuesta.texto);
    // Con hora de regreso (20:00) la ocupación sí llega a las 20:00.
    let con_hora = con(
        jornada(HOY),
        json!({
            "requiere_regreso_origen": true,
            "regreso_origen_programado": "2026-12-16T20:00:00-06:00",
        }),
    );
    esperar(
        &api,
        Envio::alta("viajes", viaje("F-C", OTRA_UNIDAD, ANA, vec![con_hora])),
        201,
    )
    .await;
    let dentro = tramo(HOY, ["19:00", "20:00", "21:00", "22:00"]);
    let respuesta = mandar(
        &api,
        Envio::alta("viajes", viaje("F-D", OTRA_UNIDAD, ANA, vec![dentro])),
    )
    .await;
    assert_eq!(respuesta.estado, 409, "{}", respuesta.texto);
    assert_eq!(respuesta.error().0, "empalme");
}

// ── R21: completar una ruta activa toma todos los campos no vacíos ───────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_completar_una_ruta_activa_toma_todos_los_campos_no_vacios(pool: PgPool) {
    let api = montar(&pool).await;
    // Ruta activa con la misma firma que el tramo, escrita en mayúsculas y
    // sin acentos.
    ejecutar(
        &pool,
        "INSERT INTO tramos_catalogo (id, cliente_id, etiqueta, ruta, origen, lugar_carga, \
            destino, instrucciones, firma_ruta, origen_tipo, veces_usada, activo) \
         VALUES (51, 2, 'Mía 51', NULL, 'PATIO LEON', 'PLANTA 2', 'Patio Querétaro', 'Guardada', \
            tracker_prog_firma('Patio León', 'Planta 2', 'Patio Querétaro'), 'manual', 5, true)",
    )
    .await;
    let tramo_nuevo = con(
        jornada(HOY),
        json!({
            "ruta": "R-1", "origen": "Patio León", "lugar_carga": "Planta 2",
            "destino": "Patio Querétaro", "instrucciones": "Nueva",
        }),
    );
    esperar(
        &api,
        Envio::alta("viajes", viaje("F-1", UNIDAD, JUAN, vec![tramo_nuevo])),
        201,
    )
    .await;
    assert_eq!(
        filas(
            &pool,
            "SELECT ruta, origen, lugar_carga, destino, instrucciones, veces_usada, activo \
             FROM tramos_catalogo WHERE id = 51",
        )
        .await,
        [json!({
            "ruta": "R-1", "origen": "Patio León", "lugar_carga": "Planta 2",
            "destino": "Patio Querétaro", "instrucciones": "Nueva",
            "veces_usada": 5, "activo": true
        })]
    );
}

// ── R23: regreso inválido y fecha pasada al agregar un tramo ─────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r23_regreso_invalido_y_fecha_pasada_al_agregar_son_400(pool: PgPool) {
    let api = montar(&pool).await;
    const PASADO: &str = "2026-12-18";
    esperar(
        &api,
        Envio::alta("viajes", viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)])),
        201,
    )
    .await;
    let antes = foto(&pool).await;
    // R15: regreso a la hora de la descarga, y sin pedir regreso.
    for (cambios, regla) in [
        (
            json!({
                "requiere_regreso_origen": true,
                "regreso_origen_programado": "2026-12-18T18:00:00-06:00",
            }),
            "debe ser posterior a la descarga del tramo",
        ),
        (
            json!({ "regreso_origen_programado": "2026-12-18T20:00:00-06:00" }),
            "solo se captura si el tramo requiere regreso a origen",
        ),
    ] {
        let nuevo = con(jornada(PASADO), cambios);
        let respuesta = agregar(&api, 1000, nuevo).await;
        assert_eq!(respuesta.estado, 400, "{}", respuesta.texto);
        assert_eq!(
            respuesta.error(),
            (
                "datos_invalidos".to_owned(),
                format!("Revisa «regreso_origen_programado»: {regla}.")
            )
        );
    }
    assert_eq!(foto(&pool).await, antes);

    // R16: un tramo de ayer que sí va después del anterior en el viaje.
    let ayer = "2026-12-15";
    heredado(
        &pool,
        900,
        ("H-1", OTRA_UNIDAD),
        (ayer, Some(ayer)),
        &[jornada(ayer)],
        Some("2026-12-16T08:00:00-06:00"),
    )
    .await;
    let antes = foto(&pool).await;
    let nuevo = tramo(ayer, ["19:00", "20:00", "21:00", "22:00"]);
    let respuesta = agregar(&api, 900, nuevo).await;
    assert_eq!(respuesta.estado, 400, "{}", respuesta.texto);
    assert_eq!(
        respuesta.error(),
        (
            "datos_invalidos".to_owned(),
            "Revisa «salida_patio»: no puede ser de un día anterior a hoy.".to_owned()
        )
    );
    assert_eq!(foto(&pool).await, antes);
}

// ── R28: la ocupación estimada se reporta como tal ───────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r28_la_ocupacion_estimada_se_reporta_como_tal(pool: PgPool) {
    let api = montar(&pool).await;
    let sin_descarga = con(jornada(HOY), json!({ "descarga_programada": null }));
    heredado(
        &pool,
        900,
        ("H-1", UNIDAD),
        (HOY, Some("2026-12-17")),
        &[sin_descarga],
        None,
    )
    .await;
    let lista = api
        .ok(
            &format!(
                "/api/v2/empalmes?unidad={UNIDAD}&inicio=2026-12-16T07:00:00-06:00&fin=2026-12-16T09:00:00-06:00"
            ),
            EDITOR_BAJIO,
        )
        .await["empalmes"]
        .take();
    assert_eq!(lista.as_array().unwrap().len(), 1, "{lista}");
    assert_eq!(lista[0]["viaje_id"], json!(900));
    assert_eq!(lista[0]["motivo"], json!("unidad"));
    assert_eq!(lista[0]["estimada"], json!(true), "{lista}");
    // Sin la descarga se estima hasta el fin del último día del viaje (17);
    // el inicio sí es la salida de patio guardada.
    assert_eq!(
        lista[0]["ocupacion_inicio"],
        json!("2026-12-16T08:00:00-06:00")
    );
    assert_eq!(
        lista[0]["ocupacion_fin"],
        json!("2026-12-18T00:00:00-06:00")
    );
}
