//! Campana de mensajes sin leer y sus marcas (mensajes-viaje, R7, R8).

#![allow(clippy::unwrap_used)]

mod comun;

use axum::http::{Method, header};
use comun::administracion::{Con, comprobar, contar, enviar_crudo, rechazada, sql};
use comun::enlaces::{DE_BAJIO, DEL_NORTE, OTRO_DE_BAJIO, preparar};
use comun::lectura::{ADMIN, Api, LECTOR_BAJIO, LECTOR_NORTE, MONITORISTA, SIN_CLIENTES};
use serde_json::{Value, json};
use sqlx::PgPool;
use tracker_api::casos::mensajes::notificaciones_mensajes::{Marca, marcar_leidos};
use tracker_api::domain::roles::{Rol, Usuario};

const CAMPANA: &str = "/api/v2/notificaciones/mensajes";
const MARCAR_LEIDA: &str = "/api/v2/notificaciones/mensajes/marcar-leida";
const MARCAR_TODAS: &str = "/api/v2/notificaciones/mensajes/marcar-todas";
const MENSAJE_MARCAS: &str = "La aplicación está en modo solo lectura durante la convivencia. \
     Las marcas de lectura se habilitarán tras el corte.";

/// Un mensaje escrito directo en la base, sin evento, con la hora indicada.
async fn escribir(pool: &PgPool, viaje: i64, origen: &str, cuerpo: &str, hora: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO viaje_mensajes (viaje_id, cliente_id, autor_id, autor_nombre, origen, cuerpo, \
                                     regla_proponente, created_at) \
         SELECT id, cliente_id, CASE WHEN $2 = 'regla' THEN NULL ELSE 1 END, 'Autor de prueba', \
                $2, $3, CASE WHEN $2 = 'regla' THEN 'cita-vencida' END, $4::text::timestamptz \
           FROM viajes WHERE id = $1 RETURNING id",
    )
    .bind(viaje)
    .bind(origen)
    .bind(cuerpo)
    .bind(hora)
    .fetch_one(pool)
    .await
    .unwrap()
}

fn campos(valor: &Value) -> Vec<&str> {
    let mut campos: Vec<&str> = valor
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    campos.sort_unstable();
    campos
}

async fn marcar(api: &Api, usuario: i64, ruta: &str, cuerpo: Value) -> Value {
    // Las pruebas anteriores a la revisión (2026-12-17) marcaban sin `hasta`:
    // se les inyecta un tope inalcanzable salvo las que lo prueban a propósito
    // con `enviar_crudo`.
    let mut cuerpo = cuerpo;
    if let Some(objeto) = cuerpo.as_object_mut() {
        objeto.entry("hasta").or_insert(json!(9_999_999_999i64));
    }
    let respuesta = enviar_crudo(
        api,
        usuario,
        Method::POST,
        ruta,
        Con::Nada,
        cuerpo.to_string(),
    )
    .await;
    comprobar(&respuesta, 200)
}

async fn fase(pool: &PgPool, encendida: bool) {
    sqlx::query("SELECT tracker_cambiar_fase($1, 'prueba de la campana')")
        .bind(encendida)
        .execute(pool)
        .await
        .unwrap();
}

