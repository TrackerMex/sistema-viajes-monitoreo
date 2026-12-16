//! migracion-administracion, R7, R9–R12 y R14: cuentas, roles, asignaciones y
//! estado, con sus eventos (R16) y sus rechazos (R15).

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::http::Method;
use comun::administracion::{
    CLIENTES, COMBINADA, Con, USUARIOS, asignar, cambiar, comprobar, contar, enviar, eventos,
    ficha, preparar, rechazada, sql,
};
use comun::clerk::capturar_trazas;
use comun::lectura::{
    ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_DOS_CLIENTES, LECTOR_NORTE, MONITORISTA,
    SIN_CLIENTES,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tracker_api::db::operador;

fn cuenta(correo: &str, rol: &str, clientes: &[i64]) -> Value {
    json!({"nombre": "Nueva Cuenta", "correo": correo, "rol": rol, "cliente_ids": clientes})
}

async fn alta(api: &Api, clave: u32, cuerpo: Value) -> comun::lectura::Respuesta {
    enviar(api, Method::POST, USUARIOS, Con::Clave(clave), cuerpo).await
}

async fn acciones(pool: &PgPool) -> Vec<String> {
    eventos(pool).await.into_iter().map(|e| e.0).collect()
}

/// `user_escenario<id>` para que la cuenta `id` pueda entrar.
async fn vincular(pool: &PgPool, id: i64) {
    sqlx::query(
        "INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) \
         VALUES ($1, 'user_escenario' || $1)",
    )
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

// ── R7 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_r16_el_alta_guarda_ficha_decision_y_clientes_y_queda_pendiente_de_vinculacion(
    pool: PgPool,
) {
    let api = preparar(&pool).await;
    let cuerpo = cuenta(
        " Nueva.Cuenta@Bitacora.local ",
        "cliente_editor",
        &[2, 1, 2],
    );
    let creada = comprobar(&alta(&api, 1, cuerpo.clone()).await, 201);
    let id = creada["id"].as_i64().unwrap();
    assert_eq!(creada["correo"], "nueva.cuenta@bitacora.local");
    assert_eq!(
        (
            &creada["rol"],
            &creada["origen"],
            &creada["vinculado"],
            &creada["activo"]
        ),
        (
            &json!("cliente_editor"),
            &json!("decision"),
            &json!(false),
            &json!(true)
        )
    );
    assert_eq!(creada["clientes"].as_array().unwrap().len(), 2);
    assert_eq!(creada, ficha(&api, USUARIOS, id).await);

    let (origen, sin_hash, role, decidido_por): (String, bool, String, String) = sqlx::query_as(
        "SELECT origen, password_hash IS NULL, role::text, decidido_por \
           FROM usuarios JOIN decisiones_rol ON usuario_id = id WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (
            origen.as_str(),
            sin_hash,
            role.as_str(),
            decidido_por.as_str()
        ),
        ("nativo", true, "editor", "usuario:1")
    );

    // Sin vínculo no entra; con él, entra con su rol y sus clientes.
    rechazada(&api.get("/api/v2/auth/yo", id).await, 403, "sin_acceso");
    vincular(&pool, id).await;
    let yo = api.ok("/api/v2/auth/yo", id).await;
    assert_eq!(yo["usuario"]["rol"], "cliente_editor");

    // Repetir la clave devuelve la misma ficha.
    let otra = comprobar(&alta(&api, 1, cuerpo).await, 201);
    assert_eq!(otra["id"], id);
    let otros = cuenta("otra@bitacora.local", "monitorista", &[]);
    rechazada(&alta(&api, 1, otros).await, 409, "conflicto");
    assert_eq!(
        eventos(&pool).await,
        [(
            "usuario_creado".into(),
            "usuario".into(),
            id,
            Value::Null,
            json!({"nombre": "Nueva Cuenta", "activo": true, "rol": "cliente_editor",
                   "clientes": [1, 2]})
        )]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_un_alta_rechazada_no_deja_nada_y_un_correo_ocupado_conserva_su_cuenta(pool: PgPool) {
    let api = preparar(&pool).await;
    const FOTO: &str = "SELECT md5(string_agg(t, '|' ORDER BY t)) FROM ( \
         SELECT u::text AS t FROM usuarios u UNION ALL SELECT d::text FROM decisiones_rol d \
         UNION ALL SELECT uc::text FROM usuario_clientes uc \
         UNION ALL SELECT v::text FROM vinculos_clerk v) x";
    let foto = async || -> String { sqlx::query_scalar(FOTO).fetch_one(&pool).await.unwrap() };
    let antes = foto().await;
    for (n, (cuerpo, estado, codigo)) in [
        (
            cuenta("LECTOR.bajio@bitacora.local", "monitorista", &[]),
            409,
            "correo_ya_registrado",
        ),
        // El usuario 7 está inactivo.
        (
            cuenta("inactivo@bitacora.local", "cliente_lector", &[1]),
            409,
            "correo_ya_registrado",
        ),
        (cuenta("a@b.mx", "admin", &[]), 409, "reservado_al_operador"),
        (
            cuenta("a@b.mx", "cliente_lector", &[]),
            409,
            "sin_cliente_activo",
        ),
        (
            cuenta("a@b.mx", "cliente_lector", &[1, 3]),
            409,
            "cliente_inactivo",
        ),
        (
            cuenta("a@b.mx", "cliente_lector", &[1, 999]),
            400,
            "datos_invalidos",
        ),
        (cuenta("a@b.mx", "editor", &[1]), 400, "datos_invalidos"),
        (
            cuenta("a@b.mx", "monitorista", &[1]),
            400,
            "datos_invalidos",
        ),
        (
            cuenta("sin-arroba", "monitorista", &[]),
            400,
            "datos_invalidos",
        ),
        (
            cuenta("a@b.mx", "cliente_lector", &[-1]),
            400,
            "datos_invalidos",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let r = alta(&api, 50 + n as u32, cuerpo).await;
        rechazada(&r, estado, codigo);
    }
    assert_eq!(foto().await, antes);
    assert!(eventos(&pool).await.is_empty());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_dos_altas_a_la_vez_con_el_mismo_correo_crean_una_cuenta(pool: PgPool) {
    let api = preparar(&pool).await;
    let (a, b) = tokio::join!(
        alta(&api, 1, cuenta("a@b.mx", "monitorista", &[])),
        alta(&api, 2, cuenta("A@B.mx", "cliente_lector", &[1]))
    );
    let mut estados = [a.estado.as_u16(), b.estado.as_u16()];
    estados.sort_unstable();
    assert_eq!(estados, [201, 409]);
    assert_eq!(acciones(&pool).await, ["usuario_creado"]);
}

// ── R9 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_r16_cambiar_nombre_y_rol_es_atomico_y_vale_desde_la_siguiente_peticion(pool: PgPool) {
    let api = preparar(&pool).await;
    let token = api.token_de(MONITORISTA, true);
    let r = api
        .pedir(Method::GET, "/api/v2/auth/yo", Some(&token))
        .await;
    assert_eq!(r.json()["usuario"]["rol"], "monitorista");

    let cuerpo = json!({"nombre": "Editor del Norte", "rol": "cliente_editor"});
    let nueva = comprobar(&cambiar(&api, USUARIOS, MONITORISTA, cuerpo).await, 200);
    assert_eq!(
        (&nueva["nombre"], &nueva["rol"], &nueva["origen"]),
        (
            &json!("Editor del Norte"),
            &json!("cliente_editor"),
            &json!("decision")
        )
    );
    // El mismo token, en la petición siguiente.
    let r = api
        .pedir(Method::GET, "/api/v2/auth/yo", Some(&token))
        .await;
    assert_eq!(r.json()["usuario"]["rol"], "cliente_editor", "{}", r.texto);
    // La vista que lista `tracker-api accesos lista`.
    let en_la_lista: String =
        sqlx::query_scalar("SELECT rol_efectivo::text FROM accesos_efectivos WHERE usuario_id = 2")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(en_la_lista, "cliente_editor");
    let (rol, legacy, por): (String, String, String) = sqlx::query_as(
        "SELECT rol::text, rol_legacy_al_decidir::text, decidido_por FROM decisiones_rol \
          WHERE usuario_id = 2",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (rol.as_str(), legacy.as_str(), por.as_str()),
        ("cliente_editor", "editor", "usuario:1")
    );
    let guardados = eventos(&pool).await;
    assert_eq!(
        guardados.iter().map(|e| e.0.as_str()).collect::<Vec<_>>(),
        ["rol_cambiado", "usuario_renombrado"]
    );
    assert_eq!(
        (&guardados[0].3, &guardados[0].4),
        (
            &json!({"rol": "monitorista", "origen": "decision"}),
            &json!({"rol": "cliente_editor", "origen": "decision"})
        )
    );
    let operaciones = contar(
        &pool,
        "SELECT count(DISTINCT operacion_id) FROM bitacora_eventos",
    )
    .await;
    assert_eq!(operaciones, 1);

    // Sin cambios no hay evento ni versión nueva.
    let vigente = ficha(&api, USUARIOS, MONITORISTA).await;
    let cuerpo = json!({"nombre": "Editor del Norte", "rol": "cliente_editor"});
    let igual = comprobar(&cambiar(&api, USUARIOS, MONITORISTA, cuerpo).await, 200);
    assert_eq!(igual, vigente);
    assert_eq!(eventos(&pool).await.len(), 2);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_un_rol_automatico_o_pendiente_pasa_a_ser_una_decision(pool: PgPool) {
    let api = preparar(&pool).await;
    // El mismo rol, pero ahora decidido: ya no depende de la asignación.
    let r = cambiar(
        &api,
        USUARIOS,
        LECTOR_BAJIO,
        json!({"rol": "cliente_lector"}),
    )
    .await;
    assert_eq!(comprobar(&r, 200)["origen"], "decision");
    // Una cuenta pendiente recibe monitorista.
    let r = cambiar(&api, USUARIOS, SIN_CLIENTES, json!({"rol": "monitorista"})).await;
    let cuenta = comprobar(&r, 200);
    assert_eq!(
        (&cuenta["rol"], &cuenta["motivo"]),
        (&json!("monitorista"), &Value::Null)
    );
    // Y una cuyo rol legacy cambió vuelve a tener una decisión vigente.
    sql(&pool, "UPDATE usuarios SET role = 'lector' WHERE id = 5").await;
    let pendiente = ficha(&api, USUARIOS, EDITOR_BAJIO).await;
    assert_ne!(pendiente["origen"], "decision");
    let r = cambiar(
        &api,
        USUARIOS,
        EDITOR_BAJIO,
        json!({"rol": "cliente_editor"}),
    )
    .await;
    assert_eq!(comprobar(&r, 200)["rol"], "cliente_editor");
    assert_eq!(
        acciones(&pool).await,
        ["rol_cambiado", "rol_cambiado", "rol_cambiado"]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_los_cambios_de_rol_no_permitidos_no_guardan_ni_el_nombre(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "UPDATE usuarios SET activo = false WHERE id = 4; \
         DELETE FROM usuario_clientes WHERE usuario_id = 2;",
    )
    .await;
    for (id, rol, codigo) in [
        (MONITORISTA, "admin", "reservado_al_operador"),
        (MONITORISTA, "cliente_lector", "sin_cliente_activo"),
        (LECTOR_BAJIO, "monitorista", "conflicto"),
        (ADMIN, "admin", "reservado_al_operador"),
        (ADMIN, "monitorista", "ultimo_admin"),
    ] {
        let cuerpo = json!({"nombre": "No se guarda", "rol": rol});
        let r = cambiar(&api, USUARIOS, id, cuerpo).await;
        rechazada(&r, 409, codigo);
        assert_ne!(ficha(&api, USUARIOS, id).await["nombre"], "No se guarda");
    }
    for rol in ["editor", "lector", "", "ADMIN"] {
        let r = cambiar(&api, USUARIOS, MONITORISTA, json!({"rol": rol})).await;
        rechazada(&r, 400, "datos_invalidos");
    }
    // El nombre sí se puede corregir en la cuenta propia, aunque sea admin.
    let r = cambiar(&api, USUARIOS, ADMIN, json!({"nombre": "Administración"})).await;
    let propia = comprobar(&r, 200);
    assert_eq!(
        (&propia["nombre"], &propia["rol"]),
        (&json!("Administración"), &json!("admin"))
    );
    assert_eq!(acciones(&pool).await, ["usuario_renombrado"]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_la_version_la_vence_tambien_un_cambio_del_operador(pool: PgPool) {
    let api = preparar(&pool).await;
    let ruta = format!("{USUARIOS}/{MONITORISTA}");
    let vieja = ficha(&api, USUARIOS, MONITORISTA).await["version"]
        .as_str()
        .unwrap()
        .to_owned();
    sql(&pool, "DELETE FROM vinculos_clerk WHERE usuario_id = 2").await;
    for cuerpo in [
        json!({"nombre": "Otro"}),
        json!({"rol": "cliente_editor"}),
        json!({"activo": false}),
    ] {
        let con = Con::Version(&vieja);
        let r = enviar(&api, Method::PATCH, &ruta, con, cuerpo.clone()).await;
        rechazada(&r, 412, "ficha_actualizada");
        let r = enviar(&api, Method::PATCH, &ruta, Con::Nada, cuerpo).await;
        rechazada(&r, 428, "version_requerida");
    }
    let r = enviar(
        &api,
        Method::PATCH,
        &format!("{USUARIOS}/999"),
        Con::Version(&vieja),
        json!({"nombre": "Otro"}),
    )
    .await;
    rechazada(&r, 404, "no_encontrado");
    assert!(eventos(&pool).await.is_empty());
}

// ── R10 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_r16_el_alta_combinada_crea_o_elige_el_cliente_en_una_operacion(pool: PgPool) {
    let api = preparar(&pool).await;
    let combinada = |n, cuerpo: Value| {
        let api = &api;
        async move { enviar(api, Method::POST, COMBINADA, Con::Clave(n), cuerpo).await }
    };
    let cuerpo = json!({"cliente_nombre": "Autotransportes del Centro", "nombre": "Nueva Cuenta",
                        "correo": "nueva.cuenta@bitacora.local", "rol": "cliente_lector"});
    let hecha = comprobar(&combinada(1, cuerpo.clone()).await, 201);
    let cliente = hecha["cliente_id"].as_i64().unwrap();
    let usuario = hecha["usuario_id"].as_i64().unwrap();
    let creada = ficha(&api, USUARIOS, usuario).await;
    assert_eq!(creada["rol"], "cliente_lector");
    assert_eq!(
        creada["clientes"],
        json!([{"id": cliente, "nombre": "Autotransportes del Centro", "activo": true}])
    );
    assert_eq!(comprobar(&combinada(1, cuerpo).await, 201), hecha);
    assert_eq!(acciones(&pool).await, ["cliente_creado", "usuario_creado"]);
    assert_eq!(
        contar(
            &pool,
            "SELECT count(DISTINCT operacion_id) FROM bitacora_eventos"
        )
        .await,
        1
    );

    let cuerpo = json!({"cliente_id": 2, "nombre": "Segunda", "correo": "segunda@bitacora.local",
                        "rol": "cliente_editor"});
    let elegida = comprobar(&combinada(2, cuerpo).await, 201);
    assert_eq!(elegida["cliente_id"], 2);
    assert_eq!(acciones(&pool).await.len(), 3, "solo la cuenta es nueva");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_un_rechazo_revierte_tambien_el_cliente_nuevo(pool: PgPool) {
    let api = preparar(&pool).await;
    let base = json!({"cliente_nombre": "Cliente Nuevo", "nombre": "Nueva Cuenta",
                      "correo": "nueva@bitacora.local", "rol": "cliente_lector"});
    let con = |campo: &str, valor: Value| {
        let mut cuerpo = base.clone();
        cuerpo[campo] = valor;
        cuerpo
    };
    let elegido = |id: i64| {
        let mut cuerpo = con("cliente_id", json!(id));
        cuerpo.as_object_mut().unwrap().remove("cliente_nombre");
        cuerpo
    };
    for (n, (cuerpo, estado, codigo)) in [
        (
            con("correo", json!("lector.bajio@bitacora.local")),
            409,
            "correo_ya_registrado",
        ),
        (
            con("cliente_nombre", json!("logistica bajio")),
            409,
            "cliente_ya_existe",
        ),
        (con("rol", json!("admin")), 409, "reservado_al_operador"),
        (con("rol", json!("monitorista")), 400, "datos_invalidos"),
        (
            con("correo", json!("no-es-un-correo")),
            400,
            "datos_invalidos",
        ),
        (con("cliente_id", json!(2)), 400, "datos_invalidos"),
        (elegido(3), 409, "cliente_inactivo"),
        (elegido(999), 400, "datos_invalidos"),
    ]
    .into_iter()
    .enumerate()
    {
        let clave = Con::Clave(60 + n as u32);
        let r = enviar(&api, Method::POST, COMBINADA, clave, cuerpo).await;
        rechazada(&r, estado, codigo);
    }
    assert_eq!(contar(&pool, "SELECT count(*) FROM clientes").await, 3);
    assert_eq!(contar(&pool, "SELECT count(*) FROM usuarios").await, 8);
    assert_eq!(ficha(&api, CLIENTES, 3).await["activo"], false);
    assert!(eventos(&pool).await.is_empty());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_r15_r16_un_fallo_a_la_mitad_revierte_todo_y_no_expone_lo_capturado(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "CREATE FUNCTION fallar() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN RAISE EXCEPTION 'fallo de prueba' USING DETAIL = NEW::text; END $$;",
    )
    .await;
    let cuerpo = json!({"cliente_nombre": "Cliente Nuevo", "nombre": "Nueva Cuenta",
                        "correo": "marcador.privado@bitacora.local", "rol": "cliente_lector"});
    for (crear, quitar) in [
        (
            "CREATE TRIGGER fallar BEFORE INSERT ON usuarios FOR EACH ROW EXECUTE FUNCTION fallar()",
            "DROP TRIGGER fallar ON usuarios",
        ),
        // El evento del cliente se guarda y falla el de la cuenta.
        (
            "CREATE TRIGGER fallar BEFORE INSERT ON bitacora_eventos FOR EACH ROW \
             WHEN (NEW.entidad = 'usuario') EXECUTE FUNCTION fallar()",
            "DROP TRIGGER fallar ON bitacora_eventos",
        ),
    ] {
        sql(&pool, crear).await;
        let (trazas, guarda) = capturar_trazas();
        let r = enviar(&api, Method::POST, COMBINADA, Con::Clave(1), cuerpo.clone()).await;
        drop(guarda);
        rechazada(&r, 500, "error_interno");
        assert!(
            trazas.texto().contains("fallo de prueba"),
            "el motivo va a la traza"
        );
        for texto in [&r.texto, &trazas.texto()] {
            assert!(!texto.contains("marcador.privado"), "{texto}");
        }
        assert_eq!(contar(&pool, "SELECT count(*) FROM clientes").await, 3);
        assert_eq!(contar(&pool, "SELECT count(*) FROM usuarios").await, 8);
        assert_eq!(
            contar(&pool, "SELECT count(*) FROM recibos_escritura").await,
            0
        );
        assert!(eventos(&pool).await.is_empty());
        sql(&pool, quitar).await;
    }
    // Sin el fallo, la misma clave sirve.
    let r = enviar(&api, Method::POST, COMBINADA, Con::Clave(1), cuerpo).await;
    comprobar(&r, 201);
}

// ── R11 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_r16_reemplazar_los_clientes_cambia_el_alcance_con_el_mismo_token(pool: PgPool) {
    let api = preparar(&pool).await;
    let token = api.token_de(EDITOR_BAJIO, true);
    let clientes_vistos = async || -> Vec<i64> {
        let r = api.pedir(Method::GET, "/api/v2/viajes", Some(&token)).await;
        let mut ids: Vec<i64> = r.json()["viajes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["cliente_id"].as_i64().unwrap())
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    };
    assert_eq!(clientes_vistos().await, [2]);
    let vieja = ficha(&api, USUARIOS, EDITOR_BAJIO).await;
    let nueva = comprobar(&asignar(&api, EDITOR_BAJIO, &[1]).await, 200);
    assert_eq!(nueva["clientes"][0]["id"], 1);
    assert_eq!(clientes_vistos().await, [1]);

    // Repetir el mismo conjunto, aun con la versión vieja: es la respuesta
    // perdida. No duplica filas ni eventos.
    let r = enviar(
        &api,
        Method::PUT,
        &format!("{USUARIOS}/{EDITOR_BAJIO}/clientes"),
        Con::Version(vieja["version"].as_str().unwrap()),
        json!({"cliente_ids": [1, 1]}),
    )
    .await;
    assert_eq!(comprobar(&r, 200), nueva);
    // Otro conjunto con la versión vieja sí es un conflicto.
    let r = enviar(
        &api,
        Method::PUT,
        &format!("{USUARIOS}/{EDITOR_BAJIO}/clientes"),
        Con::Version(vieja["version"].as_str().unwrap()),
        json!({"cliente_ids": [1, 2]}),
    )
    .await;
    rechazada(&r, 412, "ficha_actualizada");
    let guardados = eventos(&pool).await;
    assert_eq!(guardados.len(), 1);
    assert_eq!(
        (&guardados[0].0, &guardados[0].3, &guardados[0].4),
        (
            &"clientes_asignados".to_owned(),
            &json!({"clientes": [2]}),
            &json!({"clientes": [1]})
        )
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_un_conjunto_invalido_no_deja_cambios_y_un_inactivo_se_conserva_o_retira(pool: PgPool) {
    let api = preparar(&pool).await;
    for (clientes, estado, codigo) in [
        (&[1_i64, 999][..], 400, "datos_invalidos"),
        (&[2, 3], 409, "cliente_inactivo"),
        (&[], 409, "sin_cliente_activo"),
    ] {
        let r = asignar(&api, LECTOR_DOS_CLIENTES, clientes).await;
        rechazada(&r, estado, codigo);
    }
    let conjunto = async |id: i64| -> Vec<i64> {
        sqlx::query_scalar(
            "SELECT cliente_id FROM usuario_clientes WHERE usuario_id = $1 ORDER BY 1",
        )
        .bind(id)
        .fetch_all(&pool)
        .await
        .unwrap()
    };
    assert_eq!(conjunto(LECTOR_DOS_CLIENTES).await, [1, 2]);

    // El cliente 1 pasa a ser historial: se conserva, pero ya no cuenta.
    comprobar(
        &cambiar(&api, CLIENTES, 1, json!({"activo": false})).await,
        200,
    );
    rechazada(
        &asignar(&api, LECTOR_DOS_CLIENTES, &[1]).await,
        409,
        "sin_cliente_activo",
    );
    comprobar(&asignar(&api, LECTOR_DOS_CLIENTES, &[2]).await, 200);
    assert_eq!(conjunto(LECTOR_DOS_CLIENTES).await, [2]);
    rechazada(
        &asignar(&api, LECTOR_DOS_CLIENTES, &[1, 2]).await,
        409,
        "cliente_inactivo",
    );
    sql(
        &pool,
        "INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (5, 1), (5, 3)",
    )
    .await;
    comprobar(&asignar(&api, EDITOR_BAJIO, &[2, 3]).await, 200);
    assert_eq!(conjunto(EDITOR_BAJIO).await, [2, 3]);
    // Una cuenta inactiva puede quedarse sin clientes.
    comprobar(
        &cambiar(&api, USUARIOS, LECTOR_BAJIO, json!({"activo": false})).await,
        200,
    );
    comprobar(&asignar(&api, LECTOR_BAJIO, &[]).await, 200);
    // La de un admin, también la propia, es del operador.
    rechazada(
        &asignar(&api, ADMIN, &[1]).await,
        409,
        "reservado_al_operador",
    );
    rechazada(
        &asignar(&api, ADMIN, &[]).await,
        409,
        "reservado_al_operador",
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_de_dos_reemplazos_con_la_misma_version_gana_uno(pool: PgPool) {
    let api = preparar(&pool).await;
    let version = ficha(&api, USUARIOS, LECTOR_DOS_CLIENTES).await["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let ruta = format!("{USUARIOS}/{LECTOR_DOS_CLIENTES}/clientes");
    let reemplazar = |id: i64| {
        enviar(
            &api,
            Method::PUT,
            &ruta,
            Con::Version(&version),
            json!({ "cliente_ids": [id] }),
        )
    };
    let (a, b) = tokio::join!(reemplazar(1), reemplazar(2));
    let mut estados = [a.estado.as_u16(), b.estado.as_u16()];
    estados.sort_unstable();
    assert_eq!(estados, [200, 412]);
    assert_eq!(
        contar(
            &pool,
            "SELECT count(*) FROM usuario_clientes WHERE usuario_id = 3"
        )
        .await,
        1
    );
    assert_eq!(eventos(&pool).await.len(), 1);
}

/// Enmienda técnica de R11 del 2026-12-16.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_un_monitorista_sin_clientes_los_recibe_y_despues_pasa_a_cliente_editor(pool: PgPool) {
    let api = preparar(&pool).await;
    let creada = comprobar(
        &alta(&api, 1, cuenta("nueva@bitacora.local", "monitorista", &[])).await,
        201,
    );
    let id = creada["id"].as_i64().unwrap();
    vincular(&pool, id).await;
    let total = async || {
        api.ok("/api/v2/viajes", id).await["total"]
            .as_i64()
            .unwrap()
    };
    let alcance = total().await;

    rechazada(
        &cambiar(&api, USUARIOS, id, json!({"rol": "cliente_editor"})).await,
        409,
        "sin_cliente_activo",
    );
    // Asignar no reduce lo que ve monitoreo; vaciar también se permite.
    let asignada = comprobar(&asignar(&api, id, &[2]).await, 200);
    assert_eq!(asignada["rol"], "monitorista");
    assert_eq!(total().await, alcance);
    assert_eq!(
        comprobar(&asignar(&api, id, &[]).await, 200)["clientes"],
        json!([])
    );
    comprobar(&asignar(&api, id, &[2]).await, 200);

    let nueva = cambiar(&api, USUARIOS, id, json!({"rol": "cliente_editor"})).await;
    assert_eq!(comprobar(&nueva, 200)["rol"], "cliente_editor");
    let yo = api.ok("/api/v2/auth/yo", id).await;
    assert_eq!(yo["usuario"]["clientes"][0]["id"], 2, "{yo}");
    assert!(total().await < alcance);

    // Una cuenta sin rol decidido también puede recibir clientes y vaciarse.
    sql(
        &pool,
        "UPDATE usuarios SET role = 'editor' WHERE id = 6; \
         INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (6, 3)",
    )
    .await;
    let pendiente = comprobar(&asignar(&api, SIN_CLIENTES, &[1, 3]).await, 200);
    assert_eq!(
        (&pendiente["rol"], &pendiente["motivo"]),
        (&Value::Null, &json!("editor_legacy"))
    );
    comprobar(&asignar(&api, SIN_CLIENTES, &[]).await, 200);
}

// ── R12 y R14 ───────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_r16_la_baja_corta_el_acceso_al_instante_y_conserva_todo(pool: PgPool) {
    let api = preparar(&pool).await;
    const CONSERVADO: &str = "SELECT (SELECT count(*) FROM usuario_clientes WHERE usuario_id = 5) \
         + 10 * (SELECT count(*) FROM decisiones_rol WHERE usuario_id = 5) \
         + 100 * (SELECT count(*) FROM vinculos_clerk WHERE usuario_id = 5)";
    let conservado = contar(&pool, CONSERVADO).await;
    let token = api.token_de(EDITOR_BAJIO, true);
    let yo = async || {
        api.pedir(Method::GET, "/api/v2/auth/yo", Some(&token))
            .await
    };
    assert_eq!(yo().await.estado, 200);

    let baja = comprobar(
        &cambiar(&api, USUARIOS, EDITOR_BAJIO, json!({"activo": false})).await,
        200,
    );
    assert_eq!(
        (&baja["activo"], &baja["rol"]),
        (&json!(false), &Value::Null)
    );
    rechazada(&yo().await, 403, "sin_acceso");
    assert_eq!(contar(&pool, CONSERVADO).await, conservado);
    // Repetirla no deja otro evento.
    comprobar(
        &cambiar(&api, USUARIOS, EDITOR_BAJIO, json!({"activo": false})).await,
        200,
    );

    // Sin cliente activo no vuelve; con uno, sí, y con su mismo rol.
    comprobar(
        &cambiar(&api, CLIENTES, 2, json!({"activo": false})).await,
        200,
    );
    rechazada(
        &cambiar(&api, USUARIOS, EDITOR_BAJIO, json!({"activo": true})).await,
        409,
        "sin_cliente_activo",
    );
    comprobar(
        &cambiar(&api, CLIENTES, 2, json!({"activo": true})).await,
        200,
    );
    let vuelta = comprobar(
        &cambiar(&api, USUARIOS, EDITOR_BAJIO, json!({"activo": true})).await,
        200,
    );
    assert_eq!(vuelta["rol"], "cliente_editor");
    assert_eq!(yo().await.estado, 200);
    let propios: Vec<String> = eventos(&pool)
        .await
        .into_iter()
        .filter(|e| e.1 == "usuario")
        .map(|e| e.0)
        .collect();
    assert_eq!(propios, ["usuario_desactivado", "usuario_reactivado"]);

    // Un lector sin decisión también vuelve a un rol cliente.
    sql(
        &pool,
        "UPDATE usuarios SET activo = false WHERE id = 8; \
         DELETE FROM usuario_clientes WHERE usuario_id = 8;",
    )
    .await;
    rechazada(
        &cambiar(&api, USUARIOS, LECTOR_NORTE, json!({"activo": true})).await,
        409,
        "sin_cliente_activo",
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_r14_el_estado_de_un_admin_es_del_operador_y_el_ultimo_no_se_quita(pool: PgPool) {
    let api = preparar(&pool).await;
    rechazada(
        &cambiar(&api, USUARIOS, ADMIN, json!({"activo": false})).await,
        409,
        "ultimo_admin",
    );
    // Con dos admin ya no es el último, pero sigue siendo del operador.
    sql(
        &pool,
        "UPDATE decisiones_rol SET rol = 'admin' WHERE usuario_id = 2",
    )
    .await;
    for (id, cuerpo) in [
        (ADMIN, json!({"activo": false})),
        (MONITORISTA, json!({"activo": false})),
        (MONITORISTA, json!({"rol": "monitorista"})),
    ] {
        rechazada(
            &cambiar(&api, USUARIOS, id, cuerpo).await,
            409,
            "reservado_al_operador",
        );
    }
    // Tampoco se reactiva desde la web.
    sql(&pool, "UPDATE usuarios SET activo = false WHERE id = 2").await;
    rechazada(
        &cambiar(&api, USUARIOS, MONITORISTA, json!({"activo": true})).await,
        409,
        "reservado_al_operador",
    );
    assert!(eventos(&pool).await.is_empty());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_un_cambio_web_espera_al_operador_y_revalida_al_actor(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "UPDATE decisiones_rol SET rol = 'admin' WHERE usuario_id = 2",
    )
    .await;
    let version = ficha(&api, USUARIOS, LECTOR_BAJIO).await["version"]
        .as_str()
        .unwrap()
        .to_owned();
    // El operador tiene el bloqueo y le quita admin al actor sin confirmar.
    let mut tx = pool.begin().await.unwrap();
    operador::bloquear_administracion(&mut tx).await.unwrap();
    assert!(!operador::es_ultimo_admin(&mut tx, ADMIN).await.unwrap());
    sqlx::query("UPDATE decisiones_rol SET rol = 'monitorista' WHERE usuario_id = 1")
        .execute(&mut *tx)
        .await
        .unwrap();
    let ruta = format!("{USUARIOS}/{LECTOR_BAJIO}");
    let envio = enviar(
        &api,
        Method::PATCH,
        &ruta,
        Con::Version(&version),
        json!({"activo": false}),
    );
    let operador = async {
        // Hasta que la petición espera el bloqueo administrativo.
        let mut espera = false;
        for _ in 0..500 {
            espera = contar(
                &pool,
                "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND NOT granted \
                    AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
            )
            .await
                > 0;
            if espera {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert!(espera, "la petición no tomó el bloqueo administrativo");
        tx.commit().await.unwrap();
    };
    let (r, ()) = tokio::join!(envio, operador);
    rechazada(&r, 403, "sin_permiso");
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM usuarios WHERE activo").await,
        7
    );
    assert!(eventos(&pool).await.is_empty());
    // Ahora el 2 es el último, y ni el operador puede quitarlo sin verlo.
    let mut conn = pool.acquire().await.unwrap();
    assert!(
        operador::es_ultimo_admin(&mut conn, MONITORISTA)
            .await
            .unwrap()
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r15_r16_ni_la_bitacora_ni_los_recibos_guardan_correos(pool: PgPool) {
    let api = preparar(&pool).await;
    let creada = comprobar(
        &alta(
            &api,
            1,
            cuenta("privado@bitacora.local", "cliente_lector", &[1]),
        )
        .await,
        201,
    );
    let id = creada["id"].as_i64().unwrap();
    comprobar(
        &cambiar(&api, USUARIOS, id, json!({"activo": false})).await,
        200,
    );
    let guardado: String = sqlx::query_scalar(
        "SELECT (SELECT string_agg(e::text, ' ') FROM bitacora_eventos e) \
             || (SELECT string_agg(r::text, ' ') FROM recibos_escritura r)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    for ajeno in ["privado", "@", "user_escenario", "$2y$"] {
        assert!(!guardado.contains(ajeno), "{ajeno}: {guardado}");
    }
}
