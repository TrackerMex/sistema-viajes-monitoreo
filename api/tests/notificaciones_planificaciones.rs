#![allow(clippy::unwrap_used)]

mod comun;
use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, header},
};
use comun::{
    lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA},
    maria::FECHA_ANCLA,
};
use serde_json::{Value, json};
use sqlx::{Executor, PgPool};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tower::ServiceExt;

use tracker_api::casos::notificaciones::detectar_planificaciones;
use tracker_api::routes::openapi::documento_en_json;

const RUTA: &str = "/api/v2/notificaciones/planificaciones";
const MARCAS: [&str; 3] = ["marcar-leida", "marcar-leidas", "marcar-todas"];

#[test]
fn r4_r5_r6_r7_contrato_del_listado_y_las_marcas() {
    let doc: serde_json::Value = serde_json::from_str(&documento_en_json().unwrap()).unwrap();
    for operacion in std::iter::once(&doc["paths"][RUTA]["get"]).chain(
        MARCAS
            .iter()
            .map(|m| &doc["paths"][format!("{RUTA}/{m}")]["post"]),
    ) {
        assert_eq!(
            operacion["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
            "#/components/schemas/ListaPlanificaciones"
        );
        assert!(operacion["responses"]["403"].is_object());
        assert!(operacion["responses"]["503"].is_object());
    }
    assert_eq!(
        doc["components"]["schemas"]["ListaPlanificaciones"]["properties"]["notificaciones"]["items"]
            ["$ref"],
        "#/components/schemas/LotePlanificacion"
    );
}

fn ahora() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(FECHA_ANCLA.unsigned_abs())
}

async fn sembrar(pool: &PgPool) {
    pool.execute(
        "INSERT INTO clientes(id,nombre,slug,activo) VALUES
          (1,'Norte','norte',true),(2,'Bajío','bajio',true),(3,'Inactivo','inactivo',false);
         INSERT INTO unidades(id,cliente_id,economico) SELECT id,id,'U1' FROM clientes;
         INSERT INTO usuarios(id,email,password_hash,nombre,role) VALUES
          (1,'a@example.com','x','Admin','admin'),(2,'m@example.com','x','GEO','editor'),
          (4,'l@example.com','x','  Lector  ','lector'),(5,' e@example.com ','x','  ','editor'),
          (6,'otro@example.com','x','Otro','editor'),(7,'anterior@example.com','x','Anterior','admin');
         INSERT INTO usuario_clientes(usuario_id,cliente_id) VALUES (4,2),(5,2);
         INSERT INTO decisiones_rol(usuario_id,rol,rol_legacy_al_decidir,decidido_por) VALUES
          (1,'admin','admin','Prueba'),(2,'monitorista','editor','Prueba'),
          (5,'cliente_editor','editor','Prueba'),(6,'admin','editor','Prueba');
         INSERT INTO vinculos_clerk(usuario_id,clerk_user_id)
           SELECT id,'user_escenario'||id FROM usuarios;
         INSERT INTO notificaciones_estado(clave,valor) VALUES ('planificacion_baseline_viaje_id',0);"
    ).await.unwrap();
}

async fn corte(pool: &PgPool) {
    pool.execute("SELECT tracker_cambiar_fase(true, 'prueba')")
        .await
        .unwrap();
}

async fn lotes(pool: &PgPool, cantidad: i64) {
    sqlx::query(
        "INSERT INTO notificaciones(id,tipo,cliente_id,creador_usuario_id,lote_fecha,total_viajes,registrado_at)
         SELECT n,'planificacion_registrada',2,n,'2026-12-11',3,'2026-12-11 12:00-06'
           FROM generate_series(1,$1::bigint) n"
    ).bind(cantidad).execute(pool).await.unwrap();
}

