//! Plantillas de importación Excel (migracion-importar-informes, R7).

#![allow(clippy::unwrap_used)]

mod comun;

use std::collections::BTreeMap;

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use comun::importar::{Libro, cuerpo_multipart, hoja_con, partes};
use comun::lectura::{
    ADMIN, Api, BAJIO, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, NORTE, escenario,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use tracker_api::casos::importaciones::plantillas::{self as caso_plantillas, EntradaPlantilla};
use tracker_api::domain::roles::{Rol, Usuario};
use tracker_api::error::AppError;

fn encabezados_validos() -> Vec<String> {
    vec![
        "Folio".into(),
        "Unidad".into(),
        "Operador".into(),
        "Fecha".into(),
        "Origen".into(),
        "Destino".into(),
        "Salida".into(),
        "Carga".into(),
        "SalidaCarga".into(),
        "Descarga".into(),
    ]
}

fn mapeo_valido() -> BTreeMap<String, String> {
    BTreeMap::from([
        ("folio".into(), "Folio".into()),
        ("unidad".into(), "Unidad".into()),
        ("operador".into(), "Operador".into()),
        ("fecha_inicio".into(), "Fecha".into()),
        ("origen".into(), "Origen".into()),
        ("destino".into(), "Destino".into()),
        ("salida_patio".into(), "Salida".into()),
        ("cita_carga".into(), "Carga".into()),
        ("salida_carga".into(), "SalidaCarga".into()),
        ("descarga_programada".into(), "Descarga".into()),
    ])
}

async fn put_plantilla(
    api: &Api,
    token: Option<&str>,
    clave: &str,
    if_match: Option<&str>,
    cuerpo: Value,
) -> (StatusCode, Option<String>, Value) {
    let mut builder = Request::builder()
        .method(Method::PUT)
        .uri("/api/v2/importaciones/plantillas")
        .header(header::CONTENT_TYPE, "application/json")
        .header("Idempotency-Key", clave);
    if let Some(t) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    if let Some(v) = if_match {
        builder = builder.header(header::IF_MATCH, format!("\"{v}\""));
    }
    let req = builder.body(Body::from(cuerpo.to_string())).unwrap();
    let resp = api.app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let cache = resp
        .headers()
        .get(header::CACHE_CONTROL)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
    let json: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, cache, json)
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_solo_admin_401_403_mfa_403_otros_roles_y_perdida_de_rol(pool: PgPool) {
    escenario(&pool).await;

    // Pérdida de rol a media petición: el token decía admin, pero el usuario en DB es monitorista.
    let fase = async |encendida: bool| {
        sqlx::query("SELECT tracker_cambiar_fase($1, 'pruebas')")
            .bind(encendida)
            .execute(&pool)
            .await
            .unwrap();
    };
    fase(true).await;
    let admin_falso = Usuario {
        id: MONITORISTA,
        rol: Rol::Admin,
        clientes: vec![],
    };
    let err_rls = caso_plantillas::guardar(
        &pool,
        &admin_falso,
        "11111111-1111-4111-8111-111111111111".into(),
        None,
        EntradaPlantilla {
            cliente_id: BAJIO,
            nombre: "Intento RLS".into(),
            encabezados: encabezados_validos(),
            mapeo: mapeo_valido(),
        },
    )
    .await;
    assert!(matches!(err_rls, Err(AppError::SinPermiso)));
    fase(false).await;

    let api = Api::nueva(pool).await;

    // 401 sin token
    let resp_401 = api
        .pedir(
            Method::GET,
            &format!("/api/v2/importaciones/plantillas?cliente={BAJIO}"),
            None,
        )
        .await;
    assert_eq!(resp_401.estado, StatusCode::UNAUTHORIZED);

    // 403 sin segundo factor
    let sin_mfa = api.token_de(ADMIN, false);
    let resp_mfa = api
        .pedir(
            Method::GET,
            &format!("/api/v2/importaciones/plantillas?cliente={BAJIO}"),
            Some(&sin_mfa),
        )
        .await;
    assert_eq!(resp_mfa.estado, StatusCode::FORBIDDEN);
    assert_eq!(resp_mfa.json()["error"]["code"], "doble_factor_requerido");

    // 403 para monitorista y los dos roles de cliente
    for u in [MONITORISTA, EDITOR_BAJIO, LECTOR_BAJIO] {
        let tok = api.token_de(u, true);
        let resp_get = api
            .pedir(
                Method::GET,
                &format!("/api/v2/importaciones/plantillas?cliente={BAJIO}"),
                Some(&tok),
            )
            .await;
        assert_eq!(resp_get.estado, StatusCode::FORBIDDEN);
        assert_eq!(resp_get.json()["error"]["code"], "sin_permiso");

        let (st_put, _, body_put) = put_plantilla(
            &api,
            Some(&tok),
            "22222222-2222-4222-8222-222222222222",
            None,
            json!({
                "cliente_id": BAJIO,
                "nombre": "No permitido",
                "encabezados": encabezados_validos(),
                "mapeo": mapeo_valido(),
            }),
        )
        .await;
        assert_eq!(st_put, StatusCode::FORBIDDEN);
        assert_eq!(body_put["error"]["code"], "sin_permiso");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_plantillas_activas_ordenadas_crear_actualizar_version_y_evento(pool: PgPool) {
    escenario(&pool).await;
    sqlx::query("SELECT tracker_cambiar_fase(true, 'pruebas')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM import_plantillas_excel WHERE cliente_id = $1")
        .bind(NORTE)
        .execute(&pool)
        .await
        .unwrap();
    let api = Api::nueva(pool.clone()).await;
    let token = api.token_de(ADMIN, true);

    // 1. Crear sin nombre en NORTE -> «Plantilla principal» (201)
    let (st1, cache1, p1) = put_plantilla(
        &api,
        Some(&token),
        "33333333-3333-4333-8333-333333333331",
        None,
        json!({
            "cliente_id": NORTE,
            "nombre": "",
            "encabezados": encabezados_validos(),
            "mapeo": mapeo_valido(),
        }),
    )
    .await;
    assert_eq!(st1, StatusCode::CREATED);
    assert_eq!(cache1.as_deref(), Some("no-store"));
    assert_eq!(p1["nombre"], "Plantilla principal");
    let v1 = p1["version"].as_str().unwrap().to_owned();
    let id1 = p1["id"].as_i64().unwrap();

    // 2. Misma clave e iguales datos -> idempotente (201)
    let (st_dup, _, p_dup) = put_plantilla(
        &api,
        Some(&token),
        "33333333-3333-4333-8333-333333333331",
        None,
        json!({
            "cliente_id": NORTE,
            "nombre": "",
            "encabezados": encabezados_validos(),
            "mapeo": mapeo_valido(),
        }),
    )
    .await;
    assert_eq!(st_dup, StatusCode::CREATED);
    assert_eq!(p_dup["id"], id1);

    // 3. Actualizar activa sin If-Match o con versión vieja -> 409 conflicto
    let (st_409, _, b_409) = put_plantilla(
        &api,
        Some(&token),
        "33333333-3333-4333-8333-333333333332",
        Some("version-vieja"),
        json!({
            "cliente_id": NORTE,
            "nombre": "Plantilla principal",
            "encabezados": ({ let mut e = encabezados_validos(); e.push("Ruta".into()); e }),
            "mapeo": mapeo_valido(),
        }),
    )
    .await;
    assert_eq!(st_409, StatusCode::CONFLICT);
    assert_eq!(b_409["error"]["code"], "conflicto");
    let mensaje = b_409["error"]["message"].as_str().unwrap();
    assert!(!mensaje.contains("viaje"), "{mensaje}");

    // 4. Actualizar con If-Match correcto -> 200 + evento plantilla_cambiada
    let (st2, _, p2) = put_plantilla(
        &api,
        Some(&token),
        "33333333-3333-4333-8333-333333333333",
        Some(&v1),
        json!({
            "cliente_id": NORTE,
            "nombre": "Plantilla principal",
            "encabezados": ({ let mut e = encabezados_validos(); e.push("Ruta".into()); e }),
            "mapeo": mapeo_valido(),
        }),
    )
    .await;
    assert_eq!(st2, StatusCode::OK);
    assert_eq!(p2["id"], id1);
    assert_ne!(p2["version"], v1);

    // 5. Otro cliente (BAJIO) con el mismo nombre («Plantilla principal» ya existe en escenario)
    // no cambia al primero; crear otro nombre en BAJIO funciona aparte
    let (st_bajio, _, p_bajio) = put_plantilla(
        &api,
        Some(&token),
        "33333333-3333-4333-8333-333333333334",
        None,
        json!({
            "cliente_id": BAJIO,
            "nombre": "Plantilla enero",
            "encabezados": encabezados_validos(),
            "mapeo": mapeo_valido(),
        }),
    )
    .await;
    assert_eq!(st_bajio, StatusCode::CREATED);
    assert_ne!(p_bajio["id"], id1);

    // 6. GET lista solo activas del cliente ordenadas + funciona en convivencia
    sqlx::query("SELECT tracker_cambiar_fase(false, 'convivencia')")
        .execute(&pool)
        .await
        .unwrap();
    let resp_get = api
        .pedir(
            Method::GET,
            &format!("/api/v2/importaciones/plantillas?cliente={NORTE}"),
            Some(&token),
        )
        .await;
    assert_eq!(resp_get.estado, StatusCode::OK);
    let body_get = resp_get.json();
    assert_eq!(body_get["solo_lectura"], true);
    assert_eq!(body_get["plantillas"].as_array().unwrap().len(), 1);
    assert_eq!(body_get["plantillas"][0]["id"], id1);

    // PUT bloqueado en convivencia (503 solo_lectura)
    let (st_503, _, b_503) = put_plantilla(
        &api,
        Some(&token),
        "33333333-3333-4333-8333-333333333335",
        None,
        json!({
            "cliente_id": BAJIO,
            "nombre": "Otra",
            "encabezados": encabezados_validos(),
            "mapeo": mapeo_valido(),
        }),
    )
    .await;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(b_503["error"]["code"], "solo_lectura");

    let eventos: Vec<(String,)> = sqlx::query_as(
        "SELECT accion FROM bitacora_eventos WHERE entidad = 'plantilla' AND entidad_id = $1 ORDER BY id ASC",
    )
    .bind(id1)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        eventos.into_iter().map(|e| e.0).collect::<Vec<_>>(),
        vec!["plantilla_creada", "plantilla_cambiada"]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_mapeo_incompleto_se_guarda_el_invalido_da_400_y_reactivacion(pool: PgPool) {
    escenario(&pool).await;
    sqlx::query("SELECT tracker_cambiar_fase(true, 'pruebas')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM import_plantillas_excel WHERE cliente_id = $1")
        .bind(NORTE)
        .execute(&pool)
        .await
        .unwrap();
    let api = Api::nueva(pool.clone()).await;
    let token = api.token_de(ADMIN, true);

    // Enmienda del 2026-12-17 (design §4): una plantilla se puede guardar
    // incompleta, con al menos una correspondencia; los destinos
    // obligatorios se exigen al usarla en la vista previa, no al guardarla.
    // Antes esta misma petición («solo unidad») esperaba 400.
    let (st_uno, _, p_uno) = put_plantilla(
        &api,
        Some(&token),
        "44444444-4444-4444-8444-444444444441",
        None,
        json!({
            "cliente_id": BAJIO,
            "nombre": "Solo unidad",
            "encabezados": ["Unidad"],
            "mapeo": { "unidad": "Unidad" },
        }),
    )
    .await;
    assert_eq!(st_uno, StatusCode::CREATED, "{p_uno}");
    assert_eq!(p_uno["mapeo"], json!({ "unidad": "Unidad" }), "{p_uno}");

    // Cuatro destinos —el mapeo de la fotografía de plantilla_guardar—
    // también se guarda tal cual y se devuelve justo ese mapeo.
    let cuatro = json!({
        "unidad": "Economico",
        "fecha_inicio": "Fecha",
        "origen": "Origen",
        "destino": "Destino",
    });
    let (st_cuatro, _, p_cuatro) = put_plantilla(
        &api,
        Some(&token),
        "44444444-4444-4444-8444-444444444444",
        None,
        json!({
            "cliente_id": BAJIO,
            "nombre": "Incompleta",
            "encabezados": ["Economico", "Fecha", "Origen", "Destino"],
            "mapeo": cuatro,
        }),
    )
    .await;
    assert_eq!(st_cuatro, StatusCode::CREATED, "{p_cuatro}");
    assert_eq!(p_cuatro["mapeo"], cuatro, "{p_cuatro}");

    // Sin ninguna correspondencia, o con una inválida, sigue dando 400.
    for (caso, mapeo) in [
        ("sin ninguno", json!({})),
        ("reservado", json!({ "gps_estado": "GPS" })),
        ("desconocido", json!({ "color": "Color" })),
        ("vacío", json!({ "unidad": "  " })),
        ("largo", json!({ "unidad": "x".repeat(256) })),
        (
            "repetido",
            json!({ "fecha": "Fecha", "fecha_inicio": "Fecha" }),
        ),
    ] {
        let (st_bad, _, b_bad) = put_plantilla(
            &api,
            Some(&token),
            &format!("44444444-4444-4444-8444-44444444444{}", caso.len()),
            None,
            json!({
                "cliente_id": BAJIO,
                "nombre": format!("Mala {caso}"),
                "encabezados": ["Unidad", "Fecha", "GPS", "Color"],
                "mapeo": mapeo,
            }),
        )
        .await;
        assert_eq!(st_bad, StatusCode::BAD_REQUEST, "{caso}: {b_bad}");
        assert_eq!(b_bad["error"]["code"], "datos_invalidos", "{caso}: {b_bad}");
    }

    // Crear y luego desactivar directo en DB para probar reactivación
    let (st_c, _, p_c) = put_plantilla(
        &api,
        Some(&token),
        "44444444-4444-4444-8444-444444444442",
        None,
        json!({
            "cliente_id": BAJIO,
            "nombre": "Temporal",
            "encabezados": encabezados_validos(),
            "mapeo": mapeo_valido(),
        }),
    )
    .await;
    assert_eq!(st_c, StatusCode::CREATED);
    let id = p_c["id"].as_i64().unwrap();
    sqlx::query("UPDATE import_plantillas_excel SET activo = false WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    // Reactivar sin If-Match -> 201 + evento plantilla_reactivada
    let (st_r, _, p_r) = put_plantilla(
        &api,
        Some(&token),
        "44444444-4444-4444-8444-444444444443",
        None,
        json!({
            "cliente_id": BAJIO,
            "nombre": "Temporal",
            "encabezados": encabezados_validos(),
            "mapeo": mapeo_valido(),
        }),
    )
    .await;
    assert_eq!(st_r, StatusCode::CREATED);
    assert_eq!(p_r["id"], id);

    let ultima_accion: String = sqlx::query_scalar(
        "SELECT accion FROM bitacora_eventos WHERE entidad = 'plantilla' AND entidad_id = $1 ORDER BY id DESC LIMIT 1",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(ultima_accion, "plantilla_reactivada");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_plantilla_incompleta_usada_sin_corregir_da_400_con_el_destino_que_falta(pool: PgPool) {
    escenario(&pool).await;
    sqlx::query("SELECT tracker_cambiar_fase(true, 'pruebas')")
        .execute(&pool)
        .await
        .unwrap();
    let api = Api::nueva(pool.clone()).await;
    let token = api.token_de(ADMIN, true);

    // Se guarda incompleta (enmienda 2026-12-17)...
    let (st_p, _, p_p) = put_plantilla(
        &api,
        Some(&token),
        "55555555-5555-4555-8555-555555555551",
        None,
        json!({
            "cliente_id": BAJIO,
            "nombre": "Incompleta para vista",
            "encabezados": ["Unidad"],
            "mapeo": { "unidad": "Unidad" },
        }),
    )
    .await;
    assert_eq!(st_p, StatusCode::CREATED, "{p_p}");

    // ...pero al usarla en una vista previa sin corregir el mapeo, la
    // petición se rechaza nombrando el primer destino obligatorio que falta.
    let libro = Libro::nuevo(&[(
        "Viajes",
        hoja_con(
            "<row r=\"1\"><c r=\"A1\" t=\"inlineStr\"><is><t>Unidad</t></is></c></row>",
            "",
        ),
    )])
    .bytes();
    let opciones = json!({
        "cliente_id": BAJIO,
        "hoja": "Viajes",
        "fila_encabezado": 1,
        "mapeo": { "unidad": "Unidad" },
        "columnas": null,
        "filtro_fecha": null,
        "plantilla_id": p_p["id"],
        "version_plantilla": p_p["version"],
    });
    let resp = api
        .multipart(comun::importar::Peticion {
            ruta: "/api/v2/importaciones/vistas-previas",
            token: Some(token),
            clave: Some("55555555-5555-4555-8555-555555555552"),
            version: None,
            cuerpo: cuerpo_multipart(&partes(&libro, opciones.to_string().as_bytes())),
        })
        .await;
    assert_eq!(resp.estado, StatusCode::BAD_REQUEST, "{}", resp.texto);
    assert_eq!(
        resp.json()["error"]["code"],
        "datos_invalidos",
        "{}",
        resp.texto
    );
    assert!(
        resp.texto.contains("mapeo.folio"),
        "debe nombrar el destino que falta: {}",
        resp.texto
    );
}
