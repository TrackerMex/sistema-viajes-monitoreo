//! migracion-administracion, R14, R16 y R18: lo que la 0012 permite y niega a
//! cada rol de la base, sin pasar por HTTP.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::importador::correr_bien;
use comun::lectura::{
    ADMIN, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_DOS_CLIENTES, MONITORISTA, escenario,
};
use comun::maria::{self, BaseMaria};
use sqlx::PgPool;
use tracker_api::db::operador::{self, EventoDeOperador};
use tracker_api::db::sesion::{TransaccionDeUsuario, transaccion_de_usuario};
use tracker_api::db::vinculos;
use tracker_api::domain::roles::{Rol, Usuario};
use tracker_api::importador::Modo;

async fn sql(pool: &PgPool, texto: &'static str) {
    sqlx::raw_sql(texto).execute(pool).await.unwrap();
}

/// La base decide por el id; el rol de la sesión no llega a SQL.
async fn como(pool: &PgPool, id: i64) -> TransaccionDeUsuario {
    let usuario = Usuario {
        id,
        rol: Rol::ClienteLector,
        clientes: vec![],
    };
    transaccion_de_usuario(pool, &usuario).await.unwrap()
}

/// El SQLSTATE y el mensaje con los que falla `consulta` como `usuario` y `tracker_app`.
async fn rechazo(pool: &PgPool, usuario: i64, consulta: &'static str) -> Option<(String, String)> {
    let mut tx = como(pool, usuario).await;
    let error = sqlx::query(consulta).execute(tx.conexion()).await.err()?;
    let error = error.as_database_error().unwrap();
    Some((
        error.code().unwrap().into_owned(),
        error.message().to_owned(),
    ))
}

async fn encendida(pool: &PgPool) {
    escenario(pool).await;
    sql(pool, "SELECT tracker_cambiar_fase(true, 'prueba')").await;
}