fn denegado(error: sqlx::Error) {
    assert_eq!(
        error.as_database_error().unwrap().code().as_deref(),
        Some("42501")
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_rls_solo_monitoreo_y_solo_la_lectura_propia(pool: PgPool) {
    sembrar(&pool).await;
    corte(&pool).await;
    lotes(&pool, 2).await;
    for (actor, destino) in [
        (ADMIN, ADMIN),
        (MONITORISTA, MONITORISTA),
        (ADMIN, MONITORISTA),
        (EDITOR_BAJIO, EDITOR_BAJIO),
        (LECTOR_BAJIO, LECTOR_BAJIO),
    ] {
        let mut tx = pool.begin().await.unwrap();
        tx.execute("SET LOCAL ROLE tracker_app").await.unwrap();
        sqlx::query("SELECT set_config('tracker.usuario_id',$1,true)")
            .bind(actor.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        let intento = sqlx::query(
            "INSERT INTO notificacion_lecturas(usuario_id,notificacion_id) VALUES ($1,1)",
        )
        .bind(destino)
        .execute(&mut *tx)
        .await;
        if actor == destino && [ADMIN, MONITORISTA].contains(&actor) {
            intento.unwrap();
            assert_eq!(
                tx.execute("UPDATE notificacion_lecturas SET viajes_leidos=1")
                    .await
                    .unwrap()
                    .rows_affected(),
                1
            );
            denegado(
                tx.execute("UPDATE notificacion_lecturas SET usuario_id=4")
                    .await
                    .unwrap_err(),
            );
        } else {
            denegado(intento.unwrap_err());
        }
        tx.rollback().await.unwrap();
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_insert_en_notificacion_lecturas_exige_capacidad_encendida(pool: PgPool) {
    sembrar(&pool).await;
    lotes(&pool, 1).await;
    let mut tx = pool.begin().await.unwrap();
    tx.execute("SET LOCAL ROLE tracker_app").await.unwrap();
    sqlx::query("SELECT set_config('tracker.usuario_id',$1,true)")
        .bind(ADMIN.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    denegado(
        tx.execute("INSERT INTO notificacion_lecturas(usuario_id,notificacion_id) VALUES (1,1)")
            .await
            .unwrap_err(),
    );
    tx.rollback().await.unwrap();
}

#[tokio::test]
async fn r11_casos_de_uso_rechazan_clientes_antes_de_abrir_transaccion() {
    use comun::clerk::pool_sin_base;
    use tracker_api::{
        casos::notificaciones::{Marca, listar_planificaciones, marcar_lectura},
        domain::roles::{Rol, Usuario},
        error::AppError,
    };
    let pool = pool_sin_base();
    pool.close().await;
    for rol in [Rol::ClienteEditor, Rol::ClienteLector] {
        let usuario = Usuario {
            id: EDITOR_BAJIO,
            rol,
            clientes: vec![1],
        };
        assert!(matches!(
            listar_planificaciones(&pool, &usuario, std::time::SystemTime::now()).await,
            Err(AppError::SinPermiso)
        ));
        assert!(matches!(
            marcar_lectura(&pool, &usuario, Marca::Una(1), std::time::SystemTime::now()).await,
            Err(AppError::SinPermiso)
        ));
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_servicio_solo_puede_ejecutar_la_pasada(pool: PgPool) {
    sembrar(&pool).await;
    corte(&pool).await;
    pool.execute("INSERT INTO viajes(id,cliente_id,unidad_id,folio,fecha_inicio) VALUES(1,2,2,'B','2026-12-11')").await.unwrap();
    for sentencia in [
        "INSERT INTO notificaciones_estado(clave,valor) VALUES ('otra',1)",
        "UPDATE notificaciones_estado SET valor=10",
        "INSERT INTO notificaciones(tipo,cliente_id,lote_fecha,registrado_at) VALUES ('planificacion_registrada',2,current_date,now())",
        "UPDATE notificaciones SET total_viajes=10",
        "INSERT INTO notificacion_viajes(viaje_id,notificacion_id) VALUES(1,1)",
        "UPDATE notificacion_viajes SET notificacion_id=2",
        "INSERT INTO notificacion_lecturas(usuario_id,notificacion_id) VALUES(1,1)",
    ] {
        let mut tx = pool.begin().await.unwrap();
        tx.execute("SET LOCAL ROLE tracker_servicio").await.unwrap();
        denegado(tx.execute(sentencia).await.unwrap_err());
        tx.rollback().await.unwrap();
    }
    let mut tx = pool.begin().await.unwrap();
    tx.execute("SET LOCAL ROLE tracker_servicio").await.unwrap();
    let total: i64 = sqlx::query_scalar("SELECT tracker_detectar_planificaciones(now())")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(total, 1);
    tx.execute("SET LOCAL ROLE tracker_app").await.unwrap();
    denegado(
        tx.execute("SELECT tracker_detectar_planificaciones(now())")
            .await
            .unwrap_err(),
    );
}

async fn cantidad(pool: &PgPool, consulta: &'static str) -> i64 {
    sqlx::query_scalar(consulta).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_referencia_y_lotes_por_cliente_creador_y_dia_local(pool: PgPool) {
    sembrar(&pool).await;
    corte(&pool).await;
    pool.execute("DELETE FROM notificaciones_estado;
        INSERT INTO viajes(id,cliente_id,unidad_id,folio,fecha_inicio) VALUES (10,1,1,'H','2026-12-01')").await.unwrap();
    assert_eq!(detectar_planificaciones(&pool, ahora()).await.unwrap(), 0);
    assert_eq!(
        cantidad(&pool, "SELECT valor FROM notificaciones_estado").await,
        10
    );
    pool.execute(
        "INSERT INTO viajes(id,cliente_id,unidad_id,folio,created_by_usuario_id,fecha_inicio,fecha_fin,created_at,eliminado_at) VALUES
        (11,2,2,'A',5,'2026-12-12',NULL,'2026-12-11 05:59Z',NULL),
        (12,2,2,'B',5,'2026-12-13','2026-12-16','2026-12-11 06:00Z',NULL),
        (13,2,2,'C',5,'2026-12-10',NULL,'2026-12-12 08:00Z',NULL),
        (14,2,2,'D',NULL,'2026-12-11',NULL,'2026-12-11 10:00Z',NULL),
        (15,1,1,'E',NULL,'2026-12-11',NULL,'2026-12-11 10:00Z',NULL),
        (16,3,3,'F',NULL,'2026-12-11',NULL,now(),NULL),
        (17,2,2,'G',2,'2026-12-11',NULL,now(),NULL),
        (18,2,2,'I',6,'2026-12-11',NULL,now(),NULL),
        (19,2,2,'J',7,'2026-12-11',NULL,now(),NULL),
        (20,2,2,'K',5,'2026-12-11',NULL,now(),now())"
    ).await.unwrap();
    assert_eq!(detectar_planificaciones(&pool, ahora()).await.unwrap(), 5);
    assert_eq!(
        cantidad(&pool, "SELECT count(*) FROM notificaciones").await,
        4
    );
    assert_eq!(
        cantidad(
            &pool,
            "SELECT count(*) FROM notificaciones WHERE creador_usuario_id=0"
        )
        .await,
        2
    );
    assert_eq!(
        cantidad(
            &pool,
            "SELECT count(*) FROM notificaciones WHERE lote_fecha='2026-12-10'"
        )
        .await,
        1
    );
    assert_eq!(
        cantidad(
            &pool,
            "SELECT ultimo_viaje_id FROM notificaciones WHERE total_viajes=2
        AND cliente_id=2 AND creador_usuario_id=5 AND lote_fecha='2026-12-11'
        AND fecha_viaje_desde='2026-12-10' AND fecha_viaje_hasta='2026-12-16'
        AND registrado_at='2026-12-11 12:00-06'"
        )
        .await,
        13
    );
    assert_eq!(
        cantidad(&pool, "SELECT valor FROM notificaciones_estado").await,
        10
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_r2_tope_margen_y_sin_doble_conteo(pool: PgPool) {
    sembrar(&pool).await;
    corte(&pool).await;
    pool.execute(
        "INSERT INTO viajes(id,cliente_id,unidad_id,folio,fecha_inicio,created_at)
        SELECT n,1,1,n::text,'2026-12-10','2026-12-11 11:00-06' FROM generate_series(10001,12001) n",
    )
    .await
    .unwrap();
    assert_eq!(
        detectar_planificaciones(&pool, ahora()).await.unwrap(),
        2000
    );
    assert_eq!(
        cantidad(&pool, "SELECT max(viaje_id) FROM notificacion_viajes").await,
        12000
    );
    pool.execute(
        "INSERT INTO viajes(id,cliente_id,unidad_id,folio,fecha_inicio,created_at)
        SELECT n,1,1,n::text,'2026-12-09','2026-12-11 10:00-06' FROM generate_series(2000,2001) n",
    )
    .await
    .unwrap();
    assert_eq!(detectar_planificaciones(&pool, ahora()).await.unwrap(), 2);
    assert_eq!(detectar_planificaciones(&pool, ahora()).await.unwrap(), 0);
    assert_eq!(
        cantidad(
            &pool,
            "SELECT total_viajes FROM notificaciones WHERE ultimo_viaje_id=12001
        AND fecha_viaje_desde='2026-12-09' AND fecha_viaje_hasta='2026-12-10'
        AND registrado_at='2026-12-11 11:00-06'"
        )
        .await,
        2002
    );
    assert_eq!(
        cantidad(
            &pool,
            "SELECT count(*) FROM notificacion_viajes WHERE viaje_id=2000"
        )
        .await,
        0
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_r2_margen_diez_mil_cubre_lote_grande_confirmado_tarde(pool: PgPool) {
    sembrar(&pool).await;
    corte(&pool).await;
    let mut tx_lote = pool.begin().await.unwrap();
    tx_lote
        .execute(
            "INSERT INTO viajes(id,cliente_id,unidad_id,folio,fecha_inicio,created_at)
             SELECT n,1,1,'L'||n,'2026-12-10','2026-12-11 10:00-06'
             FROM generate_series(1,2000) n",
        )
        .await
        .unwrap();

    pool.execute(
        "INSERT INTO viajes(id,cliente_id,unidad_id,folio,fecha_inicio,created_at)
         VALUES (2001,1,1,'P2001','2026-12-10','2026-12-11 11:00-06')",
    )
    .await
    .unwrap();
    assert_eq!(detectar_planificaciones(&pool, ahora()).await.unwrap(), 1);

    tx_lote.commit().await.unwrap();
    assert_eq!(
        detectar_planificaciones(&pool, ahora()).await.unwrap(),
        2000
    );
    assert_eq!(
        cantidad(&pool, "SELECT total_viajes FROM notificaciones").await,
        2001
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_pasada_simultanea_se_omite_sin_esperar(pool: PgPool) {
    sembrar(&pool).await;
    corte(&pool).await;
    pool.execute("INSERT INTO viajes(id,cliente_id,unidad_id,folio,fecha_inicio) VALUES (1,1,1,'A','2026-12-11')").await.unwrap();
    let mut primera = pool.begin().await.unwrap();
    // La primera pasada ya agrupó, pero aún no confirma. La segunda no la ve.
    primera
        .execute("SELECT tracker_detectar_planificaciones(now())")
        .await
        .unwrap();
    let segunda = tokio::time::timeout(
        Duration::from_secs(2),
        detectar_planificaciones(&pool, ahora()),
    )
    .await
    .unwrap();
    assert_eq!(segunda.unwrap(), 0);
    primera.commit().await.unwrap();
    assert_eq!(detectar_planificaciones(&pool, ahora()).await.unwrap(), 0);
    assert_eq!(
        cantidad(&pool, "SELECT total_viajes FROM notificaciones").await,
        1
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_error_revierte_el_lote_y_la_siguiente_pasada_reintenta(pool: PgPool) {
    sembrar(&pool).await;
    corte(&pool).await;
    pool.execute("INSERT INTO viajes(id,cliente_id,unidad_id,folio,fecha_inicio) VALUES (1,1,1,'A','2026-12-11');
        ALTER TABLE notificacion_viajes ADD CONSTRAINT falla CHECK (viaje_id<>1)").await.unwrap();
    let (trazas, _guarda) = comun::clerk::capturar_trazas();
    tracker_api::casos::notificaciones::pasada_periodica(&pool, ahora()).await;
    assert!(
        trazas
            .texto()
            .contains("falló la detección de planificaciones")
    );
    assert_eq!(
        cantidad(&pool, "SELECT count(*) FROM notificaciones").await,
        0
    );
    pool.execute("ALTER TABLE notificacion_viajes DROP CONSTRAINT falla")
        .await
        .unwrap();
    tracker_api::casos::notificaciones::pasada_periodica(&pool, ahora()).await;
    assert_eq!(
        cantidad(&pool, "SELECT total_viajes FROM notificaciones").await,
        1
    );
}

async fn post(api: &Api, marca: &str, actor: i64, datos: Value, esperado: u16) -> Value {
    let peticion = Request::post(format!("{RUTA}/{marca}"))
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(actor, true)),
        )
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(datos.to_string()))
        .unwrap();
    let respuesta = api.app.clone().oneshot(peticion).await.unwrap();
    assert_eq!(respuesta.headers()[header::CACHE_CONTROL], "no-store");
    let estado = respuesta.status();
    let cuerpo: Value =
        serde_json::from_slice(&to_bytes(respuesta.into_body(), 65536).await.unwrap()).unwrap();
    assert_eq!(estado.as_u16(), esperado, "{marca}: {cuerpo}");
    if esperado == 400 {
        assert_eq!(cuerpo["error"]["code"], "datos_invalidos");
    }
    cuerpo
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_get_repetido_no_inicializa_ni_detecta(pool: PgPool) {
    sembrar(&pool).await;
    corte(&pool).await;
    pool.execute("DELETE FROM notificaciones_estado;
        INSERT INTO viajes(id,cliente_id,unidad_id,folio,fecha_inicio) VALUES(1,1,1,'A','2026-12-11')").await.unwrap();
    let api = Api::nueva(pool.clone()).await;
    let vacio = json!({"notificaciones":[],"no_leidas":0,"solo_lectura":false});
    assert_eq!(api.ok(RUTA, ADMIN).await, vacio);
    assert_eq!(
        cantidad(&pool, "SELECT count(*) FROM notificaciones_estado").await,
        0
    );
    pool.execute("INSERT INTO notificaciones_estado(clave,valor) VALUES('planificacion_baseline_viaje_id',0)").await.unwrap();
    for _ in 0..2 {
        assert_eq!(api.ok(RUTA, ADMIN).await, vacio);
    }
    assert_eq!(
        cantidad(&pool, "SELECT valor FROM notificaciones_estado").await,
        0
    );
    assert_eq!(
        cantidad(&pool, "SELECT count(*) FROM notificacion_viajes").await,
        0
    );
    assert_eq!(
        cantidad(&pool, "SELECT count(*) FROM notificaciones").await,
        0
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_ventana_orden_limite_y_contador_completo(pool: PgPool) {
    sembrar(&pool).await;
    lotes(&pool, 35).await;
    pool.execute("UPDATE notificaciones SET tipo='otra' WHERE id=35;
        UPDATE notificaciones SET registrado_at='2026-11-27 11:59:59-06' WHERE id=34;
        UPDATE notificaciones SET registrado_at='2026-11-27 12:00-06' WHERE id=33;
        INSERT INTO notificacion_lecturas(usuario_id,notificacion_id,viajes_leidos) VALUES(2,32,4),(2,31,1)").await.unwrap();
    let api = Api::nueva(pool).await;
    let respuesta = api.get(RUTA, MONITORISTA).await;
    assert_eq!(respuesta.estado, 200);
    assert_eq!(respuesta.cabecera(header::CACHE_CONTROL), "no-store");
    let datos = respuesta.json();
    assert_eq!(datos["solo_lectura"], true);
    assert_eq!(datos["no_leidas"], 32);
    let filas = datos["notificaciones"].as_array().unwrap();
    assert_eq!(filas.len(), 30);
    assert_eq!(filas[0]["id"], 32);
    assert_eq!(filas[0]["leida"], true);
    assert_eq!(filas[0]["viajes_nuevos"], 0);
    assert_eq!(filas[0]["creador"], Value::Null);
    assert_eq!(filas[0]["registrado_at"], "2026-12-11T12:00:00-06:00");
    assert_eq!(filas[1]["viajes_nuevos"], 2);
    assert_eq!(filas[27]["creador"], "e@example.com");
    assert_eq!(filas[28]["creador"], "Lector");
    assert_eq!(filas[29]["id"], 3);
    assert_eq!(api.ok(RUTA, ADMIN).await["no_leidas"], 33);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_id_inexistente_y_actualizacion(pool: PgPool) {
    sembrar(&pool).await;
    corte(&pool).await;
    lotes(&pool, 1).await;
    let api = Api::nueva(pool.clone()).await;
    for invalido in [
        json!({}),
        json!({"id":0}),
        json!({"id":-1}),
        json!({"id":"1"}),
        json!({"id":1,"usuario_id":2}),
    ] {
        post(&api, MARCAS[0], ADMIN, invalido, 400).await;
    }
    let sin_cambio = post(&api, MARCAS[0], ADMIN, json!({"id":2}), 200).await;
    assert_eq!(sin_cambio["no_leidas"], 1);
    assert_eq!(
        cantidad(&pool, "SELECT count(*) FROM notificacion_lecturas").await,
        0
    );
    for _ in 0..2 {
        let datos = post(&api, MARCAS[0], ADMIN, json!({"id":1}), 200).await;
        assert_eq!(datos["no_leidas"], 0);
        assert_eq!(datos["solo_lectura"], false);
        assert_eq!(datos["notificaciones"][0]["leida"], true);
    }
    assert_eq!(
        cantidad(
            &pool,
            "SELECT viajes_leidos FROM notificacion_lecturas WHERE usuario_id=1
        AND leida_at='2026-12-11 12:00-06'"
        )
        .await,
        3
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_primeros_cien_positivos_y_duplicados(pool: PgPool) {
    sembrar(&pool).await;
    corte(&pool).await;
    lotes(&pool, 101).await;
    let api = Api::nueva(pool.clone()).await;
    for ids in [json!([]), json!([null, 0, -4, "2", true, 1.5]), json!(1)] {
        post(&api, MARCAS[1], MONITORISTA, json!({"ids":ids}), 400).await;
    }
    let mut ids = vec![json!(0), json!(-1), json!("1"), json!(null)];
    ids.extend((1..=101).map(Value::from));
    let datos = post(&api, MARCAS[1], MONITORISTA, json!({"ids":ids}), 200).await;
    assert_eq!(datos["no_leidas"], 1);
    assert_eq!(datos["notificaciones"][0]["leida"], false);
    let datos = post(
        &api,
        MARCAS[1],
        MONITORISTA,
        json!({"ids":[101,101,999]}),
        200,
    )
    .await;
    assert_eq!(datos["no_leidas"], 0);
    assert_eq!(
        cantidad(
            &pool,
            "SELECT count(*) FROM notificacion_lecturas WHERE usuario_id=2"
        )
        .await,
        101
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_todas_incluye_fuera_de_pagina_y_respeta_ventana_y_tipo(pool: PgPool) {
    sembrar(&pool).await;
    corte(&pool).await;
    lotes(&pool, 36).await;
    pool.execute(
        "UPDATE notificaciones SET registrado_at='2026-11-27 12:00-06' WHERE id=1;
        UPDATE notificaciones SET registrado_at='2026-11-27 11:59-06' WHERE id=2;
        UPDATE notificaciones SET tipo='otra' WHERE id=3",
    )
    .await
    .unwrap();
    let api = Api::nueva(pool.clone()).await;
    post(&api, MARCAS[2], ADMIN, json!({"ids":[]}), 400).await;
    let datos = post(&api, MARCAS[2], ADMIN, json!({}), 200).await;
    assert_eq!(datos["no_leidas"], 0);
    assert_eq!(
        cantidad(&pool, "SELECT count(*) FROM notificacion_lecturas").await,
        34
    );
    assert_eq!(
        cantidad(
            &pool,
            "SELECT count(*) FROM notificacion_lecturas WHERE notificacion_id IN (2,3)"
        )
        .await,
        0
    );
    let vacia = api
        .pedir(
            Method::POST,
            &format!("{RUTA}/{}", MARCAS[2]),
            Some(&api.token_de(MONITORISTA, true)),
        )
        .await;
    assert_eq!(vacia.estado, 200);
    assert_eq!(vacia.json()["no_leidas"], 0);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_reapertura_y_lecturas_independientes(pool: PgPool) {
    sembrar(&pool).await;
    corte(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    for n in 1..=2_i64 {
        sqlx::query(
            "INSERT INTO viajes(id,cliente_id,unidad_id,folio,fecha_inicio,created_at)
            VALUES ($1,2,2,$2,'2026-12-13','2026-12-11 09:00-06')",
        )
        .bind(n)
        .bind(n.to_string())
        .execute(&pool)
        .await
        .unwrap();
        assert_eq!(detectar_planificaciones(&pool, ahora()).await.unwrap(), 1);
        let datos = api.ok(RUTA, ADMIN).await;
        assert_eq!(datos["no_leidas"], 1);
        assert_eq!(datos["notificaciones"][0]["leida"], false);
        assert_eq!(datos["notificaciones"][0]["total_viajes"], n);
        assert_eq!(datos["notificaciones"][0]["viajes_nuevos"], 1);
        let leidas = post(&api, MARCAS[0], ADMIN, json!({"id":1}), 200).await;
        assert_eq!(leidas["no_leidas"], 0);
        assert_eq!(
            api.ok(RUTA, MONITORISTA).await["notificaciones"][0]["viajes_nuevos"],
            n
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_convivencia_o_fase_desconocida_bloquean_antes_del_cuerpo(pool: PgPool) {
    sembrar(&pool).await;
    lotes(&pool, 1).await;
    pool.execute("DELETE FROM notificaciones_estado")
        .await
        .unwrap();
    let api = Api::nueva(pool.clone()).await;
    for desconocida in [false, true] {
        if desconocida {
            pool.execute("DELETE FROM capacidad_escritura")
                .await
                .unwrap();
        }
        let (trazas, _guarda) = comun::clerk::capturar_trazas();
        assert_eq!(detectar_planificaciones(&pool, ahora()).await.unwrap(), 0);
        // Aun si la fase cambia después del extractor, la transacción la relee.
        use tracker_api::{
            casos::notificaciones::{Marca, marcar_lectura},
            domain::roles::{Rol, Usuario},
            error::AppError,
        };
        let actor = Usuario {
            id: ADMIN,
            rol: Rol::Admin,
            clientes: vec![],
        };
        assert!(matches!(
            marcar_lectura(&pool, &actor, Marca::Todas, ahora()).await,
            Err(AppError::SoloLecturaNotificaciones)
        ));
        assert_eq!(
            cantidad(&pool, "SELECT tracker_detectar_planificaciones(now())").await,
            0
        );
        let datos = api.ok(RUTA, ADMIN).await;
        assert_eq!(datos["solo_lectura"], true);
        assert_eq!(datos["no_leidas"], 1);
        for marca in MARCAS {
            let error = post(&api, marca, MONITORISTA, json!(null), 503).await;
            assert_eq!(error["error"]["code"], "solo_lectura");
            assert_eq!(
                error["error"]["message"],
                "La aplicación está en modo solo lectura durante la convivencia. Las marcas de lectura se habilitarán tras el corte."
            );
        }
        if desconocida {
            assert!(trazas.texto().contains("fase de escritura"));
        }
    }
    assert_eq!(
        cantidad(&pool, "SELECT count(*) FROM notificaciones_estado").await,
        0
    );
    assert_eq!(
        cantidad(&pool, "SELECT count(*) FROM notificacion_lecturas").await,
        0
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_sesion_rol_y_segundo_factor_antes_de_fase(pool: PgPool) {
    sembrar(&pool).await;
    lotes(&pool, 1).await;
    let api = Api::nueva(pool.clone()).await;
    for activa in [false, true] {
        if activa {
            corte(&pool).await;
        }
        for (token, estado, codigo) in [
            (None, 401, "sin_sesion"),
            (Some(api.token_de(EDITOR_BAJIO, true)), 403, "sin_permiso"),
            (Some(api.token_de(LECTOR_BAJIO, true)), 403, "sin_permiso"),
            (
                Some(api.token_de(MONITORISTA, false)),
                403,
                "doble_factor_requerido",
            ),
            (
                Some(api.token_de(ADMIN, false)),
                403,
                "doble_factor_requerido",
            ),
        ] {
            for (metodo, ruta) in std::iter::once((Method::GET, RUTA.to_owned()))
                .chain(MARCAS.map(|marca| (Method::POST, format!("{RUTA}/{marca}"))))
            {
                let r = api.pedir(metodo, &ruta, token.as_deref()).await;
                assert_eq!(r.estado.as_u16(), estado, "{ruta}");
                assert_eq!(r.error().0, codigo, "{ruta}");
            }
        }
    }
    assert_eq!(
        cantidad(&pool, "SELECT count(*) FROM notificacion_lecturas").await,
        0
    );
}

#[test]
fn r4_r8_diferencia_sin_negativos_ni_desbordamiento() {
    use tracker_api::domain::notificaciones::calcular_viajes_nuevos;
    assert_eq!(calcular_viajes_nuevos(1, 2), 0);
    assert_eq!(calcular_viajes_nuevos(5, 3), 2);
    assert_eq!(calcular_viajes_nuevos(i64::MAX, -1), i64::MAX);
}

#[tokio::test]
async fn r10_sin_jwks_prevalece_el_error_de_autenticacion() {
    use comun::clerk::{estado, pool_sin_base, reloj_en_fecha_ancla};
    use std::sync::Arc;
    use tracker_api::{
        clerk::{http::ClienteHttp, verificador::Verificador},
        config::ConfigClerk,
        routes::router,
    };

    let verificador = Verificador::nuevo(
        ConfigClerk {
            // Sin llaves ni caché, R4 de autenticación devuelve 503 incluso
            // sin token. El 401 con JWKS se verifica en r10_sesion_rol_y_segundo_factor.
            emisor: "http://127.0.0.1:0".to_owned(),
            partes_autorizadas: vec!["https://app.example.com".to_owned()],
        },
        ClienteHttp::nuevo().unwrap(),
        reloj_en_fecha_ancla(),
    );
    let app = router(estado(pool_sin_base(), Arc::new(verificador)));
    for solicitud in std::iter::once(Request::get(RUTA))
        .chain(MARCAS.map(|marca| Request::post(format!("{RUTA}/{marca}"))))
    {
        let respuesta = app
            .clone()
            .oneshot(solicitud.body(Body::from("{")).unwrap())
            .await
            .unwrap();
        assert_eq!(respuesta.status(), 503);
        assert_eq!(respuesta.headers()[header::CACHE_CONTROL], "no-store");
        let datos = to_bytes(respuesta.into_body(), 65536).await.unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&datos).unwrap()["error"]["code"],
            "autenticacion_no_disponible"
        );
    }
}

#[tokio::test]
async fn r3_pool_cerrado_traza_y_el_ciclo_puede_continuar() {
    let pool = comun::clerk::pool_sin_base();
    pool.close().await;
    let (trazas, _guarda) = comun::clerk::capturar_trazas();
    for _ in 0..2 {
        tracker_api::casos::notificaciones::pasada_periodica(&pool, ahora()).await;
    }
    assert_eq!(
        trazas
            .texto()
            .matches("falló la detección de planificaciones")
            .count(),
        2
    );
}

#[test]
fn r4_creador_con_nombre_correo_o_nulo() {
    use tracker_api::domain::notificaciones::creador;
    assert_eq!(
        creador(Some("  Luz "), Some("otro")).as_deref(),
        Some("Luz")
    );
    assert_eq!(
        creador(Some(" \t"), Some(" a@example.com ")).as_deref(),
        Some("a@example.com")
    );
    assert_eq!(creador(None, Some(" ")), None);
}
