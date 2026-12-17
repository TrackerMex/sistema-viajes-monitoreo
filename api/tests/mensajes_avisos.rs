//! Aviso al operador por WhatsApp (`POST /api/v2/viajes/{id}/avisos-operador`,
//! mensajes-viaje, R5 y R6).

#![allow(clippy::unwrap_used)]

mod comun;

use axum::http::{Method, header};
use comun::administracion::{Con, contar, enviar_crudo, rechazada, sql};
use comun::clerk::capturar_trazas;
use comun::enlaces::{DE_BAJIO, DEL_NORTE, OTRO_DE_BAJIO, preparar};
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, Respuesta};
use serde_json::{Value, json};
use sqlx::PgPool;

fn ruta(viaje: i64) -> String {
    format!("/api/v2/viajes/{viaje}/avisos-operador")
}

async fn post_aviso(api: &Api, usuario: i64, viaje: i64, clave: u32, cuerpo: Value) -> Respuesta {
    enviar_crudo(
        api,
        usuario,
        Method::POST,
        &ruta(viaje),
        Con::Clave(clave),
        cuerpo.to_string(),
    )
    .await
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_cliente_recibe_403_sin_permiso_y_otros_metodos_405_con_allow(pool: PgPool) {
    let api = preparar(&pool).await;
    for usuario in [EDITOR_BAJIO, LECTOR_BAJIO] {
        let resp = post_aviso(&api, usuario, DE_BAJIO, 1, json!({ "mensaje": "Hola" })).await;
        rechazada(&resp, 403, "sin_permiso");
    }
    // El rol va antes que todo lo demás: ni el viaje, ni el teléfono, ni el
    // cuerpo, ni la fase cambian la respuesta.
    let telefonos = "UPDATE operadores SET telefonos = NULL; UPDATE unidades SET telefonos = NULL";
    sql(&pool, telefonos).await;
    let sin_mas = async || {
        for usuario in [EDITOR_BAJIO, LECTOR_BAJIO] {
            for (viaje, con, cuerpo) in [
                (DE_BAJIO, Con::Clave(2), r#"{"mensaje":"Hola"}"#),
                (DEL_NORTE, Con::Clave(2), r#"{"mensaje":"Hola"}"#),
                (999_999, Con::Clave(2), r#"{"mensaje":"Hola"}"#),
                (DE_BAJIO, Con::Nada, "no es JSON"),
            ] {
                let cuerpo = cuerpo.to_owned();
                let resp =
                    enviar_crudo(&api, usuario, Method::POST, &ruta(viaje), con, cuerpo).await;
                rechazada(&resp, 403, "sin_permiso");
            }
        }
    };
    sin_mas().await;
    sql(&pool, "SELECT tracker_cambiar_fase(false, 'prueba')").await;
    sin_mas().await;
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM viaje_avisos_operador").await,
        0
    );

    for metodo in [
        Method::GET,
        Method::PUT,
        Method::PATCH,
        Method::DELETE,
        Method::HEAD,
    ] {
        let resp = enviar_crudo(
            &api,
            MONITORISTA,
            metodo.clone(),
            &ruta(DE_BAJIO),
            Con::Nada,
            String::new(),
        )
        .await;
        assert_eq!(resp.estado, 405);
        assert_eq!(resp.cabecera(header::ALLOW), "POST");
        if metodo != Method::HEAD {
            rechazada(&resp, 405, "metodo_no_permitido");
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_solo_lectura_responde_503_antes_que_400_del_cuerpo(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "SELECT tracker_cambiar_fase(false, 'convivencia de prueba')",
    )
    .await;

    let resp = post_aviso(&api, MONITORISTA, DE_BAJIO, 1, json!({ "mensaje": "" })).await;
    rechazada(&resp, 503, "solo_lectura");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_viaje_o_tramo_no_visible_responde_404_identico(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(&pool, "UPDATE viajes SET eliminado_at = now() WHERE id = 6").await;

    for viaje_malo in [OTRO_DE_BAJIO, 999_999] {
        let resp = post_aviso(
            &api,
            MONITORISTA,
            viaje_malo,
            1,
            json!({ "mensaje": "Hola" }),
        )
        .await;
        rechazada(&resp, 404, "no_encontrado");
    }

    let tramo_ajeno: i64 =
        sqlx::query_scalar("SELECT id FROM viaje_tramos WHERE viaje_id = $1 LIMIT 1")
            .bind(DEL_NORTE)
            .fetch_one(&pool)
            .await
            .unwrap();
    for tramo_malo in [tramo_ajeno, 999_999] {
        let resp = post_aviso(
            &api,
            ADMIN,
            DE_BAJIO,
            2,
            json!({ "mensaje": "Hola", "tramo_id": tramo_malo }),
        )
        .await;
        rechazada(&resp, 404, "no_encontrado");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_valida_mensaje_y_tramo_id_en_cuerpo(pool: PgPool) {
    let api = preparar(&pool).await;
    let largo_1001 = "a".repeat(1001);
    for (i, cuerpo) in [
        json!({ "mensaje": "   " }),
        json!({ "mensaje": largo_1001 }),
        json!({ "mensaje": "a\0b" }),
        json!({ "mensaje": "Hola", "tramo_id": null }),
        json!({ "mensaje": "Hola", "tramo_id": 0 }),
        json!({ "mensaje": "Hola", "extra": 1 }),
    ]
    .into_iter()
    .enumerate()
    {
        let resp = post_aviso(&api, MONITORISTA, DE_BAJIO, 10 + i as u32, cuerpo).await;
        rechazada(&resp, 400, "datos_invalidos");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_telefono_operador_respaldo_unidad_codificacion_y_evento_sin_telefono(pool: PgPool) {
    let api = preparar(&pool).await;
    let unidad_id: i64 = sqlx::query_scalar("SELECT unidad_id FROM viajes WHERE id = $1")
        .bind(DE_BAJIO)
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE operadores SET telefonos = '477 123 4567 / 477 999 0000' \
          WHERE id = (SELECT operador_id FROM unidades WHERE id = $1)",
    )
    .bind(unidad_id)
    .execute(&pool)
    .await
    .unwrap();

    let texto = "Ángel 🚚: carga & descarga #1 100% + listo\nSegunda línea";
    let resp = post_aviso(&api, MONITORISTA, DE_BAJIO, 20, json!({ "mensaje": texto })).await;
    assert_eq!(resp.estado, 201);
    let body = resp.json();
    let url = body["wa_me_url"].as_str().unwrap();
    assert!(url.starts_with("https://wa.me/524771234567?text="));
    assert!(url.contains("%26"));
    assert!(url.contains("%23"));
    assert!(url.contains("%25"));
    assert!(url.contains("%2B"));
    assert!(url.contains("%0A"));
    assert!(!body["aviso"].to_string().contains("4771234567"));

    // El evento no contiene teléfono, URL ni texto del aviso.
    let evento_raw: String = sqlx::query_scalar(
        "SELECT COALESCE(antes::text, '') || '|' || COALESCE(despues::text, '') || '|' || COALESCE(motivo, '') \
           FROM bitacora_eventos WHERE accion = 'aviso_operador_whatsapp' AND viaje_id = $1",
    )
    .bind(DE_BAJIO)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!evento_raw.contains("4771234567"));
    assert!(!evento_raw.contains("wa.me"));
    assert!(!evento_raw.contains("Ángel"));

    // Sin operador asignado: usa el respaldo de unidades.telefonos.
    sqlx::query("UPDATE unidades SET operador_id = NULL, telefonos = '55 1122 3344, 55 0000 0000' WHERE id = $1")
        .bind(unidad_id)
        .execute(&pool)
        .await
        .unwrap();
    let resp2 = post_aviso(&api, ADMIN, DE_BAJIO, 21, json!({ "mensaje": "Respaldo" })).await;
    assert_eq!(resp2.estado, 201);
    assert_eq!(
        resp2.json()["wa_me_url"],
        "https://wa.me/525511223344?text=Respaldo"
    );

    // Operador presente con teléfono inválido y unidad con teléfono válido -> 400 (no usa respaldo).
    let op_id: i64 = sqlx::query_scalar("SELECT id FROM operadores WHERE cliente_id = 2 LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE operadores SET telefonos = 'no-valido' WHERE id = $1")
        .bind(op_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE unidades SET operador_id = $1 WHERE id = $2")
        .bind(op_id)
        .bind(unidad_id)
        .execute(&pool)
        .await
        .unwrap();
    let resp3 = post_aviso(&api, ADMIN, DE_BAJIO, 22, json!({ "mensaje": "Falla" })).await;
    rechazada(&resp3, 400, "datos_invalidos");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_idempotencia_sin_telefono_en_huella_y_409_si_cambia_cuerpo(pool: PgPool) {
    let api = preparar(&pool).await;
    sqlx::query(
        "UPDATE operadores SET telefonos = '477 123 4567' \
          WHERE id = (SELECT operador_id FROM unidades u JOIN viajes v ON v.unidad_id = u.id WHERE v.id = $1)",
    )
    .bind(DE_BAJIO)
    .execute(&pool)
    .await
    .unwrap();

    let primero = post_aviso(&api, MONITORISTA, DE_BAJIO, 30, json!({ "mensaje": "Uno" })).await;
    assert_eq!(primero.estado, 201);
    let repetido = post_aviso(&api, MONITORISTA, DE_BAJIO, 30, json!({ "mensaje": "Uno" })).await;
    assert_eq!(repetido.estado, 201);
    assert_eq!(primero.json(), repetido.json());
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM viaje_avisos_operador").await,
        1
    );
    assert_eq!(
        contar(
            &pool,
            "SELECT count(*) FROM bitacora_eventos WHERE accion = 'aviso_operador_whatsapp'"
        )
        .await,
        1
    );

    let conflicto = post_aviso(
        &api,
        MONITORISTA,
        DE_BAJIO,
        30,
        json!({ "mensaje": "Otro" }),
    )
    .await;
    rechazada(&conflicto, 409, "conflicto");
    assert_eq!(
        conflicto.json()["error"]["message"],
        "Ese envío ya se usó con otros datos. Vuelve a capturarlo."
    );
    // El recibo guarda el id del aviso y nada más: ni teléfono ni texto.
    let recibos: Vec<String> =
        sqlx::query_scalar("SELECT to_jsonb(r)::text FROM recibos_escritura r")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(recibos.len(), 1);
    assert!(!recibos[0].contains("4771234567"), "{}", recibos[0]);
    assert!(!recibos[0].contains("Uno"), "{}", recibos[0]);
}

/// Dos envíos a la vez con la misma clave dejan un solo aviso.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_dos_envios_a_la_vez_con_la_misma_clave_dejan_un_aviso(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "UPDATE operadores SET telefonos = '477 123 4567'; \
                UPDATE unidades SET telefonos = '477 123 4567'",
    )
    .await;
    let cuerpo = json!({ "mensaje": "Uno" });
    let (a, b) = tokio::join!(
        post_aviso(&api, MONITORISTA, DE_BAJIO, 31, cuerpo.clone()),
        post_aviso(&api, MONITORISTA, DE_BAJIO, 31, cuerpo.clone()),
    );
    assert_eq!(a.estado, 201, "{}", a.texto);
    assert_eq!(b.estado, 201, "{}", b.texto);
    assert_eq!(a.json(), b.json());
    for cuenta in [
        "SELECT count(*) FROM viaje_avisos_operador",
        "SELECT count(*) FROM recibos_escritura",
        "SELECT count(*) FROM bitacora_eventos WHERE entidad = 'aviso_operador'",
    ] {
        assert_eq!(contar(&pool, cuenta).await, 1, "{cuenta}");
    }
}

/// El rol cambia cuando la petición ya pasó la sesión: 403 y nada guardado.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_perder_el_acceso_a_media_peticion_da_403(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "UPDATE operadores SET telefonos = '477 123 4567'; \
         UPDATE unidades SET telefonos = '477 123 4567'; \
         CREATE FUNCTION perder_acceso() RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER AS $$ \
         BEGIN UPDATE usuarios SET activo = false WHERE id = 2; RETURN NEW; END $$",
    )
    .await;
    for (disparador, quitar) in [
        (
            "CREATE TRIGGER pierde BEFORE INSERT ON viaje_avisos_operador \
                FOR EACH ROW EXECUTE FUNCTION perder_acceso()",
            "DROP TRIGGER pierde ON viaje_avisos_operador",
        ),
        (
            "CREATE TRIGGER pierde AFTER INSERT ON viaje_avisos_operador \
                FOR EACH ROW EXECUTE FUNCTION perder_acceso()",
            "DROP TRIGGER pierde ON viaje_avisos_operador",
        ),
        (
            "CREATE TRIGGER pierde AFTER INSERT ON bitacora_eventos \
                FOR EACH ROW EXECUTE FUNCTION perder_acceso()",
            "DROP TRIGGER pierde ON bitacora_eventos",
        ),
    ] {
        sql(&pool, disparador).await;
        let cuerpo = json!({ "mensaje": "Hola" });
        let respuesta = post_aviso(&api, MONITORISTA, DE_BAJIO, 41, cuerpo).await;
        assert_eq!(respuesta.estado, 403, "{disparador}: {}", respuesta.texto);
        rechazada(&respuesta, 403, "sin_permiso");
        sin_avisos(&pool).await;
        sql(&pool, quitar).await;
    }
}

async fn sin_avisos(pool: &PgPool) {
    let guardados = contar(
        pool,
        "SELECT (SELECT count(*) FROM viaje_avisos_operador) \
              + (SELECT count(*) FROM recibos_escritura) \
              + (SELECT count(*) FROM bitacora_eventos WHERE entidad = 'aviso_operador')",
    )
    .await;
    assert_eq!(guardados, 0);
}

/// Un teléfono que no sirve es un 400 que dice qué capturar; una extensión no
/// se le pega al número.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_telefonos_de_la_ficha_que_no_sirven_dan_400_y_no_500(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(&pool, "UPDATE unidades SET telefonos = NULL").await;
    for (n, (telefonos, digitos)) in [
        ("477 123 4567 12", None),
        ("044 477 123 4567", Some("524771234567")),
        ("+52 1 477 123 4567", Some("524771234567")),
        ("0123456789", None),
        ("123", None),
        ("", None),
        ("477 123 4567 ext. 12", Some("524771234567")),
        ("+1 956 123 4567", Some("19561234567")),
    ]
    .into_iter()
    .enumerate()
    {
        sqlx::query("UPDATE operadores SET telefonos = $1")
            .bind(telefonos)
            .execute(&pool)
            .await
            .unwrap();
        let respuesta = post_aviso(
            &api,
            MONITORISTA,
            DE_BAJIO,
            60 + n as u32,
            json!({ "mensaje": "Hola" }),
        )
        .await;
        match digitos {
            None => rechazada(&respuesta, 400, "datos_invalidos"),
            Some(digitos) => {
                assert_eq!(respuesta.estado, 201, "{telefonos}: {}", respuesta.texto);
                assert_eq!(
                    respuesta.json()["wa_me_url"],
                    format!("https://wa.me/{digitos}?text=Hola")
                );
            }
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_rol_perdido_a_media_peticion_da_403_y_sql_directo_tracker_app_bloqueado(pool: PgPool) {
    let api = preparar(&pool).await;
    sqlx::query("UPDATE usuarios SET activo = false WHERE id = $1")
        .bind(MONITORISTA)
        .execute(&pool)
        .await
        .unwrap();
    let resp = post_aviso(
        &api,
        MONITORISTA,
        DE_BAJIO,
        40,
        json!({ "mensaje": "Hola" }),
    )
    .await;
    rechazada(&resp, 403, "sin_acceso");

    // Hay un aviso de un viaje de su cliente: que no lo vea no es por vacío.
    sql(
        &pool,
        "INSERT INTO viaje_avisos_operador (viaje_id, cliente_id, actor_id, telefono, mensaje) \
         VALUES (5, 2, 1, '524771234567', 'De monitoreo')",
    )
    .await;
    // SQL directo como tracker_app con rol cliente: no ve ni puede insertar avisos.
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("SELECT set_config('tracker.usuario_id', $1, true)")
        .bind(EDITOR_BAJIO.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    let visibles: i64 = sqlx::query_scalar("SELECT count(*) FROM viaje_avisos_operador")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(visibles, 0);
    let ins = sqlx::query(
        "INSERT INTO viaje_avisos_operador (viaje_id, cliente_id, actor_id, telefono, mensaje) \
         VALUES ($1, 2, $2, '524771234567', 'Intento')",
    )
    .bind(DE_BAJIO)
    .bind(EDITOR_BAJIO)
    .execute(&mut *tx)
    .await;
    let err = ins.unwrap_err();
    assert_eq!(
        err.as_database_error().unwrap().code().as_deref(),
        Some("42501")
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_aviso_con_tramo_id_responde_201_y_evento_lleva_tramo_numero(pool: PgPool) {
    let api = preparar(&pool).await;
    sqlx::query(
        "UPDATE operadores SET telefonos = '477 123 4567' \
          WHERE id = (SELECT operador_id FROM unidades u JOIN viajes v ON v.unidad_id = u.id WHERE v.id = $1)",
    )
    .bind(DE_BAJIO)
    .execute(&pool)
    .await
    .unwrap();

    let (tramo_id, tramo_numero): (i64, i64) = sqlx::query_as(
        "SELECT id, tramo_numero FROM viaje_tramos WHERE viaje_id = $1 AND eliminado_at IS NULL LIMIT 1",
    )
    .bind(DE_BAJIO)
    .fetch_one(&pool)
    .await
    .unwrap();

    let resp = post_aviso(
        &api,
        MONITORISTA,
        DE_BAJIO,
        50,
        json!({ "mensaje": "Aviso de tramo", "tramo_id": tramo_id }),
    )
    .await;
    assert_eq!(resp.estado, 201);
    assert_eq!(resp.json()["aviso"]["tramo_id"], tramo_id);

    let evento_tramo: Option<i32> = sqlx::query_scalar(
        "SELECT tramo_numero FROM bitacora_eventos \
          WHERE accion = 'aviso_operador_whatsapp' AND viaje_id = $1",
    )
    .bind(DE_BAJIO)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(evento_tramo, Some(tramo_numero as i32));

    // Un tramo en papelera sigue dando 404.
    sqlx::query("UPDATE viaje_tramos SET eliminado_at = now() WHERE id = $1")
        .bind(tramo_id)
        .execute(&pool)
        .await
        .unwrap();
    let en_papelera = post_aviso(
        &api,
        MONITORISTA,
        DE_BAJIO,
        51,
        json!({ "mensaje": "Tramo borrado", "tramo_id": tramo_id }),
    )
    .await;
    rechazada(&en_papelera, 404, "no_encontrado");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn a18_el_telefono_nunca_sale_de_un_operador_de_otro_cliente(pool: PgPool) {
    let api = preparar(&pool).await;
    let unidad_id: i64 = sqlx::query_scalar("SELECT unidad_id FROM viajes WHERE id = $1")
        .bind(DE_BAJIO)
        .fetch_one(&pool)
        .await
        .unwrap();
    // La unidad (del Bajío) apunta a un operador del Norte, con un teléfono
    // inconfundible. Ese teléfono jamás puede salir en el aviso del Bajío:
    // se usa el respaldo de la unidad.
    sql(
        &pool,
        "UPDATE operadores SET telefonos = '477 000 1111' WHERE cliente_id = 1",
    )
    .await;
    let ajeno: i64 = sqlx::query_scalar("SELECT id FROM operadores WHERE cliente_id = 1 LIMIT 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE unidades SET operador_id = $1, telefonos = '55 1122 3344' WHERE id = $2")
        .bind(ajeno)
        .bind(unidad_id)
        .execute(&pool)
        .await
        .unwrap();

    let resp = post_aviso(
        &api,
        MONITORISTA,
        DE_BAJIO,
        70,
        json!({ "mensaje": "Hola" }),
    )
    .await;
    assert_eq!(resp.estado, 201, "{}", resp.texto);
    let url = resp.json()["wa_me_url"].as_str().unwrap().to_owned();
    assert_eq!(url, "https://wa.me/525511223344?text=Hola", "{url}");
    assert!(!url.contains("4770001111"), "{url}");
    let guardado: String =
        sqlx::query_scalar("SELECT telefono FROM viaje_avisos_operador WHERE viaje_id = $1")
            .bind(DE_BAJIO)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(guardado, "525511223344");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_ni_el_texto_ni_el_telefono_llegan_a_las_trazas_aun_si_la_base_falla(pool: PgPool) {
    let api = preparar(&pool).await;
    let unidad_id: i64 = sqlx::query_scalar("SELECT unidad_id FROM viajes WHERE id = $1")
        .bind(DE_BAJIO)
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE operadores SET telefonos = '477 555 0199' \
                  WHERE id = (SELECT operador_id FROM unidades WHERE id = $1)",
    )
    .bind(unidad_id)
    .execute(&pool)
    .await
    .unwrap();
    let texto = "MENSAJE-PRIVADO-XYZ-123";

    let (trazas, guarda) = capturar_trazas();
    let ok = post_aviso(&api, MONITORISTA, DE_BAJIO, 80, json!({ "mensaje": texto })).await;
    assert_eq!(ok.estado, 201, "{}", ok.texto);
    // La base falla al registrar el evento del segundo aviso.
    sql(
        &pool,
        "CREATE OR REPLACE FUNCTION fallar_aviso() RETURNS trigger \
           LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'fallo de prueba'; END $$; \
         CREATE TRIGGER fallar_aviso_trg BEFORE INSERT ON bitacora_eventos \
           FOR EACH ROW WHEN (NEW.accion = 'aviso_operador_whatsapp') \
           EXECUTE FUNCTION fallar_aviso()",
    )
    .await;
    let mal = post_aviso(&api, MONITORISTA, DE_BAJIO, 81, json!({ "mensaje": texto })).await;
    drop(guarda);
    rechazada(&mal, 500, "error_interno");
    // La respuesta exitosa sí lleva el texto y la URL para quien avisa; lo
    // que nunca debe salir es la traza, y la respuesta de error tampoco.
    for salida in [&mal.texto, &trazas.texto()] {
        assert!(!salida.contains(texto), "el texto salió: {salida}");
        assert!(
            !salida.contains("4775550199"),
            "el teléfono salió: {salida}"
        );
        assert!(
            !salida.contains("524775550199"),
            "el teléfono normalizado salió: {salida}"
        );
    }
    assert!(
        trazas.texto().contains("fallo de prueba"),
        "el fallo sí va a la traza: {}",
        trazas.texto()
    );
    assert_eq!(
        contar(
            &pool,
            "SELECT count(*) FROM viaje_avisos_operador WHERE viaje_id = 5"
        )
        .await,
        1,
        "solo quedó el primer aviso"
    );
}