const UUID: &str = "f90dc550-2379-48db-8b8c-000000000001";

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_el_rol_de_las_operaciones_no_entra_ni_salta_rls_y_sus_funciones_estan_cerradas(
    pool: PgPool,
) {
    let (entra, bypass, es_super, hereda, tablas): (bool, bool, bool, bool, i64) = sqlx::query_as(
        "SELECT rolcanlogin, rolbypassrls, rolsuper, rolinherit, \
                (SELECT count(*) FROM pg_class c WHERE c.relowner = r.oid) \
           FROM pg_roles r WHERE rolname = 'tracker_administracion'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (entra, bypass, es_super, hereda, tablas),
        (false, false, false, false, 0)
    );

    // Todas las funciones de la 0012: quién las ejecuta, con qué permisos y
    // con qué search_path.
    let funciones: Vec<(String, bool, bool, bool, bool)> = sqlx::query_as(
        "SELECT proname::text, prosecdef AND proowner = 'tracker_administracion'::regrole, \
                has_function_privilege('tracker_app', oid, 'EXECUTE'), \
                EXISTS (SELECT FROM aclexplode(proacl) WHERE grantee = 0) OR proacl IS NULL, \
                coalesce('search_path=pg_catalog, public, pg_temp' = ANY (proconfig), false) \
           FROM pg_proc WHERE pronamespace = 'public'::regnamespace \
            AND (proname LIKE 'tracker_admin%' OR proname IN ('tracker_bloquear_administracion', \
                 'tracker_es_ultimo_admin', 'tracker_evento_operador', 'tracker_version_cliente')) \
          ORDER BY proname COLLATE \"C\"",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let resumen: Vec<(&str, bool, bool)> = funciones
        .iter()
        .map(|(nombre, definer, app, publica, ruta)| {
            assert!(!publica, "{nombre}: EXECUTE de PUBLIC");
            assert!(ruta, "{nombre}: search_path");
            (nombre.as_str(), *definer, *app)
        })
        .collect();
    assert_eq!(
        resumen,
        [
            ("tracker_admin_activar_usuario", true, true),
            ("tracker_admin_asignar_clientes", true, true),
            ("tracker_admin_crear_cliente", true, true),
            ("tracker_admin_crear_usuario", true, true),
            ("tracker_admin_editar_cliente", true, true),
            ("tracker_admin_editar_usuario", true, true),
            ("tracker_admin_evento", false, false),
            ("tracker_admin_exigir", true, true),
            ("tracker_admin_exigir_delegable", false, false),
            ("tracker_admin_usuarios", true, true),
            ("tracker_bloquear_administracion", false, false),
            ("tracker_es_ultimo_admin", false, false),
            ("tracker_evento_operador", false, false),
            ("tracker_version_cliente", false, true),
        ]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_tracker_app_no_lee_hashes_ni_escribe_las_tablas_administrativas(pool: PgPool) {
    encendida(&pool).await;
    for consulta in [
        "SELECT password_hash FROM usuarios",
        "SELECT origen FROM usuarios",
        "SELECT * FROM decisiones_rol",
        "SELECT * FROM vinculos_clerk",
        "INSERT INTO clientes (nombre, slug) VALUES ('Uno', 'uno')",
        "UPDATE clientes SET activo = false",
        "DELETE FROM clientes",
        "INSERT INTO usuarios (email, nombre, origen) VALUES ('x@x.mx', 'x', 'nativo')",
        "UPDATE usuarios SET role = 'admin' WHERE id = 2",
        "INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (5, 1)",
        "DELETE FROM usuario_clientes",
        "UPDATE decisiones_rol SET rol = 'admin'",
        "SELECT tracker_bloquear_administracion()",
        "SELECT tracker_evento_operador(gen_random_uuid(), 'x', 'usuario_creado', 'usuario', 1, NULL, NULL)",
        "SELECT tracker_admin_evento(gen_random_uuid(), 'usuario_creado', 'usuario', 1, NULL, NULL)",
    ] {
        let (codigo, mensaje) = rechazo(&pool, ADMIN, consulta)
            .await
            .unwrap_or_else(|| panic!("permitido: {consulta}"));
        assert_eq!(codigo, "42501", "{consulta}: {mensaje}");
    }
    // Ni tracker_app puede tomar el rol de las operaciones, ni ese rol alcanza
    // la contraseña, el correo, el rol legacy, los vínculos o los eventos.
    let de_mas: bool = sqlx::query_scalar(
        "SELECT pg_has_role('tracker_app', 'tracker_administracion', 'MEMBER') \
             OR has_column_privilege('tracker_administracion', 'usuarios', 'password_hash', 'SELECT') \
             OR has_column_privilege('tracker_administracion', 'usuarios', 'password_hash', 'INSERT') \
             OR has_column_privilege('tracker_administracion', 'usuarios', 'email', 'UPDATE') \
             OR has_column_privilege('tracker_administracion', 'usuarios', 'role', 'UPDATE') \
             OR has_table_privilege('tracker_administracion', 'usuarios', 'DELETE') \
             OR has_table_privilege('tracker_administracion', 'clientes', 'DELETE') \
             OR has_any_column_privilege('tracker_administracion', 'vinculos_clerk', 'INSERT,UPDATE') \
             OR has_any_column_privilege('tracker_administracion', 'bitacora_eventos', 'SELECT,UPDATE')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!de_mas);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_llamar_a_una_funcion_sin_ser_admin_o_en_lectura_no_lee_ni_cambia_nada(pool: PgPool) {
    escenario(&pool).await;
    let alta = "SELECT tracker_admin_crear_cliente('Uno', gen_random_uuid())";
    assert_eq!(
        rechazo(&pool, ADMIN, alta).await.unwrap(),
        ("42501".into(), "solo_lectura".into())
    );
    sql(&pool, "SELECT tracker_cambiar_fase(true, 'prueba')").await;
    for usuario in [MONITORISTA, EDITOR_BAJIO, LECTOR_BAJIO] {
        for consulta in [
            alta,
            "SELECT tracker_admin_exigir()",
            "SELECT tracker_admin_editar_cliente(1, '', 'Otro', NULL, gen_random_uuid())",
            "SELECT tracker_admin_crear_usuario('x', 'x@x.mx', 'admin', '{}', gen_random_uuid())",
            "SELECT tracker_admin_editar_usuario(2, '', NULL, 'admin', gen_random_uuid())",
            "SELECT tracker_admin_activar_usuario(2, '', false, gen_random_uuid())",
            "SELECT tracker_admin_asignar_clientes(5, '', '{1}', gen_random_uuid())",
        ] {
            assert_eq!(
                rechazo(&pool, usuario, consulta).await.unwrap(),
                ("42501".into(), "sin_permiso".into()),
                "{consulta}"
            );
        }
        let mut tx = como(&pool, usuario).await;
        let vistas: i64 = sqlx::query_scalar("SELECT count(*) FROM tracker_admin_usuarios()")
            .fetch_one(tx.conexion())
            .await
            .unwrap();
        assert_eq!(vistas, 0);
    }
    // Una transacción de tracker_app sin actor.
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *tx)
        .await
        .unwrap();
    let vistas: i64 = sqlx::query_scalar("SELECT count(*) FROM tracker_admin_usuarios()")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(vistas, 0);
    let error = sqlx::query(alta).execute(&mut *tx).await.unwrap_err();
    assert_eq!(error.as_database_error().unwrap().message(), "sin_acceso");
    drop(tx);
    // El actor inactivo deja de ser admin.
    sql(&pool, "UPDATE usuarios SET activo = false WHERE id = 1").await;
    assert_eq!(
        rechazo(&pool, ADMIN, alta).await.unwrap(),
        ("42501".into(), "sin_acceso".into())
    );
    let clientes: i64 = sqlx::query_scalar("SELECT count(*) FROM clientes")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(clientes, 3);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_solo_una_ficha_nativa_puede_no_tener_hash(pool: PgPool) {
    escenario(&pool).await;
    let origenes: Vec<String> = sqlx::query_scalar("SELECT DISTINCT origen FROM usuarios")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(origenes, ["legacy"], "toda fila importada es legacy");
    let error = sqlx::query("UPDATE usuarios SET password_hash = NULL WHERE id = 2")
        .execute(&pool)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("ck_usuarios_password_hash"));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_el_ultimo_admin_cuenta_rol_estado_vinculo_y_baneo(pool: PgPool) {
    encendida(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    assert!(operador::es_ultimo_admin(&mut conn, ADMIN).await.unwrap());
    assert!(
        !operador::es_ultimo_admin(&mut conn, MONITORISTA)
            .await
            .unwrap()
    );
    sql(
        &pool,
        "UPDATE decisiones_rol SET rol = 'admin' WHERE usuario_id = 2",
    )
    .await;
    assert!(!operador::es_ultimo_admin(&mut conn, ADMIN).await.unwrap());
    for (quita, devuelve) in [
        (
            "UPDATE usuarios SET activo = false WHERE id = 2",
            "UPDATE usuarios SET activo = true WHERE id = 2",
        ),
        (
            "UPDATE vinculos_clerk SET baneado = true WHERE usuario_id = 2",
            "UPDATE vinculos_clerk SET baneado = false WHERE usuario_id = 2",
        ),
        (
            "UPDATE decisiones_rol SET rol_legacy_al_decidir = 'lector' WHERE usuario_id = 2",
            "UPDATE decisiones_rol SET rol_legacy_al_decidir = 'editor' WHERE usuario_id = 2",
        ),
        (
            "DELETE FROM vinculos_clerk WHERE usuario_id = 2",
            "SELECT 1",
        ),
    ] {
        sql(&pool, quita).await;
        assert!(
            operador::es_ultimo_admin(&mut conn, ADMIN).await.unwrap(),
            "{quita}"
        );
        sql(&pool, devuelve).await;
    }
    sql(&pool, "DELETE FROM vinculos_clerk").await;
    assert!(
        !operador::es_ultimo_admin(&mut conn, ADMIN).await.unwrap(),
        "sin ningún admin con acceso no hay último que proteger"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_el_evento_del_operador_lleva_su_identidad_y_no_admite_datos_de_identidad(
    pool: PgPool,
) {
    encendida(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let evento = |accion, despues| EventoDeOperador {
        operacion: UUID,
        operador: "Ana",
        accion,
        usuario_id: 5,
        antes: None,
        despues: Some(despues),
        motivo: None,
    };
    let id = operador::registrar_evento(
        &mut conn,
        &evento("usuario_vinculado", serde_json::json!({"vinculado": true})),
    )
    .await
    .unwrap();
    let (actor, nombre, entidad): (Option<i64>, String, i64) = sqlx::query_as(
        "SELECT actor_id, actor_nombre, entidad_id FROM bitacora_eventos WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&mut *conn)
    .await
    .unwrap();
    assert_eq!(
        (actor, nombre.as_str(), entidad),
        (None, "Operador: Ana", 5)
    );

    for malo in [
        evento("usuario_vinculado", serde_json::json!({"correo": "x@x.mx"})),
        evento(
            "usuario_vinculado",
            serde_json::json!({"password_hash": "x"}),
        ),
        evento("usuario_vinculado", serde_json::json!({"url": "https://x"})),
        evento("usuario_borrado", serde_json::json!({})),
        EventoDeOperador {
            operador: " ",
            ..evento("usuario_vinculado", serde_json::json!({}))
        },
    ] {
        let error = operador::registrar_evento(&mut conn, &malo)
            .await
            .unwrap_err();
        assert_eq!(error.as_database_error().unwrap().code().unwrap(), "23514");
    }
    // Tampoco se cuela en la bitácora de un viaje.
    for (columna, valor) in [
        ("viaje_id", "5"),
        ("folio", "'LB-0202'"),
        ("tramo_numero", "1"),
    ] {
        let error = sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "INSERT INTO bitacora_eventos (operacion_id, actor_nombre, accion, entidad, \
                                           entidad_id, {columna}) \
                  VALUES (gen_random_uuid(), 'Ana', 'usuario_creado', 'usuario', 5, {valor})"
        )))
        .execute(&mut *conn)
        .await
        .unwrap_err();
        let error = error.as_database_error().unwrap();
        assert_eq!(
            error.constraint(),
            Some("ck_bitacora_eventos_administracion"),
            "{columna}"
        );
    }
}

/// La bitácora es la misma para los dos roles de monitoreo (decisión N5 de
/// `specs/pantalla-bitacora`).
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_admin_y_monitorista_leen_los_eventos_administrativos_y_ningun_cliente_los_ve(
    pool: PgPool,
) {
    encendida(&pool).await;
    // El del cliente 2 lleva el cliente de quienes no deben verlo.
    sql(
        &pool,
        "INSERT INTO bitacora_eventos (operacion_id, actor_id, actor_nombre, accion, entidad, \
                                       entidad_id, cliente_id, antes, despues) \
              VALUES (gen_random_uuid(), 1, 'Ana', 'cliente_renombrado', 'cliente', 2, 2, \
                      '{\"nombre\": \"Uno\"}', '{\"nombre\": \"Dos\"}'), \
                     (gen_random_uuid(), 1, 'Ana', 'rol_cambiado', 'usuario', 5, NULL, \
                      '{\"rol\": \"cliente_lector\"}', '{\"rol\": \"cliente_editor\"}')",
    )
    .await;
    const VISTOS: &str = "SELECT coalesce(jsonb_agg(to_jsonb(e) ORDER BY e.id), '[]')::text \
                            FROM bitacora_eventos e";
    let mut vistos = Vec::new();
    for usuario in [
        ADMIN,
        MONITORISTA,
        EDITOR_BAJIO,
        LECTOR_BAJIO,
        LECTOR_DOS_CLIENTES,
    ] {
        let mut tx = como(&pool, usuario).await;
        let filas: String = sqlx::query_scalar(VISTOS)
            .fetch_one(tx.conexion())
            .await
            .unwrap();
        vistos.push(serde_json::from_str::<serde_json::Value>(&filas).unwrap());
    }
    let acciones: Vec<&str> = vistos[0]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["accion"].as_str().unwrap())
        .collect();
    assert_eq!(acciones, ["cliente_renombrado", "rol_cambiado"]);
    assert_eq!(vistos[1], vistos[0], "monitorista ve lo mismo que admin");
    for (n, cliente) in vistos[2..].iter().enumerate() {
        assert_eq!(cliente, &serde_json::json!([]), "rol cliente {n}");
    }
    // Tampoco una sesión sin actor.
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *tx)
        .await
        .unwrap();
    let filas: String = sqlx::query_scalar(VISTOS)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(filas, "[]");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_importar_completo_e_incremental_siguen_y_sus_filas_son_legacy(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    // Lo que hace el PHP durante la convivencia: un alta y un cambio de clave.
    base.ejecutar(
        "INSERT INTO usuarios (email, password_hash, nombre, role) \
              VALUES ('nuevo@bitacora.local', 'hash-nuevo', 'Nuevo', 'lector'); \
         UPDATE usuarios SET password_hash = 'hash-cambiado', updated_at = NOW() + INTERVAL 1 MINUTE \
          WHERE id = 1;",
    )
    .await;
    correr_bien(Modo::Incremental, &pool, &base).await;
    let (filas, legacy, sin_hash, cambiado): (i64, i64, i64, String) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE origen = 'legacy'), \
                count(*) FILTER (WHERE password_hash IS NULL), \
                max(password_hash) FILTER (WHERE id = 1) FROM usuarios",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((legacy, sin_hash), (filas, 0));
    assert!(filas > 1);
    assert_eq!(cambiado, "hash-cambiado");
    correr_bien(Modo::Completo, &pool, &base).await;
}

/// Los comandos heredados (`clerk importar` y `sincronizar`) no tratan a una
/// ficha nativa como un usuario que el PHP borró.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_la_sincronizacion_heredada_no_ve_las_fichas_nativas(pool: PgPool) {
    escenario(&pool).await;
    sql(
        &pool,
        "INSERT INTO usuarios (id, email, nombre, role, origen) \
              VALUES (50, 'nativa@bitacora.local', 'Nativa', 'editor', 'nativo'); \
         INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) VALUES (50, 'user_nativa'), \
                (60, 'user_borrado');",
    )
    .await;
    let mut conn = pool.acquire().await.unwrap();
    let ids: Vec<i64> = vinculos::para_sincronizar(&mut conn)
        .await
        .unwrap()
        .iter()
        .map(|u| u.usuario_id)
        .collect();
    assert_eq!(ids, [1, 2, 3, 4, 5, 6, 8, 60]);
    assert!(vinculos::uno(&mut conn, 50).await.unwrap().is_none());
    assert!(vinculos::uno(&mut conn, 60).await.unwrap().is_some());
}
