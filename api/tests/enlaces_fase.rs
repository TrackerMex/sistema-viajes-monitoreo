//! Los enlaces durante la convivencia (enlace-publico-seguimiento, «Fase»):
//! con la escritura apagada se ven y se abren, pero no cambian.

#![allow(clippy::unwrap_used)]

mod comun;

use axum::http::Method;
use comun::administracion::{Con, enviar_crudo, rechazada, sql};
use comun::enlaces::{
    DE_BAJIO, OTRO_DE_BAJIO, abrir, acciones, crear, delete, patch, post, preparar, ruta, token,
};
use comun::lectura::{BAJIO, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA};
use serde_json::json;
use sqlx::PgPool;
use tracker_api::db::sesion::transaccion_de_usuario;
use tracker_api::domain::roles::{Rol, Usuario};

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_r3_r4_con_la_escritura_apagada_503_y_sin_cambios(pool: PgPool) {
    let api = preparar(&pool).await;
    let enlace = crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    sql(&pool, "SELECT tracker_cambiar_fase(false, 'se apaga')").await;
    for usuario in [EDITOR_BAJIO, MONITORISTA] {
        for respuesta in [
            post(&api, usuario, DE_BAJIO, 2, json!({})).await,
            // Tampoco el reintento de un envío que ya se había hecho.
            post(&api, usuario, DE_BAJIO, 1, json!({})).await,
            patch(&api, usuario, DE_BAJIO, 3, json!({"mostrar_mapa": false})).await,
            delete(&api, usuario, DE_BAJIO).await,
        ] {
            rechazada(&respuesta, 503, "solo_lectura");
        }
    }
    // Ver y abrir siguen funcionando.
    let visto = api.ok(&ruta(DE_BAJIO), EDITOR_BAJIO).await;
    assert_eq!(visto["enlace"], enlace);
    assert_eq!(abrir(&api, token(&enlace)).await.estado, 200);
    assert_eq!(acciones(&pool).await, ["enlace_creado"]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_la_sesion_y_el_rol_van_antes_que_la_fase_y_la_fase_antes_que_el_cuerpo(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(&pool, "SELECT tracker_cambiar_fase(false, 'se apaga')").await;
    for metodo in [Method::POST, Method::PATCH, Method::DELETE] {
        let anonimo = api.pedir(metodo.clone(), &ruta(DE_BAJIO), None).await;
        rechazada(&anonimo, 401, "sin_sesion");
        for (usuario, estado, codigo) in [
            (LECTOR_BAJIO, 403, "sin_permiso"),
            (EDITOR_BAJIO, 503, "solo_lectura"),
        ] {
            let respuesta = enviar_crudo(
                &api,
                usuario,
                metodo.clone(),
                &ruta(DE_BAJIO),
                Con::Nada,
                "esto no es JSON".to_owned(),
            )
            .await;
            rechazada(&respuesta, estado, codigo);
        }
    }
}

/// La guarda de la ruta no es la única: RLS también mira la fase.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_rls_no_deja_escribir_enlaces_con_la_fase_apagada(pool: PgPool) {
    let api = preparar(&pool).await;
    crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    sql(&pool, "SELECT tracker_cambiar_fase(false, 'se apaga')").await;
    let editor = Usuario {
        id: EDITOR_BAJIO,
        rol: Rol::ClienteEditor,
        clientes: vec![BAJIO],
    };
    let mut tx = transaccion_de_usuario(&pool, &editor).await.unwrap();
    let cambiados = sqlx::query("UPDATE enlaces SET mostrar_mapa = false")
        .execute(tx.conexion())
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(cambiados, 0);
    let error = sqlx::query(
        "INSERT INTO enlaces (viaje_id, token_hash, token, mostrar_mapa, mostrar_horarios, \
                              mostrar_operador, vence_el, creado_por) \
         VALUES ($1, encode(sha256(convert_to($2, 'UTF8')), 'hex'), $2, true, true, false, \
                 now() + interval '1 hour', $3)",
    )
    .bind(OTRO_DE_BAJIO)
    .bind("D".repeat(43))
    .bind(EDITOR_BAJIO)
    .execute(tx.conexion())
    .await
    .unwrap_err();
    let codigo = error.as_database_error().and_then(|e| e.code()).unwrap();
    assert_eq!(codigo, "42501");
}
