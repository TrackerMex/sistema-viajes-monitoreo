//! Unión 15+19: un viaje creado por el portal (`cliente_editor`, ruta real
//! de programación de la 15) se puede compartir con un enlace (19) y abrir
//! por la vista pública sin sesión, con el folio del viaje creado.

#![allow(clippy::unwrap_used)]

mod comun;

use comun::enlaces::{abrir, crear, token};
use comun::portal::{Envio, esperar};
use comun::programar::{HOY, JUAN, UNIDAD, jornada, montar, viaje};
use serde_json::json;
use sqlx::PgPool;

/// El editor del escenario de programación (cliente 2, como en la 15).
const EVA_EDITOR: i64 = 5;

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn union_un_viaje_del_portal_se_comparte_y_abre_por_el_enlace(pool: PgPool) {
    let api = montar(&pool).await;

    // El editor crea el viaje por la ruta real del portal (POST /viajes).
    let creado = esperar(
        &api,
        Envio::alta(
            "viajes",
            viaje("TN-UNION", UNIDAD, JUAN, vec![jornada(HOY)]),
        ),
        201,
    )
    .await;
    let viaje_id = creado["viaje"]["id"].as_i64().unwrap();
    assert_eq!(creado["viaje"]["folio"], "TN-UNION");

    // El mismo editor crea el enlace público de ese viaje (19).
    let enlace = crear(
        &api,
        EVA_EDITOR,
        viaje_id,
        77,
        json!({"mostrar_mapa": true, "mostrar_horarios": true, "mostrar_operador": true}),
    )
    .await;
    let clave = token(&enlace);
    assert_eq!(clave.len(), 43, "{enlace}");

    // La vista pública abre sin sesión y muestra el viaje del portal.
    let respuesta = abrir(&api, clave).await;
    assert_eq!(respuesta.estado, 200, "{}", respuesta.texto);
    let vista = respuesta.json();
    assert_eq!(vista["folio"], "TN-UNION");
    assert_eq!(vista["tramos"].as_array().unwrap().len(), 1);
    assert!(
        vista["operador"].as_str().is_some_and(|n| !n.is_empty()),
        "{vista}"
    );
    assert!(vista["tramos"][0]["horarios"].is_object(), "{vista}");

    // Ni el token ni claves internas salen en la respuesta pública.
    assert!(!respuesta.texto.contains(clave), "{}", respuesta.texto);
    assert!(
        !respuesta.texto.contains("token_hash"),
        "{}",
        respuesta.texto
    );
}
