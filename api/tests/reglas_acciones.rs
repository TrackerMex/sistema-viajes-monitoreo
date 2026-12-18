//! Decisiones sobre acciones propuestas (motor-reglas, R12–R15): aprobar
//! ejecuta la escritura del tipo una sola vez (recibo e idempotencia),
//! editar valida por tipo junto a la versión, descartar cierra la alerta, y
//! un disparo de dos viajes genera una acción por viaje sin mezclar datos.
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode, header},
};
use comun::lectura::{ADMIN, Api, BAJIO, MONITORISTA, Respuesta, escenario};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use tracker_api::casos::reglas::evaluar_reglas;

const AHORA: i64 = 1_769_904_000;

fn ahora() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(AHORA as u64)
}

async fn enviar(
    api: &Api,
    metodo: Method,
    ruta: &str,
    usuario: i64,
    cuerpo: Option<Value>,
    cabeceras: &[(&str, &str)],
) -> Respuesta {
    let mut peticion = Request::builder().method(metodo).uri(ruta).header(
        header::AUTHORIZATION,
        format!("Bearer {}", api.token_de(usuario, true)),
    );
    for (nombre, valor) in cabeceras {
        peticion = peticion.header(*nombre, *valor);
    }
    let cuerpo = match cuerpo {
        Some(valor) => {
            peticion = peticion.header(header::CONTENT_TYPE, "application/json");
            Body::from(valor.to_string())
        }
        None => Body::empty(),
    };
    let respuesta = api
        .app
        .clone()
        .oneshot(peticion.body(cuerpo).unwrap())
        .await
        .unwrap();
    let estado = respuesta.status();
    let cabeceras = respuesta.headers().clone();
    let bytes = to_bytes(respuesta.into_body(), 16 * 1024 * 1024)
        .await
        .unwrap();
    Respuesta {
        estado,
        cabeceras,
        texto: String::from_utf8(bytes.to_vec()).unwrap(),
    }
}

async fn encender(pool: &PgPool) {
    sqlx::query("SELECT tracker_cambiar_fase(true, 'prueba del motor')")
        .execute(pool)
        .await
        .unwrap();
}

async fn contar(pool: &PgPool, consulta: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(consulta.to_owned()))
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Viaje en curso del cliente 2 con un tramo en curso; permite fijar los
/// horarios para disparar la regla que la prueba necesita.
async fn viaje_con_tramo(
    pool: &PgPool,
    folio: &str,
    cliente: i64,
    retraso_salida_min: i64,
) -> (i64, i64) {
    let unidad: i64 =
        sqlx::query_scalar("SELECT id FROM unidades WHERE cliente_id = $1 AND activo LIMIT 1")
            .bind(cliente)
            .fetch_one(pool)
            .await
            .unwrap();
    let viaje: i64 = sqlx::query_scalar(
        "INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio, estado) \
         VALUES ($1, $2, $3, '2026-02-02', 'en_curso') RETURNING id",
    )
    .bind(cliente)
    .bind(unidad)
    .bind(folio)
    .fetch_one(pool)
    .await
    .unwrap();
    let tramo: i64 = sqlx::query_scalar(
        "INSERT INTO viaje_tramos (viaje_id, tramo_numero, estado, operador_monitoreo, \
            salida_patio, cita_carga, salida_carga, salida_carga_real, lugar_carga) \
         VALUES ($1, 1, 'en_curso', 'GEO-01', to_timestamp($2), to_timestamp($3), \
            to_timestamp($4), to_timestamp($5), 'Planta Silao') RETURNING id",
    )
    .bind(viaje)
    .bind(AHORA - 3 * 3600)
    .bind(AHORA - 2 * 3600)
    .bind(AHORA - 7200)
    .bind(AHORA - 7200 + retraso_salida_min * 60)
    .fetch_one(pool)
    .await
    .unwrap();
    (viaje, tramo)
}

async fn accion_pendiente(api: &Api, tipo: &str) -> Value {
    let lista = api
        .ok(
            &format!("/api/v2/acciones?estado=pendiente&limite=50"),
            MONITORISTA,
        )
        .await;
    lista["acciones"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["tipo"] == tipo)
        .unwrap_or_else(|| panic!("falta una acción {tipo} en {lista}"))
        .clone()
}

