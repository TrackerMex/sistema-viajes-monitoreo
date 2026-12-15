//! Roles de PostgreSQL, transacción de usuario y RLS
//! (specs/migracion-auth-roles, R14–R18).
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeSet;

use sqlx::postgres::PgPoolOptions;
use sqlx::{AssertSqlSafe, Connection, Executor, PgConnection, PgPool};
use tracker_api::db::sesion::transaccion_de_usuario;
use tracker_api::domain::roles::{Rol, Usuario};

/// Las 15 tablas con cliente (R16), con la columna que lo nombra.
const TABLAS_CON_CLIENTE: &[(&str, &str)] = &[
    ("clientes", "id"),
    ("unidades", "cliente_id"),
    ("viajes", "cliente_id"),
    ("despachos", "cliente_id"),
    ("seguimiento_despacho", "cliente_id"),
    ("despacho_origen_destino", "cliente_id"),
    ("solicitudes_edicion_tramo", "cliente_id"),
    ("tramos_catalogo", "cliente_id"),
    ("import_plantillas_excel", "cliente_id"),
    ("import_lotes", "cliente_id"),
    ("informes_guardados", "cliente_id"),
    ("directorio_monitoreo", "cliente_id"),
    ("contactos", "cliente_id"),
    ("notificaciones", "cliente_id"),
    ("operadores", "cliente_id"),
];

/// Las 8 tablas hijas (R16): (tabla, columna, padre).
const TABLAS_HIJAS: &[(&str, &str, &str)] = &[
    ("viaje_tramos", "viaje_id", "viajes"),
    ("viaje_incidencias", "viaje_id", "viajes"),
    ("viaje_reaperturas", "viaje_id", "viajes"),
    ("notificacion_viajes", "viaje_id", "viajes"),
    ("despacho_lectores", "despacho_id", "despachos"),
    (
        "seguimiento_incidencias",
        "seguimiento_id",
        "seguimiento_despacho",
    ),
    ("import_lote_errores", "lote_id", "import_lotes"),
    ("notificacion_lecturas", "notificacion_id", "notificaciones"),
];

/// Las 3 tablas de usuarios (R16): un rol cliente solo ve las filas propias.
const TABLAS_DE_USUARIO: &[(&str, &str)] = &[
    ("usuarios", "id"),
    ("usuario_clientes", "usuario_id"),
    ("usuario_tabs", "usuario_id"),
];

/// Tablas que `tracker_app` puede leer sin RLS, con su motivo (R16).
const EXCEPCIONES: &[(&str, &str)] = &[(
    "numeros_emergencia_estado",
    "catálogo de números de emergencia por estado, sin cliente",
)];

/// Las 26 tablas de R16.
fn tablas_con_rls() -> BTreeSet<&'static str> {
    TABLAS_CON_CLIENTE
        .iter()
        .map(|(tabla, _)| *tabla)
        .chain(TABLAS_HIJAS.iter().map(|(tabla, _, _)| *tabla))
        .chain(TABLAS_DE_USUARIO.iter().map(|(tabla, _)| *tabla))
        .collect()
}

/// Tablas de `public` que no son de una extensión (PostGIS trae
/// `spatial_ref_sys`, con `SELECT` para `PUBLIC`: la usa `ST_Transform`).
async fn tablas_propias(pool: &PgPool) -> BTreeSet<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT c.relname::text FROM pg_class c \
           JOIN pg_namespace n ON n.oid = c.relnamespace \
          WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p') \
            AND NOT EXISTS (SELECT 1 FROM pg_depend d \
                             WHERE d.classid = 'pg_class'::regclass \
                               AND d.objid = c.oid AND d.deptype = 'e')",
    )
    .fetch_all(pool)
    .await
    .unwrap()
    .into_iter()
    .collect()
}

const PRIVILEGIOS: &[&str] = &[
    "SELECT",
    "INSERT",
    "UPDATE",
    "DELETE",
    "TRUNCATE",
    "REFERENCES",
    "TRIGGER",
];

/// Privilegios de tabla de `tracker_app` en `tabla`.
async fn privilegios_de_tabla(pool: &PgPool, tabla: &str) -> BTreeSet<String> {
    let mut tiene = BTreeSet::new();
    for privilegio in PRIVILEGIOS {
        let si: bool = sqlx::query_scalar(
            "SELECT has_table_privilege('tracker_app', format('public.%I', $1::text), $2)",
        )
        .bind(tabla)
        .bind(privilegio)
        .fetch_one(pool)
        .await
        .unwrap();
        if si {
            tiene.insert((*privilegio).to_owned());
        }
    }
    tiene
}

