//! migracion-administracion, R1–R4: quién entra y qué contestan los tres GET.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::http::{Method, header};
use comun::administracion::{
    CLIENTES, COMBINADA, Con, RESUMEN, USUARIOS, contar, enviar, enviar_crudo, ficha, preparar,
    rechazada, sql,
};
use comun::clerk::{JwksLocal, RelojDePrueba, RelojFijo, estado};
use comun::lectura::{
    ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, SIN_CLIENTES, escenario,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};
use tracker_api::routes::router;

const LECTURAS: [&str; 3] = [RESUMEN, CLIENTES, USUARIOS];

fn escrituras() -> [(Method, String); 6] {
    [
        (Method::POST, CLIENTES.to_owned()),
        (Method::PATCH, format!("{CLIENTES}/2")),
        (Method::POST, USUARIOS.to_owned()),
        (Method::PATCH, format!("{USUARIOS}/4")),
        (Method::PUT, format!("{USUARIOS}/4/clientes")),
        (Method::POST, COMBINADA.to_owned()),
    ]
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_solo_entra_un_admin_con_segundo_factor_y_antes_de_mirar_el_cuerpo(pool: PgPool) {
    let api = preparar(&pool).await;
    let rutas: Vec<(Method, String)> = LECTURAS
        .iter()
        .map(|ruta| (Method::GET, (*ruta).to_owned()))
        .chain(escrituras())
        .collect();
    for (metodo, ruta) in rutas {
        // Con parámetros y cuerpo inválidos: la sesión y el rol van primero.
        let ruta = format!("{ruta}?no=existe");
        rechazada(
            &api.pedir(metodo.clone(), &ruta, None).await,
            401,
            "sin_sesion",
        );
        let sin_factor = api.token_de(ADMIN, false);
        rechazada(
            &api.pedir(metodo.clone(), &ruta, Some(&sin_factor)).await,
            403,
            "doble_factor_requerido",
        );
        for (usuario, codigo) in [
            (MONITORISTA, "sin_permiso"),
            (EDITOR_BAJIO, "sin_permiso"),
            (LECTOR_BAJIO, "sin_permiso"),
            (SIN_CLIENTES, "sin_acceso"),
            (999, "sin_acceso"),
        ] {
            let r = enviar_crudo(&api, usuario, metodo.clone(), &ruta, Con::Nada, "{".into()).await;
            rechazada(&r, 403, codigo);
        }
    }
    let eventos: i64 = sqlx::query_scalar("SELECT count(*) FROM bitacora_eventos")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(eventos, 0);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_r15_los_get_no_se_guardan_ni_aceptan_parametros_y_otro_metodo_es_405(pool: PgPool) {
    let api = preparar(&pool).await;
    let token = api.token_de(ADMIN, true);
    for ruta in LECTURAS {
        let r = api.get(ruta, ADMIN).await;
        assert_eq!(r.estado, 200, "{}", r.texto);
        assert_eq!(r.cabecera(header::CACHE_CONTROL), "no-store");
        rechazada(
            &api.get(&format!("{ruta}?pagina=2"), ADMIN).await,
            400,
            "datos_invalidos",
        );
        for metodo in [Method::DELETE, Method::PUT, Method::HEAD] {
            let r = api.pedir(metodo.clone(), ruta, Some(&token)).await;
            assert_eq!(r.estado, 405, "{metodo} {ruta}");
            assert!(r.cabecera(header::ALLOW).contains("GET"));
            assert_eq!(r.cabecera(header::CACHE_CONTROL), "no-store");
        }
    }
    for (_, ruta) in escrituras()
        .into_iter()
        .skip(1)
        .filter(|(m, _)| *m != Method::POST)
    {
        let r = api.pedir(Method::DELETE, &ruta, Some(&token)).await;
        rechazada(&r, 405, "metodo_no_permitido");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_el_catalogo_de_clientes_cuenta_sin_multiplicar_y_ordena_por_nombre_e_id(pool: PgPool) {
    let api = preparar(&pool).await;
    // Un duplicado importado, inactivo y sin relaciones, y una asignación a
    // una cuenta inactiva, que también se cuenta.
    sql(
        &pool,
        "INSERT INTO clientes (id, nombre, slug, activo) \
              VALUES (9, 'transportes del norte', 'norte-viejo', false); \
         UPDATE usuarios SET activo = false WHERE id = 5;",
    )
    .await;
    let cuerpo = api.ok(CLIENTES, ADMIN).await;
    assert_eq!(cuerpo["escritura_nativa"], true);
    let filas: Vec<(i64, bool, i64, i64)> = cuerpo["clientes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            assert_eq!(c["version"].as_str().unwrap().len(), 64);
            (
                c["id"].as_i64().unwrap(),
                c["activo"].as_bool().unwrap(),
                c["unidades_activas"].as_i64().unwrap(),
                c["usuarios_asignados"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        filas,
        [
            (2, true, 2, 3),
            (1, true, 2, 4),
            (9, false, 0, 0),
            (3, false, 0, 0)
        ]
    );

    sql(&pool, "TRUNCATE clientes CASCADE").await;
    assert_eq!(api.ok(CLIENTES, ADMIN).await["clientes"], json!([]));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_el_catalogo_de_cuentas_distingue_rol_origen_revision_y_vinculo(pool: PgPool) {
    let api = preparar(&pool).await;
    sql(
        &pool,
        "UPDATE clientes SET nombre = 'Carga, Norte y Cía.' WHERE id = 1; \
         UPDATE usuarios SET created_at = created_at + interval '1 day' WHERE id = 3; \
         INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (3, 3);",
    )
    .await;
    let cuerpo = api.ok(USUARIOS, ADMIN).await;
    assert_eq!(cuerpo["escritura_nativa"], true);
    let cuentas = cuerpo["usuarios"].as_array().unwrap();
    let ids: Vec<i64> = cuentas.iter().map(|c| c["id"].as_i64().unwrap()).collect();
    assert_eq!(
        ids,
        [8, 3, 7, 6, 5, 4, 2, 1],
        "fecha de alta e id descendentes"
    );
    let acceso = |id: i64| {
        let c = cuentas.iter().find(|c| c["id"] == id).unwrap();
        (
            c["rol"].clone(),
            c["origen"].clone(),
            c["motivo"].clone(),
            c["activo"].clone(),
            c["vinculado"].clone(),
        )
    };
    let nulo = Value::Null;
    assert_eq!(
        acceso(1),
        (
            json!("admin"),
            json!("decision"),
            nulo.clone(),
            json!(true),
            json!(true)
        )
    );
    assert_eq!(
        acceso(4),
        (
            json!("cliente_lector"),
            json!("automatico"),
            nulo.clone(),
            json!(true),
            json!(true)
        )
    );
    assert_eq!(
        acceso(6),
        (
            nulo.clone(),
            nulo.clone(),
            json!("lector_sin_clientes"),
            json!(true),
            json!(true)
        )
    );
    assert_eq!(
        acceso(7),
        (nulo.clone(), nulo.clone(), nulo, json!(false), json!(false))
    );
    // Los otros motivos de revisión de la vista compartida (feature 4).
    sql(
        &pool,
        "DELETE FROM decisiones_rol WHERE usuario_id = 2; \
         UPDATE usuarios SET role = 'admin' WHERE id = 5; \
         INSERT INTO usuarios (id, email, password_hash, nombre, role) \
              VALUES (20, 'otro.admin@bitacora.local', 'x', 'Otro', 'admin');",
    )
    .await;
    for (id, motivo) in [
        (2, "editor_legacy"),
        (5, "rol_legacy_cambio"),
        (20, "admin_legacy"),
    ] {
        let c = ficha(&api, USUARIOS, id).await;
        assert_eq!((&c["rol"], &c["motivo"]), (&Value::Null, &json!(motivo)));
    }
    let tres = cuentas.iter().find(|c| c["id"] == 3).unwrap();
    assert_eq!(
        tres["clientes"],
        json!([
            {"id": 1, "nombre": "Carga, Norte y Cía.", "activo": true},
            {"id": 2, "nombre": "Logística Bajío", "activo": true},
            {"id": 3, "nombre": "Transportes Sierra Gorda", "activo": false},
        ])
    );
    let texto = cuerpo.to_string();
    for ajeno in [
        "password",
        "hash",
        "user_escenario",
        "baneado",
        "$2y$",
        "tabs",
    ] {
        assert!(!texto.contains(ajeno), "{ajeno}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_la_version_cambia_con_lo_editable_y_no_con_lo_demas(pool: PgPool) {
    let api = preparar(&pool).await;
    let version = async |id| ficha(&api, USUARIOS, id).await["version"].clone();
    let antes = version(5).await;
    for igual in [
        "UPDATE usuarios SET updated_at = now() WHERE id = 5",
        "UPDATE vinculos_clerk SET baneado = true WHERE usuario_id = 5",
        "UPDATE clientes SET nombre = 'Otro nombre' WHERE id = 2",
        "UPDATE usuarios SET nombre = 'Ajeno' WHERE id = 4",
    ] {
        sql(&pool, igual).await;
        assert_eq!(version(5).await, antes, "{igual}");
    }
    let mut vistas = vec![antes];
    for cambio in [
        "UPDATE usuarios SET nombre = 'Nuevo' WHERE id = 5",
        "UPDATE usuarios SET email = 'otro@bitacora.local' WHERE id = 5",
        "UPDATE usuarios SET activo = false WHERE id = 5",
        "UPDATE decisiones_rol SET rol = 'cliente_lector' WHERE usuario_id = 5",
        "INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (5, 1)",
        "DELETE FROM vinculos_clerk WHERE usuario_id = 5",
    ] {
        sql(&pool, cambio).await;
        let nueva = version(5).await;
        assert!(!vistas.contains(&nueva), "{cambio}");
        vistas.push(nueva);
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_el_resumen_usa_el_hoy_de_mexico_con_la_papelera_y_cinco_recientes(pool: PgPool) {
    let api = preparar(&pool).await;
    // 2026-12-11 es el hoy del reloj de prueba. El despacho 12 pasa a la
    // papelera y se sigue contando, como en el PHP.
    let antes = api.ok(RESUMEN, ADMIN).await;
    sql(
        &pool,
        "UPDATE despachos SET eliminado_at = now() WHERE id = 12; \
         INSERT INTO clientes (id, nombre, slug, activo, created_at) \
         SELECT n, 'Cliente ' || n, 'cliente-' || n, n % 2 = 0, '2026-12-12T18:00:00Z' \
           FROM generate_series(11, 16) n;",
    )
    .await;
    let r = api.ok(RESUMEN, ADMIN).await;
    assert_eq!(r["despachos_hoy"], antes["despachos_hoy"]);
    assert_eq!(antes["despachos_hoy"], 5);
    assert_eq!(
        (
            &r["clientes_activos"],
            &r["usuarios_activos"],
            &r["unidades_activas"]
        ),
        (&json!(5), &json!(7), &json!(4))
    );
    assert_eq!(r["escritura_nativa"], true);
    let ids = |lista: &str| -> Vec<i64> {
        r[lista]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["id"].as_i64().unwrap())
            .collect()
    };
    assert_eq!(ids("clientes_recientes"), [16, 15, 14, 13, 12]);
    assert_eq!(ids("usuarios_recientes"), [8, 7, 6, 5, 4]);
    assert_eq!(
        r["clientes_recientes"][1],
        json!({"id": 15, "nombre": "Cliente 15", "activo": false,
               "created_at": "2026-12-12T12:00:00-06:00"})
    );
    assert_eq!(r["usuarios_recientes"][3]["rol"], "cliente_editor");
    assert_eq!(
        r["usuarios_recientes"][3]["correo"],
        "editor.bajio@bitacora.local"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_el_dia_del_resumen_cambia_a_medianoche_de_mexico_y_no_de_utc(pool: PgPool) {
    escenario(&pool).await;
    let hoy_a_las = async |epoca: &'static str| {
        let segundos = contar(&pool, epoca).await;
        let jwks = JwksLocal::con_la_principal().await;
        let mut estado = estado(pool.clone(), jwks.verificador(RelojDePrueba::nuevo()));
        estado.reloj = Arc::new(RelojFijo(
            UNIX_EPOCH + Duration::from_secs(segundos.try_into().unwrap()),
        ));
        let api = Api::con_router(router(estado), jwks);
        api.ok(RESUMEN, ADMIN).await["despachos_hoy"].clone()
    };
    let once_y_media =
        hoy_a_las("SELECT extract(epoch FROM '2026-12-11 23:30-06'::timestamptz)::bigint").await;
    assert_eq!(once_y_media, 5, "en UTC ya es el día 12");
    sql(
        &pool,
        "UPDATE despachos SET fecha_programada = '2026-12-12' WHERE id = 12",
    )
    .await;
    let doce_y_media =
        hoy_a_las("SELECT extract(epoch FROM '2026-12-12 00:30-06'::timestamptz)::bigint").await;
    assert_eq!(
        doce_y_media,
        contar(
            &pool,
            "SELECT count(*) FROM despachos WHERE fecha_programada = '2026-12-12'"
        )
        .await
    );
    assert_ne!(doce_y_media, 5);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_en_convivencia_se_consulta_y_toda_escritura_contesta_solo_lectura(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    for ruta in LECTURAS {
        assert_eq!(api.ok(ruta, ADMIN).await["escritura_nativa"], false);
    }
    for (metodo, ruta) in escrituras() {
        let r = enviar(&api, metodo, &ruta, Con::Nada, json!({})).await;
        rechazada(&r, 503, "solo_lectura");
        assert_eq!(r.error().1, "La aplicación está en modo de solo lectura.");
    }
}
