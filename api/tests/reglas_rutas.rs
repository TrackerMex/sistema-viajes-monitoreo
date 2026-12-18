//! Rutas del motor (motor-reglas, R1–R3, R8–R11, R16): reglas solo admin con
//! umbral validado y su evento, alertas y acciones solo monitoreo, resumen
//! con `en_riesgo` y el parámetro `en_riesgo` del listado de viajes.
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode, header},
};
use comun::lectura::{
    ADMIN, Api, BAJIO, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, Respuesta, escenario,
};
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
    usuario: Option<i64>,
    cuerpo: Option<Value>,
    cabeceras: &[(&str, &str)],
) -> Respuesta {
    let mut peticion = Request::builder().method(metodo).uri(ruta);
    if let Some(usuario) = usuario {
        peticion = peticion.header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(usuario, true)),
        );
    }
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

/// Un viaje en curso con un tramo cuya salida de carga llegó `retraso_min`
/// tarde (dispara `salida_tarde` si pasa de 30). El patio y la cita salieron
/// a tiempo (real = programado) para no contar como retraso de lectura.
async fn viaje_tardio(pool: &PgPool, folio: &str, retraso_min: i64) -> i64 {
    viaje_tardio_en(pool, folio, retraso_min, AHORA).await
}

async fn viaje_tardio_en(pool: &PgPool, folio: &str, retraso_min: i64, base: i64) -> i64 {
    let unidad: i64 =
        sqlx::query_scalar("SELECT id FROM unidades WHERE cliente_id = $1 AND activo LIMIT 1")
            .bind(BAJIO)
            .fetch_one(pool)
            .await
            .unwrap();
    let viaje: i64 = sqlx::query_scalar(
        "INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio, estado) \
         VALUES ($1, $2, $3, '2026-02-02', 'en_curso') RETURNING id",
    )
    .bind(BAJIO)
    .bind(unidad)
    .bind(folio)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO viaje_tramos (viaje_id, tramo_numero, estado, operador_monitoreo, \
            salida_patio, salida_patio_real, cita_carga, cita_carga_real, \
            salida_carga, salida_carga_real, lugar_carga) \
         VALUES ($1, 1, 'en_curso', 'GEO-01', to_timestamp($2), to_timestamp($2), \
            to_timestamp($3), to_timestamp($3), to_timestamp($4), to_timestamp($5), 'Planta Silao')",
    )
    .bind(viaje)
    .bind(base - 3 * 3600)
    .bind(base - 2 * 3600)
    .bind(base - 7200)
    .bind(base - 7200 + retraso_min * 60)
    .execute(pool)
    .await
    .unwrap();
    viaje
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_solo_admin_lista_las_reglas_con_su_umbral(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;

    let respuesta = api.get("/api/v2/reglas", ADMIN).await;
    assert_eq!(respuesta.estado, StatusCode::OK, "{}", respuesta.texto);
    assert_eq!(
        respuesta.cabecera(header::CACHE_CONTROL),
        "no-store",
        "cabeceras: {:?}",
        respuesta.cabeceras
    );
    let cuerpo = respuesta.json();
    let reglas = cuerpo["reglas"].as_array().unwrap();
    assert_eq!(reglas.len(), 4);
    let salida = reglas
        .iter()
        .find(|r| r["clave"] == "salida_tarde")
        .expect("falta salida_tarde");
    assert_eq!(salida["umbral"], 30);
    assert_eq!(salida["unidad"], "min");
    assert_eq!(salida["activa"], true);
    assert_eq!(salida["severidad"], "media");

    for usuario in [MONITORISTA, LECTOR_BAJIO, EDITOR_BAJIO] {
        let respuesta = api.get("/api/v2/reglas", usuario).await;
        assert_eq!(respuesta.estado, StatusCode::FORBIDDEN, "usuario {usuario}");
        assert_eq!(respuesta.error().0, "sin_permiso");
    }
    let sin_sesion = api.pedir(Method::GET, "/api/v2/reglas", None).await;
    assert_eq!(sin_sesion.estado, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_editar_regla_valida_guarda_y_deja_su_evento(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    encender(&pool).await;

    let respuesta = enviar(
        &api,
        Method::PUT,
        "/api/v2/reglas/salida_tarde",
        Some(ADMIN),
        Some(json!({"umbral": 45})),
        &[],
    )
    .await;
    assert_eq!(respuesta.estado, StatusCode::OK, "{}", respuesta.texto);
    assert_eq!(respuesta.json()["umbral"], 45);
    let en_base: i64 = sqlx::query_scalar("SELECT umbral FROM reglas WHERE clave = 'salida_tarde'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(en_base, 45);
    let evento: (Option<i64>, Option<String>) = sqlx::query_as(
        "SELECT actor_id, regla_proponente FROM bitacora_eventos \
          WHERE entidad = 'regla' AND accion = 'regla_actualizada'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(evento, (Some(ADMIN), None));

    // Fuera de rango: 400 y no se guarda.
    let respuesta = enviar(
        &api,
        Method::PUT,
        "/api/v2/reglas/salida_tarde",
        Some(ADMIN),
        Some(json!({"umbral": 4})),
        &[],
    )
    .await;
    assert_eq!(
        respuesta.estado,
        StatusCode::BAD_REQUEST,
        "{}",
        respuesta.texto
    );
    assert_eq!(respuesta.error().0, "datos_invalidos");
    let en_base: i64 = sqlx::query_scalar("SELECT umbral FROM reglas WHERE clave = 'salida_tarde'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(en_base, 45);

    // Cuerpo vacío y clave desconocida.
    let respuesta = enviar(
        &api,
        Method::PUT,
        "/api/v2/reglas/salida_tarde",
        Some(ADMIN),
        Some(json!({})),
        &[],
    )
    .await;
    assert_eq!(
        respuesta.estado,
        StatusCode::BAD_REQUEST,
        "{}",
        respuesta.texto
    );
    let respuesta = enviar(
        &api,
        Method::PUT,
        "/api/v2/reglas/no_existe",
        Some(ADMIN),
        Some(json!({"umbral": 10})),
        &[],
    )
    .await;
    assert_eq!(
        respuesta.estado,
        StatusCode::NOT_FOUND,
        "{}",
        respuesta.texto
    );
    assert_eq!(respuesta.error().0, "no_encontrado");

    // Un monitorista no edita aunque la fase esté encendida.
    let respuesta = enviar(
        &api,
        Method::PUT,
        "/api/v2/reglas/salida_tarde",
        Some(MONITORISTA),
        Some(json!({"umbral": 20})),
        &[],
    )
    .await;
    assert_eq!(respuesta.estado, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_con_la_capacidad_apagada_editar_responde_503_antes_del_cuerpo(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    // La capacidad queda apagada tras importar: ni un cuerpo válido ni uno
    // roto se validan; manda la fase (R25).
    for cuerpo in [json!({"umbral": 45}), json!({"umbral": "x"})] {
        let respuesta = enviar(
            &api,
            Method::PUT,
            "/api/v2/reglas/salida_tarde",
            Some(ADMIN),
            Some(cuerpo),
            &[],
        )
        .await;
        assert_eq!(
            respuesta.estado,
            StatusCode::SERVICE_UNAVAILABLE,
            "{}",
            respuesta.texto
        );
        assert_eq!(respuesta.error().0, "solo_lectura");
    }
    // Y la lista sigue disponible.
    assert_eq!(
        api.get("/api/v2/reglas", ADMIN).await.estado,
        StatusCode::OK
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_r9_alertas_y_acciones_solo_monitoreo(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    viaje_tardio(&pool, "TN-RUTAS-1", 40).await;
    encender(&pool).await;
    evaluar_reglas(&pool, ahora()).await.unwrap();

    let alertas = api.ok("/api/v2/alertas", MONITORISTA).await;
    assert_eq!(alertas["total"], 1, "{alertas}");
    assert_eq!(alertas["alertas"][0]["regla"], "salida_tarde");
    assert_eq!(alertas["alertas"][0]["estado"], "activa");
    let sin_filtro = api.ok("/api/v2/alertas?estado=resuelta", MONITORISTA).await;
    assert_eq!(sin_filtro["total"], 0);
    let por_regla = api.ok("/api/v2/alertas?regla=salida_tarde", ADMIN).await;
    assert_eq!(por_regla["total"], 1);

    let acciones = api
        .ok("/api/v2/acciones?estado=pendiente", MONITORISTA)
        .await;
    assert_eq!(acciones["total"], 1, "{acciones}");
    assert_eq!(acciones["acciones"][0]["tipo"], "abrir_incidencia");
    assert_eq!(acciones["acciones"][0]["folio"], "TN-RUTAS-1");

    for ruta in [
        "/api/v2/alertas",
        "/api/v2/acciones",
        "/api/v2/alertas/resumen?viajes=1",
    ] {
        let respuesta = api.get(ruta, LECTOR_BAJIO).await;
        assert_eq!(
            respuesta.estado,
            StatusCode::FORBIDDEN,
            "{ruta}: {}",
            respuesta.texto
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_r16_resumen_y_filtro_en_riesgo(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let en_riesgo = viaje_tardio(&pool, "TN-RIESGO-1", 40).await;
    // Un viaje con retraso ya producido (descarga real después de la
    // programada) y una alerta activa: manda «Con retraso», no riesgo.
    let con_retraso: i64 = sqlx::query_scalar(
        "INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio, estado) \
         SELECT cliente_id, unidad_id, 'TN-RIESGO-2', '2026-02-02', 'en_curso' \
           FROM viajes WHERE id = $1 RETURNING id",
    )
    .bind(en_riesgo)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO viaje_tramos (viaje_id, tramo_numero, estado, operador_monitoreo, \
            salida_carga, salida_carga_real, descarga_programada, descarga_real) \
         VALUES ($1, 1, 'en_curso', 'GEO-01', to_timestamp($2), to_timestamp($3), \
            to_timestamp($4), to_timestamp($5))",
    )
    .bind(con_retraso)
    .bind(AHORA - 7200)
    .bind(AHORA - 7200 + 40 * 60)
    .bind(AHORA - 3600)
    .bind(AHORA - 3600 + 3600)
    .execute(&pool)
    .await
    .unwrap();
    encender(&pool).await;
    evaluar_reglas(&pool, ahora()).await.unwrap();

    let resumen = api
        .ok(
            &format!("/api/v2/alertas/resumen?viajes={en_riesgo},{con_retraso}"),
            MONITORISTA,
        )
        .await;
    assert_eq!(
        resumen[en_riesgo.to_string()]["en_riesgo"],
        true,
        "{resumen}"
    );
    assert!(resumen[en_riesgo.to_string()]["activas"].as_i64().unwrap() >= 1);
    assert_eq!(
        resumen[con_retraso.to_string()]["en_riesgo"],
        false,
        "{resumen}"
    );

    let sin_param = api.get("/api/v2/alertas/resumen", MONITORISTA).await;
    assert_eq!(
        sin_param.estado,
        StatusCode::BAD_REQUEST,
        "{}",
        sin_param.texto
    );

    // El listado de viajes filtra igual (R16): riesgo sí, retraso no entra.
    let lista = api
        .ok(
            &format!("/api/v2/viajes?en_riesgo=true&limite=50&q=TN-RIESGO"),
            MONITORISTA,
        )
        .await;
    let folios: Vec<&str> = lista["viajes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v["folio"].as_str())
        .collect();
    assert!(folios.contains(&"TN-RIESGO-1"), "{lista}");
    assert!(!folios.contains(&"TN-RIESGO-2"), "{lista}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_con_la_capacidad_apagada_las_listas_responden_vacias(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    // Sin encender: las listas responden 200 vacías (R8).
    assert_eq!(
        api.ok("/api/v2/alertas", MONITORISTA).await["alertas"],
        json!([])
    );
    assert_eq!(
        api.ok("/api/v2/acciones", MONITORISTA).await["acciones"],
        json!([])
    );
    let resumen = api
        .ok("/api/v2/alertas/resumen?viajes=1", MONITORISTA)
        .await;
    assert_eq!(resumen["1"]["activas"], 0);
}
