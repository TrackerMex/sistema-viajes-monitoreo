//! migracion-administracion, R5, R6 y R13: alta, nombre y estado de clientes,
//! con sus eventos (R16) y sus rechazos (R15).

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::http::{Method, header};
use comun::administracion::{
    CLIENTES, Con, cambiar, comprobar, contar, enviar, enviar_crudo, eventos, ficha, preparar,
    rechazada, sql,
};
use comun::lectura::{ADMIN, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA};
use serde_json::{Value, json};
use sqlx::PgPool;
use tracker_api::db::sesion::transaccion_de_usuario;
use tracker_api::domain::roles::{Rol, Usuario};

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r16_el_alta_crea_un_cliente_activo_y_repetir_la_clave_no_lo_duplica(pool: PgPool) {
    let api = preparar(&pool).await;
    let cuerpo = json!({"nombre": "  Autotransportes del Centro "});
    let alta = enviar(&api, Method::POST, CLIENTES, Con::Clave(1), cuerpo.clone()).await;
    assert_eq!(alta.cabecera(header::CACHE_CONTROL), "no-store");
    let creado = comprobar(&alta, 201);
    let id = creado["id"].as_i64().unwrap();
    assert_eq!(creado["nombre"], "Autotransportes del Centro");
    assert_eq!(creado["slug"], "autotransportes-del-centro");
    assert_eq!(
        (
            &creado["activo"],
            &creado["unidades_activas"],
            &creado["usuarios_asignados"]
        ),
        (&json!(true), &json!(0), &json!(0))
    );
    assert_eq!(creado, ficha(&api, CLIENTES, id).await);

    // La respuesta perdida: misma clave y cuerpo, aun tras otro cambio.
    let otra = enviar(&api, Method::POST, CLIENTES, Con::Clave(1), cuerpo).await;
    assert_eq!(comprobar(&otra, 201), creado);
    comprobar(
        &cambiar(&api, CLIENTES, id, json!({"activo": false})).await,
        200,
    );
    let otra = enviar(
        &api,
        Method::POST,
        CLIENTES,
        Con::Clave(1),
        json!({"nombre": "Autotransportes del Centro"}),
    )
    .await;
    assert_eq!(comprobar(&otra, 201)["activo"], false, "la ficha vigente");
    let distinta = enviar(
        &api,
        Method::POST,
        CLIENTES,
        Con::Clave(1),
        json!({"nombre": "Otro"}),
    )
    .await;
    rechazada(&distinta, 409, "conflicto");

    assert_eq!(contar(&pool, "SELECT count(*) FROM clientes").await, 4);
    let eventos = eventos(&pool).await;
    assert_eq!(eventos.len(), 2);
    assert_eq!(
        eventos[0],
        (
            "cliente_creado".into(),
            "cliente".into(),
            id,
            Value::Null,
            json!({"nombre": "Autotransportes del Centro", "activo": true})
        )
    );
    let (actor, nombre, cliente, regla): (i64, String, i64, Option<String>) = sqlx::query_as(
        "SELECT actor_id, actor_nombre, cliente_id, regla_proponente FROM bitacora_eventos LIMIT 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (actor, nombre.as_str(), cliente, regla),
        (ADMIN, "Administrador", id, None)
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_un_nombre_repetido_da_409_y_un_slug_repetido_lleva_sufijo(pool: PgPool) {
    let api = preparar(&pool).await;
    // El catálogo compara sin mayúsculas, acentos ni espacios al final.
    for (n, nombre) in ["LOGISTICA bajio", "transportes sierra gorda  "]
        .into_iter()
        .enumerate()
    {
        let r = enviar(
            &api,
            Method::POST,
            CLIENTES,
            Con::Clave(10 + n as u32),
            json!({ "nombre": nombre }),
        )
        .await;
        rechazada(&r, 409, "cliente_ya_existe");
    }
    assert_eq!(ficha(&api, CLIENTES, 3).await["activo"], false);
    assert!(eventos(&pool).await.is_empty());

    for (n, nombre, slug) in [
        (20, "Transportes / del Norte", "transportes-del-norte-2"),
        (21, "Transportes - del Norte", "transportes-del-norte-3"),
        (22, "¡¡!!", "cliente"),
        (23, "¿¿??", "cliente-2"),
    ] {
        let r = enviar(
            &api,
            Method::POST,
            CLIENTES,
            Con::Clave(n),
            json!({ "nombre": nombre }),
        )
        .await;
        assert_eq!(comprobar(&r, 201)["slug"], slug);
    }
    // Un slug de 150 caracteres también admite su sufijo.
    let mut slugs = Vec::new();
    for (n, nombre) in [(30, "a".repeat(150)), (31, format!("{}!", "a".repeat(149)))] {
        let r = enviar(
            &api,
            Method::POST,
            CLIENTES,
            Con::Clave(n),
            json!({ "nombre": nombre }),
        )
        .await;
        slugs.push(comprobar(&r, 201)["slug"].as_str().unwrap().len());
    }
    assert_eq!(slugs, [150, 149]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_dos_altas_a_la_vez_del_mismo_nombre_crean_un_cliente(pool: PgPool) {
    let api = preparar(&pool).await;
    let alta = |n, nombre: &'static str| {
        enviar(
            &api,
            Method::POST,
            CLIENTES,
            Con::Clave(n),
            json!({ "nombre": nombre }),
        )
    };
    let (a, b) = tokio::join!(alta(1, "Cargas Únicas"), alta(2, "cargas unicas"));
    let mut estados = [a.estado.as_u16(), b.estado.as_u16()];
    estados.sort_unstable();
    assert_eq!(estados, [201, 409]);
    let (c, d) = tokio::join!(alta(3, "Dos, uno"), alta(4, "Dos uno"));
    let (c, d) = (comprobar(&c, 201), comprobar(&d, 201));
    let mut slugs = [c["slug"].as_str().unwrap(), d["slug"].as_str().unwrap()];
    slugs.sort_unstable();
    assert_eq!(slugs, ["dos-uno", "dos-uno-2"]);
    // El mismo intento enviado dos veces a la vez.
    let (e, f) = tokio::join!(alta(5, "Doble clic"), alta(5, "Doble clic"));
    assert_eq!(comprobar(&e, 201), comprobar(&f, 201));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_renombrar_conserva_slug_y_estado_y_un_nombre_ajeno_da_409(pool: PgPool) {
    let api = preparar(&pool).await;
    let antes = ficha(&api, CLIENTES, 2).await;
    let r = cambiar(
        &api,
        CLIENTES,
        2,
        json!({"nombre": "Logística Bajío Centro"}),
    )
    .await;
    let nueva = comprobar(&r, 200);
    assert_eq!(nueva["nombre"], "Logística Bajío Centro");
    assert_eq!(
        (&nueva["slug"], &nueva["activo"]),
        (&antes["slug"], &antes["activo"])
    );
    assert_ne!(nueva["version"], antes["version"]);

    let r = cambiar(
        &api,
        CLIENTES,
        2,
        json!({"nombre": "Transportes del NORTE"}),
    )
    .await;
    rechazada(&r, 409, "cliente_ya_existe");
    // Corregir mayúsculas o acentos propios sí es un cambio.
    let r = cambiar(
        &api,
        CLIENTES,
        2,
        json!({"nombre": "LOGISTICA BAJIO CENTRO"}),
    )
    .await;
    assert_eq!(comprobar(&r, 200)["nombre"], "LOGISTICA BAJIO CENTRO");
    // El mismo nombre no deja un evento ni cambia la versión.
    let vigente = ficha(&api, CLIENTES, 2).await;
    let r = cambiar(
        &api,
        CLIENTES,
        2,
        json!({"nombre": " LOGISTICA BAJIO CENTRO "}),
    )
    .await;
    assert_eq!(comprobar(&r, 200), vigente);

    let acciones: Vec<String> = eventos(&pool).await.into_iter().map(|e| e.0).collect();
    assert_eq!(acciones, ["cliente_renombrado", "cliente_renombrado"]);
    assert_eq!(
        eventos(&pool).await[0].3,
        json!({"nombre": "Logística Bajío"})
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_un_duplicado_importado_puede_guardar_su_nombre_actual(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "INSERT INTO clientes (id, nombre, slug) VALUES (9, 'Logistica Bajio', 'bajio-viejo')",
    )
    .await;
    let r = cambiar(&api, CLIENTES, 9, json!({"nombre": "Logistica Bajio"})).await;
    comprobar(&r, 200);
    let r = cambiar(&api, CLIENTES, 9, json!({"activo": false})).await;
    assert_eq!(comprobar(&r, 200)["activo"], false);
    let r = cambiar(&api, CLIENTES, 9, json!({"nombre": "logistica bajio"})).await;
    rechazada(&r, 409, "cliente_ya_existe");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_sin_version_da_428_con_una_vieja_412_y_sin_fila_404(pool: PgPool) {
    let api = preparar(&pool).await;
    let ruta = format!("{CLIENTES}/2");
    let vieja = ficha(&api, CLIENTES, 2).await["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let cuerpo = json!({"nombre": "Nuevo nombre"});
    let parche = |ruta: String, con, cuerpo: Value| {
        let api = &api;
        async move { enviar(api, Method::PATCH, &ruta, con, cuerpo).await }
    };
    rechazada(
        &parche(ruta.clone(), Con::Nada, cuerpo.clone()).await,
        428,
        "version_requerida",
    );
    rechazada(
        &parche(ruta.clone(), Con::Version("*"), cuerpo.clone()).await,
        400,
        "datos_invalidos",
    );
    sql(&pool, "UPDATE clientes SET activo = false WHERE id = 2").await;
    let r = parche(ruta.clone(), Con::Version(&vieja), cuerpo.clone()).await;
    rechazada(&r, 412, "ficha_actualizada");
    assert_eq!(
        r.error().1,
        "Esta ficha cambió. Vuelve a cargarla antes de guardar."
    );
    rechazada(
        &parche(
            format!("{CLIENTES}/999"),
            Con::Version(&vieja),
            cuerpo.clone(),
        )
        .await,
        404,
        "no_encontrado",
    );
    for malo in ["0", "-1", "dos", "99999999999999999999"] {
        rechazada(
            &parche(
                format!("{CLIENTES}/{malo}"),
                Con::Version(&vieja),
                cuerpo.clone(),
            )
            .await,
            400,
            "datos_invalidos",
        );
    }
    assert!(eventos(&pool).await.is_empty());
    assert_eq!(ficha(&api, CLIENTES, 2).await["nombre"], "Logística Bajío");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_de_dos_ediciones_con_la_misma_version_gana_una(pool: PgPool) {
    let api = preparar(&pool).await;
    let version = ficha(&api, CLIENTES, 2).await["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let ruta = format!("{CLIENTES}/2");
    let renombrar = |nombre: &'static str| {
        enviar(
            &api,
            Method::PATCH,
            &ruta,
            Con::Version(&version),
            json!({ "nombre": nombre }),
        )
    };
    let (a, b) = tokio::join!(renombrar("Uno"), renombrar("Dos"));
    let mut estados = [a.estado.as_u16(), b.estado.as_u16()];
    estados.sort_unstable();
    assert_eq!(estados, [200, 412]);
    assert_eq!(eventos(&pool).await.len(), 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_desactivar_un_cliente_quita_el_alcance_sin_borrar_nada_y_reactivarlo_lo_devuelve(
    pool: PgPool,
) {
    let api = preparar(&pool).await;
    const CONSERVADO: &str = "SELECT (SELECT count(*) FROM viajes WHERE cliente_id = 2) * 10000 \
         + (SELECT count(*) FROM unidades WHERE cliente_id = 2) * 100 \
         + (SELECT count(*) FROM usuario_clientes WHERE cliente_id = 2)";
    let conservado = contar(&pool, CONSERVADO).await;
    let viajes = |usuario| {
        let api = &api;
        async move {
            api.ok("/api/v2/viajes", usuario).await["total"]
                .as_i64()
                .unwrap()
        }
    };
    let de_editor = viajes(EDITOR_BAJIO).await;
    // Los listados ocultan a todos los viajes de un cliente inactivo (R6 de la
    // lectura de viajes). El acceso de monitoreo es el de RLS: no cambia.
    let filas_de_monitoreo = async || {
        let monitorista = Usuario {
            id: MONITORISTA,
            rol: Rol::Monitorista,
            clientes: vec![],
        };
        let mut tx = transaccion_de_usuario(&pool, &monitorista).await.unwrap();
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM viajes WHERE cliente_id = 2")
            .fetch_one(tx.conexion())
            .await
            .unwrap()
    };
    let de_monitoreo = filas_de_monitoreo().await;
    assert!(de_monitoreo > 0);
    assert!(de_editor > 0);

    comprobar(
        &cambiar(&api, CLIENTES, 2, json!({"activo": false})).await,
        200,
    );
    assert_eq!(contar(&pool, CONSERVADO).await, conservado);
    assert_eq!(filas_de_monitoreo().await, de_monitoreo);
    // Con rol decidido conserva el rol y se queda sin alcance; el lector
    // automático se queda sin rol, como en la vista de la 4.
    let yo = api.ok("/api/v2/auth/yo", EDITOR_BAJIO).await;
    assert_eq!(yo["usuario"]["rol"], "cliente_editor", "{yo}");
    assert_eq!(yo["usuario"]["clientes"], json!([]), "{yo}");
    assert_eq!(viajes(EDITOR_BAJIO).await, 0);
    rechazada(
        &api.get("/api/v2/viajes", LECTOR_BAJIO).await,
        403,
        "sin_acceso",
    );

    // Repetirlo no deja otro evento.
    comprobar(
        &cambiar(&api, CLIENTES, 2, json!({"activo": false})).await,
        200,
    );
    comprobar(
        &cambiar(&api, CLIENTES, 2, json!({"activo": true})).await,
        200,
    );
    assert_eq!(viajes(EDITOR_BAJIO).await, de_editor);
    assert_eq!(viajes(LECTOR_BAJIO).await, de_editor);
    let acciones: Vec<(String, Value, Value)> = eventos(&pool)
        .await
        .into_iter()
        .map(|e| (e.0, e.3, e.4))
        .collect();
    assert_eq!(
        acciones,
        [
            (
                "cliente_desactivado".into(),
                json!({"activo": true}),
                json!({"activo": false})
            ),
            (
                "cliente_reactivado".into(),
                json!({"activo": false}),
                json!({"activo": true})
            ),
        ]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r15_una_entrada_invalida_no_escribe_ni_repite_lo_que_llego(pool: PgPool) {
    let api = preparar(&pool).await;
    const MARCADOR: &str = "clave-secreta-del-operador";
    for (n, cuerpo) in [
        "{".to_owned(),
        "[]".to_owned(),
        "{}".to_owned(),
        json!({"nombre": ""}).to_string(),
        json!({"nombre": "   "}).to_string(),
        json!({"nombre": "a".repeat(151)}).to_string(),
        json!({"nombre": {"password": MARCADOR}}).to_string(),
        json!({"nombre": "Uno", "password": MARCADOR}).to_string(),
        json!({"nombre": "Uno", MARCADOR: 1}).to_string(),
        r#"{"nombre": "Uno", "nombre": "Dos"}"#.to_owned(),
    ]
    .into_iter()
    .enumerate()
    {
        let clave = Con::Clave(100 + n as u32);
        let r = enviar_crudo(&api, ADMIN, Method::POST, CLIENTES, clave, cuerpo.clone()).await;
        rechazada(&r, 400, "datos_invalidos");
        assert!(!r.texto.contains(MARCADOR), "{cuerpo}: {}", r.texto);
    }
    let enorme = json!({"nombre": "a".repeat(70_000)});
    let r = enviar(&api, Method::POST, CLIENTES, Con::Clave(1), enorme).await;
    rechazada(&r, 413, "cuerpo_demasiado_grande");
    let r = enviar(
        &api,
        Method::POST,
        CLIENTES,
        Con::Nada,
        json!({"nombre": "Uno"}),
    )
    .await;
    rechazada(&r, 400, "datos_invalidos");
    assert_eq!(contar(&pool, "SELECT count(*) FROM clientes").await, 3);
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM recibos_escritura").await,
        0
    );
    assert!(eventos(&pool).await.is_empty());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_si_falla_la_auditoria_no_queda_el_cambio(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "CREATE FUNCTION fallar() RETURNS trigger LANGUAGE plpgsql AS \
         $$ BEGIN RAISE EXCEPTION 'detalle interno'; END $$; \
         CREATE TRIGGER fallar BEFORE INSERT ON bitacora_eventos \
         FOR EACH ROW EXECUTE FUNCTION fallar();",
    )
    .await;
    let r = enviar(
        &api,
        Method::POST,
        CLIENTES,
        Con::Clave(1),
        json!({"nombre": "Uno"}),
    )
    .await;
    rechazada(&r, 500, "error_interno");
    assert!(!r.texto.contains("detalle interno"));
    let r = cambiar(&api, CLIENTES, 2, json!({"activo": false})).await;
    rechazada(&r, 500, "error_interno");
    assert_eq!(contar(&pool, "SELECT count(*) FROM clientes").await, 3);
    assert_eq!(ficha(&api, CLIENTES, 2).await["activo"], true);
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM recibos_escritura").await,
        0
    );
}
