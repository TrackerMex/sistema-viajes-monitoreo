//! migracion-escritura-monitoreo, R22–R24 y R43. La papelera de PHP
//! no prueba el estado anterior. Solo las operaciones nativas se restauran.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, header};
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, Respuesta, escenario};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const LISTA: &str = "/api/v2/papelera";
const MOTIVO: &str = "Captura duplicada";
async fn preparar(pool: &PgPool) -> Api {
    escenario(pool).await;
    sqlx::raw_sql("
        INSERT INTO operadores (id,cliente_id,nombre,activo) VALUES (91,2,'Operador de prueba',true);
        UPDATE unidades SET operador_id=91,operador='Operador de prueba' WHERE id=3;
        SELECT tracker_cambiar_fase(true,'prueba de papelera');
    ").execute(pool).await.unwrap();
    Api::nueva(pool.clone()).await
}
async fn detalle(api: &Api, id: i64) -> Value {
    api.ok(&format!("/api/v2/viajes/{id}"), MONITORISTA).await["viaje"].take()
}
async fn enviar(
    api: &Api,
    usuario: i64,
    ruta: &str,
    anterior: &Value,
    clave: i32,
    datos: Value,
) -> Respuesta {
    let metodo = if ruta.ends_with("/estado") {
        Method::PUT
    } else {
        Method::POST
    };
    let req = Request::builder()
        .method(metodo)
        .uri(format!("/api/v2/{ruta}"))
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(usuario, true)),
        )
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::IF_MATCH,
            format!(r#""{}""#, anterior["version"].as_str().unwrap()),
        )
        .header(
            "Idempotency-Key",
            format!("00000000-0000-4000-8000-{clave:012x}"),
        )
        .body(Body::from(datos.to_string()))
        .unwrap();
    let (p, c) = api.app.clone().oneshot(req).await.unwrap().into_parts();
    Respuesta {
        estado: p.status,
        cabeceras: p.headers,
        texto: String::from_utf8(to_bytes(c, usize::MAX).await.unwrap().to_vec()).unwrap(),
    }
}
fn ok(r: Respuesta) -> Value {
    assert_eq!(r.estado, 200, "{}", r.texto);
    assert!(r.cabecera(header::CACHE_CONTROL).contains("no-store"));
    r.json()
}