// ── R7 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_monitoreo_ve_solo_mensajes_del_cliente_con_sus_campos_y_orden(pool: PgPool) {
    let api = preparar(&pool).await;
    escribir(&pool, DE_BAJIO, "cliente", "uno", "2026-12-11T17:00:00Z").await;
    escribir(&pool, DE_BAJIO, "monitoreo", "mio", "2026-12-11T17:30:00Z").await;
    escribir(&pool, DE_BAJIO, "cliente", "dos", "2026-12-11T18:00:00Z").await;
    escribir(
        &pool,
        DE_BAJIO,
        "regla",
        "de la regla",
        "2026-12-11T19:00:00Z",
    )
    .await;
    escribir(&pool, DE_BAJIO, "cliente", "tres", "2026-12-11T20:00:00Z").await;
    escribir(
        &pool,
        DEL_NORTE,
        "cliente",
        "del norte",
        "2026-12-11T21:00:00Z",
    )
    .await;

    let folio: String = sqlx::query_scalar("SELECT folio FROM viajes WHERE id = $1")
        .bind(DE_BAJIO)
        .fetch_one(&pool)
        .await
        .unwrap();
    for usuario in [MONITORISTA, ADMIN] {
        let respuesta = api.get(CAMPANA, usuario).await;
        let lista = comprobar(&respuesta, 200);
        assert_eq!(respuesta.cabecera(header::CACHE_CONTROL), "no-store");
        assert_eq!(
            campos(&lista),
            ["conversaciones", "no_leidos", "solo_lectura"]
        );
        assert_eq!(lista["solo_lectura"], false);
        // 3 del cliente en Bajío (el de regla y el propio no cuentan) y 1 del Norte.
        assert_eq!(lista["no_leidos"], 4);
        let conversaciones = lista["conversaciones"].as_array().unwrap();
        assert_eq!(conversaciones.len(), 2);
        // Orden: la de mensaje más reciente primero (Norte, 21:00).
        assert_eq!(conversaciones[0]["viaje_id"], DEL_NORTE);
        let bajio = &conversaciones[1];
        assert_eq!(bajio["viaje_id"], DE_BAJIO);
        assert_eq!(bajio["folio"], folio);
        assert_eq!(bajio["cliente"], "Logística Bajío");
        assert_eq!(bajio["no_leidos"], 3);
        assert_eq!(
            campos(bajio),
            [
                "cliente",
                "folio",
                "no_leidos",
                "ultimo_mensaje",
                "viaje_id"
            ]
        );
        let ultimo = &bajio["ultimo_mensaje"];
        assert_eq!(
            campos(ultimo),
            ["autor_nombre", "created_at", "cuerpo", "id", "origen"]
        );
        assert_eq!(ultimo["cuerpo"], "tres");
        assert_eq!(ultimo["origen"], "cliente");
        assert_eq!(ultimo["created_at"], "2026-12-11T14:00:00-06:00");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_cliente_ve_monitoreo_y_regla_pero_no_lo_suyo_y_sin_ajenos_vacio(pool: PgPool) {
    let api = preparar(&pool).await;
    escribir(
        &pool,
        DE_BAJIO,
        "monitoreo",
        "del monitoreo",
        "2026-12-11T17:00:00Z",
    )
    .await;
    escribir(&pool, DE_BAJIO, "cliente", "mio", "2026-12-11T18:00:00Z").await;
    escribir(
        &pool,
        DE_BAJIO,
        "regla",
        "de la regla",
        "2026-12-11T19:00:00Z",
    )
    .await;

    let lista = api.ok(CAMPANA, LECTOR_BAJIO).await;
    assert_eq!(lista["no_leidos"], 2);
    let conversaciones = lista["conversaciones"].as_array().unwrap();
    assert_eq!(conversaciones.len(), 1);
    assert_eq!(conversaciones[0]["no_leidos"], 2);
    assert_eq!(conversaciones[0]["ultimo_mensaje"]["cuerpo"], "de la regla");
    assert_eq!(conversaciones[0]["ultimo_mensaje"]["origen"], "regla");

    // Un cliente sin mensajes ajenos ve lista vacía y ceros, no un error.
    let vacia = api.ok(CAMPANA, LECTOR_NORTE).await;
    assert_eq!(vacia["conversaciones"], json!([]));
    assert_eq!(vacia["no_leidos"], 0);

    // Sin rol efectivo no entra; las planificaciones siguen siendo de monitoreo.
    let sin_rol = api.token_de(SIN_CLIENTES, true);
    let respuesta = api.pedir(Method::GET, CAMPANA, Some(&sin_rol)).await;
    rechazada(&respuesta, 403, "sin_acceso");
    let planificaciones = api
        .get("/api/v2/notificaciones/planificaciones", LECTOR_BAJIO)
        .await;
    rechazada(&planificaciones, 403, "sin_permiso");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_solo_lectura_se_deriva_de_la_fase_aun_con_la_base_llena(pool: PgPool) {
    let api = preparar(&pool).await;
    escribir(&pool, DE_BAJIO, "cliente", "uno", "2026-12-11T17:00:00Z").await;
    assert_eq!(api.ok(CAMPANA, MONITORISTA).await["solo_lectura"], false);

    fase(&pool, false).await;
    let apagada = api.ok(CAMPANA, MONITORISTA).await;
    assert_eq!(apagada["solo_lectura"], true);
    assert_eq!(apagada["no_leidos"], 1);

    // Fase ilegible (sin fila): también vale solo lectura, con la lista igual.
    sqlx::query("DELETE FROM capacidad_escritura")
        .execute(&pool)
        .await
        .unwrap();
    let ilegible = api.ok(CAMPANA, MONITORISTA).await;
    assert_eq!(ilegible["solo_lectura"], true);
    assert_eq!(ilegible["no_leidos"], 1);
}

/// La campana solo avisa de lo que se puede abrir: si el detalle del viaje da
/// 404, su conversación tampoco sale ni se puede marcar.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_r8_la_campana_ve_los_mismos_viajes_que_la_conversacion(pool: PgPool) {
    let api = preparar(&pool).await;
    escribir(&pool, DE_BAJIO, "cliente", "uno", "2026-12-11T17:00:00Z").await;
    for (ocultar, mostrar) in [
        (
            "UPDATE viajes SET eliminado_at = now() WHERE id = 5",
            "UPDATE viajes SET eliminado_at = NULL WHERE id = 5",
        ),
        (
            "UPDATE clientes SET activo = false WHERE id = 2",
            "UPDATE clientes SET activo = true WHERE id = 2",
        ),
        (
            "UPDATE unidades SET activo = false \
              WHERE id = (SELECT unidad_id FROM viajes WHERE id = 5)",
            "UPDATE unidades SET activo = true \
              WHERE id = (SELECT unidad_id FROM viajes WHERE id = 5)",
        ),
        (
            "UPDATE viaje_tramos SET eliminado_at = now() WHERE viaje_id = 5",
            "UPDATE viaje_tramos SET eliminado_at = NULL WHERE viaje_id = 5",
        ),
    ] {
        assert_eq!(
            api.ok(CAMPANA, MONITORISTA).await["no_leidos"],
            1,
            "{mostrar}"
        );
        sql(&pool, ocultar).await;
        let conversacion = api
            .get(&format!("/api/v2/viajes/{DE_BAJIO}/mensajes"), MONITORISTA)
            .await;
        rechazada(&conversacion, 404, "no_encontrado");
        let campana = api.ok(CAMPANA, MONITORISTA).await;
        assert_eq!(campana["no_leidos"], 0, "{ocultar}");
        assert_eq!(campana["conversaciones"], json!([]), "{ocultar}");
        marcar(&api, MONITORISTA, MARCAR_TODAS, json!({})).await;
        assert_eq!(
            contar(&pool, "SELECT count(*) FROM viaje_mensaje_lecturas").await,
            0,
            "{ocultar}"
        );
        sql(&pool, mostrar).await;
    }
}

/// La lista trae 50 conversaciones; el número cuenta también las demás.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_mas_de_50_conversaciones_se_cuentan_completas(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio) \
         SELECT 1000 + n, v.cliente_id, v.unidad_id, 'MAS-' || n, '2026-12-11' \
           FROM viajes v, generate_series(1, 53) n WHERE v.id = 5; \
         INSERT INTO viaje_tramos (viaje_id, tramo_numero) \
         SELECT 1000 + n, 1 FROM generate_series(1, 53) n; \
         INSERT INTO viaje_mensajes (viaje_id, cliente_id, autor_id, autor_nombre, origen, cuerpo) \
         SELECT v.id, v.cliente_id, 1, 'Autor', 'cliente', 'm' \
           FROM viajes v, generate_series(1, 2) WHERE v.id > 1000",
    )
    .await;
    let lista = api.ok(CAMPANA, MONITORISTA).await;
    assert_eq!(lista["conversaciones"].as_array().unwrap().len(), 50);
    assert_eq!(lista["no_leidos"], 106);
    // «Marcar todas» alcanza también a las que no cupieron.
    let despues = marcar(&api, MONITORISTA, MARCAR_TODAS, json!({})).await;
    assert_eq!(despues["no_leidos"], 0);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_rol_perdido_a_media_peticion_es_403_no_500(pool: PgPool) {
    let _api = preparar(&pool).await;
    use tracker_api::{
        casos::mensajes::notificaciones_mensajes::{Marca, listar_sin_leer, marcar_leidos},
        domain::roles::{Rol, Usuario},
        error::AppError,
    };
    // El snapshot dice un rol y la base otro (cambió tras el extractor).
    let cambiado = Usuario {
        id: MONITORISTA,
        rol: Rol::ClienteLector,
        clientes: vec![2],
    };
    assert!(matches!(
        listar_sin_leer(&pool, &cambiado).await,
        Err(AppError::SinPermiso)
    ));
    assert!(matches!(
        marcar_leidos(&pool, &cambiado, Marca::Todas(9_999_999_999)).await,
        Err(AppError::SinPermiso)
    ));
    // Y sin rol efectivo en la base: sin acceso, tampoco un error interno.
    let sin_rol = Usuario {
        id: SIN_CLIENTES,
        rol: Rol::ClienteLector,
        clientes: vec![],
    };
    assert!(matches!(
        listar_sin_leer(&pool, &sin_rol).await,
        Err(AppError::SinAcceso)
    ));
}

