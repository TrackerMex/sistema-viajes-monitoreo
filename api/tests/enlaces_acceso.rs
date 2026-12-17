//! El enlace de un viaje con sesión (enlace-publico-seguimiento, R1–R4, R6 y
//! R19): su ciclo, la bitácora, el aislamiento entre clientes y la papelera.

#![allow(clippy::unwrap_used)]

mod comun;

use std::time::SystemTime;

use axum::http::{Method, header};
use comun::administracion::{comprobar, rechazada, sql};
use comun::clerk::{JwksLocal, RelojDePrueba, RelojFijo, capturar_trazas, estado};
use comun::enlaces::{
    DE_BAJIO, DEL_NORTE, OTRO_DE_BAJIO, abrir, acciones, crear, delete, envejecer, eventos, patch,
    post, preparar, ruta, token,
};
use comun::lectura::{
    Api, BAJIO, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_DOS_CLIENTES, MONITORISTA, NORTE,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;
use tracker_api::db::sesion::{TransaccionDeUsuario, transaccion_de_usuario};
use tracker_api::domain::roles::{Rol, Usuario};
use tracker_api::routes::router;

/// Cuántos enlaces sin revocar hay.
async fn sin_revocar(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM enlaces WHERE revocado_en IS NULL")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Todo lo que guardan la bitácora y los recibos, como texto.
async fn rastro(pool: &PgPool) -> String {
    sqlx::query_scalar(
        "SELECT coalesce((SELECT string_agg(to_jsonb(e)::text, ' ') FROM bitacora_eventos e), '') \
             || coalesce((SELECT string_agg(to_jsonb(r)::text, ' ') FROM recibos_escritura r), '')",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

// ── R1 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_crear_devuelve_el_enlace_y_deja_su_evento(pool: PgPool) {
    let api = preparar(&pool).await;
    let respuesta = post(
        &api,
        EDITOR_BAJIO,
        DE_BAJIO,
        1,
        json!({"mostrar_mapa": false, "mostrar_operador": true, "vigencia": "7d"}),
    )
    .await;
    let cuerpo = comprobar(&respuesta, 201);
    assert_eq!(respuesta.cabecera(header::CACHE_CONTROL), "no-store");
    let enlace = &cuerpo["enlace"];
    assert_eq!(cuerpo.as_object().unwrap().len(), 1);
    assert_eq!(enlace.as_object().unwrap().len(), 5, "{enlace}");
    assert_eq!(enlace["mostrar_mapa"], false);
    assert_eq!(enlace["mostrar_horarios"], true);
    assert_eq!(enlace["mostrar_operador"], true);

    // 32 bytes en base64url sin relleno.
    let token = token(enlace);
    assert_eq!(token.len(), 43);
    assert!(
        token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    );
    assert_eq!(abrir(&api, token).await.estado, 200);

    // La base guarda su huella y la vigencia exacta en horas.
    let (viaje, huella, horas, actor, vence): (i64, bool, f64, i64, String) = sqlx::query_as(
        "SELECT viaje_id, token_hash = encode(sha256(convert_to($1, 'UTF8')), 'hex'), \
                extract(epoch FROM vence_el - creado_en)::float8 / 3600, creado_por, \
                to_char(vence_el AT TIME ZONE 'America/Mexico_City', \
                        'YYYY-MM-DD\"T\"HH24:MI:SS\"-06:00\"') \
           FROM enlaces",
    )
    .bind(token)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (viaje, huella, horas, actor),
        (DE_BAJIO, true, 168.0, EDITOR_BAJIO)
    );
    assert_eq!(enlace["vence_el"], vence);

    // Un evento, con permisos y vencimiento y nada más.
    assert_eq!(
        eventos(&pool).await,
        [(
            "enlace_creado".to_owned(),
            EDITOR_BAJIO,
            None,
            Some(json!({
                "mostrar_mapa": false, "mostrar_horarios": true, "mostrar_operador": true,
                "vence_el": vence,
            }))
        )]
    );
    let (cliente, viaje, folio, nombre): (i64, i64, String, String) = sqlx::query_as(
        "SELECT cliente_id, viaje_id, folio, actor_nombre FROM bitacora_eventos \
          WHERE entidad = 'enlace'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((cliente, viaje), (BAJIO, DE_BAJIO));
    assert_eq!(
        (folio.as_str(), nombre.as_str()),
        ("LB-0202", "Editor Bajío")
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_un_enlace_nuevo_reemplaza_al_activo(pool: PgPool) {
    let api = preparar(&pool).await;
    let primero = crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    let segundo = crear(&api, MONITORISTA, DE_BAJIO, 2, json!({})).await;
    assert_ne!(token(&primero), token(&segundo));
    rechazada(&abrir(&api, token(&primero)).await, 404, "no_encontrado");
    assert_eq!(abrir(&api, token(&segundo)).await.estado, 200);
    assert_eq!(sin_revocar(&pool).await, 1);
    assert_eq!(
        acciones(&pool).await,
        ["enlace_creado", "enlace_revocado", "enlace_creado"]
    );
    // Reemplazar es una sola operación de quien crea el nuevo.
    let (operaciones, actores): (i64, i64) = sqlx::query_as(
        "SELECT count(DISTINCT operacion_id), count(DISTINCT actor_id) FROM (\
            SELECT * FROM bitacora_eventos WHERE entidad = 'enlace' ORDER BY id OFFSET 1) e",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((operaciones, actores), (1, 1));
    // Otro viaje tiene el suyo.
    crear(&api, EDITOR_BAJIO, OTRO_DE_BAJIO, 3, json!({})).await;
    assert_eq!(sin_revocar(&pool).await, 2);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_uno_vencido_no_estorba_ni_deja_evento_de_revocado(pool: PgPool) {
    let api = preparar(&pool).await;
    crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    envejecer(&pool, 25).await;
    crear(&api, EDITOR_BAJIO, DE_BAJIO, 2, json!({})).await;
    assert_eq!(sin_revocar(&pool).await, 1);
    assert_eq!(
        acciones(&pool).await,
        ["enlace_creado", "enlace_creado"],
        "el primero ya había vencido solo"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_dos_personas_a_la_vez_dejan_un_solo_enlace(pool: PgPool) {
    let api = preparar(&pool).await;
    let (a, b) = tokio::join!(
        post(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})),
        post(&api, MONITORISTA, DE_BAJIO, 2, json!({})),
    );
    let (a, b) = (comprobar(&a, 201), comprobar(&b, 201));
    assert_ne!(token(&a["enlace"]), token(&b["enlace"]));
    assert_eq!(sin_revocar(&pool).await, 1);
}

/// El token solo está en su columna y en la respuesta de quien comparte.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_el_token_no_sale_en_eventos_recibos_trazas_ni_errores(pool: PgPool) {
    let api = preparar(&pool).await;
    let (trazas, _guarda) = capturar_trazas();
    let enlace = crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    let secreto = token(&enlace).to_owned();
    let huella: String = sqlx::query_scalar("SELECT token_hash FROM enlaces")
        .fetch_one(&pool)
        .await
        .unwrap();
    comprobar(
        &patch(
            &api,
            EDITOR_BAJIO,
            DE_BAJIO,
            2,
            json!({"mostrar_mapa": false}),
        )
        .await,
        200,
    );
    comprobar(&api.get(&ruta(DE_BAJIO), EDITOR_BAJIO).await, 200);
    abrir(&api, &secreto).await;
    // Un fallo de la base: su detalle lleva la fila entera.
    sql(
        &pool,
        "ALTER TABLE enlaces ADD CONSTRAINT falla CHECK (mostrar_horarios) NOT VALID",
    )
    .await;
    let fallo = patch(
        &api,
        EDITOR_BAJIO,
        DE_BAJIO,
        3,
        json!({"mostrar_horarios": false}),
    )
    .await;
    rechazada(&fallo, 500, "error_interno");
    assert!(!fallo.texto.contains(&secreto));
    sql(&pool, "ALTER TABLE enlaces DROP CONSTRAINT falla").await;
    assert_eq!(delete(&api, EDITOR_BAJIO, DE_BAJIO).await.estado, 204);

    let trazas = trazas.texto();
    assert!(trazas.contains("error de PostgreSQL"), "{trazas}");
    let rastro = rastro(&pool).await;
    assert!(rastro.contains("enlace_revocado") && rastro.contains("enlace_id"));
    for (donde, texto) in [("trazas", &trazas), ("base", &rastro)] {
        assert!(!texto.contains(&secreto), "el token está en: {donde}");
        assert!(!texto.contains(&huella), "la huella está en: {donde}");
    }
    // Tras revocar, la columna del token también queda vacía.
    let en_claro: i64 = sqlx::query_scalar("SELECT count(token) FROM enlaces")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(en_claro, 0);
}

// ── R2 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_ver_devuelve_el_activo_o_404(pool: PgPool) {
    let api = preparar(&pool).await;
    rechazada(
        &api.get(&ruta(DE_BAJIO), EDITOR_BAJIO).await,
        404,
        "no_encontrado",
    );
    let creado = crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({"vigencia": "30d"})).await;
    // Lo ve quien lo creó y también monitoreo.
    for usuario in [EDITOR_BAJIO, MONITORISTA] {
        let visto = api.get(&ruta(DE_BAJIO), usuario).await;
        assert_eq!(comprobar(&visto, 200), json!({ "enlace": creado }));
        assert_eq!(visto.cabecera(header::CACHE_CONTROL), "no-store");
    }
    assert_eq!(acciones(&pool).await.len(), 1, "ver no deja evento");
    envejecer(&pool, 721).await;
    rechazada(
        &api.get(&ruta(DE_BAJIO), EDITOR_BAJIO).await,
        404,
        "no_encontrado",
    );
}

// ── R3 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_actualizar_conserva_el_token_y_lo_omitido(pool: PgPool) {
    let api = preparar(&pool).await;
    let creado = crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({"vigencia": "7d"})).await;
    let creacion = "SELECT creado_en::text FROM enlaces";
    let antes: String = sqlx::query_scalar(creacion).fetch_one(&pool).await.unwrap();
    let cambio = patch(
        &api,
        MONITORISTA,
        DE_BAJIO,
        2,
        json!({"mostrar_operador": true}),
    )
    .await;
    let cambiado = comprobar(&cambio, 200)["enlace"].take();
    let mut esperado = creado.clone();
    esperado["mostrar_operador"] = json!(true);
    assert_eq!(cambiado, esperado, "solo cambia lo pedido");
    assert_eq!(cambio.cabecera(header::CACHE_CONTROL), "no-store");

    // La vigencia cuenta desde la creación, no desde el cambio.
    envejecer(&pool, 48).await;
    let cambio = patch(&api, EDITOR_BAJIO, DE_BAJIO, 3, json!({"vigencia": "30d"})).await;
    let cambiado = comprobar(&cambio, 200)["enlace"].take();
    assert_eq!(cambiado["url"], creado["url"]);
    let (horas, creado_despues): (f64, String) = sqlx::query_as(
        "SELECT extract(epoch FROM vence_el - creado_en)::float8 / 3600, \
                (creado_en + interval '48 hours')::text FROM enlaces",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(horas, 720.0);
    assert_eq!(creado_despues, antes, "la creación no cambia");
    let vista = comprobar(&abrir(&api, token(&creado)).await, 200);
    assert!(vista["operador"].is_string(), "{vista}");

    // Cada evento lleva solo lo que cambió.
    let eventos = eventos(&pool).await;
    assert_eq!(
        eventos[1],
        (
            "enlace_actualizado".to_owned(),
            MONITORISTA,
            Some(json!({"mostrar_operador": false})),
            Some(json!({"mostrar_operador": true}))
        )
    );
    let (accion, _, antes, despues) = &eventos[2];
    assert_eq!(accion, "enlace_actualizado");
    assert_eq!(despues, &Some(json!({"vence_el": cambiado["vence_el"]})));
    let antes = antes.as_ref().unwrap().as_object().unwrap();
    assert!(antes.len() == 1 && antes.contains_key("vence_el"));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_una_vigencia_que_ya_paso_no_mata_el_enlace(pool: PgPool) {
    let api = preparar(&pool).await;
    let creado = crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({"vigencia": "30d"})).await;
    envejecer(&pool, 25 * 24).await;
    let respuesta = patch(
        &api,
        EDITOR_BAJIO,
        DE_BAJIO,
        2,
        json!({"mostrar_mapa": false, "vigencia": "7d"}),
    )
    .await;
    rechazada(&respuesta, 400, "datos_invalidos");
    assert!(respuesta.error().1.contains("«vigencia»"));
    let visto = api.ok(&ruta(DE_BAJIO), EDITOR_BAJIO).await;
    assert_eq!(visto["enlace"]["mostrar_mapa"], true, "no cambió nada");
    assert_eq!(abrir(&api, token(&creado)).await.estado, 200);
    assert_eq!(acciones(&pool).await, ["enlace_creado"]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_guardar_lo_mismo_no_deja_evento(pool: PgPool) {
    let api = preparar(&pool).await;
    let creado = crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    let igual = patch(
        &api,
        EDITOR_BAJIO,
        DE_BAJIO,
        2,
        json!({"mostrar_mapa": true, "vigencia": "24h"}),
    )
    .await;
    assert_eq!(comprobar(&igual, 200)["enlace"], creado);
    assert_eq!(acciones(&pool).await, ["enlace_creado"]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_r4_sin_enlace_activo_404(pool: PgPool) {
    let api = preparar(&pool).await;
    let cambio = json!({"mostrar_mapa": false});
    rechazada(
        &patch(&api, EDITOR_BAJIO, DE_BAJIO, 1, cambio.clone()).await,
        404,
        "no_encontrado",
    );
    rechazada(
        &delete(&api, EDITOR_BAJIO, DE_BAJIO).await,
        404,
        "no_encontrado",
    );
    crear(&api, EDITOR_BAJIO, DE_BAJIO, 2, json!({})).await;
    envejecer(&pool, 25).await;
    rechazada(
        &patch(&api, EDITOR_BAJIO, DE_BAJIO, 3, cambio).await,
        404,
        "no_encontrado",
    );
    rechazada(
        &delete(&api, EDITOR_BAJIO, DE_BAJIO).await,
        404,
        "no_encontrado",
    );
    assert_eq!(acciones(&pool).await, ["enlace_creado"]);
}

// ── R4 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_revocar_apaga_la_url_y_borra_el_token(pool: PgPool) {
    let api = preparar(&pool).await;
    let creado = crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    let respuesta = delete(&api, MONITORISTA, DE_BAJIO).await;
    assert_eq!(respuesta.estado, 204);
    assert_eq!(respuesta.texto, "");
    rechazada(&abrir(&api, token(&creado)).await, 404, "no_encontrado");
    rechazada(
        &api.get(&ruta(DE_BAJIO), EDITOR_BAJIO).await,
        404,
        "no_encontrado",
    );
    rechazada(
        &delete(&api, MONITORISTA, DE_BAJIO).await,
        404,
        "no_encontrado",
    );
    let eventos = eventos(&pool).await;
    assert_eq!(eventos.len(), 2);
    assert_eq!(
        (eventos[1].0.as_str(), eventos[1].1),
        ("enlace_revocado", MONITORISTA)
    );
    assert_eq!(eventos[1].2.as_ref().unwrap()["mostrar_horarios"], true);
    assert_eq!(eventos[1].3, None);
    // Queda la fila con su huella, sin el token.
    let (filas, tokens, huellas): (i64, i64, i64) =
        sqlx::query_as("SELECT count(*), count(token), count(token_hash) FROM enlaces")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((filas, tokens, huellas), (1, 0, 1));
}

// ── R6 ──────────────────────────────────────────────────────────────────

/// Las cuatro operaciones de `usuario` sobre `viaje`.
async fn las_cuatro(api: &Api, usuario: i64, viaje: i64) -> Vec<comun::lectura::Respuesta> {
    vec![
        post(api, usuario, viaje, 90, json!({})).await,
        api.get(&ruta(viaje), usuario).await,
        patch(api, usuario, viaje, 91, json!({"mostrar_mapa": false})).await,
        delete(api, usuario, viaje).await,
    ]
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_el_editor_de_un_cliente_no_toca_los_viajes_de_otro(pool: PgPool) {
    let api = preparar(&pool).await;
    let del_norte = crear(&api, MONITORISTA, DEL_NORTE, 1, json!({})).await;
    let ajeno = las_cuatro(&api, EDITOR_BAJIO, DEL_NORTE).await;
    let inexistente = las_cuatro(&api, EDITOR_BAJIO, 999_999).await;
    for (ajeno, inexistente) in ajeno.iter().zip(&inexistente) {
        rechazada(ajeno, 404, "no_encontrado");
        assert_eq!(ajeno.texto, inexistente.texto, "no dice si el viaje existe");
        assert!(!ajeno.texto.contains(token(&del_norte)));
    }
    // El enlace del otro cliente sigue igual.
    assert_eq!(abrir(&api, token(&del_norte)).await.estado, 200);
    assert_eq!(acciones(&pool).await, ["enlace_creado"]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_un_lector_recibe_403_y_sin_sesion_401(pool: PgPool) {
    let api = preparar(&pool).await;
    crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    for lector in [LECTOR_BAJIO, LECTOR_DOS_CLIENTES] {
        for respuesta in las_cuatro(&api, lector, DE_BAJIO).await {
            rechazada(&respuesta, 403, "sin_permiso");
        }
    }
    for metodo in [Method::POST, Method::GET, Method::PATCH, Method::DELETE] {
        let anonimo = api.pedir(metodo.clone(), &ruta(DE_BAJIO), None).await;
        rechazada(&anonimo, 401, "sin_sesion");
        // Monitoreo necesita el doble factor.
        let sin_factor = api.token_de(MONITORISTA, false);
        let respuesta = api.pedir(metodo, &ruta(DE_BAJIO), Some(&sin_factor)).await;
        rechazada(&respuesta, 403, "doble_factor_requerido");
    }
    assert_eq!(acciones(&pool).await, ["enlace_creado"]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_head_y_otros_metodos_no_se_permiten(pool: PgPool) {
    let api = preparar(&pool).await;
    crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    let sesion = api.token_de(EDITOR_BAJIO, true);
    for metodo in [Method::HEAD, Method::PUT] {
        let respuesta = api.pedir(metodo, &ruta(DE_BAJIO), Some(&sesion)).await;
        assert_eq!(respuesta.estado, 405);
        assert_eq!(respuesta.cabecera(header::ALLOW), "GET,POST,PATCH,DELETE");
    }
}

/// Una transacción como `tracker_app` de un usuario del escenario.
async fn como(pool: &PgPool, id: i64, rol: Rol, clientes: &[i64]) -> TransaccionDeUsuario {
    let usuario = Usuario {
        id,
        rol,
        clientes: clientes.to_vec(),
    };
    transaccion_de_usuario(pool, &usuario).await.unwrap()
}

fn codigo(error: &sqlx::Error) -> String {
    error
        .as_database_error()
        .and_then(|e| e.code())
        .unwrap_or_default()
        .into_owned()
}

const INSERTAR: &str = "INSERT INTO enlaces (viaje_id, token_hash, token, mostrar_mapa, \
        mostrar_horarios, mostrar_operador, vence_el, creado_por) \
     VALUES ($1, encode(sha256(convert_to($2, 'UTF8')), 'hex'), $2, true, true, false, \
             now() + interval '1 hour', $3)";

/// El aislamiento no depende de la API: RLS lo impone con SQL sin filtros.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_rls_aisla_a_los_clientes_con_sql_directo(pool: PgPool) {
    let api = preparar(&pool).await;
    let de_bajio = crear(&api, MONITORISTA, DE_BAJIO, 1, json!({})).await;
    crear(&api, MONITORISTA, DEL_NORTE, 2, json!({})).await;

    for (id, rol, clientes, esperados) in [
        (
            MONITORISTA,
            Rol::Monitorista,
            &[][..],
            vec![DE_BAJIO, DEL_NORTE],
        ),
        (EDITOR_BAJIO, Rol::ClienteEditor, &[BAJIO], vec![DE_BAJIO]),
        (LECTOR_BAJIO, Rol::ClienteLector, &[BAJIO], vec![]),
        (
            LECTOR_DOS_CLIENTES,
            Rol::ClienteLector,
            &[NORTE, BAJIO],
            vec![],
        ),
    ] {
        let mut tx = como(&pool, id, rol, clientes).await;
        let vistos: Vec<i64> = sqlx::query_scalar("SELECT viaje_id FROM enlaces ORDER BY 1")
            .fetch_all(tx.conexion())
            .await
            .unwrap();
        assert_eq!(vistos, esperados, "usuario {id}");
    }

    // Editar sin filtro solo alcanza al propio; un lector no alcanza ninguno.
    for (id, rol, filas) in [
        (EDITOR_BAJIO, Rol::ClienteEditor, 1),
        (LECTOR_BAJIO, Rol::ClienteLector, 0),
    ] {
        let mut tx = como(&pool, id, rol, &[BAJIO]).await;
        let cambiados = sqlx::query("UPDATE enlaces SET mostrar_mapa = false")
            .execute(tx.conexion())
            .await
            .unwrap()
            .rows_affected();
        assert_eq!(cambiados, filas, "usuario {id}");
    }

    // Insertar para el viaje de otro cliente, con otro autor o siendo lector.
    let nuevo = "C".repeat(43);
    for (id, rol, viaje, autor) in [
        (EDITOR_BAJIO, Rol::ClienteEditor, DEL_NORTE, EDITOR_BAJIO),
        (EDITOR_BAJIO, Rol::ClienteEditor, OTRO_DE_BAJIO, MONITORISTA),
        (
            LECTOR_BAJIO,
            Rol::ClienteLector,
            OTRO_DE_BAJIO,
            LECTOR_BAJIO,
        ),
        (MONITORISTA, Rol::Monitorista, 999_999, MONITORISTA),
    ] {
        let mut tx = como(&pool, id, rol, &[BAJIO]).await;
        let error = sqlx::query(INSERTAR)
            .bind(viaje)
            .bind(&nuevo)
            .bind(autor)
            .execute(tx.conexion())
            .await
            .unwrap_err();
        assert_eq!(codigo(&error), "42501", "usuario {id}, viaje {viaje}");
    }
    // El propio sí se puede.
    let mut tx = como(&pool, EDITOR_BAJIO, Rol::ClienteEditor, &[BAJIO]).await;
    sqlx::query(INSERTAR)
        .bind(OTRO_DE_BAJIO)
        .bind(&nuevo)
        .bind(EDITOR_BAJIO)
        .execute(tx.conexion())
        .await
        .unwrap();
    drop(tx);

    // Un enlace revocado no se puede revivir ni apuntar a otro token.
    let mut tx = como(&pool, EDITOR_BAJIO, Rol::ClienteEditor, &[BAJIO]).await;
    let error = sqlx::query("UPDATE enlaces SET token = $1")
        .bind(&nuevo)
        .execute(tx.conexion())
        .await
        .unwrap_err();
    assert_eq!(codigo(&error), "23514");
    drop(tx);
    assert_eq!(delete(&api, EDITOR_BAJIO, DE_BAJIO).await.estado, 204);
    let mut tx = como(&pool, MONITORISTA, Rol::Monitorista, &[]).await;
    let revividos =
        sqlx::query("UPDATE enlaces SET token = $1, revocado_en = NULL WHERE viaje_id = $2")
            .bind(token(&de_bajio))
            .bind(DE_BAJIO)
            .execute(tx.conexion())
            .await
            .unwrap()
            .rows_affected();
    assert_eq!(revividos, 0);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_ningun_rol_de_la_api_lee_la_huella(pool: PgPool) {
    for rol in ["tracker_app", "tracker_servicio", "tracker_importador"] {
        let (huella, ejecuta, borra): (bool, bool, bool) = sqlx::query_as(
            "SELECT has_column_privilege($1, 'enlaces', 'token_hash', 'SELECT'), \
                    has_function_privilege($1, 'tracker_enlace_publico(text)', 'EXECUTE'), \
                    has_table_privilege($1, 'enlaces', 'DELETE')",
        )
        .bind(rol)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(!huella && !borra, "{rol}");
        assert_eq!(ejecuta, rol == "tracker_servicio", "{rol}");
    }
    // Y de verdad: ni siquiera para comparar.
    let mut tx = como(&pool, MONITORISTA, Rol::Monitorista, &[]).await;
    let error = sqlx::query("SELECT id FROM enlaces WHERE token_hash = 'x'")
        .execute(tx.conexion())
        .await
        .unwrap_err();
    assert_eq!(codigo(&error), "42501");
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_servicio")
        .execute(&mut *tx)
        .await
        .unwrap();
    let error = sqlx::query("SELECT token FROM enlaces")
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(codigo(&error), "42501");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_r6_los_eventos_de_un_enlace_tienen_dueno_y_campos_cerrados(pool: PgPool) {
    let api = preparar(&pool).await;
    crear(&api, MONITORISTA, DE_BAJIO, 1, json!({})).await;
    crear(&api, MONITORISTA, DEL_NORTE, 2, json!({})).await;
    const EVENTO: &str = "INSERT INTO bitacora_eventos (operacion_id, actor_id, actor_nombre, \
            accion, entidad, entidad_id, cliente_id, viaje_id, folio, despues) \
         SELECT gen_random_uuid(), u.id, u.nombre, $1, 'enlace', e.id, v.cliente_id, v.id, \
                v.folio, $2::text::jsonb \
           FROM usuarios u, enlaces e JOIN viajes v ON v.id = e.viaje_id \
          WHERE u.id = $3 AND e.viaje_id = $4";
    // Ni el token ni la URL caben, tampoco para monitoreo ni para el dueño.
    for (accion, datos) in [
        ("enlace_creado", json!({"token": "x"})),
        (
            "enlace_creado",
            json!({"mostrar_mapa": true, "url": "/s/x"}),
        ),
        ("otra_cosa", json!({"mostrar_mapa": true})),
    ] {
        let mut tx = como(&pool, MONITORISTA, Rol::Monitorista, &[]).await;
        let error = sqlx::query(EVENTO)
            .bind(accion)
            .bind(datos.to_string())
            .bind(MONITORISTA)
            .bind(DE_BAJIO)
            .execute(tx.conexion())
            .await
            .unwrap_err();
        assert!(
            ["23514", "42501"].contains(&codigo(&error).as_str()),
            "{error}"
        );
    }
    // Un cliente escribe el suyo, no el de otro cliente ni a nombre de otro.
    let datos = json!({"mostrar_mapa": true}).to_string();
    const A_MANO: &str = "INSERT INTO bitacora_eventos (operacion_id, actor_id, actor_nombre, \
            accion, entidad, entidad_id, cliente_id, viaje_id, folio) \
         VALUES (gen_random_uuid(), $1, $2, 'enlace_creado', 'enlace', $3, $4, $5, $6)";
    let ids: Vec<(i64, i64, i64, String)> = sqlx::query_as(
        "SELECT e.id, v.cliente_id, v.id, v.folio::text FROM enlaces e \
           JOIN viajes v ON v.id = e.viaje_id ORDER BY v.id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let (propio, ajeno) = (&ids[0], &ids[1]);
    for (actor, nombre, fila, cliente) in [
        (EDITOR_BAJIO, "Editor Bajío", ajeno, NORTE),
        (EDITOR_BAJIO, "Editor Bajío", ajeno, BAJIO),
        (EDITOR_BAJIO, "Otra persona", propio, BAJIO),
        (MONITORISTA, "Editor Bajío", propio, BAJIO),
    ] {
        let mut tx = como(&pool, EDITOR_BAJIO, Rol::ClienteEditor, &[BAJIO]).await;
        let error = sqlx::query(A_MANO)
            .bind(actor)
            .bind(nombre)
            .bind(fila.0)
            .bind(cliente)
            .bind(fila.2)
            .bind(&fila.3)
            .execute(tx.conexion())
            .await
            .unwrap_err();
        assert_eq!(codigo(&error), "42501", "{actor} {nombre} {cliente}");
    }
    let mut tx = como(&pool, EDITOR_BAJIO, Rol::ClienteEditor, &[BAJIO]).await;
    sqlx::query(EVENTO)
        .bind("enlace_creado")
        .bind(&datos)
        .bind(EDITOR_BAJIO)
        .bind(DE_BAJIO)
        .execute(tx.conexion())
        .await
        .unwrap();
}

// ── R7: la función real ─────────────────────────────────────────────────

/// La vista pública dice «con retraso» en los mismos viajes que el detalle.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_el_retraso_y_el_operador_son_los_del_detalle(pool: PgPool) {
    preparar(&pool).await;
    // El detalle usa el reloj de la API y el enlace, el de la base: se igualan.
    let jwks = JwksLocal::con_la_principal().await;
    let mut estado = estado(pool.clone(), jwks.verificador(RelojDePrueba::nuevo()));
    estado.reloj = Arc::new(RelojFijo(SystemTime::now()));
    let api = Api::con_router(router(estado), jwks);
    let lista = api.ok("/api/v2/viajes?limite=500", MONITORISTA).await;
    let viajes: Vec<i64> = sqlx::query_scalar(
        "SELECT v.id FROM viajes v JOIN unidades u ON u.id = v.unidad_id AND u.activo \
           JOIN clientes c ON c.id = v.cliente_id AND c.activo \
          WHERE v.eliminado_at IS NULL ORDER BY v.id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(lista["viajes"].as_array().unwrap().len() > 3);
    let mut retrasos = Vec::new();
    for (n, viaje) in viajes.iter().enumerate() {
        let respuesta = post(
            &api,
            MONITORISTA,
            *viaje,
            u32::try_from(n).unwrap() + 1,
            json!({"mostrar_operador": true}),
        )
        .await;
        let detalle = api
            .get(&format!("/api/v2/viajes/{viaje}"), MONITORISTA)
            .await;
        if detalle.estado != 200 {
            rechazada(&respuesta, 404, "no_encontrado");
            continue;
        }
        let detalle = detalle.json()["viaje"].take();
        let enlace = comprobar(&respuesta, 201)["enlace"].take();
        let vista = comprobar(&abrir(&api, token(&enlace)).await, 200);
        for campo in ["con_retraso", "estado", "folio"] {
            assert_eq!(vista[campo], detalle[campo], "{viaje} {campo}");
        }
        assert_eq!(vista["operador"], detalle["operador"], "{viaje}");
        retrasos.push(vista["con_retraso"].as_bool().unwrap());
    }
    assert!(
        retrasos.contains(&true) && retrasos.contains(&false),
        "{retrasos:?}"
    );
}

/// La función aplica la visibilidad del detalle y recorta dentro de la base.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_r8_la_funcion_solo_devuelve_lo_visible_y_permitido(pool: PgPool) {
    let api = preparar(&pool).await;
    let enlace = crear(
        &api,
        EDITOR_BAJIO,
        DE_BAJIO,
        1,
        json!({"mostrar_horarios": false}),
    )
    .await;
    let secreto = token(&enlace);
    const CRUDA: &str = "SELECT operador_nombre, tramos FROM \
        tracker_enlace_publico(encode(sha256(convert_to($1, 'UTF8')), 'hex'))";
    let (operador, tramos): (Option<String>, Value) = sqlx::query_as(CRUDA)
        .bind(secreto)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(operador, None, "sin permiso no sale ni de la base");
    let claves: Vec<&String> = tramos[0].as_object().unwrap().keys().collect();
    // `estado` sí sale de la función (interno, para `tramo_en_curso` de R7);
    // el DTO público no lo serializa, como prueba la lista cerrada de
    // `enlaces_publico.rs`.
    let sin_horarios = [
        "ruta",
        "origen",
        "destino",
        "lugar_carga",
        "tramo_numero",
        "estado",
    ];
    assert_eq!(claves.len(), sin_horarios.len(), "{claves:?}");
    assert!(claves.iter().all(|c| sin_horarios.contains(&c.as_str())));

    // Un tramo cancelado o en la papelera no sale.
    let visibles = tramos.as_array().unwrap().len();
    assert!(visibles > 1);
    sql(
        &pool,
        "UPDATE viaje_tramos SET estado = 'cancelado' WHERE id = 13",
    )
    .await;
    let vista = comprobar(&abrir(&api, secreto).await, 200);
    assert_eq!(vista["tramos"].as_array().unwrap().len(), visibles - 1);

    // Con la unidad o el cliente inactivos el detalle no existe: el enlace tampoco.
    for (apagar, prender) in [
        (
            "UPDATE unidades SET activo = false WHERE id = 3",
            "UPDATE unidades SET activo = true WHERE id = 3",
        ),
        (
            "UPDATE clientes SET activo = false WHERE id = 2",
            "UPDATE clientes SET activo = true WHERE id = 2",
        ),
    ] {
        sql(&pool, apagar).await;
        rechazada(&abrir(&api, secreto).await, 404, "no_encontrado");
        rechazada(
            &api.get(&ruta(DE_BAJIO), MONITORISTA).await,
            404,
            "no_encontrado",
        );
        sql(&pool, prender).await;
    }
    assert_eq!(abrir(&api, secreto).await.estado, 200);

    // Un viaje cancelado se ve como cancelado y sin retraso.
    sql(
        &pool,
        "UPDATE viaje_tramos SET estado = 'cancelado' WHERE viaje_id = 5; \
         UPDATE viajes SET estado = 'cancelado' WHERE id = 5",
    )
    .await;
    let vista = comprobar(&abrir(&api, secreto).await, 200);
    assert_eq!(vista["estado"], "cancelado");
    assert_eq!(vista["con_retraso"], false);
}

// ── R19 ─────────────────────────────────────────────────────────────────

const MOTIVO: &str = "Captura duplicada";

/// Manda el viaje, o uno de sus tramos, a la papelera por la ruta de la 13.
async fn a_la_papelera(api: &Api, viaje: i64, tramo: Option<i64>, clave: &str) -> Value {
    let version = api
        .ok(&format!("/api/v2/viajes/{viaje}"), MONITORISTA)
        .await["viaje"]["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let destino = match tramo {
        Some(tramo) => format!("viajes/{viaje}/tramos/{tramo}/papelera"),
        None => format!("viajes/{viaje}/papelera"),
    };
    con_version(api, &destino, &version, clave, json!({"motivo": MOTIVO})).await
}

async fn con_version(api: &Api, destino: &str, version: &str, clave: &str, datos: Value) -> Value {
    use axum::body::{Body, to_bytes};
    use tower::ServiceExt;
    let peticion = axum::http::Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v2/{destino}"))
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(MONITORISTA, true)),
        )
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::IF_MATCH, format!("\"{version}\""))
        .header(
            "Idempotency-Key",
            format!("00000000-0000-4000-8000-{clave:0>12}"),
        )
        .body(Body::from(datos.to_string()))
        .unwrap();
    let (partes, cuerpo) = api
        .app
        .clone()
        .oneshot(peticion)
        .await
        .unwrap()
        .into_parts();
    let cuerpo = to_bytes(cuerpo, usize::MAX).await.unwrap();
    let texto = String::from_utf8(cuerpo.to_vec()).unwrap();
    assert_eq!(partes.status, 200, "{destino}: {texto}");
    serde_json::from_str(&texto).unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_la_papelera_revoca_el_enlace_y_restaurar_no_lo_revive(pool: PgPool) {
    let api = preparar(&pool).await;
    let creado = crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    let de_otro = crear(&api, EDITOR_BAJIO, OTRO_DE_BAJIO, 2, json!({})).await;
    let baja = a_la_papelera(&api, DE_BAJIO, None, "1").await;
    rechazada(&abrir(&api, token(&creado)).await, 404, "no_encontrado");
    assert_eq!(abrir(&api, token(&de_otro)).await.estado, 200);
    // El mismo actor y la misma operación que la baja del viaje.
    let (operacion, actor, del_token): (String, i64, i64) = sqlx::query_as(
        "SELECT operacion_id::text, actor_id, (SELECT count(token) FROM enlaces \
                 WHERE viaje_id = $1) FROM bitacora_eventos WHERE accion = 'enlace_revocado'",
    )
    .bind(DE_BAJIO)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (json!(operacion), actor, del_token),
        (baja["operacion"].clone(), MONITORISTA, 0)
    );
    // En la papelera nadie crea ni ve su enlace, tampoco monitoreo.
    for usuario in [EDITOR_BAJIO, MONITORISTA] {
        for respuesta in las_cuatro(&api, usuario, DE_BAJIO).await {
            rechazada(&respuesta, 404, "no_encontrado");
        }
    }

    let operacion = baja["operacion"].as_str().unwrap();
    con_version(
        &api,
        &format!("papelera/{operacion}/restauraciones"),
        baja["version"].as_str().unwrap(),
        "2",
        json!({"operacion": operacion}),
    )
    .await;
    rechazada(&abrir(&api, token(&creado)).await, 404, "no_encontrado");
    rechazada(
        &api.get(&ruta(DE_BAJIO), EDITOR_BAJIO).await,
        404,
        "no_encontrado",
    );
    // El reintento del alta tampoco lo recupera.
    rechazada(
        &post(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await,
        409,
        "conflicto",
    );
    let nuevo = crear(&api, EDITOR_BAJIO, DE_BAJIO, 3, json!({})).await;
    assert_ne!(token(&nuevo), token(&creado));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_un_tramo_no_revoca_y_el_ultimo_si(pool: PgPool) {
    let api = preparar(&pool).await;
    let creado = crear(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})).await;
    let tramos: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM viaje_tramos WHERE viaje_id = $1 AND eliminado_at IS NULL \
            AND estado <> 'cancelado' ORDER BY id DESC",
    )
    .bind(DE_BAJIO)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(tramos.len() > 1);
    for (n, tramo) in tramos.iter().enumerate() {
        a_la_papelera(&api, DE_BAJIO, Some(*tramo), &(n + 1).to_string()).await;
        let ultimo = n + 1 == tramos.len();
        let estado = abrir(&api, token(&creado)).await.estado;
        assert_eq!(estado, if ultimo { 404 } else { 200 }, "tramo {tramo}");
    }
    assert_eq!(acciones(&pool).await, ["enlace_creado", "enlace_revocado"]);
    assert_eq!(sin_revocar(&pool).await, 0);
}

/// Un alta que espera a que termine la baja del viaje vuelve a mirarlo: no deja
/// un enlace vivo en la papelera.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_un_alta_que_espera_a_la_papelera_no_deja_un_enlace_vivo(pool: PgPool) {
    let api = preparar(&pool).await;
    // El bloqueo por viaje que toma la papelera antes de leer.
    let mut baja = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('viaje:' || $1, 0))")
        .bind(DE_BAJIO.to_string())
        .execute(&mut *baja)
        .await
        .unwrap();
    let eliminar = async {
        let mut espera = false;
        for _ in 0..200 {
            espera = sqlx::query_scalar(
                "SELECT EXISTS (SELECT FROM pg_locks WHERE locktype = 'advisory' AND NOT granted \
                    AND database = (SELECT oid FROM pg_database WHERE datname = current_database()))",
            )
            .fetch_one(&mut *baja)
            .await
            .unwrap();
            if espera {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        assert!(espera, "el alta no esperó el bloqueo del viaje");
        sqlx::query("UPDATE viajes SET eliminado_at = now() WHERE id = $1")
            .bind(DE_BAJIO)
            .execute(&mut *baja)
            .await
            .unwrap();
        baja.commit().await.unwrap();
    };
    let (alta, ()) = tokio::join!(post(&api, EDITOR_BAJIO, DE_BAJIO, 1, json!({})), eliminar);
    rechazada(&alta, 404, "no_encontrado");
    assert_eq!(sin_revocar(&pool).await, 0);
}