const CLAVE1: &str = "11111111-1111-4111-8111-111111111111";
const CLAVE2: &str = "22222222-2222-4222-8222-222222222222";

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_aprobar_abrir_incidencia_crea_una_sola_y_resuelve(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let (viaje, _tramo) = viaje_con_tramo(&pool, "TN-ACC-1", BAJIO, 40).await;
    encender(&pool).await;
    evaluar_reglas(&pool, ahora()).await.unwrap();
    let accion = accion_pendiente(&api, "abrir_incidencia").await;
    let id = accion["id"].as_i64().unwrap();

    let respuesta = enviar(
        &api,
        Method::POST,
        &format!("/api/v2/acciones/{id}/aprobar"),
        MONITORISTA,
        None,
        &[("Idempotency-Key", CLAVE1)],
    )
    .await;
    assert_eq!(respuesta.estado, StatusCode::OK, "{}", respuesta.texto);
    assert_eq!(respuesta.json()["estado"], "aprobada");
    assert_eq!(
        contar(
            &pool,
            &format!("SELECT count(*) FROM viaje_incidencias WHERE viaje_id = {viaje}")
        )
        .await,
        1
    );
    let (estado_alerta, por): (String, Option<String>) =
        sqlx::query_as("SELECT estado, resuelta_por FROM alertas WHERE id = $1")
            .bind(accion["alerta_id"].as_i64().unwrap())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        (estado_alerta.as_str(), por.as_deref()),
        ("resuelta", Some("decision"))
    );
    let evento: (Option<i64>, Option<String>) = sqlx::query_as(
        "SELECT actor_id, regla_proponente FROM bitacora_eventos \
          WHERE entidad = 'accion' AND accion = 'accion_aprobada'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(evento, (Some(MONITORISTA), Some("salida_tarde".to_owned())));

    // Repetir el mismo UUID devuelve el resultado sin duplicar la incidencia.
    let repetido = enviar(
        &api,
        Method::POST,
        &format!("/api/v2/acciones/{id}/aprobar"),
        MONITORISTA,
        None,
        &[("Idempotency-Key", CLAVE1)],
    )
    .await;
    assert_eq!(repetido.estado, StatusCode::OK, "{}", repetido.texto);
    assert_eq!(
        contar(
            &pool,
            &format!("SELECT count(*) FROM viaje_incidencias WHERE viaje_id = {viaje}")
        )
        .await,
        1
    );

    // Con otra clave ya no está pendiente: 409 sin «viaje» en el mensaje.
    let conflicto = enviar(
        &api,
        Method::POST,
        &format!("/api/v2/acciones/{id}/aprobar"),
        MONITORISTA,
        None,
        &[("Idempotency-Key", CLAVE2)],
    )
    .await;
    assert_eq!(
        conflicto.estado,
        StatusCode::CONFLICT,
        "{}",
        conflicto.texto
    );
    assert_eq!(conflicto.error().0, "conflicto");
    assert!(
        conflicto.error().1.contains("Alguien cambió estos datos"),
        "{}",
        conflicto.texto
    );
    assert_eq!(
        contar(
            &pool,
            &format!("SELECT count(*) FROM viaje_incidencias WHERE viaje_id = {viaje}")
        )
        .await,
        1
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r15_dos_aprobaciones_simultaneas_ejecutan_una_sola_vez(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let (viaje, _tramo) = viaje_con_tramo(&pool, "TN-ACC-2", BAJIO, 40).await;
    encender(&pool).await;
    evaluar_reglas(&pool, ahora()).await.unwrap();
    let accion = accion_pendiente(&api, "abrir_incidencia").await;
    let id = accion["id"].as_i64().unwrap();

    let api_a = api;
    let ruta = format!("/api/v2/acciones/{id}/aprobar");
    let (a, b) = tokio::join!(
        enviar(
            &api_a,
            Method::POST,
            &ruta,
            MONITORISTA,
            None,
            &[("Idempotency-Key", CLAVE1)]
        ),
        enviar(
            &api_a,
            Method::POST,
            &ruta,
            MONITORISTA,
            None,
            &[("Idempotency-Key", CLAVE2)]
        ),
    );
    let codigos = [a.estado, b.estado];
    assert!(codigos.contains(&StatusCode::OK), "{codigos:?}");
    assert!(codigos.contains(&StatusCode::CONFLICT), "{codigos:?}");
    assert_eq!(
        contar(
            &pool,
            &format!("SELECT count(*) FROM viaje_incidencias WHERE viaje_id = {viaje}")
        )
        .await,
        1
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_reasignar_monitorista_cambia_el_geo_de_los_tramos(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    // Umbral chico para disparar con tres tramos, como en el dominio.
    sqlx::query("UPDATE reglas SET umbral = 2 WHERE clave = 'monitorista_saturado'")
        .execute(&pool)
        .await
        .unwrap();
    for i in 0..3 {
        viaje_con_tramo(&pool, &format!("TN-SAT-{i}"), BAJIO, -90).await;
    }
    encender(&pool).await;
    evaluar_reglas(&pool, ahora()).await.unwrap();
    let accion = accion_pendiente(&api, "reasignar_monitorista").await;
    assert_eq!(accion["parametros"]["de"], "GEO-01");
    let destino = accion["parametros"]["a"].as_str().unwrap().to_owned();
    assert_ne!(destino, "GEO-01");

    let id = accion["id"].as_i64().unwrap();
    let respuesta = enviar(
        &api,
        Method::POST,
        &format!("/api/v2/acciones/{id}/aprobar"),
        MONITORISTA,
        None,
        &[("Idempotency-Key", CLAVE1)],
    )
    .await;
    assert_eq!(respuesta.estado, StatusCode::OK, "{}", respuesta.texto);
    let pendientes_geo: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM viaje_tramos WHERE operador_monitoreo = 'GEO-01' \
          AND estado IN ('pendiente', 'en_curso') AND viaje_id IN \
          (SELECT id FROM viajes WHERE folio LIKE 'TN-SAT-%')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(pendientes_geo, 0, "los tramos ya no quedan en GEO-01");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_r13_avisar_cliente_publica_y_editar_valida_por_tipo(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    // Retraso acumulado: salida real 50 min tarde (y todavía ≤ 45 de otro
    // hito… no: 50 > 45 dispara también retraso_acumulado).
    let (viaje, _tramo) = viaje_con_tramo(&pool, "TN-ACC-3", BAJIO, 50).await;
    encender(&pool).await;
    evaluar_reglas(&pool, ahora()).await.unwrap();
    let accion = accion_pendiente(&api, "avisar_cliente").await;
    let id = accion["id"].as_i64().unwrap();
    let version = accion["version"].as_i64().unwrap();

    // Editar con la versión correcta: guarda y sube la versión en 1.
    let editada = enviar(
        &api,
        Method::PATCH,
        &format!("/api/v2/acciones/{id}"),
        MONITORISTA,
        Some(json!({"parametros": {"mensaje": "Tu viaje acumula 50 minutos de retraso. Cualquier cambio te lo avisamos aquí.", "incluir_detalle": false}})),
        &[("If-Match", &format!("\"{version}\""))],
    )
    .await;
    assert_eq!(editada.estado, StatusCode::OK, "{}", editada.texto);
    assert_eq!(editada.json()["version"], version + 1);
    assert_eq!(editada.json()["estado"], "pendiente");

    // Versión vieja: 409 sin «viaje» en el mensaje.
    let vieja = enviar(
        &api,
        Method::PATCH,
        &format!("/api/v2/acciones/{id}"),
        MONITORISTA,
        Some(json!({"parametros": {"mensaje": "Otro texto."}})),
        &[("If-Match", &format!("\"{version}\""))],
    )
    .await;
    assert_eq!(vieja.estado, StatusCode::CONFLICT, "{}", vieja.texto);
    assert!(
        vieja.error().1.contains("Alguien cambió estos datos"),
        "{}",
        vieja.texto
    );

    // Mensaje vacío: 400 junto al campo.
    let invalida = enviar(
        &api,
        Method::PATCH,
        &format!("/api/v2/acciones/{id}"),
        MONITORISTA,
        Some(json!({"parametros": {"mensaje": "   "}})),
        &[("If-Match", &format!("\"{}\"", version + 1))],
    )
    .await;
    assert_eq!(
        invalida.estado,
        StatusCode::BAD_REQUEST,
        "{}",
        invalida.texto
    );

    // Aprobar publica el aviso editado en la conversación, una sola vez.
    let aprobada = enviar(
        &api,
        Method::POST,
        &format!("/api/v2/acciones/{id}/aprobar"),
        MONITORISTA,
        None,
        &[("Idempotency-Key", CLAVE1)],
    )
    .await;
    assert_eq!(aprobada.estado, StatusCode::OK, "{}", aprobada.texto);
    let mensajes: Vec<String> = sqlx::query_scalar(
        "SELECT cuerpo FROM viaje_mensajes WHERE viaje_id = $1 AND origen = 'regla'",
    )
    .bind(viaje)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        mensajes,
        ["Tu viaje acumula 50 minutos de retraso. Cualquier cambio te lo avisamos aquí."]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_descartar_cierra_la_alerta_y_no_vuelve_a_disparar_hasta_limpiar(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let (_viaje, tramo) = viaje_con_tramo(&pool, "TN-ACC-4", BAJIO, 40).await;
    encender(&pool).await;
    evaluar_reglas(&pool, ahora()).await.unwrap();
    let accion = accion_pendiente(&api, "abrir_incidencia").await;
    let id = accion["id"].as_i64().unwrap();
    let version = accion["version"].as_i64().unwrap();
    let alerta_id = accion["alerta_id"].as_i64().unwrap();

    // Motivo demasiado largo: 400 sin tocar nada.
    let largo = enviar(
        &api,
        Method::POST,
        &format!("/api/v2/acciones/{id}/descartar"),
        MONITORISTA,
        Some(json!({"motivo": "x".repeat(501)})),
        &[("If-Match", &format!("\"{version}\""))],
    )
    .await;
    assert_eq!(largo.estado, StatusCode::BAD_REQUEST, "{}", largo.texto);

    let descartada = enviar(
        &api,
        Method::POST,
        &format!("/api/v2/acciones/{id}/descartar"),
        MONITORISTA,
        Some(json!({"motivo": "ya avisado por teléfono"})),
        &[("If-Match", &format!("\"{version}\""))],
    )
    .await;
    assert_eq!(descartada.estado, StatusCode::OK, "{}", descartada.texto);
    assert_eq!(descartada.json()["estado"], "descartada");
    assert_eq!(
        descartada.json()["motivo_descarte"],
        "ya avisado por teléfono"
    );
    let (estado_alerta, por): (String, Option<String>) =
        sqlx::query_as("SELECT estado, resuelta_por FROM alertas WHERE id = $1")
            .bind(alerta_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        (estado_alerta.as_str(), por.as_deref()),
        ("resuelta", Some("decision"))
    );

    // La condición sigue cumplida: el job no recrea la alerta (R14).
    evaluar_reglas(&pool, ahora()).await.unwrap();
    assert_eq!(
        contar(
            &pool,
            &format!(
                "SELECT count(*) FROM alertas WHERE id = {alerta_id} OR alcance = 'tramo:{tramo}'"
            )
        )
        .await,
        1
    );
    // Se limpia y vuelve a aparecer: disparo nuevo.
    sqlx::query("UPDATE viaje_tramos SET salida_carga_real = salida_carga WHERE id = $1")
        .bind(tramo)
        .execute(&pool)
        .await
        .unwrap();
    evaluar_reglas(&pool, ahora()).await.unwrap();
    sqlx::query(
        "UPDATE viaje_tramos SET salida_carga_real = salida_carga + INTERVAL '40 minutes' WHERE id = $1",
    )
    .bind(tramo)
    .execute(&pool)
    .await
    .unwrap();
    evaluar_reglas(&pool, ahora()).await.unwrap();
    assert_eq!(
        contar(
            &pool,
            &format!("SELECT count(*) FROM alertas WHERE alcance = 'tramo:{tramo}'")
        )
        .await,
        2
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_citas_empalmadas_una_accion_por_viaje_sin_mezclar_clientes(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    // Dos viajes (clientes 2 y 1) con cita en el mismo lugar a 10 min.
    let (viaje_a, _ta) = viaje_con_tramo(&pool, "TN-CITA-A", BAJIO, -90).await;
    let (viaje_b, _tb) = viaje_con_tramo(&pool, "TN-CITA-B", 1, -90).await;
    sqlx::query(
        "UPDATE viaje_tramos SET cita_carga = to_timestamp($1), \
            salida_carga = to_timestamp($1) + INTERVAL '1 hour', \
            salida_carga_real = NULL WHERE viaje_id = $2",
    )
    .bind(AHORA - 3600)
    .bind(viaje_a)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE viaje_tramos SET cita_carga = to_timestamp($1), \
            salida_carga = to_timestamp($1) + INTERVAL '1 hour', \
            salida_carga_real = NULL WHERE viaje_id = $2",
    )
    .bind(AHORA - 3600 + 600)
    .bind(viaje_b)
    .execute(&pool)
    .await
    .unwrap();
    encender(&pool).await;
    evaluar_reglas(&pool, ahora()).await.unwrap();

    let lista = api
        .ok("/api/v2/acciones?estado=pendiente&limite=50", MONITORISTA)
        .await;
    let de_citas: Vec<&Value> = lista["acciones"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["regla"] == "citas_empalmadas")
        .collect();
    assert_eq!(de_citas.len(), 2, "{lista}");
    let propia = de_citas
        .iter()
        .find(|a| a["viaje_id"] == viaje_a)
        .expect("falta la acción del viaje A")
        .clone();
    // Su borrador solo trae datos de su viaje: nada del otro folio.
    let mensaje = propia["parametros"]["mensaje"].as_str().unwrap();
    assert!(mensaje.contains("Planta Silao"), "{mensaje}");
    assert!(!mensaje.contains("TN-CITA-B"), "{mensaje}");

    let id = propia["id"].as_i64().unwrap();
    let aprobada = enviar(
        &api,
        Method::POST,
        &format!("/api/v2/acciones/{id}/aprobar"),
        MONITORISTA,
        None,
        &[("Idempotency-Key", CLAVE1)],
    )
    .await;
    assert_eq!(aprobada.estado, StatusCode::OK, "{}", aprobada.texto);
    let ajenos: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM viaje_mensajes WHERE viaje_id = $1 AND origen = 'regla'",
    )
    .bind(viaje_b)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        ajenos, 0,
        "el aviso aprobado no toca la conversación del otro viaje"
    );
    let _ = ADMIN;
}