// ── R8 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_marcar_una_y_todas_solo_tocan_lo_propio(pool: PgPool) {
    let api = preparar(&pool).await;
    escribir(&pool, DE_BAJIO, "cliente", "b1", "2026-12-11T17:00:00Z").await;
    escribir(
        &pool,
        OTRO_DE_BAJIO,
        "cliente",
        "b2",
        "2026-12-11T18:00:00Z",
    )
    .await;
    escribir(&pool, DE_BAJIO, "monitoreo", "m1", "2026-12-11T19:00:00Z").await;

    // Marcar una conversación del monitoreo no toca la del cliente lector.
    let tras_una = marcar(
        &api,
        MONITORISTA,
        MARCAR_LEIDA,
        json!({"viaje_id": DE_BAJIO}),
    )
    .await;
    assert_eq!(tras_una["no_leidos"], 1);
    assert_eq!(tras_una["conversaciones"][0]["viaje_id"], OTRO_DE_BAJIO);
    assert_eq!(api.ok(CAMPANA, LECTOR_BAJIO).await["no_leidos"], 1);

    // SQL directo como tracker_app: la fila ajena está protegida por RLS y
    // la propia sí se puede marcar en la misma sesión.
    let mut conexion = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *conexion)
        .await
        .unwrap();
    sqlx::query("SELECT set_config('tracker.usuario_id', '2', true)")
        .execute(&mut *conexion)
        .await
        .unwrap();
    let ajena = sqlx::query(
        "INSERT INTO viaje_mensaje_lecturas (usuario_id, viaje_id, ultimo_mensaje_id) \
         VALUES (4, 5, 1)",
    )
    .execute(&mut *conexion)
    .await;
    let codigo = ajena.unwrap_err().to_string();
    assert!(
        codigo.contains("42501") || codigo.contains("row-level security"),
        "{codigo}"
    );
    // El error abortó la transacción: la fila propia se toca en otra.
    conexion.rollback().await.unwrap();
    let mut conexion = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *conexion)
        .await
        .unwrap();
    sqlx::query("SELECT set_config('tracker.usuario_id', '2', true)")
        .execute(&mut *conexion)
        .await
        .unwrap();
    let propia = sqlx::query(
        "UPDATE viaje_mensaje_lecturas SET ultimo_mensaje_id = ultimo_mensaje_id \
          WHERE usuario_id = 2 AND viaje_id = 5",
    )
    .execute(&mut *conexion)
    .await
    .unwrap();
    assert_eq!(propia.rows_affected(), 1);
    conexion.rollback().await.unwrap();

    // Marcar todas deja la campana en ceros para quien marcó.
    let tras_todas = marcar(&api, MONITORISTA, MARCAR_TODAS, json!({})).await;
    assert_eq!(tras_todas["no_leidos"], 0);
    assert_eq!(tras_todas["conversaciones"], json!([]));
    assert_eq!(api.ok(CAMPANA, LECTOR_BAJIO).await["no_leidos"], 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_marcar_nunca_retrocede_ni_resucita_leidos(pool: PgPool) {
    let api = preparar(&pool).await;
    for n in 1..=3_i64 {
        escribir(
            &pool,
            DE_BAJIO,
            "cliente",
            &format!("c{n}"),
            &format!("2026-12-11T17:0{n}:00Z"),
        )
        .await;
    }
    // Dos marcas a la vez sobre la misma conversación.
    let (una, todas) = tokio::join!(
        enviar_crudo(
            &api,
            MONITORISTA,
            Method::POST,
            MARCAR_LEIDA,
            Con::Nada,
            json!({"viaje_id": DE_BAJIO, "hasta": 9_999_999_999i64}).to_string(),
        ),
        enviar_crudo(
            &api,
            MONITORISTA,
            Method::POST,
            MARCAR_TODAS,
            Con::Nada,
            json!({"hasta": 9_999_999_999i64}).to_string(),
        ),
    );
    comprobar(&una, 200);
    comprobar(&todas, 200);
    let maximo: i64 = contar(
        &pool,
        "SELECT max(id) FROM viaje_mensajes WHERE viaje_id = 5 AND origen = 'cliente'",
    )
    .await;
    assert_eq!(api.ok(CAMPANA, MONITORISTA).await["no_leidos"], 0);

    // Repetir la marca no retrocede el registro…
    marcar(
        &api,
        MONITORISTA,
        MARCAR_LEIDA,
        json!({"viaje_id": DE_BAJIO}),
    )
    .await;
    assert_eq!(
        contar(
            &pool,
            "SELECT ultimo_mensaje_id FROM viaje_mensaje_lecturas \
              WHERE usuario_id = 2 AND viaje_id = 5",
        )
        .await,
        maximo
    );
    // …y un mensaje nuevo cuenta exactamente uno, sin resucitar los leídos.
    let nuevo = escribir(&pool, DE_BAJIO, "cliente", "nuevo", "2026-12-11T20:00:00Z").await;
    let lista = api.ok(CAMPANA, MONITORISTA).await;
    assert_eq!(lista["no_leidos"], 1);
    assert_eq!(
        lista["conversaciones"][0]["ultimo_mensaje"]["cuerpo"],
        "nuevo"
    );

    // Marcar otra vez sí avanza la fila existente hasta el mensaje nuevo.
    marcar(
        &api,
        MONITORISTA,
        MARCAR_LEIDA,
        json!({"viaje_id": DE_BAJIO}),
    )
    .await;
    assert_eq!(api.ok(CAMPANA, MONITORISTA).await["no_leidos"], 0);
    assert_eq!(
        contar(
            &pool,
            "SELECT ultimo_mensaje_id FROM viaje_mensaje_lecturas \
              WHERE usuario_id = 2 AND viaje_id = 5",
        )
        .await,
        nuevo
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_capacidad_apagada_da_503_de_las_marcas_antes_que_el_400(pool: PgPool) {
    let api = preparar(&pool).await;
    escribir(&pool, DE_BAJIO, "cliente", "uno", "2026-12-11T17:00:00Z").await;
    fase(&pool, false).await;

    for (ruta, cuerpo) in [
        (
            MARCAR_LEIDA,
            json!({"viaje_id": DE_BAJIO, "campo_de_mas": 1}).to_string(),
        ),
        (MARCAR_LEIDA, "{\"viaje_id\":".to_owned()),
        (MARCAR_TODAS, json!({}).to_string()),
    ] {
        let respuesta =
            enviar_crudo(&api, MONITORISTA, Method::POST, ruta, Con::Nada, cuerpo).await;
        rechazada(&respuesta, 503, "solo_lectura");
        assert_eq!(
            respuesta.json()["error"]["message"],
            MENSAJE_MARCAS,
            "{ruta} con la capacidad apagada"
        );
    }
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM viaje_mensaje_lecturas").await,
        0
    );

    // Con la capacidad encendida: el campo de más sí es 400, y desde el contrato
    // de `hasta` (R8, revisión 2026-12-17) también el cuerpo vacío y {} sin
    // `hasta`.
    fase(&pool, true).await;
    let de_mas = enviar_crudo(
        &api,
        MONITORISTA,
        Method::POST,
        MARCAR_TODAS,
        Con::Nada,
        json!({"foo": 1}).to_string(),
    )
    .await;
    rechazada(&de_mas, 400, "datos_invalidos");
    let vacio = enviar_crudo(
        &api,
        MONITORISTA,
        Method::POST,
        MARCAR_TODAS,
        Con::Nada,
        String::new(),
    )
    .await;
    rechazada(&vacio, 400, "datos_invalidos");
    let vacio_objeto = enviar_crudo(
        &api,
        MONITORISTA,
        Method::POST,
        MARCAR_TODAS,
        Con::Nada,
        json!({}).to_string(),
    )
    .await;
    rechazada(&vacio_objeto, 400, "datos_invalidos");
    let todas = marcar(
        &api,
        MONITORISTA,
        MARCAR_TODAS,
        json!({ "hasta": 9_999_999_999i64 }),
    )
    .await;
    assert_eq!(todas["no_leidos"], 0);
    // Sin clave de idempotencia y sin recibo: la petición sin cabecera funcionó.
    assert_eq!(
        contar(
            &pool,
            "SELECT ultimo_mensaje_id FROM viaje_mensaje_lecturas \
              WHERE usuario_id = 2 AND viaje_id = 5",
        )
        .await,
        contar(
            &pool,
            "SELECT max(id) FROM viaje_mensajes WHERE viaje_id = 5"
        )
        .await
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_viaje_ajeno_o_en_papelera_es_404_y_no_toca_filas(pool: PgPool) {
    let api = preparar(&pool).await;
    escribir(&pool, DE_BAJIO, "monitoreo", "m1", "2026-12-11T17:00:00Z").await;
    escribir(&pool, DE_BAJIO, "cliente", "c1", "2026-12-11T18:00:00Z").await;

    // Cliente ajeno: 404 idéntico y cero filas de ese usuario.
    let ajeno = enviar_crudo(
        &api,
        LECTOR_NORTE,
        Method::POST,
        MARCAR_LEIDA,
        Con::Nada,
        json!({"viaje_id": DE_BAJIO, "hasta": 9_999_999_999i64}).to_string(),
    )
    .await;
    rechazada(&ajeno, 404, "no_encontrado");
    assert_eq!(
        contar(
            &pool,
            "SELECT count(*) FROM viaje_mensaje_lecturas WHERE usuario_id = 8",
        )
        .await,
        0
    );

    // En papelera: tampoco se marca, aunque el viaje exista.
    sql(&pool, "UPDATE viajes SET eliminado_at = now() WHERE id = 5").await;
    let papelera = enviar_crudo(
        &api,
        MONITORISTA,
        Method::POST,
        MARCAR_LEIDA,
        Con::Nada,
        json!({"viaje_id": DE_BAJIO, "hasta": 9_999_999_999i64}).to_string(),
    )
    .await;
    rechazada(&papelera, 404, "no_encontrado");
    assert_eq!(
        contar(
            &pool,
            "SELECT count(*) FROM viaje_mensaje_lecturas WHERE usuario_id = 2",
        )
        .await,
        0
    );
    // Y la campana ya no lo lista.
    assert_eq!(
        api.ok(CAMPANA, MONITORISTA).await["conversaciones"],
        json!([])
    );
}

/// Una marca que espera a otra más reciente del mismo usuario no la hace
/// retroceder.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_una_marca_que_espera_a_otra_no_la_hace_retroceder(pool: PgPool) {
    let api = preparar(&pool).await;
    let leido = escribir(&pool, DE_BAJIO, "cliente", "uno", "2026-12-11T17:00:00Z").await;
    let mut otra = pool.begin().await.unwrap();
    sqlx::query("INSERT INTO viaje_mensaje_lecturas VALUES (2, 5, $1)")
        .bind(leido + 10)
        .execute(&mut *otra)
        .await
        .unwrap();
    let terminar = async {
        for _ in 0..200 {
            let esperan = contar(
                &pool,
                "SELECT count(*) FROM pg_stat_activity \
                  WHERE datname = current_database() AND wait_event_type = 'Lock'",
            )
            .await;
            if esperan > 0 {
                otra.commit().await.unwrap();
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        panic!("la marca no esperó a la otra");
    };
    let cuerpo = json!({"viaje_id": DE_BAJIO});
    tokio::join!(marcar(&api, MONITORISTA, MARCAR_LEIDA, cuerpo), terminar);
    assert_eq!(
        contar(
            &pool,
            "SELECT ultimo_mensaje_id FROM viaje_mensaje_lecturas"
        )
        .await,
        leido + 10
    );
}

/// El filtro por cliente de cada consulta basta aunque la RLS no esté.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_r3_r7_r8_las_consultas_filtran_por_cliente_aun_sin_rls(pool: PgPool) {
    let api = preparar(&pool).await;
    for viaje in [DE_BAJIO, DEL_NORTE] {
        escribir(&pool, viaje, "monitoreo", "m", "2026-12-11T17:00:00Z").await;
    }
    sql(
        &pool,
        "ALTER TABLE clientes DISABLE ROW LEVEL SECURITY; \
         ALTER TABLE unidades DISABLE ROW LEVEL SECURITY; \
         ALTER TABLE viajes DISABLE ROW LEVEL SECURITY; \
         ALTER TABLE viaje_tramos DISABLE ROW LEVEL SECURITY; \
         ALTER TABLE viaje_mensajes DISABLE ROW LEVEL SECURITY; \
         ALTER TABLE viaje_mensaje_lecturas DISABLE ROW LEVEL SECURITY",
    )
    .await;
    let conversacion = format!("/api/v2/viajes/{DE_BAJIO}/mensajes");
    rechazada(
        &api.get(&conversacion, LECTOR_NORTE).await,
        404,
        "no_encontrado",
    );
    for (ruta, con, cuerpo) in [
        (conversacion.as_str(), Con::Clave(1), json!({"cuerpo": "x"})),
        (
            MARCAR_LEIDA,
            Con::Nada,
            json!({"viaje_id": DE_BAJIO, "hasta": 9_999_999_999i64}),
        ),
    ] {
        let cuerpo = cuerpo.to_string();
        let respuesta = enviar_crudo(&api, LECTOR_NORTE, Method::POST, ruta, con, cuerpo).await;
        rechazada(&respuesta, 404, "no_encontrado");
    }
    let campana = api.ok(CAMPANA, LECTOR_NORTE).await;
    assert_eq!(campana["no_leidos"], 1);
    assert_eq!(campana["conversaciones"][0]["viaje_id"], DEL_NORTE);
    marcar(&api, LECTOR_NORTE, MARCAR_TODAS, json!({})).await;
    let marcados: Vec<i64> = sqlx::query_scalar("SELECT viaje_id FROM viaje_mensaje_lecturas")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(marcados, [DEL_NORTE]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn a32_si_la_fase_se_apaga_a_media_peticion_el_503_es_el_de_las_marcas(pool: PgPool) {
    let _api = preparar(&pool).await;
    escribir(&pool, DE_BAJIO, "cliente", "uno", "2026-12-11T17:00:00Z").await;
    // La petición ya pasó el extractor con la capacidad encendida; al llegar
    // al caso la fase está apagada: el 503 debe traer el texto propio de las
    // marcas de la 12, no el genérico de solo lectura.
    fase(&pool, false).await;
    let usuario = Usuario {
        id: MONITORISTA,
        rol: Rol::Monitorista,
        clientes: vec![],
    };
    let error = match marcar_leidos(&pool, &usuario, Marca::Todas(9_999_999_999)).await {
        Ok(_) => panic!("con la fase apagada debía fallar"),
        Err(error) => error,
    };
    assert_eq!(
        error.estado(),
        axum::http::StatusCode::SERVICE_UNAVAILABLE,
        "{error:?}"
    );
    assert_eq!(error.codigo(), "solo_lectura", "{error:?}");
    assert_eq!(error.mensaje(), MENSAJE_MARCAS, "{error:?}");
    let marcas: i64 =
        sqlx::query_scalar("SELECT count(*) FROM viaje_mensaje_lecturas WHERE usuario_id = $1")
            .bind(MONITORISTA)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(marcas, 0);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_la_marca_llega_solo_hasta_el_mensaje_visto(pool: PgPool) {
    let api = preparar(&pool).await;
    let m1 = escribir(&pool, DE_BAJIO, "cliente", "uno", "2026-12-11T17:00:00Z").await;
    let m2 = escribir(&pool, DE_BAJIO, "cliente", "dos", "2026-12-11T18:00:00Z").await;
    let _m3 = escribir(&pool, DE_BAJIO, "cliente", "tres", "2026-12-11T19:00:00Z").await;
    let norte = escribir(
        &pool,
        DEL_NORTE,
        "cliente",
        "del norte",
        "2026-12-11T20:00:00Z",
    )
    .await;

    // Hasta el segundo: el tercero, llegado después, sigue sin leer.
    let tras = marcar(
        &api,
        MONITORISTA,
        MARCAR_LEIDA,
        json!({ "viaje_id": DE_BAJIO, "hasta": m2 }),
    )
    .await;
    assert_eq!(tras["no_leidos"], 2, "{tras}");
    // Un `hasta` viejo no hace retroceder la marca.
    let tras_viejo = marcar(
        &api,
        MONITORISTA,
        MARCAR_LEIDA,
        json!({ "viaje_id": DE_BAJIO, "hasta": m1 }),
    )
    .await;
    assert_eq!(tras_viejo["no_leidos"], 2, "{tras_viejo}");
    // Un `hasta` mayor que todo marca hasta el último que existe hoy; el que
    // llegue después sigue sin leer.
    marcar(
        &api,
        MONITORISTA,
        MARCAR_LEIDA,
        json!({ "viaje_id": DE_BAJIO, "hasta": 9_999_999_999i64 }),
    )
    .await;
    escribir(&pool, DE_BAJIO, "cliente", "cuatro", "2026-12-11T21:00:00Z").await;
    let con_cuatro = api.ok(CAMPANA, MONITORISTA).await;
    assert_eq!(con_cuatro["no_leidos"], 2, "{con_cuatro}");
    // El `hasta` de un mensaje de otro viaje no marca lo que no le toca: con el
    // id del primero del Bajío, el del Norte sigue entero sin leer para su lector.
    let _ = norte;
    marcar(
        &api,
        LECTOR_NORTE,
        MARCAR_LEIDA,
        json!({ "viaje_id": DEL_NORTE, "hasta": m1 }),
    )
    .await;
    let norte_sigue = api.ok(CAMPANA, MONITORISTA).await;
    assert_eq!(norte_sigue["no_leidos"], 2, "{norte_sigue}");

    // `marcar-todas` respeta el mismo tope y el aislamiento entre clientes.
    let tras_todas = marcar(&api, MONITORISTA, MARCAR_TODAS, json!({ "hasta": m1 })).await;
    assert_eq!(tras_todas["no_leidos"], 2, "{tras_todas}");

    // `hasta` ausente, cero, negativo o texto: 400 en las dos rutas.
    for (ruta, cuerpo) in [
        (MARCAR_LEIDA, json!({ "viaje_id": DE_BAJIO })),
        (MARCAR_LEIDA, json!({ "viaje_id": DE_BAJIO, "hasta": 0 })),
        (MARCAR_LEIDA, json!({ "viaje_id": DE_BAJIO, "hasta": -3 })),
        (MARCAR_LEIDA, json!({ "viaje_id": DE_BAJIO, "hasta": "12" })),
        (MARCAR_TODAS, json!({})),
        (MARCAR_TODAS, json!({ "hasta": 0 })),
        (MARCAR_TODAS, json!({ "hasta": -1 })),
        (MARCAR_TODAS, json!({ "hasta": "12" })),
    ] {
        let respuesta = enviar_crudo(
            &api,
            MONITORISTA,
            Method::POST,
            ruta,
            Con::Nada,
            cuerpo.to_string(),
        )
        .await;
        rechazada(&respuesta, 400, "datos_invalidos");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn a26_la_base_no_deja_leer_ni_mover_las_marcas_de_otra_persona(pool: PgPool) {
    let api = preparar(&pool).await;
    escribir(
        &pool,
        DE_BAJIO,
        "monitoreo",
        "para el cliente",
        "2026-12-11T17:00:00Z",
    )
    .await;
    marcar(
        &api,
        LECTOR_BAJIO,
        MARCAR_TODAS,
        json!({ "hasta": 9_999_999_999i64 }),
    )
    .await;

    // SQL directo como cada actor: las marcas del otro no se leen ni se mueven.
    for usuario in [MONITORISTA, LECTOR_BAJIO] {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE tracker_app")
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::query("SELECT set_config('tracker.usuario_id', $1::text, true)")
            .bind(usuario.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
        let ajenas: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM viaje_mensaje_lecturas WHERE usuario_id <> $1",
        )
        .bind(usuario)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
        assert_eq!(ajenas, 0, "usuario {usuario} ve marcas ajenas");
        let propias: i64 =
            sqlx::query_scalar("SELECT count(*) FROM viaje_mensaje_lecturas WHERE usuario_id = $1")
                .bind(usuario)
                .fetch_one(&mut *tx)
                .await
                .unwrap();
        if usuario == LECTOR_BAJIO {
            assert_eq!(propias, 1, "el lector sí ve la suya");
        }
        let movidas = sqlx::query(
            "UPDATE viaje_mensaje_lecturas SET ultimo_mensaje_id = 999999999 \
              WHERE usuario_id <> $1",
        )
        .bind(usuario)
        .execute(&mut *tx)
        .await
        .unwrap();
        assert_eq!(
            movidas.rows_affected(),
            0,
            "usuario {usuario} movió marcas ajenas"
        );
        tx.rollback().await.unwrap();
    }
    let marca_lector: i64 = sqlx::query_scalar(
        "SELECT ultimo_mensaje_id FROM viaje_mensaje_lecturas WHERE usuario_id = $1",
    )
    .bind(LECTOR_BAJIO)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        marca_lector,
        contar(&pool, "SELECT max(id) FROM viaje_mensajes").await
    );
}
