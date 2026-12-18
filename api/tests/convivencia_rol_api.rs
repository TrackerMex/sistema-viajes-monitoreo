//! migracion-convivencia-lectura, R25. Solo PostgreSQL efímero de sqlx::test.
//! Los roles son globales: nunca se cambia la cuenta de otra base. El ensayo
//! de R26 prueba además la migración como tracker_owner en un clúster nuevo.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::lectura::{ADMIN, Api, EDITOR_BAJIO};
use sqlx::postgres::PgPoolOptions;
use sqlx::{Acquire, AssertSqlSafe, Executor, PgPool};

const ARRANQUE: &str = include_str!("../../db/produccion/arranque.sql");
const ROL_API: &str = include_str!("../../db/produccion/rol-api.sql");
const PRIVADAS: [&str; 5] = [
    "vinculos_clerk",
    "decisiones_rol",
    "corte_ventanas",
    "corte_cambios",
    "corte_recibos_reversa",
];

async fn probar_arranque(pool: &PgPool) {
    // El cambio de dueño solo dura en esta transacción de la base de prueba.
    let mut tx = pool.begin().await.unwrap();
    let nombre: String =
        sqlx::query_scalar("SELECT 'tracker_owner_' || replace(gen_random_uuid()::text, '-', '')")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    let script = ARRANQUE.replace("tracker_owner", &nombre);
    for _ in 0..2 {
        sqlx::raw_sql(AssertSqlSafe(script.as_str()))
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    let correcto: bool = sqlx::query_scalar(
        "SELECT rolname = $1 AND rolcanlogin AND rolcreaterole
            AND NOT (rolsuper OR rolcreatedb OR rolreplication OR rolbypassrls)
            AND EXISTS (SELECT 1 FROM pg_extension WHERE extname = 'postgis')
         FROM pg_database JOIN pg_roles ON pg_roles.oid = datdba
         WHERE datname = current_database()",
    )
    .bind(nombre)
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    tx.rollback().await.unwrap();
    assert!(correcto);
}

#[sqlx::test(migrations = false)]
async fn r25_reaplicar_rechaza_roles_con_permisos_ajenos_sin_corregirlos(pool: PgPool) {
    // Todos los roles son exclusivos de esta transacción, incluso los de las
    // migraciones. Solo se interpolan identificadores generados y SQL fijo.
    let mut tx = pool.begin().await.unwrap();
    let prefijo: String =
        sqlx::query_scalar("SELECT 'r25_' || replace(gen_random_uuid()::text, '-', '') || '_'")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    let propio = |sql: &str| {
        [
            "owner",
            "api",
            "app",
            "importador",
            "servicio",
            "ajeno",
            "solicitudes",
            "administracion",
            "programacion",
            "importacion",
        ]
        .into_iter()
        .fold(sql.to_owned(), |texto, rol| {
            texto.replace(&format!("tracker_{rol}"), &format!("{prefijo}{rol}"))
        })
    };
    let arranque = propio(ARRANQUE);
    let api = propio(ROL_API);
    sqlx::raw_sql(AssertSqlSafe(arranque.as_str()))
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.execute(AssertSqlSafe(propio("CREATE ROLE tracker_ajeno NOLOGIN")))
        .await
        .unwrap();
    tx.execute(AssertSqlSafe(propio("SET LOCAL ROLE tracker_owner")))
        .await
        .unwrap();
    for migracion in tracker_api::db::MIGRATOR.iter() {
        let sql = propio(migracion.sql.as_str());
        sqlx::raw_sql(AssertSqlSafe(sql.as_str()))
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    for _ in 0..2 {
        sqlx::raw_sql(AssertSqlSafe(api.as_str()))
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx.execute("RESET ROLE").await.unwrap();
    // El dueño ya tiene las membresías que le dejó la instalación.
    sqlx::raw_sql(AssertSqlSafe(arranque.as_str()))
        .execute(&mut *tx)
        .await
        .unwrap();

    // R25–R28, y las funciones del portal del cliente (0015), de la
    // administración (0012) y de importar e informes (0017). La cesión de funciones no debe dejar SET,
    // herencia ni capacidad de crear objetos al dueño de las operaciones.
    for (rol, funciones) in [
        ("tracker_solicitudes", 3),
        ("tracker_programacion", 9),
        ("tracker_administracion", 8),
        ("tracker_importacion", 11),
    ] {
        let permisos = propio(&format!(
            "SELECT pg_has_role('tracker_owner','{rol}','SET')
            OR pg_has_role('tracker_owner','{rol}','USAGE')
            OR has_schema_privilege('{rol}','public','CREATE')
            OR (SELECT count(*) FROM pg_proc WHERE proowner='{rol}'::regrole AND prosecdef)<>{funciones}"
        ));
        assert!(
            !sqlx::query_scalar::<_, bool>(AssertSqlSafe(permisos.as_str()))
                .fetch_one(&mut *tx)
                .await
                .unwrap(),
            "{rol}"
        );
    }
    // El dueño importa con tablas temporales (importador/destino.rs), también
    // sin ser superusuario. Nadie más las crea (0015, R48 del portal).
    let temporales: Vec<String> = sqlx::query_scalar(AssertSqlSafe(propio(
        "SELECT rolname::text FROM pg_roles
          WHERE rolname IN ('tracker_owner', 'tracker_api', 'tracker_servicio', 'tracker_app',
                'tracker_importador', 'tracker_solicitudes', 'tracker_administracion',
                'tracker_programacion', 'tracker_ajeno')
            AND has_database_privilege(oid, current_database(), 'TEMPORARY')",
    )))
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    assert_eq!(temporales, [propio("tracker_owner")]);
    // Con un dueño que no es superusuario, sus permisos bastan y no sobran.
    let mut ensayo = tx.begin().await.unwrap();
    sqlx::raw_sql(AssertSqlSafe(propio(
        "INSERT INTO usuarios (id, email, password_hash, nombre, role)
              VALUES (1, 'admin@example.com', 'x', 'Admin', 'admin');
         INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por)
              VALUES (1, 'admin', 'admin', 'prueba');
         UPDATE capacidad_escritura SET encendida = true, cambiada_at = now(), cambiada_por = 'prueba';
         SELECT setval(pg_get_serial_sequence('usuarios', 'id'), 10);
         SET LOCAL ROLE tracker_app;
         SET LOCAL tracker.usuario_id = '1';
         SELECT tracker_admin_crear_usuario('Nueva', 'nueva@example.com', 'cliente_lector',
                    ARRAY[tracker_admin_crear_cliente('Uno', gen_random_uuid())], gen_random_uuid());
         SELECT tracker_admin_editar_usuario(id, version, 'Otra', 'cliente_editor', gen_random_uuid()),
                tracker_admin_editar_cliente((clientes->0->>'id')::bigint,
                    (SELECT tracker_version_cliente(c) FROM clientes c), 'Dos', NULL, gen_random_uuid())
           FROM tracker_admin_usuarios() WHERE correo = 'nueva@example.com';
         SELECT tracker_admin_activar_usuario(id, version, false, gen_random_uuid())
           FROM tracker_admin_usuarios() WHERE correo = 'nueva@example.com';
         SELECT tracker_admin_asignar_clientes(id, version, '{}', gen_random_uuid())
           FROM tracker_admin_usuarios() WHERE correo = 'nueva@example.com';",
    )))
    .execute(&mut *ensayo)
    .await
    .unwrap();
    let acciones: Vec<String> =
        sqlx::query_scalar("SELECT accion FROM bitacora_eventos ORDER BY id")
            .fetch_all(&mut *ensayo)
            .await
            .unwrap();
    assert_eq!(
        acciones,
        [
            "cliente_creado",
            "usuario_creado",
            "rol_cambiado",
            "usuario_renombrado",
            "cliente_renombrado",
            "usuario_desactivado",
            "clientes_asignados",
        ]
    );
    ensayo.rollback().await.unwrap();

    // El enlace público (0016): su función lee como el dueño de las tablas,
    // que tampoco es superusuario, y la llama el login de la API.
    let mut ensayo = tx.begin().await.unwrap();
    sqlx::raw_sql(AssertSqlSafe(propio(
        "INSERT INTO usuarios (id, email, password_hash, nombre, role)
              VALUES (1, 'editor@example.com', 'x', 'Editor', 'editor');
         INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por)
              VALUES (1, 'cliente_editor', 'editor', 'prueba');
         INSERT INTO clientes (id, nombre, slug) VALUES (1, 'Uno', 'uno');
         INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (1, 1);
         INSERT INTO unidades (id, cliente_id, economico) VALUES (1, 1, 'U-1');
         INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio)
              VALUES (1, 1, 1, 'F-1', '2026-12-16');
         INSERT INTO viaje_tramos (viaje_id, tramo_numero, ruta) VALUES (1, 1, 'A-B');
         UPDATE capacidad_escritura SET encendida = true, cambiada_at = now(), cambiada_por = 'prueba';
         SET LOCAL ROLE tracker_app;
         SET LOCAL tracker.usuario_id = '1';
         INSERT INTO enlaces (viaje_id, token_hash, token, mostrar_mapa, mostrar_horarios,
                              mostrar_operador, vence_el, creado_por)
              VALUES (1, encode(sha256(convert_to(repeat('A', 43), 'UTF8')), 'hex'), repeat('A', 43),
                      true, true, false, now() + interval '1 hour', 1);
         SET LOCAL ROLE tracker_api;
         SET LOCAL ROLE tracker_servicio;",
    )))
    .execute(&mut *ensayo)
    .await
    .unwrap();
    let vista: (String, i64) = sqlx::query_as(
        "SELECT folio, jsonb_array_length(tramos)::bigint FROM tracker_enlace_publico(
            encode(sha256(convert_to(repeat('A', 43), 'UTF8')), 'hex'))",
    )
    .fetch_one(&mut *ensayo)
    .await
    .unwrap();
    assert_eq!(vista, ("F-1".to_owned(), 1));
    ensayo.rollback().await.unwrap();
    for (cambio, script) in [
        (
            "GRANT tracker_administracion TO tracker_owner WITH SET TRUE, INHERIT FALSE",
            &arranque,
        ),
        (
            "GRANT tracker_solicitudes TO tracker_owner WITH SET TRUE, INHERIT FALSE",
            &arranque,
        ),
        (
            "GRANT tracker_solicitudes TO tracker_owner WITH SET FALSE, INHERIT TRUE",
            &arranque,
        ),
        (
            "GRANT tracker_programacion TO tracker_owner WITH SET TRUE, INHERIT FALSE",
            &arranque,
        ),
        ("ALTER ROLE tracker_owner CREATEDB", &arranque),
        ("GRANT tracker_ajeno TO tracker_owner", &arranque),
        ("ALTER ROLE tracker_api CREATEDB", &api),
        ("ALTER ROLE tracker_servicio LOGIN", &api),
        ("ALTER ROLE tracker_app BYPASSRLS", &api),
        ("GRANT tracker_importador TO tracker_api", &api),
        ("GRANT tracker_importador TO tracker_servicio", &api),
        ("GRANT SELECT ON clientes TO tracker_api", &api),
        (
            "GRANT UPDATE (nombre) ON clientes TO tracker_servicio",
            &api,
        ),
    ] {
        let mut intento = tx.begin().await.unwrap();
        intento
            .execute(AssertSqlSafe(propio(cambio)))
            .await
            .unwrap();
        if script == &api {
            intento
                .execute(AssertSqlSafe(propio("SET LOCAL ROLE tracker_owner")))
                .await
                .unwrap();
        }
        let error = sqlx::raw_sql(AssertSqlSafe(script.as_str()))
            .execute(&mut *intento)
            .await
            .expect_err(cambio);
        intento.rollback().await.unwrap();
        assert_eq!(
            error.as_database_error().unwrap().code().as_deref(),
            Some("P0001"),
            "{cambio}: {error}"
        );
    }
    tx.rollback().await.unwrap();
}