async fn borrar(api: &Api, id: i64, tramo: Option<i64>, clave: i32) -> Value {
    let v = detalle(api, id).await;
    let seleccion = match tramo {
        Some(t) => format!("viajes/{id}/tramos/{t}/papelera"),
        None => format!("viajes/{id}/papelera"),
    };
    ok(enviar(
        api,
        MONITORISTA,
        &seleccion,
        &v,
        clave,
        json!({"motivo":MOTIVO}),
    )
    .await)
}
async fn restaurar(api: &Api, operacion: &Value, clave: i32) -> Respuesta {
    let id = operacion["operacion"].as_str().unwrap();
    enviar(
        api,
        ADMIN,
        &format!("papelera/{id}/restauraciones"),
        operacion,
        clave,
        json!({"operacion":id}),
    )
    .await
}
async fn fila(api: &Api, eliminacion: &Value) -> Value {
    api.ok(LISTA, ADMIN).await["elementos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["operacion"] == eliminacion["operacion"])
        .unwrap()
        .clone()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_r2_r23_r43_cuatro_fotos_de_obtener_papelera_mas_tramos_sin_correos(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    macro_rules! foto {
        ($caso:literal) => {
            serde_json::from_str::<Value>(include_str!(concat!(
                "fixtures/paridad/bitacora/src/despachos/obtener_papelera/GET/",
                $caso,
                ".json"
            )))
            .unwrap()["respuesta"]
                .take()
        };
    }
    for (sesion, php) in [
        (None, foto!("sin-sesion")),
        (Some(LECTOR_BAJIO), foto!("lector-un-cliente")),
        (Some(EDITOR_BAJIO), foto!("editor-un-cliente")),
    ] {
        let token = sesion.map(|u| api.token_de(u, true));
        let r = api.pedir(Method::GET, LISTA, token.as_deref()).await;
        assert_eq!(json!(r.estado.as_u16()), php["estado"]);
        assert_eq!(
            r.error().0,
            if sesion.is_some() {
                "sin_permiso"
            } else {
                "sin_sesion"
            }
        );
    }
    let admin = foto!("admin");
    let r = api.get(LISTA, ADMIN).await;
    assert_eq!(json!(r.estado.as_u16()), admin["estado"]);
    let pagina = ok(r);
    // P7: ambos roles de monitoreo, con paginación e históricos sin evidencia.
    assert_eq!(pagina, api.ok(LISTA, MONITORISTA).await);
    assert!(!pagina.to_string().contains('@') && !pagina.to_string().contains("email"));
    assert_eq!(pagina["total"], 3);
    let filas = pagina["elementos"].as_array().unwrap();
    assert_eq!(filas.len(), 3);
    assert_eq!(filas[0]["id"], 16);
    assert_eq!(filas[0]["tramo_numero"], 3);
    for (v2, php) in filas[1..]
        .iter()
        .zip(admin["cuerpo"]["data"].as_array().unwrap())
    {
        for campo in [
            "id",
            "folio",
            "cliente",
            "eliminado_motivo",
            "estado",
            "total_tramos",
        ] {
            assert_eq!(v2[campo], php[campo], "{campo}");
        }
        let fecha = php["eliminado_at"].as_str().unwrap().replace(' ', "T");
        assert_eq!(v2["eliminado_at"], format!("{fecha}-06:00"));
        assert_eq!(v2["economico"], php["unidad"]);
        assert_eq!(
            v2["eliminado_por"].as_str().unwrap_or("Desconocido"),
            php["eliminado_por"]
        );
    }
    for f in filas {
        assert_eq!(f["puede_restaurar"], false);
        assert_eq!(f["bloqueo"], "Requiere revisión");
    }
    let siguiente = api.ok("/api/v2/papelera?pagina=2&limite=1", ADMIN).await;
    assert_eq!(
        siguiente,
        json!({"total":3,"pagina":2,"limite":1,"elementos":[filas[1]]})
    );
    assert_eq!(
        api.get("/api/v2/papelera?pagina=0", ADMIN).await.estado,
        400
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_r4_r5_r22_r24_permisos_fase_motivo_y_evidencia(pool: PgPool) {
    let api = preparar(&pool).await;
    let v = detalle(&api, 5).await;
    let historica = api.ok(LISTA, ADMIN).await["elementos"][0].take();
    assert_eq!(restaurar(&api, &historica, 1).await.estado, 409);
    for usuario in [LECTOR_BAJIO, EDITOR_BAJIO] {
        for ruta in [
            "viajes/5/papelera",
            "viajes/5/tramos/12/papelera",
            "papelera/otra/restauraciones",
        ] {
            assert_eq!(
                enviar(&api, usuario, ruta, &v, 2, json!({})).await.estado,
                403
            );
        }
    }
    for cuerpo in [
        json!({"motivo":" "}),
        json!({"motivo":"á".repeat(256)}),
        json!({"motivo":"A","viaje_id":6}),
    ] {
        assert_eq!(
            enviar(&api, ADMIN, "viajes/5/papelera", &v, 3, cuerpo)
                .await
                .estado,
            400
        );
    }
    assert_eq!(
        enviar(
            &api,
            ADMIN,
            "viajes/5/tramos/14/papelera",
            &v,
            4,
            json!({"motivo":"A"})
        )
        .await
        .estado,
        404
    );
    sqlx::query("SELECT tracker_cambiar_fase(false,'prueba')")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        enviar(&api, ADMIN, "viajes/5/papelera", &v, 5, json!({}))
            .await
            .estado,
        503
    );
    assert_eq!(restaurar(&api, &historica, 6).await.estado, 503);
    assert_eq!(detalle(&api, 5).await, v);
}

// P eliminar_registro cancelaba al grupo por folio. P7 exige conservar
// estado y acotar las marcas a los ids ligados a este viaje.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_r6_r7_r8_r22_r23_r24_r43_ciclo_viaje_con_nota_y_doble_envio(pool: PgPool) {
    let api = preparar(&pool).await;
    let v = detalle(&api, 5).await;
    let nota = "Recordatorio privado";
    let previo = enviar(&api, ADMIN, "viajes/5/notas", &v, 1, json!({"texto":nota})).await;
    assert_eq!(previo.estado, 201);
    let antes = detalle(&api, 5).await;
    let solicitud = || {
        enviar(
            &api,
            MONITORISTA,
            "viajes/5/papelera",
            &antes,
            2,
            json!({"motivo":MOTIVO}),
        )
    };
    let baja = ok(solicitud().await);
    assert_eq!(baja, ok(solicitud().await));
    assert_eq!(api.get("/api/v2/viajes/5", ADMIN).await.estado, 404);
    let f = fila(&api, &baja).await;
    assert_eq!(f["puede_restaurar"], true);
    assert_eq!(f["tramos"], json!([12, 13]));
    assert_eq!(f["despachos"], json!([12]));
    assert_eq!(f["eliminado_motivo"], MOTIVO);
    assert_eq!(f["estado"], "en_curso");
    let eventos: (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(DISTINCT operacion_id)
          FROM bitacora_eventos WHERE accion <> 'nota_agregada'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(eventos, (4, 1));
    let vuelta = ok(restaurar(&api, &f, 3).await);
    assert_eq!(vuelta, ok(restaurar(&api, &f, 3).await));
    assert_eq!(restaurar(&api, &f, 4).await.estado, 409);
    let despues = detalle(&api, 5).await;
    assert_eq!(despues["estado"], antes["estado"]);
    assert_eq!(
        despues["tramos"][0]["salida_patio_real"],
        antes["tramos"][0]["salida_patio_real"]
    );
    assert!(despues["eventos"].to_string().contains(nota));
    assert_eq!(despues["eventos"]["total"], 9);
    assert_eq!(despues["version"], vuelta["version"]);
    assert_eq!(api.ok(LISTA, ADMIN).await["total"], 3);
}

// P eliminar_despacho propagaba la cancelación al último tramo. P7 incluye
// el padre y los restantes, sin apropiarse de eliminaciones anteriores.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_r22_r24_r43_ultimo_tramo_arrastra_padre_sin_absorber_eliminacion_anterior(
    pool: PgPool,
) {
    let api = preparar(&pool).await;
    let a = borrar(&api, 5, Some(12), 1).await;
    let v = detalle(&api, 5).await;
    assert_eq!(v["estado"], "planificado");
    assert_eq!(v["tramos"].as_array().unwrap().len(), 1);
    let b = borrar(&api, 5, Some(13), 2).await;
    let fb = fila(&api, &b).await;
    assert_eq!(fb["entidad"], "viaje");
    assert_eq!(fb["tramos"], json!([13]));
    assert_eq!(fb["despachos"], json!([]));
    let fa = fila(&api, &a).await;
    assert_eq!(fa["puede_restaurar"], false);
    assert_eq!(restaurar(&api, &fa, 3).await.estado, 409);
    ok(restaurar(&api, &fb, 4).await);
    assert_eq!(
        detalle(&api, 5).await["tramos"].as_array().unwrap().len(),
        1
    );
    ok(restaurar(&api, &fila(&api, &a).await, 5).await);
    assert_eq!(detalle(&api, 5).await["estado"], "en_curso");
    let baja = borrar(&api, 6, Some(14), 6).await;
    let grupo = fila(&api, &baja).await;
    assert_eq!(grupo["tramos"], json!([14, 15]));
    assert_eq!(grupo["despachos"], json!([14, 15]));
    ok(restaurar(&api, &grupo, 7).await);
    assert_eq!(detalle(&api, 6).await["tramos"][1]["estado"], "cancelado");
    assert_eq!(api.ok(LISTA, ADMIN).await["total"], 3);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_r7_r22_r24_folio_ocupado_otra_unidad_y_huella_rota_no_restauran_en_parte(pool: PgPool) {
    let api = preparar(&pool).await;
    sqlx::raw_sql(
        "UPDATE viajes SET folio='LEÓN-0202' WHERE id=5;
            UPDATE despachos SET folio='LEÓN-0202' WHERE id=12",
    )
    .execute(&pool)
    .await
    .unwrap();
    let baja = borrar(&api, 5, None, 1).await;
    let f = fila(&api, &baja).await;
    sqlx::query("UPDATE viajes SET folio='  leon-0202  ' WHERE id=6")
        .execute(&pool)
        .await
        .unwrap();
    let bloqueada = fila(&api, &baja).await;
    assert_eq!(bloqueada["puede_restaurar"], false);
    assert_eq!(restaurar(&api, &f, 2).await.estado, 409);
    sqlx::raw_sql(
        "UPDATE viajes SET folio='LB-0203' WHERE id=6;
                    UPDATE despachos SET eliminado_motivo='Una causa distinta' WHERE id=12;",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(restaurar(&api, &f, 2).await.estado, 409);
    assert_eq!(fila(&api, &baja).await["bloqueo"], "Requiere revisión");
    let resultado: (i64, i64, i64) = sqlx::query_as(
        "
        SELECT (SELECT count(*) FROM viaje_tramos WHERE viaje_id=5 AND eliminado_at IS NOT NULL),
               (SELECT count(*) FROM bitacora_eventos),
               (SELECT count(*) FROM recibos_escritura)
    ",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(resultado, (2, 4, 1));
    assert_eq!(api.get("/api/v2/viajes/5", ADMIN).await.estado, 404);
}

// Ambas unidades comparten operador a la hora de restaurar. El último
// tramo del viaje 5 se empalma con la salida de patio del viaje 6.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_r24_r29_dos_restauraciones_en_paralelo_validan_ocupacion_bajo_bloqueo(pool: PgPool) {
    let api = preparar(&pool).await;
    let a = borrar(&api, 5, None, 1).await;
    let b = borrar(&api, 6, None, 2).await;
    sqlx::query("UPDATE unidades SET operador_id=91 WHERE id=4")
        .execute(&pool)
        .await
        .unwrap();
    let fa = fila(&api, &a).await;
    let fb = fila(&api, &b).await;
    let (a, b) = tokio::join!(restaurar(&api, &fa, 3), restaurar(&api, &fb, 4));
    let mut estados = [a.estado.as_u16(), b.estado.as_u16()];
    estados.sort();
    assert_eq!(estados, [200, 409]);
    assert_eq!(api.ok(LISTA, ADMIN).await["total"], 4);
    let activos: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM viajes WHERE id IN (5,6) AND eliminado_at IS NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(activos, 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_r24_marca_contradictoria_o_despacho_compartido_no_se_propagan(pool: PgPool) {
    let api = preparar(&pool).await;
    sqlx::query("UPDATE despachos SET eliminado_at=clock_timestamp() WHERE id=12")
        .execute(&pool)
        .await
        .unwrap();
    let ruta = "viajes/5/tramos/12/papelera";
    let v = detalle(&api, 5).await;
    assert_eq!(
        enviar(&api, ADMIN, ruta, &v, 1, json!({"motivo":"A"}))
            .await
            .estado,
        409
    );
    sqlx::raw_sql(
        "UPDATE despachos SET eliminado_at=NULL WHERE id=12;
        UPDATE viajes SET folio='LB-0202',unidad_id=3 WHERE id=6;",
    )
    .execute(&pool)
    .await
    .unwrap();
    let v = detalle(&api, 5).await;
    assert_eq!(
        enviar(&api, ADMIN, ruta, &v, 2, json!({"motivo":"A"}))
            .await
            .estado,
        409
    );
    assert_eq!(detalle(&api, 5).await, v);
    assert_eq!(api.ok(LISTA, ADMIN).await["total"], 3);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_r24_restaurar_un_tramo_no_reabre_un_cierre_posterior(pool: PgPool) {
    let api = preparar(&pool).await;
    let a = borrar(&api, 5, Some(13), 1).await;
    let antes = fila(&api, &a).await;
    let padre = detalle(&api, 5).await;
    ok(enviar(
        &api,
        MONITORISTA,
        "viajes/5/estado",
        &padre,
        2,
        json!({"estado":"completado"}),
    )
    .await);
    assert_eq!(restaurar(&api, &antes, 3).await.estado, 409);
    let cerrada = fila(&api, &a).await;
    assert_eq!(restaurar(&api, &cerrada, 4).await.estado, 409);
    assert_eq!(cerrada["puede_restaurar"], false);
    let v = detalle(&api, 5).await;
    assert_eq!(v["estado"], "completado");
    assert_eq!(v["tramos"].as_array().unwrap().len(), 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_r6_r7_r22_r43_misma_marca_sin_eliminar_otro_viaje_del_mismo_folio(pool: PgPool) {
    let api = preparar(&pool).await;
    sqlx::raw_sql(
        "UPDATE viajes SET folio='LB-0202' WHERE id=6;
          UPDATE despachos SET folio='LB-0202' WHERE id IN (14,15,16);",
    )
    .execute(&pool)
    .await
    .unwrap();
    let v = detalle(&api, 5).await;
    let otro = detalle(&api, 6).await;
    let ruta = "viajes/5/papelera";
    let solicitud = || {
        enviar(
            &api,
            MONITORISTA,
            ruta,
            &v,
            1,
            json!({"motivo":"ñ".repeat(255)}),
        )
    };
    let enviada = ok(solicitud().await);
    assert_eq!(detalle(&api, 6).await, otro);
    let marcas: (i64, i64, bool) = sqlx::query_as(
        "
        SELECT count(*),count(DISTINCT eliminado_at),bool_and(
            eliminado_por_usuario_id=2 AND char_length(eliminado_motivo)=255)
        FROM (
          SELECT eliminado_at,eliminado_por_usuario_id,eliminado_motivo FROM viajes WHERE id=5
          UNION ALL SELECT eliminado_at,eliminado_por_usuario_id,eliminado_motivo FROM viaje_tramos WHERE viaje_id=5
          UNION ALL SELECT eliminado_at,eliminado_por_usuario_id,eliminado_motivo FROM despachos WHERE id=12
        ) marcas WHERE eliminado_at IS NOT NULL
    ",
    ).fetch_one(&pool).await.unwrap();
    assert_eq!(marcas, (4, 1, true));
    assert_eq!(fila(&api, &enviada).await["puede_restaurar"], false);
    let distinta = enviar(&api, MONITORISTA, ruta, &v, 1, json!({"motivo":MOTIVO})).await;
    assert_eq!(distinta.estado, 409);
    let nueva = enviar(&api, MONITORISTA, ruta, &v, 2, json!({"motivo":MOTIVO})).await;
    assert_eq!(nueva.estado, 404);
    sqlx::query("DELETE FROM vinculos_clerk WHERE usuario_id=2")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(solicitud().await.estado, 403);
}

// Un tramo que ya estaba cancelado no cambia el cierre posterior del padre.
// El conflicto de R24 solo se aplica si la restauración lo reabriría.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_r24_tramo_cancelado_es_compatible_con_cierre_posterior(pool: PgPool) {
    let api = preparar(&pool).await;
    let baja = borrar(&api, 6, Some(15), 1).await;
    let v = detalle(&api, 6).await;
    ok(enviar(
        &api,
        ADMIN,
        "viajes/6/estado",
        &v,
        2,
        json!({"estado":"completado"}),
    )
    .await);
    let f = fila(&api, &baja).await;
    assert_eq!(f["puede_restaurar"], true);
    ok(restaurar(&api, &f, 3).await);
    let v = detalle(&api, 6).await;
    assert_eq!(v["estado"], "completado");
    assert_eq!(v["tramos"][1]["estado"], "cancelado");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_r24_r29_restaurar_un_viaje_cancelado_no_lo_reactiva_ni_reserva_horarios(pool: PgPool) {
    let api = preparar(&pool).await;
    sqlx::query("UPDATE viajes SET estado='cancelado' WHERE id=5")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE viaje_tramos SET estado='cancelado' WHERE viaje_id=5")
        .execute(&pool)
        .await
        .unwrap();
    let grupo = borrar(&api, 5, None, 1).await;
    let f = fila(&api, &grupo).await;
    ok(restaurar(&api, &f, 2).await);
    let v = detalle(&api, 5).await;
    assert_eq!(v["estado"], "cancelado");
    assert!(
        v["tramos"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t["estado"] == "cancelado")
    );
}
