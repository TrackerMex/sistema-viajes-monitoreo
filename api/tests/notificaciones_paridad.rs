//! R12. El PHP detectaba en la lectura. Aquí el detector corre una sola vez
//! antes de los cuatro GET. Los errores conservan el estado HTTP y cambian
//! success/message por error.code: sin_sesion o sin_permiso (sin_acceso
//! correspondería a una sesión sin vínculo o rol efectivo).
#![allow(clippy::unwrap_used)]

mod comun;

use axum::http::Method;
use comun::{
    inventario,
    lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, escenario},
    maria::FECHA_ANCLA,
};
use serde_json::{Value, json};
use sqlx::{Executor, PgPool};
use std::time::{Duration, UNIX_EPOCH};
use tracker_api::casos::notificaciones::detectar_planificaciones;

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_cuatro_fotos_de_planificaciones(pool: PgPool) {
    escenario(&pool).await;
    pool.execute("SELECT tracker_cambiar_fase(true, 'corte')")
        .await
        .unwrap();
    let ahora = UNIX_EPOCH + Duration::from_secs(FECHA_ANCLA.unsigned_abs());
    assert_eq!(detectar_planificaciones(&pool, ahora).await.unwrap(), 3);
    let api = Api::nueva(pool).await;
    let carpeta = inventario::raiz()
        .join("api/tests/fixtures/paridad/bitacora/src/notificaciones/planificaciones/GET");
    for (caso, usuario, codigo) in [
        ("admin", Some(ADMIN), ""),
        ("editor-un-cliente", Some(EDITOR_BAJIO), "sin_permiso"),
        ("lector-un-cliente", Some(LECTOR_BAJIO), "sin_permiso"),
        ("sin-sesion", None, "sin_sesion"),
    ] {
        let foto: Value =
            serde_json::from_slice(&std::fs::read(carpeta.join(format!("{caso}.json"))).unwrap())
                .unwrap();
        let token = usuario.map(|id| api.token_de(id, true));
        let respuesta = api
            .pedir(
                Method::GET,
                "/api/v2/notificaciones/planificaciones",
                token.as_deref(),
            )
            .await;
        assert_eq!(
            respuesta.estado.as_u16(),
            foto["respuesta"]["estado"].as_u64().unwrap() as u16,
            "{caso}"
        );
        if !codigo.is_empty() {
            assert_eq!(respuesta.error().0, codigo, "{caso}");
            continue;
        }
        let php = &foto["respuesta"]["cuerpo"];
        let mut lotes = php["data"].clone();
        for lote in lotes.as_array_mut().unwrap() {
            lote["registrado_at"] = json!(format!(
                "{}-06:00",
                lote["registrado_at"].as_str().unwrap().replace(' ', "T")
            ));
        }
        assert_eq!(
            respuesta.json(),
            json!({
                "notificaciones": lotes, "no_leidas": php["no_leidas"], "solo_lectura": false
            })
        );
    }
}
