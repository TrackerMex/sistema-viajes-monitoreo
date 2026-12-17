//! Pruebas de integración para `/api/v2/ubicaciones` y
//! `/api/v2/ubicaciones/{id}` (mapa-en-vivo, R6).

#![allow(clippy::unwrap_used)]

mod comun;

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, escenario};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use tracker_api::casos::mapa::ubicaciones::{self as caso, CambioDeUbicacion};
use tracker_api::domain::roles::{Rol, Usuario};
use tracker_api::error::AppError;

async fn insertar_ubicacion(
    pool: &PgPool,
    texto_normalizado: &str,
    etiqueta: &str,
    lat: f64,
    lng: f64,
    verificado: bool,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO ubicaciones (texto_normalizado, etiqueta, punto, fuente, verificado) \
         VALUES ($1, $2, ST_SetSRID(ST_MakePoint($4, $3), 4326)::geography, 'manual', $5) \
         RETURNING id",
    )
    .bind(texto_normalizado)
    .bind(etiqueta)
    .bind(lat)
    .bind(lng)
    .bind(verificado)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn patch_json(
    api: &Api,
    ruta: &str,
    token: Option<&str>,
    cuerpo: Value,
) -> (StatusCode, Option<String>, Option<String>, Value) {
    let mut builder = Request::builder()
        .method(Method::PATCH)
        .uri(ruta)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(t) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    let req = builder.body(Body::from(cuerpo.to_string())).unwrap();
    let resp = api.app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let cache = resp
        .headers()
        .get(header::CACHE_CONTROL)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let allow = resp
        .headers()
        .get(header::ALLOW)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
    let json: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, cache, allow, json)
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_get_ubicaciones_no_verificadas_primero_con_no_store(pool: PgPool) {
    escenario(&pool).await;
    let id_verificada =
        insertar_ubicacion(&pool, "cedis leon", "CEDIS León", 21.12, -101.68, true).await;
    let id_sin_verificar = insertar_ubicacion(
        &pool,
        "cedis queretaro",
        "CEDIS Querétaro",
        20.58,
        -100.38,
        false,
    )
    .await;

    let api = Api::nueva(pool).await;
    let token = api.token_de(MONITORISTA, true);
    let resp = api
        .pedir(Method::GET, "/api/v2/ubicaciones", Some(&token))
        .await;

    assert_eq!(resp.estado, StatusCode::OK);
    assert_eq!(resp.cabecera(header::CACHE_CONTROL), "no-store");
    let cuerpo = resp.json();
    let lista = cuerpo["ubicaciones"].as_array().unwrap();
    assert_eq!(lista.len(), 2);
    assert_eq!(lista[0]["id"], id_sin_verificar);
    assert_eq!(lista[0]["verificado"], false);
    assert_eq!(lista[1]["id"], id_verificada);
    assert_eq!(lista[1]["verificado"], true);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_patch_ubicaciones_actualiza_y_registra_evento_en_misma_tx(pool: PgPool) {
    escenario(&pool).await;
    let id = insertar_ubicacion(&pool, "cedis queretaro", "CEDIS Qro", 20.50, -100.30, false).await;

    let api = Api::nueva(pool.clone()).await;
    let token = api.token_de(ADMIN, true);
    let (status, cache, _, body) = patch_json(
        &api,
        &format!("/api/v2/ubicaciones/{id}"),
        Some(&token),
        json!({
            "lat": 20.5888,
            "lng": -100.3899,
            "etiqueta": "CEDIS Querétaro",
            "verificado": true
        }),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(cache.as_deref(), Some("no-store"));
    assert_eq!(body["id"], id);
    assert_eq!(body["etiqueta"], "CEDIS Querétaro");
    assert_eq!(body["verificado"], true);
    assert!((body["lat"].as_f64().unwrap() - 20.5888).abs() < 1e-6);
    assert!((body["lng"].as_f64().unwrap() - (-100.3899)).abs() < 1e-6);

    // Quién, qué y solo lo que cambió (AGENTS.md §9.1).
    let evento = "SELECT accion, actor_id, actor_nombre, entidad_id, antes, despues \
                    FROM bitacora_eventos WHERE entidad = 'ubicacion'";
    let (accion, actor, actor_nombre, entidad_id, antes, despues): (
        String,
        i64,
        String,
        i64,
        Value,
        Value,
    ) = sqlx::query_as(evento).fetch_one(&pool).await.unwrap();
    assert_eq!(
        (accion.as_str(), actor, entidad_id),
        ("ubicacion_actualizada", ADMIN, id)
    );
    // La persona queda por su nombre, nunca por su correo.
    let (nombre, correo): (String, String) =
        sqlx::query_as("SELECT nombre, email FROM usuarios WHERE id = $1")
            .bind(ADMIN)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(actor_nombre, nombre);
    assert!(correo.contains('@'));
    assert!(!actor_nombre.contains('@'), "{actor_nombre}");
    assert_eq!(
        antes,
        json!({"lat": 20.50, "lng": -100.30, "etiqueta": "CEDIS Qro", "verificado": false})
    );
    assert_eq!(
        despues,
        json!({"lat": 20.5888, "lng": -100.3899, "etiqueta": "CEDIS Querétaro", "verificado": true})
    );

    // Guardar lo mismo no es un cambio: no deja otro evento.
    let (status, _, _, _) = patch_json(
        &api,
        &format!("/api/v2/ubicaciones/{id}"),
        Some(&token),
        despues,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let eventos: i64 = sqlx::query_scalar("SELECT count(*) FROM bitacora_eventos")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(eventos, 1);
}

/// El rechazo de cada extractor sale en el JSON del proyecto, sin caché.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_los_rechazos_de_los_extractores_son_json_del_proyecto(pool: PgPool) {
    escenario(&pool).await;
    let id = insertar_ubicacion(&pool, "silao", "Silao", 20.94, -101.42, false).await;
    let api = Api::nueva(pool).await;
    let token = api.token_de(MONITORISTA, true);
    let valido = r#"{"lat": 20.9, "lng": -101.4, "etiqueta": "Silao", "verificado": true}"#;
    let grande = format!(r#"{{"etiqueta": "{}"}}"#, "x".repeat(65_536));
    for (ruta, tipo, cuerpo, estado, codigo) in [
        (
            format!("{id}"),
            "text/plain",
            valido,
            415,
            "tipo_no_admitido",
        ),
        (
            format!("{id}"),
            "application/json",
            "{",
            400,
            "datos_invalidos",
        ),
        (
            format!("{id}"),
            "application/json",
            "{}",
            400,
            "datos_invalidos",
        ),
        (
            format!("{id}"),
            "application/json",
            grande.as_str(),
            413,
            "cuerpo_demasiado_grande",
        ),
        (
            format!("{id}?x=1"),
            "application/json",
            valido,
            400,
            "datos_invalidos",
        ),
        (
            "abc".to_owned(),
            "application/json",
            valido,
            404,
            "no_encontrado",
        ),
        (
            "%FF".to_owned(),
            "application/json",
            valido,
            404,
            "no_encontrado",
        ),
    ] {
        let peticion = Request::builder()
            .method(Method::PATCH)
            .uri(format!("/api/v2/ubicaciones/{ruta}"))
            .header(header::CONTENT_TYPE, tipo)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::from(cuerpo.to_owned()))
            .unwrap();
        let respuesta = api.app.clone().oneshot(peticion).await.unwrap();
        assert_eq!(respuesta.status().as_u16(), estado, "{ruta} {tipo}");
        assert_eq!(respuesta.headers()[header::CACHE_CONTROL], "no-store");
        let bytes = to_bytes(respuesta.into_body(), 4096).await.unwrap();
        let json: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["error"]["code"], codigo, "{ruta} {tipo}");
    }
    let con_parametro = api.get("/api/v2/ubicaciones?x=1", MONITORISTA).await;
    assert_eq!(con_parametro.estado, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_patch_ubicaciones_funciona_durante_convivencia(pool: PgPool) {
    escenario(&pool).await;
    sqlx::query("SELECT tracker_cambiar_fase(false, 'convivencia')")
        .execute(&pool)
        .await
        .unwrap();
    let id = insertar_ubicacion(
        &pool,
        "planta celaya",
        "Planta Celaya",
        20.52,
        -100.81,
        false,
    )
    .await;

    let api = Api::nueva(pool).await;
    let token = api.token_de(MONITORISTA, true);
    let (status, _, _, body) = patch_json(
        &api,
        &format!("/api/v2/ubicaciones/{id}"),
        Some(&token),
        json!({
            "lat": 20.53,
            "lng": -100.82,
            "etiqueta": "Planta Celaya Norte",
            "verificado": true
        }),
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["etiqueta"], "Planta Celaya Norte");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_validaciones_rango_campo_desconocido_no_finito_y_404(pool: PgPool) {
    escenario(&pool).await;
    let id = insertar_ubicacion(&pool, "silao", "Silao", 20.94, -101.42, false).await;

    // No finito directo al caso de uso (JSON no representa NaN/Infinity)
    let usuario_mon = Usuario {
        id: MONITORISTA,
        rol: Rol::Monitorista,
        clientes: vec![],
    };
    let err_nan = caso::actualizar(
        &pool,
        &usuario_mon,
        id,
        CambioDeUbicacion {
            lat: f64::NAN,
            lng: -101.4,
            etiqueta: "Silao".into(),
            verificado: true,
        },
    )
    .await
    .unwrap_err();
    assert!(matches!(err_nan, AppError::Invalido { .. }));

    let api = Api::nueva(pool).await;
    let token = api.token_de(MONITORISTA, true);

    for malo in [
        json!({"lat": 91.0, "lng": -101.0, "etiqueta": "Silao", "verificado": true}),
        json!({"lat": -91.0, "lng": -101.0, "etiqueta": "Silao", "verificado": true}),
        json!({"lat": 20.9, "lng": 181.0, "etiqueta": "Silao", "verificado": true}),
        json!({"lat": 20.9, "lng": -181.0, "etiqueta": "Silao", "verificado": true}),
        json!({"lat": 20.9, "lng": -101.4, "etiqueta": "Silao", "verificado": true, "extra": 1}),
    ] {
        let (status, cache, _, body) = patch_json(
            &api,
            &format!("/api/v2/ubicaciones/{id}"),
            Some(&token),
            malo,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(cache.as_deref(), Some("no-store"));
        assert_eq!(body["error"]["code"], "datos_invalidos");
    }

    let (status_404, _, _, body_404) = patch_json(
        &api,
        "/api/v2/ubicaciones/999999",
        Some(&token),
        json!({"lat": 20.9, "lng": -101.4, "etiqueta": "Silao", "verificado": true}),
    )
    .await;
    assert_eq!(status_404, StatusCode::NOT_FOUND);
    assert_eq!(body_404["error"]["code"], "no_encontrado");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_solo_monitoreo_401_403_mfa_403_clientes_y_perdida_de_rol_y_405(pool: PgPool) {
    escenario(&pool).await;
    let id = insertar_ubicacion(&pool, "irapuato", "Irapuato", 20.67, -101.35, false).await;

    // Pérdida de rol a media petición: el token decía monitorista, pero en DB
    // se cambia a cliente_lector antes de ejecutar el caso de uso (RLS bloquea).
    let monitor_en_memoria = Usuario {
        id: LECTOR_BAJIO,
        rol: Rol::Monitorista,
        clientes: vec![2],
    };
    assert_eq!(
        caso::listar(&pool, &monitor_en_memoria).await.unwrap_err(),
        AppError::SinPermiso
    );
    let res_rls_patch = caso::actualizar(
        &pool,
        &monitor_en_memoria,
        id,
        CambioDeUbicacion {
            lat: 20.68,
            lng: -101.36,
            etiqueta: "Irapuato Centro".into(),
            verificado: true,
        },
    )
    .await;
    assert_eq!(res_rls_patch.unwrap_err(), AppError::SinPermiso);

    let api = Api::nueva(pool).await;

    // 401 sin token
    let resp_401 = api.pedir(Method::GET, "/api/v2/ubicaciones", None).await;
    assert_eq!(resp_401.estado, StatusCode::UNAUTHORIZED);
    assert_eq!(resp_401.json()["error"]["code"], "sin_sesion");

    // 403 doble factor requerido
    let sin_mfa = api.token_de(MONITORISTA, false);
    let resp_mfa = api
        .pedir(Method::GET, "/api/v2/ubicaciones", Some(&sin_mfa))
        .await;
    assert_eq!(resp_mfa.estado, StatusCode::FORBIDDEN);
    assert_eq!(resp_mfa.json()["error"]["code"], "doble_factor_requerido");

    // 403 para los dos roles de cliente
    for cliente in [EDITOR_BAJIO, LECTOR_BAJIO] {
        let token_cli = api.token_de(cliente, true);
        let resp_get = api
            .pedir(Method::GET, "/api/v2/ubicaciones", Some(&token_cli))
            .await;
        assert_eq!(resp_get.estado, StatusCode::FORBIDDEN);
        assert_eq!(resp_get.json()["error"]["code"], "sin_permiso");

        let (st_patch, _, _, body_patch) = patch_json(
            &api,
            &format!("/api/v2/ubicaciones/{id}"),
            Some(&token_cli),
            json!({"lat": 20.7, "lng": -101.3, "etiqueta": "Irapuato", "verificado": true}),
        )
        .await;
        assert_eq!(st_patch, StatusCode::FORBIDDEN);
        assert_eq!(body_patch["error"]["code"], "sin_permiso");
    }

    // 405 con Allow y no-store
    let token_mon = api.token_de(MONITORISTA, true);
    let resp_405_col = api
        .pedir(Method::POST, "/api/v2/ubicaciones", Some(&token_mon))
        .await;
    assert_eq!(resp_405_col.estado, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(resp_405_col.cabecera(header::ALLOW), "GET");
    assert_eq!(resp_405_col.cabecera(header::CACHE_CONTROL), "no-store");
    assert_eq!(resp_405_col.json()["error"]["code"], "metodo_no_permitido");

    let resp_405_rec = api
        .pedir(
            Method::GET,
            &format!("/api/v2/ubicaciones/{id}"),
            Some(&token_mon),
        )
        .await;
    assert_eq!(resp_405_rec.estado, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(resp_405_rec.cabecera(header::ALLOW), "PATCH");
    assert_eq!(resp_405_rec.cabecera(header::CACHE_CONTROL), "no-store");
    assert_eq!(resp_405_rec.json()["error"]["code"], "metodo_no_permitido");
}

/// El rol se pierde con la petición ya dentro de la base: pasó la guarda y
/// espera la fila. Es un 403, no un 404 ni un 500, y el cambio no se guarda.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_perder_el_rol_a_media_peticion_da_403(pool: PgPool) {
    escenario(&pool).await;
    let id = insertar_ubicacion(&pool, "silao", "Silao", 20.94, -101.42, false).await;
    let mut bloqueo = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM ubicaciones WHERE id = $1 FOR UPDATE")
        .bind(id)
        .execute(&mut *bloqueo)
        .await
        .unwrap();

    let api = Api::nueva(pool.clone()).await;
    let token = api.token_de(MONITORISTA, true);
    let peticion = tokio::spawn(async move {
        patch_json(
            &api,
            &format!("/api/v2/ubicaciones/{id}"),
            Some(&token),
            json!({"lat": 20.9, "lng": -101.4, "etiqueta": "Otra", "verificado": true}),
        )
        .await
    });
    // Hasta que la petición espere a esa fila.
    while !peticion.is_finished() {
        let esperando: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT FROM pg_stat_activity WHERE datname = current_database() \
               AND wait_event_type = 'Lock')",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        if esperando {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    sqlx::query("UPDATE decisiones_rol SET rol = 'cliente_lector' WHERE usuario_id = $1")
        .bind(MONITORISTA)
        .execute(&pool)
        .await
        .unwrap();
    bloqueo.rollback().await.unwrap();

    let (estado, _, _, cuerpo) = peticion.await.unwrap();
    assert_eq!(estado, StatusCode::FORBIDDEN, "{cuerpo}");
    assert_eq!(cuerpo["error"]["code"], "sin_permiso");
    let (etiqueta, eventos): (String, i64) =
        sqlx::query_as("SELECT etiqueta, (SELECT count(*) FROM bitacora_eventos) FROM ubicaciones")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((etiqueta.as_str(), eventos), ("Silao", 0));
}