async fn conectar_como_api(pool: &PgPool) -> (PgPool, String) {
    // Solo se sustituye el identificador del login por uno exclusivo de esta
    // prueba. Los dos UUID se generan en esta base y no se imprimen.
    let (nombre, temporal): (String, String) = sqlx::query_as(
        "SELECT 'tracker_api_' || replace(gen_random_uuid()::text, '-', ''), gen_random_uuid()::text",
    ).fetch_one(pool).await.unwrap();
    let script = ROL_API.replace("tracker_api", &nombre);
    let mut tx = pool.begin().await.unwrap();
    for _ in 0..2 {
        sqlx::raw_sql(AssertSqlSafe(script.as_str()))
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    // ALTER ROLE no admite parámetros. Solo entran el identificador y el UUID generados arriba.
    sqlx::query(AssertSqlSafe(format!(
        "ALTER ROLE {nombre} PASSWORD '{temporal}'"
    )))
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
    let opciones = pool
        .connect_options()
        .as_ref()
        .clone()
        .username(&nombre)
        .password(&temporal);
    let api = PgPoolOptions::new()
        .max_connections(2)
        .connect_with(opciones)
        .await
        .unwrap();
    (api, nombre)
}

async fn sin_permiso(api: &PgPool, en_sesion: bool, sql: String) {
    let mut tx = api.begin().await.unwrap();
    if en_sesion {
        tx.execute("SET LOCAL ROLE tracker_app").await.unwrap();
    }
    // Solo sentencias fijas o nombres de TABLAS y PRIVADAS.
    let error = tx
        .execute(AssertSqlSafe(sql.as_str()))
        .await
        .expect_err("se concedió acceso");
    tx.rollback().await.unwrap();
    assert_eq!(
        error.as_database_error().unwrap().code().as_deref(),
        Some("42501"),
        "{sql}, en sesión = {en_sesion}: {error}"
    );
}

async fn comprobar_permisos(api: &PgPool, nombre: &str) {
    let correcto: bool = sqlx::query_scalar(
        "SELECT current_user = $1 AND rolcanlogin AND rolinherit
           AND NOT (rolsuper OR rolcreatedb OR rolcreaterole OR rolreplication OR rolbypassrls)
           AND pg_has_role(current_user, 'tracker_servicio', 'USAGE')
           AND NOT pg_has_role(current_user, 'tracker_app', 'USAGE')
           AND pg_has_role(current_user, 'tracker_app', 'SET')
           AND NOT pg_has_role(current_user, 'tracker_importador', 'MEMBER')
           AND current_setting('statement_timeout') = '15s'
           AND current_setting('idle_in_transaction_session_timeout') = '30s'
         FROM pg_roles WHERE rolname = current_user",
    )
    .bind(nombre)
    .fetch_one(api)
    .await
    .unwrap();
    assert!(correcto);
    for en_sesion in [false, true] {
        let mut tx = api.begin().await.unwrap();
        if en_sesion {
            tx.execute("SET LOCAL ROLE tracker_app").await.unwrap();
            tx.execute("SET LOCAL tracker.usuario_id = '5'")
                .await
                .unwrap();
            // Sin filtro explícito: la segunda barrera es RLS.
            let ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM clientes ORDER BY id")
                .fetch_all(&mut *tx)
                .await
                .unwrap();
            assert_eq!(ids, [2]);
        }
        let estado: (bool, bool, i64) = sqlx::query_as(
            "SELECT encendida, tracker_ultimo_refresco() IS NULL,
                    (SELECT usuario_id FROM tracker_acceso_por_clerk('user_escenario1'))
               FROM capacidad_escritura",
        )
        .fetch_one(&mut *tx)
        .await
        .unwrap();
        assert_eq!(estado, (false, true, ADMIN));
        tx.commit().await.unwrap();
        for sql in [
            "UPDATE capacidad_escritura SET encendida = true",
            "SELECT tracker_cambiar_fase(true, 'sin permiso')",
        ] {
            sin_permiso(api, en_sesion, sql.into()).await;
        }
        let tablas: Vec<String> = sqlx::query_scalar(
            "SELECT tablename FROM pg_tables WHERE schemaname = 'public' \
             AND tablename NOT IN ('_sqlx_migrations', 'spatial_ref_sys', 'capacidad_escritura', 'notificaciones', 'reglas', 'alertas', 'viajes', 'viaje_tramos') ORDER BY tablename",
        )
        .fetch_all(api)
        .await
        .unwrap();
        for tabla in PRIVADAS.iter().map(|s| s.to_string()).chain(tablas) {
            let tabla = tabla.as_str();
            if !en_sesion || PRIVADAS.contains(&tabla) {
                sin_permiso(api, en_sesion, format!("SELECT * FROM {tabla} LIMIT 0")).await;
                sin_permiso(
                    api,
                    en_sesion,
                    format!("INSERT INTO {tabla} DEFAULT VALUES"),
                )
                .await;
                sin_permiso(api, en_sesion, format!("DELETE FROM {tabla} WHERE false")).await;
                let escritura: bool = sqlx::query_scalar(
                    "SELECT has_any_column_privilege(current_user, $1, 'UPDATE, INSERT, SELECT')
                         OR has_table_privilege(current_user, $1, 'TRUNCATE, DELETE')",
                )
                .bind(tabla)
                .fetch_one(api)
                .await
                .unwrap();
                assert!(!escritura, "{tabla}, en sesión = {en_sesion}");
            }
        }
    }
}

async fn comprobar_rutas(pool: PgPool, limitada: PgPool) {
    let referencia = Api::nueva(pool).await;
    let api = Api::nueva(limitada).await;
    for recurso in [
        "salud",
        "auth/yo",
        "viajes",
        "viajes/1",
        "unidades?cliente=2",
        "kpis/hoy",
        "despachos",
        "seguimiento",
        "origen-destino",
        "openapi.json",
        "fase",
        "admin/resumen",
        "admin/clientes",
        "admin/usuarios",
    ] {
        let ruta = format!("/api/v2/{recurso}");
        assert_eq!(
            api.ok(&ruta, ADMIN).await,
            referencia.ok(&ruta, ADMIN).await,
            "{ruta}"
        );
    }
    for recurso in ["auth/yo", "viajes", "fase"] {
        let ruta = format!("/api/v2/{recurso}");
        assert_eq!(
            api.ok(&ruta, EDITOR_BAJIO).await,
            referencia.ok(&ruta, EDITOR_BAJIO).await,
            "{ruta}"
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r25_r11_dos_aplicaciones_router_real_y_permisos_con_y_sin_sesion(pool: PgPool) {
    let mut guarda = pool.acquire().await.unwrap();
    guarda
        .execute("SELECT pg_advisory_lock(0x7472_6163_6b72_6f6c)")
        .await
        .unwrap();
    probar_arranque(&pool).await;
    pool.execute(
        "INSERT INTO clientes(id, nombre, slug) VALUES (1,'Norte','norte'), (2,'Bajío','bajio');
         INSERT INTO usuarios(id, email, password_hash, nombre, role) VALUES
            (1,'admin@example.com','x','Admin','admin'), (5,'editor@example.com','x','Editor','editor');
         INSERT INTO decisiones_rol(usuario_id, rol, rol_legacy_al_decidir, decidido_por) VALUES
            (1,'admin','admin','Prueba'), (5,'cliente_editor','editor','Prueba');
         INSERT INTO usuario_clientes(usuario_id, cliente_id) VALUES (5,2);
         INSERT INTO vinculos_clerk(usuario_id, clerk_user_id) VALUES
            (1,'user_escenario1'), (5,'user_escenario5');
         INSERT INTO unidades(id, cliente_id, economico) VALUES (1,1,'N1'), (2,2,'B2');
         INSERT INTO viajes(id, cliente_id, unidad_id, folio, fecha_inicio) VALUES
            (1,1,1,'N-1','2026-12-10'), (2,2,2,'B-2','2026-12-10');
         INSERT INTO viaje_tramos(viaje_id, tramo_numero) VALUES (1,1), (2,1);",
    ).await.unwrap();

    let (api, nombre) = conectar_como_api(&pool).await;
    // Se recoge el resultado después de cerrar el login efímero, incluso si falla un assert.
    let limitada = api.clone();
    let referencia = pool.clone();
    let login = nombre.clone();
    let resultado = tokio::spawn(async move {
        comprobar_permisos(&limitada, &login).await;
        comprobar_rutas(referencia, limitada).await;
    })
    .await;
    api.close().await;
    guarda
        .execute(AssertSqlSafe(format!("DROP ROLE {nombre}")))
        .await
        .unwrap();
    guarda
        .execute("SELECT pg_advisory_unlock(0x7472_6163_6b72_6f6c)")
        .await
        .unwrap();
    resultado.unwrap();
}