/// Columnas de `tabla` en las que `tracker_app` tiene `privilegio`.
async fn columnas_con(pool: &PgPool, tabla: &str, privilegio: &str) -> BTreeSet<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT a.attname::text FROM pg_attribute a \
          WHERE a.attrelid = format('public.%I', $1::text)::regclass \
            AND a.attnum > 0 AND NOT a.attisdropped \
            AND has_column_privilege('tracker_app', a.attrelid, a.attnum, $2)",
    )
    .bind(tabla)
    .bind(privilegio)
    .fetch_all(pool)
    .await
    .unwrap()
    .into_iter()
    .collect()
}

// ── R14 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_los_roles_existen_sin_login_y_tracker_app_sin_privilegios_especiales(pool: PgPool) {
    let roles: Vec<(String, bool, bool, bool)> = sqlx::query_as(
        "SELECT rolname::text, rolsuper, rolbypassrls, rolcanlogin FROM pg_roles \
          WHERE rolname IN ('tracker_app', 'tracker_importador') ORDER BY rolname",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let nombres: Vec<&str> = roles.iter().map(|r| r.0.as_str()).collect();
    assert_eq!(nombres, ["tracker_app", "tracker_importador"]);
    for (rol, superusuario, bypassrls, login) in &roles {
        assert!(!login, "{rol} no debe tener LOGIN");
        if rol == "tracker_app" {
            assert!(!superusuario, "tracker_app no debe ser superusuario");
            assert!(!bypassrls, "tracker_app no debe tener BYPASSRLS");
        }
    }

    let duenas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pg_class c JOIN pg_roles r ON r.oid = c.relowner \
          WHERE r.rolname = 'tracker_app'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(duenas, 0, "tracker_app no debe ser dueño de ninguna tabla");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_tracker_app_solo_lee_las_26_tablas_y_el_catalogo_de_emergencias(pool: PgPool) {
    let mut legibles = tablas_con_rls();
    legibles.extend(EXCEPCIONES.iter().map(|(tabla, _)| *tabla));
    for tabla in tablas_propias(&pool).await {
        let tiene = privilegios_de_tabla(&pool, &tabla).await;
        if tabla == "usuarios" {
            // Por columnas: todas menos password_hash, y solo SELECT.
            assert!(tiene.is_empty(), "usuarios: privilegios de tabla {tiene:?}");
            let todas = columnas_con(&pool, "usuarios", "SELECT").await;
            assert!(
                !todas.contains("password_hash"),
                "usuarios.password_hash legible"
            );
            for columna in [
                "id",
                "email",
                "nombre",
                "role",
                "activo",
                "created_at",
                "updated_at",
            ] {
                assert!(todas.contains(columna), "usuarios.{columna} no legible");
            }
            for privilegio in ["INSERT", "UPDATE", "REFERENCES"] {
                let con = columnas_con(&pool, "usuarios", privilegio).await;
                assert!(con.is_empty(), "usuarios: {privilegio} en {con:?}");
            }
            continue;
        }
        let esperado: BTreeSet<String> = if legibles.contains(tabla.as_str()) {
            BTreeSet::from(["SELECT".to_owned()])
        } else {
            BTreeSet::new()
        };
        assert_eq!(tiene, esperado, "privilegios de tracker_app en {tabla}");
        for privilegio in ["INSERT", "UPDATE", "REFERENCES"] {
            let con = columnas_con(&pool, &tabla, privilegio).await;
            assert!(
                con.is_empty(),
                "{tabla}: {privilegio} por columnas en {con:?}"
            );
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_el_rol_que_migra_es_miembro_de_los_dos(pool: PgPool) {
    for rol in ["tracker_app", "tracker_importador"] {
        let miembro: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pg_auth_members m \
                              JOIN pg_roles r ON r.oid = m.roleid \
                              JOIN pg_roles u ON u.oid = m.member \
                             WHERE r.rolname = $1 AND u.rolname = current_user)",
        )
        .bind(rol)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(miembro, "el rol que migra no es miembro de {rol}");
    }
}

#[tokio::test]
async fn r14_migrar_varias_bases_en_paralelo_no_falla_por_los_roles() {
    let servidor = comun::variable("DATABASE_URL");
    let mut admin = PgConnection::connect(&servidor).await.unwrap();
    let prefijo = format!("auth_r14_{}", std::process::id());
    let nombres: Vec<String> = (0..4).map(|n| format!("{prefijo}_{n}")).collect();
    for nombre in &nombres {
        admin
            .execute(AssertSqlSafe(format!("CREATE DATABASE \"{nombre}\"")))
            .await
            .unwrap();
    }
    let (sin_base, _) = servidor.rsplit_once('/').unwrap();
    let urls: Vec<String> = nombres.iter().map(|n| format!("{sin_base}/{n}")).collect();
    // Las cuatro a la vez, en el mismo servidor.
    let (a, b, c, d) = tokio::join!(
        migrar(&urls[0]),
        migrar(&urls[1]),
        migrar(&urls[2]),
        migrar(&urls[3])
    );
    let resultados = [a, b, c, d];
    for nombre in &nombres {
        admin
            .execute(AssertSqlSafe(format!(
                "DROP DATABASE \"{nombre}\" WITH (FORCE)"
            )))
            .await
            .unwrap();
    }
    for (nombre, resultado) in nombres.iter().zip(resultados) {
        assert!(resultado.is_ok(), "{nombre}: {resultado:?}");
    }
}

/// Aplica las migraciones en la base de `url`.
async fn migrar(url: &str) -> Result<(), String> {
    let mut conn = PgConnection::connect(url)
        .await
        .map_err(|e| e.to_string())?;
    let resultado = tracker_api::db::MIGRATOR
        .run(&mut conn)
        .await
        .map_err(|e| e.to_string());
    let _ = conn.close().await;
    resultado
}

// ── R15 ─────────────────────────────────────────────────────────────────

/// Pool de una sola conexión hacia la base de `pool`: así la conexión que
/// usa la transacción de usuario es la misma que se revisa después.
async fn pool_de_una_conexion(pool: &PgPool) -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .connect_with((*pool.connect_options()).clone())
        .await
        .unwrap()
}

/// `current_user` y `tracker.usuario_id` (NULL si nunca se fijó).
async fn rol_y_usuario(conn: &mut PgConnection) -> (String, Option<String>) {
    sqlx::query_as("SELECT current_user::text, current_setting('tracker.usuario_id', true)")
        .fetch_one(conn)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r15_la_transaccion_de_usuario_usa_tracker_app_y_fija_el_usuario(pool: PgPool) {
    let unico = pool_de_una_conexion(&pool).await;
    let (rol_de_conexion, _) = rol_y_usuario(&mut *unico.acquire().await.unwrap()).await;
    assert_ne!(rol_de_conexion, "tracker_app");
    let usuario = Usuario {
        id: 42,
        rol: Rol::ClienteLector,
        clientes: vec![1],
    };

    let mut tx = transaccion_de_usuario(&unico, &usuario).await.unwrap();
    let (rol, id) = rol_y_usuario(tx.conexion()).await;
    assert_eq!(rol, "tracker_app");
    assert_eq!(id.as_deref(), Some("42"));
    tx.commit().await.unwrap();

    let (rol, id) = rol_y_usuario(&mut *unico.acquire().await.unwrap()).await;
    assert_eq!(rol, rol_de_conexion, "el rol no volvió al de la conexión");
    assert!(
        id.unwrap_or_default().is_empty(),
        "tracker.usuario_id sobrevivió"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r15_al_revertir_o_soltar_la_transaccion_tampoco_sobreviven(pool: PgPool) {
    let unico = pool_de_una_conexion(&pool).await;
    let (rol_de_conexion, _) = rol_y_usuario(&mut *unico.acquire().await.unwrap()).await;
    let usuario = Usuario {
        id: 7,
        rol: Rol::Monitorista,
        clientes: vec![],
    };

    let tx = transaccion_de_usuario(&unico, &usuario).await.unwrap();
    tx.rollback().await.unwrap();
    let (rol, id) = rol_y_usuario(&mut *unico.acquire().await.unwrap()).await;
    assert_eq!(rol, rol_de_conexion);
    assert!(id.unwrap_or_default().is_empty());

    // Soltada sin commit ni rollback, como cuando una ruta devuelve un error.
    {
        let mut tx = transaccion_de_usuario(&unico, &usuario).await.unwrap();
        let (rol, _) = rol_y_usuario(tx.conexion()).await;
        assert_eq!(rol, "tracker_app");
    }
    let (rol, id) = rol_y_usuario(&mut *unico.acquire().await.unwrap()).await;
    assert_eq!(rol, rol_de_conexion);
    assert!(id.unwrap_or_default().is_empty());
}
