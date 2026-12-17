//! El cuerpo y la clave de cada envío de un enlace
//! (enlace-publico-seguimiento, R1, R3 y R5).

#![allow(clippy::unwrap_used)]

mod comun;

use axum::http::{Method, StatusCode};
use comun::administracion::{Con, comprobar, enviar_crudo, rechazada};
use comun::enlaces::{
    DE_BAJIO, OTRO_DE_BAJIO, acciones, crear, delete, envejecer, patch, post, preparar, ruta, token,
};
use comun::lectura::{EDITOR_BAJIO, MONITORISTA};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_lo_omitido_toma_su_valor_por_defecto(pool: PgPool) {
    let api = preparar(&pool).await;
    let enlace = crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    assert_eq!(enlace["mostrar_mapa"], true);
    assert_eq!(enlace["mostrar_horarios"], true);
    assert_eq!(
        enlace["mostrar_operador"], false,
        "el operador nace apagado"
    );
    for (clave, vigencia, horas) in [(2, "24h", 24.0), (3, "7d", 168.0), (4, "30d", 720.0)] {
        crear(
            &api,
            EDITOR_BAJIO,
            DE_BAJIO,
            clave,
            json!({ "vigencia": vigencia }),
        )
        .await;
        let guardadas: f64 = sqlx::query_scalar(
            "SELECT extract(epoch FROM vence_el - creado_en)::float8 / 3600 FROM enlaces \
              WHERE revocado_en IS NULL",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(guardadas, horas, "{vigencia}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_un_cuerpo_invalido_nombra_el_campo_y_no_cambia_nada(pool: PgPool) {
    let api = preparar(&pool).await;
    crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    for metodo in [Method::POST, Method::PATCH] {
        for (cuerpo, campo) in [
            (r#"{"vigencia":"1h"}"#, "vigencia"),
            (r#"{"vigencia":"90d"}"#, "vigencia"),
            (r#"{"vigencia":24}"#, "vigencia"),
            (r#"{"vigencia":null}"#, "vigencia"),
            (r#"{"mostrar_mapa":"si"}"#, "mostrar_mapa"),
            (r#"{"mostrar_horarios":1}"#, "mostrar_horarios"),
            (r#"{"mostrar_operador":null}"#, "mostrar_operador"),
            (r#"{"token":"propio"}"#, "cuerpo"),
            (r#"{"vence_el":"2030-01-01T00:00:00-06:00"}"#, "cuerpo"),
            (r#"{"mostrar_mapa":true,"mostrar_mapa":false}"#, "cuerpo"),
            ("[]", "cuerpo"),
            ("", "cuerpo"),
        ] {
            let respuesta = enviar_crudo(
                &api,
                EDITOR_BAJIO,
                metodo.clone(),
                &ruta(DE_BAJIO),
                Con::Clave(50),
                cuerpo.to_owned(),
            )
            .await;
            rechazada(&respuesta, 400, "datos_invalidos");
            let mensaje = respuesta.error().1;
            assert!(
                mensaje.contains(&format!("«{campo}»")),
                "{cuerpo}: {mensaje}"
            );
            assert!(!mensaje.contains("propio"), "no repite lo que llegó");
        }
    }
    let mensaje = post(
        &api,
        EDITOR_BAJIO,
        DE_BAJIO,
        51,
        json!({"vigencia": "siempre"}),
    )
    .await;
    assert_eq!(mensaje.error().1, "Revisa «vigencia»: usa 24h, 7d o 30d.");
    // Un PATCH sin nada que cambiar.
    let vacio = patch(&api, EDITOR_BAJIO, DE_BAJIO, 52, json!({})).await;
    rechazada(&vacio, 400, "datos_invalidos");
    assert_eq!(acciones(&pool).await, ["enlace_creado"]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_la_ruta_la_clave_y_el_tipo_se_comprueban(pool: PgPool) {
    let api = preparar(&pool).await;
    for id in ["0", "-5", "abc"] {
        let ruta = format!("/api/v2/viajes/{id}/enlaces");
        let respuesta = api.get(&ruta, EDITOR_BAJIO).await;
        rechazada(&respuesta, 400, "datos_invalidos");
        assert!(respuesta.error().1.contains("«id»"));
    }
    for metodo in [Method::POST, Method::PATCH] {
        let sin_clave = enviar_crudo(
            &api,
            EDITOR_BAJIO,
            metodo,
            &ruta(DE_BAJIO),
            Con::Nada,
            r#"{"mostrar_mapa":true}"#.to_owned(),
        )
        .await;
        rechazada(&sin_clave, 400, "datos_invalidos");
    }
    // Sin Content-Type de JSON.
    let sesion = api.token_de(EDITOR_BAJIO, true);
    let respuesta = api
        .pedir(Method::POST, &ruta(DE_BAJIO), Some(&sesion))
        .await;
    rechazada(&respuesta, 415, "tipo_no_admitido");
    let parametros = format!("{}?vigencia=7d", ruta(DE_BAJIO));
    let respuesta = api.get(&parametros, EDITOR_BAJIO).await;
    rechazada(&respuesta, 400, "datos_invalidos");
}

// ── Reintentos (R1, R3) ─────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_repetir_el_envio_devuelve_el_mismo_enlace_sin_rotarlo(pool: PgPool) {
    let api = preparar(&pool).await;
    // Dos veces a la vez y una más después, como tras un corte de red.
    let datos = json!({"vigencia": "7d"});
    let (a, b) = tokio::join!(
        post(&api, EDITOR_BAJIO, DE_BAJIO, 1, datos.clone()),
        post(&api, EDITOR_BAJIO, DE_BAJIO, 1, datos.clone()),
    );
    let primero = comprobar(&a, 201);
    assert_eq!(comprobar(&b, 201), primero);
    let despues = post(&api, EDITOR_BAJIO, DE_BAJIO, 1, datos).await;
    assert_eq!(comprobar(&despues, 201), primero);
    let filas: i64 = sqlx::query_scalar("SELECT count(*) FROM enlaces")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(filas, 1);
    assert_eq!(acciones(&pool).await, ["enlace_creado"]);

    // `{}` y los valores por defecto escritos son el mismo envío.
    let vacio = crear(&api, EDITOR_BAJIO, OTRO_DE_BAJIO, 2, json!({})).await;
    let escrito = crear(
        &api,
        EDITOR_BAJIO,
        OTRO_DE_BAJIO,
        2,
        json!({"vigencia": "24h", "mostrar_mapa": true, "mostrar_horarios": true,
               "mostrar_operador": false}),
    )
    .await;
    assert_eq!(vacio, escrito);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_la_misma_clave_con_otros_datos_es_un_conflicto(pool: PgPool) {
    let api = preparar(&pool).await;
    crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    for respuesta in [
        post(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({"vigencia": "7d"})).await,
        post(&api, EDITOR_BAJIO, OTRO_DE_BAJIO, 1, json!({})).await,
        patch(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({"vigencia": "7d"})).await,
    ] {
        rechazada(&respuesta, 409, "conflicto");
        assert_eq!(
            respuesta.error().1,
            "Ese envío ya se usó con otros datos. Vuelve a capturarlo."
        );
    }
    // La clave es de cada persona: la de otra no choca.
    crear(&api, MONITORISTA, OTRO_DE_BAJIO, 1, json!({})).await;
    assert_eq!(acciones(&pool).await, ["enlace_creado", "enlace_creado"]);
}

/// Un reintento nunca recupera un token apagado ni crea otro en su lugar.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_repetir_el_envio_de_un_enlace_apagado_es_un_conflicto(pool: PgPool) {
    let api = preparar(&pool).await;
    // Revocado.
    let primero = crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    assert_eq!(
        delete(&api, MONITORISTA, DE_BAJIO).await.estado,
        StatusCode::NO_CONTENT
    );
    let respuesta = post(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    rechazada(&respuesta, 409, "conflicto");
    assert!(!respuesta.texto.contains(token(&primero)));
    // Reemplazado por otro.
    crear(&api, EDITOR_BAJIO, DE_BAJIO, 2, json!({})).await;
    let vigente = crear(&api, MONITORISTA, DE_BAJIO, 3, json!({})).await;
    let respuesta = post(&api, EDITOR_BAJIO, DE_BAJIO, 2, json!({})).await;
    rechazada(&respuesta, 409, "conflicto");
    assert!(!respuesta.texto.contains(token(&vigente)));
    let visto = api.ok(&ruta(DE_BAJIO), EDITOR_BAJIO).await;
    assert_eq!(visto["enlace"], vigente, "el vigente no cambia");
    // Vencido.
    envejecer(&pool, 25).await;
    let respuesta = post(&api, MONITORISTA, DE_BAJIO, 3, json!({})).await;
    rechazada(&respuesta, 409, "conflicto");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_repetir_un_cambio_no_lo_aplica_dos_veces(pool: PgPool) {
    let api = preparar(&pool).await;
    crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    let apagar = json!({"mostrar_mapa": false});
    comprobar(
        &patch(&api, EDITOR_BAJIO, DE_BAJIO, 2, apagar.clone()).await,
        200,
    );
    // Monitoreo lo vuelve a prender; el reintento tardío no lo apaga otra vez.
    let prender = json!({"mostrar_mapa": true});
    comprobar(&patch(&api, MONITORISTA, DE_BAJIO, 3, prender).await, 200);
    let tardio = patch(&api, EDITOR_BAJIO, DE_BAJIO, 2, apagar.clone()).await;
    assert_eq!(comprobar(&tardio, 200)["enlace"]["mostrar_mapa"], true);
    assert_eq!(acciones(&pool).await.len(), 3);
    // Si el enlace ya es otro, el reintento no lo toca.
    crear(&api, MONITORISTA, DE_BAJIO, 4, json!({})).await;
    let tardio = patch(&api, EDITOR_BAJIO, DE_BAJIO, 2, apagar).await;
    rechazada(&tardio, 409, "conflicto");
}
