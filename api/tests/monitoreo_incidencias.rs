//! R17–R21. Las dos fuentes de PHP conservan identidad e historial independientes.
#![allow(clippy::expect_used, clippy::unwrap_used)]
mod comun;

use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, header},
};
use comun::{
    importador::{correr_bien, filas},
    lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, escenario},
    maria::{self, BaseMaria},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use tracker_api::importador::Modo;

const COLA: &str = "/api/v2/incidencias";
const DETALLE: &str = "/api/v2/viajes/5";
const ALTA: &str = "/api/v2/viajes/5/tramos/12/incidencias";

async fn preparar(pool: &PgPool) -> Api {
    escenario(pool).await;
    sqlx::query("SELECT tracker_cambiar_fase(true,'prueba de incidencias')")
        .execute(pool)
        .await
        .unwrap();
    Api::nueva(pool.clone()).await
}

async fn guardar(
    api: &Api,
    ruta: &str,
    fila: &Value,
    clave: u64,
    cuerpo: Value,
    esperado: u16,
) -> Value {
    let req = Request::builder()
        .method(if ruta.ends_with("/estado") {
            Method::PUT
        } else {
            Method::POST
        })
        .uri(ruta)
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(MONITORISTA, true)),
        )
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::IF_MATCH,
            format!(r#""{}""#, fila["version"].as_str().unwrap()),
        )
        .header(
            "Idempotency-Key",
            format!("00000000-0000-4000-8000-{clave:012x}"),
        )
        .body(Body::from(cuerpo.to_string()))
        .unwrap();
    let (partes, body) = api.app.clone().oneshot(req).await.unwrap().into_parts();
    let respuesta: Value =
        serde_json::from_slice(&to_bytes(body, usize::MAX).await.unwrap()).unwrap();
    assert_eq!(partes.status, esperado, "{ruta} {respuesta}");
    assert!(
        partes.headers[header::CACHE_CONTROL]
            .to_str()
            .unwrap()
            .contains("no-store")
    );
    respuesta
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_importar_dos_veces_sin_materializar_ni_inventar_historial(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let base = BaseMaria::en_fecha_ancla(maria::CON_ESCENARIO).await;
    let mut primera = None;
    for modo in [
        Modo::Completo,
        Modo::Completo,
        Modo::Incremental,
        Modo::Incremental,
    ] {
        correr_bien(modo, &pool, &base).await;
        let viaje = api.ok(COLA, ADMIN).await;
        let seguimiento = api.ok(&format!("{COLA}?origen=seguimiento"), ADMIN).await;
        for cola in [&viaje, &seguimiento] {
            assert!(cola["total"].as_i64().unwrap() > 0);
            for fila in cola["incidencias"].as_array().unwrap() {
                assert_eq!(fila["estado"], "abierta");
                assert_eq!(fila["importada"], true);
            }
        }
        let datos = (viaje, seguimiento);
        assert_eq!(&datos, primera.get_or_insert_with(|| datos.clone()));
        assert_eq!(filas(&pool, "bitacora_eventos").await, 0);
        assert_eq!(filas(&pool, "estados_incidencia").await, 0);
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_alta_valida_fecha_autor_y_tramo_abierto_sin_duplicar(pool: PgPool) {
    let api = preparar(&pool).await;
    let viaje = &api.ok(DETALLE, ADMIN).await["viaje"];
    let alta = json!({"tipo":" Retén ","fecha":"2026-12-11T21:00:00Z","notas":" control "});
    for (k, v) in [
        ("tipo", json!(" ")),
        ("fecha", json!("2026-02-30T12:00:00Z")),
        ("severidad", json!("leve")),
        ("severidad", Value::Null),
        ("creado_por", json!(1)),
        ("direccion", json!("á".repeat(256))),
        ("notas", json!("x".repeat(4001))),
    ] {
        let mut invalida = alta.clone();
        invalida[k] = v;
        guardar(&api, ALTA, viaje, 1, invalida, 400).await;
    }
    guardar(
        &api,
        "/api/v2/viajes/5/tramos/7/incidencias",
        viaje,
        2,
        alta.clone(),
        404,
    )
    .await;
    let cerrada = api.ok("/api/v2/viajes/3", ADMIN).await;
    guardar(
        &api,
        "/api/v2/viajes/3/tramos/7/incidencias",
        &cerrada["viaje"],
        2,
        alta.clone(),
        409,
    )
    .await;
    let resultado = guardar(&api, ALTA, viaje, 3, alta.clone(), 201).await;
    assert_eq!(
        resultado,
        guardar(&api, ALTA, viaje, 3, alta.clone(), 201).await
    );
    guardar(&api, ALTA, viaje, 4, alta, 409).await;
    let detalle = api.ok(DETALLE, ADMIN).await;
    let filas = &detalle["viaje"]["tramos"][0]["incidencias"];
    assert_eq!(filas[0], viaje["tramos"][0]["incidencias"][0]);
    let nueva = &filas[1];
    assert_eq!(nueva["id"], resultado["id"]);
    assert_eq!(nueva["estado"], "abierta");
    assert_eq!(nueva["tipo"], "Retén");
    assert_eq!(nueva["fecha"], "2026-12-11T15:00:00-06:00");
    assert_eq!(nueva["severidad"], "media");
    assert_eq!(nueva["importada"], false);
    let autor: i64 = sqlx::query_scalar("SELECT creado_por FROM viaje_incidencias WHERE id=$1")
        .bind(nueva["id"].as_i64().unwrap())
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(autor, MONITORISTA);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_r21_separar_origenes_con_el_mismo_id_y_avanzar_aun_cerrado(pool: PgPool) {
    let api = preparar(&pool).await;
    sqlx::raw_sql(
        "UPDATE viaje_tramos SET estado='completado' WHERE id=12;
      INSERT INTO seguimiento_incidencias (id,seguimiento_id,tipo) VALUES (3,2,'Mismo id')",
    )
    .execute(&pool)
    .await
    .unwrap();
    for origen in ["viaje", "seguimiento"] {
        let ruta = format!("{COLA}/{origen}/3/estado");
        let lista = format!("{COLA}?origen={origen}");
        let inicial = api.ok(&lista, ADMIN).await;
        let fila = inicial["incidencias"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["id"] == 3)
            .unwrap();
        let n = inicial["total"].as_i64().unwrap();
        assert_eq!(fila["estado"], "abierta");
        let avance = json!({"estado":"en_seguimiento"});
        let fin = json!({"estado":"resuelta"});
        let clave = if origen == "viaje" { 100 } else { 200 };
        guardar(&api, &ruta, fila, clave, fin.clone(), 409).await;
        let paso = guardar(&api, &ruta, fila, clave, avance.clone(), 200).await;
        assert_eq!(
            paso,
            guardar(&api, &ruta, fila, clave, avance.clone(), 200).await
        );
        guardar(&api, &ruta, fila, clave + 1, fin.clone(), 409).await;
        guardar(&api, &ruta, &paso, clave + 1, avance, 409).await;
        guardar(
            &api,
            &ruta,
            &paso,
            clave + 1,
            json!({"estado":"abierta"}),
            409,
        )
        .await;
        let intermedia = api
            .ok(&format!("{lista}&estado=en_seguimiento"), ADMIN)
            .await;
        assert_eq!(intermedia["total"], 1);
        assert_eq!(intermedia["incidencias"][0]["importada"], true);
        let resuelta = guardar(&api, &ruta, &paso, clave + 1, fin.clone(), 200).await;
        guardar(&api, &ruta, &resuelta, clave + 2, fin, 409).await;
        for (filtro, total) in [
            ("activas", n - 1),
            ("abiertas", n - 1),
            ("en_seguimiento", 0),
            ("resueltas", 1),
            ("todas", n),
        ] {
            let pagina = api
                .ok(&format!("{lista}&estado={filtro}&limite=1&pagina=2"), ADMIN)
                .await;
            assert_eq!(pagina["total"], total);
            assert_eq!(pagina["activas"], n - 1);
            assert_eq!(
                pagina["incidencias"].as_array().unwrap().len(),
                usize::from(total >= 2)
            );
        }
    }
    assert_eq!(filas(&pool, "bitacora_eventos").await, 4);
    assert_eq!(
        api.ok("/api/v2/kpis/hoy", ADMIN).await["incidencias"]["alta"],
        1
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r20_r21_anular_con_motivo_conserva_original_y_quita_de_lecturas(pool: PgPool) {
    let api = preparar(&pool).await;
    let viaje = &api.ok(DETALLE, ADMIN).await["viaje"];
    let incidencia = &viaje["tramos"][0]["incidencias"][0];
    let ruta = format!("{COLA}/viaje/3/anulaciones");
    guardar(&api, &ruta, incidencia, 1, json!({"motivo":" "}), 400).await;
    let motivo = json!({"motivo":"Duplicada"});
    let resultado = guardar(&api, &ruta, incidencia, 1, motivo.clone(), 201).await;
    assert_eq!(
        resultado,
        guardar(&api, &ruta, incidencia, 1, motivo, 201).await
    );
    guardar(
        &api,
        &format!("{COLA}/viaje/3/estado"),
        &resultado,
        2,
        json!({"estado":"en_seguimiento"}),
        409,
    )
    .await;
    for usuario in [ADMIN, LECTOR_BAJIO, EDITOR_BAJIO] {
        let detalle = api.ok(DETALLE, usuario).await;
        assert_eq!(detalle["viaje"]["tramos"][0]["incidencias"], json!([]));
        assert_eq!(detalle["viaje"]["con_incidencias"], false);
        assert_eq!(
            api.ok("/api/v2/kpis/hoy", usuario).await["incidencias"]["alta"],
            0
        );
        let filtrado = api
            .ok(
                "/api/v2/viajes?con_incidencias=true&orden=incidencias",
                usuario,
            )
            .await;
        assert!(
            filtrado["viajes"]
                .as_array()
                .unwrap()
                .iter()
                .all(|v| v["id"] != 5)
        );
    }
    let texto: String =
        sqlx::query_scalar("SELECT motivo FROM bitacora_eventos WHERE entidad_id=3")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(texto, "Duplicada");
    assert_eq!(filas(&pool, "viaje_incidencias").await, 3);
    let todas = api.ok(&format!("{COLA}?estado=todas"), ADMIN).await;
    assert!(
        todas["incidencias"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["id"] != 3)
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_r3_r21_acceso_solo_monitoreo_y_papelera(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    for u in [LECTOR_BAJIO, EDITOR_BAJIO] {
        assert_eq!(api.get(COLA, u).await.estado, 403);
    }
    for (metodo, ruta) in [
        (Method::POST, ALTA),
        (Method::POST, "/api/v2/incidencias/viaje/3/anulaciones"),
        (Method::PUT, "/api/v2/incidencias/seguimiento/2/estado"),
    ] {
        for (u, codigo) in [(ADMIN, 503), (EDITOR_BAJIO, 403), (LECTOR_BAJIO, 403)] {
            assert_eq!(
                api.pedir(metodo.clone(), ruta, Some(&api.token_de(u, true)))
                    .await
                    .estado,
                codigo
            );
        }
    }
    sqlx::raw_sql(
        "UPDATE despachos SET eliminado_at=now() WHERE id=6;
        UPDATE viaje_tramos SET eliminado_at=now() WHERE id=12",
    )
    .execute(&pool)
    .await
    .unwrap();
    for (origen, id) in [("viaje", 3), ("seguimiento", 2)] {
        let pagina = api.ok(&format!("{COLA}?origen={origen}"), ADMIN).await;
        assert!(
            pagina["incidencias"]
                .as_array()
                .unwrap()
                .iter()
                .all(|i| i["id"] != id)
        );
    }
}

#[test]
fn r21_r44_openapi_filtros_y_rutas_con_version_de_incidencia() {
    let documento = tracker_api::routes::openapi::documento_en_json().unwrap();
    let api: Value = serde_json::from_str(&documento).unwrap();
    let componentes = &api["components"]["schemas"];
    assert_eq!(
        componentes["OrigenIncidencia"]["enum"],
        json!(["viaje", "seguimiento"])
    );
    assert_eq!(
        componentes["EstadoIncidencia"]["enum"],
        json!(["abierta", "en_seguimiento", "resuelta"])
    );
    assert_eq!(
        componentes["FiltroIncidencias"]["enum"],
        json!([
            "activas",
            "abiertas",
            "en_seguimiento",
            "resueltas",
            "todas"
        ])
    );
    for (ruta, metodo) in [
        ("/api/v2/viajes/{id}/tramos/{tramo_id}/incidencias", "post"),
        ("/api/v2/incidencias/{origen}/{incidencia_id}/estado", "put"),
        (
            "/api/v2/incidencias/{origen}/{incidencia_id}/anulaciones",
            "post",
        ),
    ] {
        let op = &api["paths"][ruta][metodo];
        for cabecera in ["If-Match", "Idempotency-Key"] {
            assert!(
                op["parameters"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|p| p["name"] == cabecera && p["required"] == true)
            );
        }
        for estado in [
            "400", "401", "403", "404", "409", "413", "415", "500", "503",
        ] {
            assert!(op["responses"][estado].is_object(), "{ruta} {estado}");
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_r4_r17_rls_mismo_id_respeta_cliente_del_origen_y_prohibe_escritura(pool: PgPool) {
    use tracker_api::{
        db::sesion::transaccion_de_usuario,
        domain::roles::{Rol, Usuario},
    };
    let _api = preparar(&pool).await;
    sqlx::raw_sql(
        "INSERT INTO estados_incidencia(origen,incidencia_id,importada)
         SELECT 'viaje',id,true FROM viaje_incidencias UNION ALL
         SELECT 'seguimiento',id,true FROM seguimiento_incidencias",
    )
    .execute(&pool)
    .await
    .unwrap();
    for (id, rol) in [
        (LECTOR_BAJIO, Rol::ClienteLector),
        (EDITOR_BAJIO, Rol::ClienteEditor),
    ] {
        let usuario = Usuario {
            id,
            rol,
            clientes: vec![2],
        };
        let mut tx = transaccion_de_usuario(&pool, &usuario).await.unwrap();
        let vistos: Vec<(String, i64)> = sqlx::query_as(
            "SELECT origen,incidencia_id FROM estados_incidencia ORDER BY origen,incidencia_id",
        )
        .fetch_all(tx.conexion())
        .await
        .unwrap();
        assert_eq!(
            vistos,
            vec![
                ("seguimiento".into(), 2),
                ("viaje".into(), 2),
                ("viaje".into(), 3)
            ]
        );
        let filas = sqlx::query("UPDATE estados_incidencia SET anulada=true")
            .execute(tx.conexion())
            .await
            .unwrap()
            .rows_affected();
        assert_eq!(filas, 0);
        let error = sqlx::query(
            "INSERT INTO viaje_incidencias(viaje_id,tramo_id,tipo,fecha,creado_por)
                    VALUES(5,12,'No autorizado',now(),tracker_usuario_actual())",
        )
        .execute(tx.conexion())
        .await
        .unwrap_err();
        assert_eq!(
            error.as_database_error().unwrap().code().as_deref(),
            Some("42501")
        );
        tx.rollback().await.unwrap();
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_r20_r21_reintentos_simultaneos_de_anulacion_en_seguimiento(pool: PgPool) {
    let api = preparar(&pool).await;
    let seguimiento = api.ok("/api/v2/seguimiento?despachos=6", ADMIN).await;
    let fila = &seguimiento["seguimientos"][0]["incidencias"][0];
    let ruta = format!("{COLA}/seguimiento/2/anulaciones");
    let cuerpo = json!({"motivo":"Se capturó por duplicado."});
    let (a, b) = tokio::join!(
        guardar(&api, &ruta, fila, 1, cuerpo.clone(), 201),
        guardar(&api, &ruta, fila, 1, cuerpo.clone(), 201)
    );
    assert_eq!(a, b);
    guardar(&api, &ruta, fila, 1, json!({"motivo":"Distinto"}), 409).await;
    guardar(&api, &ruta, &a, 2, cuerpo, 409).await;
    assert_eq!(filas(&pool, "bitacora_eventos").await, 1);
    assert_eq!(filas(&pool, "recibos_escritura").await, 1);
    assert_eq!(filas(&pool, "seguimiento_incidencias").await, 2);
    let auditoria: (String, Option<i64>, String) =
        sqlx::query_as("SELECT entidad,viaje_id,motivo FROM bitacora_eventos")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        auditoria,
        (
            "incidencia_seguimiento".into(),
            None,
            "Se capturó por duplicado.".into()
        )
    );
    for rol in [MONITORISTA, EDITOR_BAJIO, LECTOR_BAJIO] {
        let seguimiento = api.ok("/api/v2/seguimiento?despachos=6", rol).await;
        assert_eq!(seguimiento["seguimientos"][0]["incidencias"], json!([]));
    }
    let pagina = api
        .ok(&format!("{COLA}?origen=seguimiento&estado=todas"), ADMIN)
        .await;
    assert_eq!(pagina["total"], 1);
    assert_eq!(pagina["activas"], 1);
    assert_eq!(pagina["incidencias"][0]["id"], 1);
    let viaje = api.ok("/api/v2/viajes/3", ADMIN).await;
    assert_eq!(
        viaje["viaje"]["tramos"][1]["incidencias"][0]["estado"],
        "abierta"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r21_orden_por_instante_y_desempate_estable_en_todas_las_paginas(pool: PgPool) {
    let api = preparar(&pool).await;
    for invalido in [
        "estado=pendientes",
        "estado=activas&estado=todas",
        "limite=501",
        "pagina=0",
        "origen=despacho",
        "cliente=2",
    ] {
        assert_eq!(
            api.get(&format!("{COLA}?{invalido}"), ADMIN).await.estado,
            400
        );
    }
    sqlx::raw_sql(
        "INSERT INTO seguimiento_incidencias(id,seguimiento_id,tipo,fecha)
         VALUES (5,2,'Con fecha','2026-12-15T12:00:00-06:00'),
                (6,2,'Con fecha','2026-12-15T18:00:00Z'),
                (7,2,'Sin fecha',null)",
    )
    .execute(&pool)
    .await
    .unwrap();
    for (n, id) in [6, 5, 1, 2, 7].into_iter().enumerate() {
        let url = format!("{COLA}?origen=seguimiento&limite=1&pagina={}", n + 1);
        let pagina = api.ok(&url, MONITORISTA).await;
        assert_eq!(pagina["total"], 5);
        assert_eq!(pagina["activas"], 5);
        assert_eq!(pagina["incidencias"][0]["id"], id);
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_un_tramo_heredado_abierto_no_admite_altas_si_cerro_el_viaje(pool: PgPool) {
    use tracker_api::{
        db::sesion::transaccion_de_usuario,
        domain::roles::{Rol, Usuario},
    };
    let api = preparar(&pool).await;
    let usuario = Usuario {
        id: MONITORISTA,
        rol: Rol::Monitorista,
        clientes: vec![],
    };
    for estado in ["completado", "cancelado"] {
        sqlx::query("UPDATE viajes SET estado=$1::text::viajes_estado WHERE id=5")
            .bind(estado)
            .execute(&pool)
            .await
            .unwrap();
        let viaje = &api.ok(DETALLE, ADMIN).await["viaje"];
        assert_eq!(viaje["tramos"][1]["estado"], "pendiente");
        guardar(
            &api,
            "/api/v2/viajes/5/tramos/13/incidencias",
            viaje,
            44,
            json!({"tipo":"Retén","fecha":"2026-12-11T21:00:00Z"}),
            409,
        )
        .await;
        let mut tx = transaccion_de_usuario(&pool, &usuario).await.unwrap();
        let error = sqlx::query(
            "INSERT INTO viaje_incidencias(viaje_id,tramo_id,tipo,fecha,creado_por)
             VALUES(5,13,'Retén',now(),tracker_usuario_actual())",
        )
        .execute(tx.conexion())
        .await
        .unwrap_err();
        assert_eq!(
            error.as_database_error().unwrap().code().as_deref(),
            Some("42501")
        );
        tx.rollback().await.unwrap();
    }
    assert_eq!(filas(&pool, "viaje_incidencias").await, 3);
    assert_eq!(filas(&pool, "bitacora_eventos").await, 0);
    assert_eq!(filas(&pool, "recibos_escritura").await, 0);
}
