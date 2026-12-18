//! Roles de PostgreSQL, transacción de usuario y RLS
//! (specs/migracion-auth-roles, R14–R18).
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeSet;

use comun::importador::correr_bien;
use comun::maria::{self, BaseMaria};
use sqlx::postgres::PgPoolOptions;
use sqlx::{AssertSqlSafe, Connection, Executor, PgConnection, PgPool};
use tracker_api::db::sesion::transaccion_de_usuario;
use tracker_api::domain::roles::{Rol, Usuario};
use tracker_api::importador::Modo;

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
const EXCEPCIONES: &[(&str, &str)] = &[
    (
        "capacidad_escritura",
        "estado global del corte, legible por todos los roles, sin datos de clientes",
    ),
    (
        "numeros_emergencia_estado",
        "catálogo de números de emergencia por estado, sin cliente",
    ),
];

/// Tablas nativas con RLS de las escrituras de monitoreo.
const TABLAS_NATIVAS_CON_RLS: &[&str] = &[
    "bitacora_eventos",
    "recibos_escritura",
    "cierres_de_tramo",
    "estados_incidencia",
    "papelera_operaciones",
    "enlaces",
    "importacion_lotes",
    "importacion_diagnosticos",
    "informes_control",
    "informes_proyeccion",
    "viaje_mensajes",
    "viaje_mensaje_lecturas",
    "viaje_avisos_operador",
    "ubicaciones",
    "posiciones_gps",
    // motor-reglas (0019): solo monitoreo; las reglas, solo admin las escribe.
    "reglas",
    "alertas",
    "acciones_propuestas",
    "motor_supresiones",
];

/// Las tablas importadas que desde la 0017 solo lee `admin`, y las copias
/// nativas de informes su autor (specs/migracion-importar-informes, R2 y R21).
/// El escenario no tiene copias nativas: ni un monitorista ni un cliente ve una
/// fila. Lo que ve `admin` está en `importaciones_plantillas.rs`.
const TABLAS_DE_ADMIN: &[&str] = &[
    "import_plantillas_excel",
    "import_lotes",
    "import_lote_errores",
    "informes_guardados",
];

/// Tablas con `INSERT` a nivel de tabla para `tracker_app` (sin restricciones por columna).
const TABLAS_CON_INSERT_COMPLETO: &[&str] = &["recibos_escritura", "cierres_de_tramo"];

/// Tablas con `INSERT` acotado por columnas para `tracker_app`.
const COLUMNAS_INSERT_PERMITIDAS: &[(&str, &[&str])] = &[
    (
        "bitacora_eventos",
        &[
            "operacion_id",
            "actor_id",
            "actor_nombre",
            "accion",
            "entidad",
            "entidad_id",
            "cliente_id",
            "viaje_id",
            "folio",
            "tramo_numero",
            "antes",
            "despues",
            "motivo",
            "regla_proponente",
        ],
    ),
    (
        "papelera_operaciones",
        &[
            "operacion_id",
            "viaje_id",
            "incluye_viaje",
            "estado_viaje",
            "tramos",
            "estados_tramo",
            "despachos",
            "actor_id",
            "eliminado_at",
            "motivo",
            "huella",
        ],
    ),
    (
        "estados_incidencia",
        &["origen", "incidencia_id", "importada"],
    ),
    (
        "enlaces",
        &[
            "viaje_id",
            "token_hash",
            "token",
            "mostrar_mapa",
            "mostrar_horarios",
            "mostrar_operador",
            "vence_el",
            "creado_por",
        ],
    ),
    (
        "viaje_mensajes",
        &[
            "viaje_id",
            "cliente_id",
            "autor_id",
            "autor_nombre",
            "origen",
            "cuerpo",
        ],
    ),
    (
        "viaje_mensaje_lecturas",
        &["usuario_id", "viaje_id", "ultimo_mensaje_id"],
    ),
    (
        "viaje_avisos_operador",
        &[
            "viaje_id",
            "tramo_id",
            "cliente_id",
            "actor_id",
            "operador",
            "telefono",
            "mensaje",
        ],
    ),
    (
        "viaje_incidencias",
        &[
            "viaje_id",
            "tramo_id",
            "tipo",
            "severidad",
            "fecha",
            "direccion",
            "notas",
            "creado_por",
        ],
    ),
    (
        "viaje_reaperturas",
        &[
            "viaje_id",
            "usuario_id",
            "estado_previo",
            "motivo",
            "tramo_ids",
        ],
    ),
    // migracion-portal-cliente (0015): los catálogos que el cliente_editor
    // escribe directo. Sin `activo` al insertar: nacen activos. `legacy_key`
    // del directorio no tiene permiso.
    (
        "unidades",
        &[
            "cliente_id",
            "economico",
            "placas",
            "operador",
            "telefonos",
            "equipos",
            "operador_id",
        ],
    ),
    ("operadores", &["cliente_id", "nombre", "telefonos"]),
    (
        "directorio_monitoreo",
        &[
            "cliente_id",
            "nombre",
            "cargo",
            "area",
            "prioridad",
            "telefonos",
            "correos",
            "acciones",
            "observaciones",
        ],
    ),
    // R11 de migracion-notificaciones: `tracker_app` marca su lectura propia.
    (
        "notificacion_lecturas",
        &["usuario_id", "notificacion_id", "viajes_leidos", "leida_at"],
    ),
    ("motor_supresiones", &["regla_id", "alcance"]),
    // migracion-importar-informes (0017): las plantillas, que escribe admin.
    (
        "import_plantillas_excel",
        &[
            "cliente_id",
            "nombre",
            "mapeo_json",
            "encabezados_json",
            "created_by_usuario_id",
        ],
    ),
];

/// Tablas con `UPDATE` acotado por columnas para `tracker_app` de monitoreo.
const COLUMNAS_UPDATE_PERMITIDAS: &[(&str, &[&str])] = &[
    (
        "viajes",
        &[
            "estado",
            "eliminado_at",
            "eliminado_por_usuario_id",
            "eliminado_motivo",
        ],
    ),
    (
        "despachos",
        &[
            "eliminado_at",
            "eliminado_por_usuario_id",
            "eliminado_motivo",
        ],
    ),
    ("papelera_operaciones", &["restaurada_at"]),
    ("viaje_mensaje_lecturas", &["ultimo_mensaje_id"]),
    // motor-reglas (0019): admin edita umbral/activa; monitoreo decide
    // acciones y cierra alertas. El job escribe por funciones acotadas.
    ("reglas", &["umbral", "activa", "updated_at"]),
    ("alertas", &["estado", "resuelta_por", "resuelta_en"]),
    (
        "acciones_propuestas",
        &[
            "estado",
            "parametros",
            "version",
            "decidido_por",
            "decidido_en",
            "motivo_descarte",
        ],
    ),
    ("estados_incidencia", &["estado", "version", "anulada"]),
    (
        "enlaces",
        &[
            "token",
            "mostrar_mapa",
            "mostrar_horarios",
            "mostrar_operador",
            "vence_el",
            "revocado_en",
        ],
    ),
    // R6 de mapa-en-vivo: verificar y corregir un lugar.
    (
        "ubicaciones",
        &["etiqueta", "punto", "fuente", "verificado"],
    ),
    (
        "viaje_tramos",
        &[
            "salida_patio_real",
            "cita_carga_real",
            "salida_carga_real",
            "descarga_real",
            "vacio_real",
            "regreso_origen_real",
            "gps_estado",
            "gps_timestamp",
            "operador_monitoreo",
            "estado",
            "eliminado_at",
            "eliminado_por_usuario_id",
            "eliminado_motivo",
        ],
    ),
    ("tramos_catalogo", &["veces_usada", "ultima_vez_usada"]),
    (
        "import_plantillas_excel",
        &[
            "mapeo_json",
            "encabezados_json",
            "activo",
            "created_by_usuario_id",
        ],
    ),
    // migracion-portal-cliente (0015): lo que el cliente_editor cambia en sus
    // catálogos. Una baja es `activo` en falso; nadie tiene DELETE.
    (
        "unidades",
        &[
            "economico",
            "placas",
            "operador",
            "telefonos",
            "equipos",
            "operador_id",
            "activo",
        ],
    ),
    ("operadores", &["nombre", "telefonos", "activo"]),
    (
        "directorio_monitoreo",
        &[
            "nombre",
            "cargo",
            "area",
            "prioridad",
            "telefonos",
            "correos",
            "acciones",
            "observaciones",
            "activo",
        ],
    ),
    // R11 de migracion-notificaciones: `tracker_app` actualiza su lectura propia.
    (
        "notificacion_lecturas",
        &["usuario_id", "notificacion_id", "viajes_leidos", "leida_at"],
    ),
];

/// Lo único que `tracker_app` lee de `enlaces`: todo menos `token_hash`
/// (enlace-publico-seguimiento).
const COLUMNAS_LEGIBLES_DE_ENLACES: &[&str] = &[
    "id",
    "viaje_id",
    "token",
    "mostrar_mapa",
    "mostrar_horarios",
    "mostrar_operador",
    "vence_el",
    "creado_por",
    "creado_en",
    "revocado_en",
];

/// Las 26 tablas de R16 más las tablas nativas de escritura de monitoreo.
fn tablas_con_rls() -> BTreeSet<&'static str> {
    tablas_importadas()
        .into_iter()
        .chain(TABLAS_NATIVAS_CON_RLS.iter().copied())
        .collect()
}

/// Las filas de ambos clientes del escenario importado cubren las 26 tablas originales.
/// Las tablas nuevas tienen pruebas independientes con datos nativos.
fn tablas_importadas() -> BTreeSet<&'static str> {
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
        let esperado: BTreeSet<String> = if tabla == "motor_supresiones" {
            // R14 de motor-reglas: el descarte suprime el redisparo hasta
            // que la condición se limpia (INSERT/DELETE de la sesión).
            BTreeSet::from([
                "SELECT".to_owned(),
                "INSERT".to_owned(),
                "DELETE".to_owned(),
            ])
        } else if tabla == "notificacion_lecturas" {
            // R11 de migracion-notificaciones: SELECT, INSERT y UPDATE de tabla.
            BTreeSet::from([
                "SELECT".to_owned(),
                "INSERT".to_owned(),
                "UPDATE".to_owned(),
            ])
        } else if TABLAS_CON_INSERT_COMPLETO.contains(&tabla.as_str()) {
            BTreeSet::from(["SELECT".to_owned(), "INSERT".to_owned()])
        } else if tabla == "enlaces" {
            // Por columnas: todas menos token_hash.
            let legibles: BTreeSet<String> = COLUMNAS_LEGIBLES_DE_ENLACES
                .iter()
                .map(|c| (*c).to_owned())
                .collect();
            assert_eq!(columnas_con(&pool, &tabla, "SELECT").await, legibles);
            BTreeSet::new()
        } else if legibles.contains(tabla.as_str()) {
            BTreeSet::from(["SELECT".to_owned()])
        } else {
            BTreeSet::new()
        };
        assert_eq!(tiene, esperado, "privilegios de tracker_app en {tabla}");

        let insert_esperado: Option<BTreeSet<String>> = COLUMNAS_INSERT_PERMITIDAS
            .iter()
            .find(|(t, _)| *t == tabla.as_str())
            .map(|(_, cols)| cols.iter().map(|c| (*c).to_owned()).collect());
        if let Some(cols_esperadas) = insert_esperado {
            assert_eq!(
                columnas_con(&pool, &tabla, "INSERT").await,
                cols_esperadas,
                "{tabla}: columnas INSERT para tracker_app"
            );
        } else if !TABLAS_CON_INSERT_COMPLETO.contains(&tabla.as_str()) {
            let con = columnas_con(&pool, &tabla, "INSERT").await;
            assert!(con.is_empty(), "{tabla}: INSERT por columnas en {con:?}");
        }

        let update_esperado: Option<BTreeSet<String>> = COLUMNAS_UPDATE_PERMITIDAS
            .iter()
            .find(|(t, _)| *t == tabla.as_str())
            .map(|(_, cols)| cols.iter().map(|c| (*c).to_owned()).collect());
        if let Some(cols_esperadas) = update_esperado {
            assert_eq!(
                columnas_con(&pool, &tabla, "UPDATE").await,
                cols_esperadas,
                "{tabla}: columnas UPDATE para tracker_app"
            );
        } else {
            let con = columnas_con(&pool, &tabla, "UPDATE").await;
            assert!(con.is_empty(), "{tabla}: UPDATE por columnas en {con:?}");
        }

        let con_ref = columnas_con(&pool, &tabla, "REFERENCES").await;
        assert!(
            con_ref.is_empty(),
            "{tabla}: REFERENCES por columnas en {con_ref:?}"
        );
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
    let (rol_de_conexion, _) = rol_y_usuario(&mut unico.acquire().await.unwrap()).await;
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

    let (rol, id) = rol_y_usuario(&mut unico.acquire().await.unwrap()).await;
    assert_eq!(rol, rol_de_conexion, "el rol no volvió al de la conexión");
    assert!(
        id.unwrap_or_default().is_empty(),
        "tracker.usuario_id sobrevivió"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r15_al_revertir_o_soltar_la_transaccion_tampoco_sobreviven(pool: PgPool) {
    let unico = pool_de_una_conexion(&pool).await;
    let (rol_de_conexion, _) = rol_y_usuario(&mut unico.acquire().await.unwrap()).await;
    let usuario = Usuario {
        id: 7,
        rol: Rol::Monitorista,
        clientes: vec![],
    };

    let tx = transaccion_de_usuario(&unico, &usuario).await.unwrap();
    tx.rollback().await.unwrap();
    let (rol, id) = rol_y_usuario(&mut unico.acquire().await.unwrap()).await;
    assert_eq!(rol, rol_de_conexion);
    assert!(id.unwrap_or_default().is_empty());

    // Soltada sin commit ni rollback, como cuando una ruta devuelve un error.
    {
        let mut tx = transaccion_de_usuario(&unico, &usuario).await.unwrap();
        let (rol, _) = rol_y_usuario(tx.conexion()).await;
        assert_eq!(rol, "tracker_app");
    }
    let (rol, id) = rol_y_usuario(&mut unico.acquire().await.unwrap()).await;
    assert_eq!(rol, rol_de_conexion);
    assert!(id.unwrap_or_default().is_empty());
}

// ── Datos de R16 y R17: dos clientes con filas en las 26 tablas ─────────

/// Cliente A y cliente B del escenario, y el inactivo.
const CLIENTE_A: i64 = 1;
const CLIENTE_B: i64 = 2;
const CLIENTE_INACTIVO: i64 = 3;

/// Usuarios de R17:
/// - 1 (`admin` legacy), con la decisión `monitorista`;
/// - 2 (`editor`, cliente A), con la decisión `cliente_lector`: lector de A;
/// - 3 (`lector`, clientes A y B): `cliente_lector` automático, de A y de B;
/// - 4 (`lector`, cliente B): `cliente_lector` automático, de B;
/// - 7 (`lector` inactivo): sin rol efectivo;
/// - 8 (`lector`, solo el cliente inactivo), con la decisión `cliente_lector`.
const MONITORISTA: i64 = 1;
const LECTOR_DE_A: i64 = 2;
const DE_A_Y_B: i64 = 3;
const LECTOR_DE_B: i64 = 4;
const INACTIVO: i64 = 7;
const SOLO_CLIENTE_INACTIVO: i64 = 8;

/// Filas que el escenario no trae, para que A y B tengan al menos una en
/// cada tabla, y una de cada tabla con `cliente_id` NULL donde se puede.
const FILAS_EXTRA: &str = include_str!("fixtures/auth/filas_extra.sql");

/// Importa el escenario con la fecha ancla y le suma lo de R17.
async fn preparar_dos_clientes(pool: &PgPool) {
    let base = BaseMaria::en_fecha_ancla(maria::CON_ESCENARIO).await;
    correr_bien(Modo::Completo, pool, &base).await;
    sqlx::raw_sql(FILAS_EXTRA).execute(pool).await.unwrap();
    assert_cobertura(pool).await;
}

/// Condición (como superusuario) de que una fila de `tabla` sea de alguno de
/// los clientes de `$1`. `None` para las tablas de usuario.
fn de_los_clientes(tabla: &str) -> Option<String> {
    // migracion-lectura-viajes, R21 (0005_lectura_viajes.sql): seguimiento y
    // origen-destino también se ven por su despacho.
    match tabla {
        "seguimiento_despacho" => {
            return Some(
                "(t.cliente_id = ANY($1) OR (t.cliente_id IS NULL AND EXISTS \
                 (SELECT 1 FROM despachos d WHERE d.id = t.despacho_id \
                 AND d.cliente_id = ANY($1))))"
                    .to_owned(),
            );
        }
        "despacho_origen_destino" => {
            return Some(
                "(t.cliente_id = ANY($1) OR (t.cliente_id IS NULL AND EXISTS ( \
                    SELECT 1 FROM despachos d \
                    JOIN unidades u ON u.id = d.unidad_id AND u.cliente_id = d.cliente_id \
                    WHERE (t.despacho_id IS NULL OR d.id = t.despacho_id) \
                      AND d.folio = t.folio AND d.fecha_programada = t.fecha_programada \
                      AND u.economico = t.unidad \
                    HAVING count(*) > 0 AND count(*) FILTER (WHERE d.cliente_id = ANY($1)) = count(*) \
                 )))"
                    .to_owned(),
            );
        }
        _ => {}
    }
    if let Some((_, columna)) = TABLAS_CON_CLIENTE.iter().find(|(t, _)| *t == tabla) {
        return Some(format!("t.{columna} = ANY($1)"));
    }
    let (_, columna, padre) = TABLAS_HIJAS.iter().find(|(t, _, _)| *t == tabla)?;
    let condicion_padre = de_los_clientes(padre)?.replace("t.", "p.");
    Some(format!(
        "EXISTS (SELECT 1 FROM {padre} p WHERE p.id = t.{columna} AND {condicion_padre})"
    ))
}

/// Columna de la fila que identifica al usuario en las tablas de usuario.
fn columna_de_usuario(tabla: &str) -> Option<&'static str> {
    TABLAS_DE_USUARIO
        .iter()
        .find(|(t, _)| *t == tabla)
        .map(|(_, columna)| *columna)
}

/// Cada tabla de R16 tiene filas de A y de B.
async fn assert_cobertura(pool: &PgPool) {
    let mut faltan = Vec::new();
    for tabla in tablas_importadas() {
        let condicion = match de_los_clientes(tabla) {
            Some(condicion) => condicion,
            // De usuario: filas de un usuario de A y de uno de B.
            None => format!("t.{} = ANY($1)", columna_de_usuario(tabla).unwrap()),
        };
        for (nombre, clientes, usuarios) in [
            ("A", [CLIENTE_A], [LECTOR_DE_A]),
            ("B", [CLIENTE_B], [LECTOR_DE_B]),
        ] {
            let ids: &[i64] = if de_los_clientes(tabla).is_some() {
                &clientes
            } else {
                &usuarios
            };
            let n: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
                "SELECT count(*) FROM {tabla} t WHERE {condicion}"
            )))
            .bind(ids)
            .fetch_one(pool)
            .await
            .unwrap();
            if n == 0 {
                faltan.push(format!("{tabla} ({nombre})"));
            }
        }
    }
    assert!(faltan.is_empty(), "faltan filas en: {faltan:?}");
}

/// Lo que ve `usuario` en `tabla` con una consulta sin filtro, dentro de su
/// transacción de usuario: (filas de `SELECT *`, `count(*)`, identificadores).
/// En `usuarios`, `SELECT *` pediría `password_hash`, que `tracker_app` no
/// puede leer (R14): se piden las demás columnas. Igual con `enlaces` y su
/// `token_hash`.
async fn lo_que_ve(pool: &PgPool, usuario: &Usuario, tabla: &str) -> (usize, i64, Vec<String>) {
    let mut tx = transaccion_de_usuario(pool, usuario).await.unwrap();
    let (todo, ident) = if tabla == "usuarios" {
        (
            "SELECT id, email, nombre, role, activo, created_at, updated_at FROM usuarios",
            "SELECT id::text FROM usuarios t",
        )
    } else if tabla == "enlaces" {
        (
            "SELECT id, viaje_id, vence_el FROM enlaces",
            "SELECT id::text FROM enlaces t",
        )
    } else {
        ("", "")
    };
    let todo = if todo.is_empty() {
        format!("SELECT * FROM {tabla}")
    } else {
        todo.to_owned()
    };
    let ident = if ident.is_empty() {
        format!("SELECT ctid::text FROM {tabla} t")
    } else {
        ident.to_owned()
    };
    let filas = sqlx::query(AssertSqlSafe(todo))
        .fetch_all(tx.conexion())
        .await
        .unwrap()
        .len();
    let cuenta: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {tabla}")))
        .fetch_one(tx.conexion())
        .await
        .unwrap();
    let mut ids: Vec<String> = sqlx::query_scalar(AssertSqlSafe(ident))
        .fetch_all(tx.conexion())
        .await
        .unwrap();
    ids.sort();
    tx.rollback().await.unwrap();
    (filas, cuenta, ids)
}

/// Lo que debería ver, calculado como superusuario: con `clientes = None`,
/// todo (monitoreo); con `Some(ids)`, las filas de esos clientes y, en las
/// tablas de usuario, las de `usuario_id`.
async fn lo_esperado(
    pool: &PgPool,
    tabla: &str,
    clientes: Option<&[i64]>,
    usuario_id: i64,
) -> Vec<String> {
    // El cálculo con usuario 0 es el de las filas de un cliente, no el de
    // quién las ve.
    if TABLAS_DE_ADMIN.contains(&tabla) && usuario_id != 0 {
        return Vec::new();
    }
    let ident = if tabla == "usuarios" {
        "id::text"
    } else {
        "ctid::text"
    };
    // R26. La bandeja conjunta es de admin. El monitorista no puede leerla
    // y un cliente solo conserva las suyas de clientes todavía asignados.
    if tabla == "solicitudes_edicion_tramo" && usuario_id != 0 {
        let mut ids: Vec<String> = sqlx::query_scalar(
            "SELECT ctid::text FROM solicitudes_edicion_tramo
             WHERE solicitado_por_usuario_id=$1 AND cliente_id=ANY($2)",
        )
        .bind(usuario_id)
        .bind(clientes.unwrap_or_default())
        .fetch_all(pool)
        .await
        .unwrap();
        ids.sort();
        return ids;
    }
    let (condicion, valor): (String, Vec<i64>) = match (clientes, de_los_clientes(tabla)) {
        (None, _) => ("true".to_owned(), Vec::new()),
        (Some(ids), Some(condicion)) => (condicion, ids.to_vec()),
        (Some(_), None) => (
            format!("t.{} = ANY($1)", columna_de_usuario(tabla).unwrap()),
            vec![usuario_id],
        ),
    };
    let mut ids: Vec<String> = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT {ident} FROM {tabla} t WHERE {condicion}"
    )))
    .bind(valor)
    .fetch_all(pool)
    .await
    .unwrap();
    ids.sort();
    ids
}

/// Inserta una decisión de rol como la guardaría `tracker-api accesos asignar`.
async fn decidir(pool: &PgPool, usuario_id: i64, rol: &str) {
    sqlx::query(
        "INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
         SELECT id, $2::rol_usuario, role, 'prueba' FROM usuarios WHERE id = $1",
    )
    .bind(usuario_id)
    .bind(rol)
    .execute(pool)
    .await
    .unwrap();
}

/// Las decisiones y el usuario 8 de R17.
async fn preparar_usuarios(pool: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO usuarios (id, email, password_hash, nombre, role, activo) \
         VALUES (8, 'solo.inactivo@example.com', 'x', 'Solo Cliente Inactivo', 'lector', true); \
         INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (8, 3);",
    )
    .execute(pool)
    .await
    .unwrap();
    decidir(pool, MONITORISTA, "monitorista").await;
    decidir(pool, LECTOR_DE_A, "cliente_lector").await;
    decidir(pool, SOLO_CLIENTE_INACTIVO, "cliente_lector").await;
}

fn usuario(id: i64, rol: Rol, clientes: &[i64]) -> Usuario {
    Usuario {
        id,
        rol,
        clientes: clientes.to_vec(),
    }
}

// ── R16 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_las_26_tablas_tienen_rls_y_una_politica_de_lectura_para_tracker_app(pool: PgPool) {
    for tabla in tablas_con_rls() {
        let (rls, forzada): (bool, bool) = sqlx::query_as(
            "SELECT relrowsecurity, relforcerowsecurity FROM pg_class \
              WHERE oid = format('public.%I', $1::text)::regclass",
        )
        .bind(tabla)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(rls, "{tabla} sin RLS");
        assert!(!forzada, "{tabla} con FORCE ROW LEVEL SECURITY");
        let politicas: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_policies WHERE schemaname = 'public' AND tablename = $1 \
                AND 'tracker_app' = ANY (roles) AND cmd IN ('SELECT', 'ALL')",
        )
        .bind(tabla)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            politicas, 1,
            "{tabla}: políticas de lectura para tracker_app"
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_las_tablas_y_columnas_de_escritura_tienen_politicas_rls_para_tracker_app(
    pool: PgPool,
) {
    let politicas_insert: &[(&str, i64)] = &[
        // `evento_portal` (0015), `evento_enlace` (0016), `evento_importacion` y
        // `evento_informe` (0017), `evento_mensaje` y `evento_aviso_operador`
        // (0018), las del motor `evento_regla`, `evento_alerta` y `evento_accion`
        // (0019) y `evento_ubicacion` (0021), sobre las cuatro base: 14.
        ("bitacora_eventos", 14),
        ("import_plantillas_excel", 1),
        ("viaje_mensajes", 1),
        ("viaje_mensaje_lecturas", 1),
        ("viaje_avisos_operador", 1),
        ("unidades", 1),
        ("operadores", 1),
        ("directorio_monitoreo", 1),
        ("enlaces", 1),
        ("viaje_incidencias", 1),
        ("estados_incidencia", 1),
        ("papelera_operaciones", 1),
        ("recibos_escritura", 1),
        ("cierres_de_tramo", 1),
        ("viaje_reaperturas", 1),
        ("notificacion_lecturas", 1),
    ];
    for (tabla, esperadas) in politicas_insert {
        let conteo: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_policies WHERE schemaname = 'public' AND tablename = $1 \
                AND 'tracker_app' = ANY (roles) AND cmd = 'INSERT'",
        )
        .bind(tabla)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            conteo, *esperadas,
            "{tabla}: políticas INSERT para tracker_app"
        );
    }

    for tabla in [
        "viajes",
        "viaje_tramos",
        "tramos_catalogo",
        "despachos",
        "estados_incidencia",
        "papelera_operaciones",
        "unidades",
        "operadores",
        "directorio_monitoreo",
        "enlaces",
        "notificacion_lecturas",
        "import_plantillas_excel",
        "viaje_mensaje_lecturas",
        "ubicaciones",
    ] {
        let conteo: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_policies WHERE schemaname = 'public' AND tablename = $1 \
                AND 'tracker_app' = ANY (roles) AND cmd = 'UPDATE'",
        )
        .bind(tabla)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(conteo, 1, "{tabla}: políticas UPDATE para tracker_app");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_un_rol_cliente_no_lee_ni_escribe_las_tablas_de_monitoreo(pool: PgPool) {
    sqlx::raw_sql(
        "INSERT INTO clientes (id, nombre, slug, updated_at) \
         VALUES (1, 'Transportes del Norte', 'tn', '2026-01-01 00:00:00+00'); \
         INSERT INTO usuarios (id, email, nombre, password_hash, role, activo, created_at, updated_at) \
         VALUES (20, 'cliente@tn.example', 'Cliente TN', 'hash', 'editor', true, now(), now()); \
         INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (20, 1); \
         INSERT INTO bitacora_eventos (operacion_id, actor_id, actor_nombre, accion, entidad, entidad_id, cliente_id, viaje_id, folio) \
         VALUES ('00000000-0000-0000-0000-000000000001', 1, 'Admin', 'nota_agregada', 'viaje', 1, 1, 1, 'F-1'); \
         INSERT INTO cierres_de_tramo (tramo_id, viaje_id) VALUES (1, 1);",
    )
    .execute(&pool)
    .await
    .unwrap();

    decidir(&pool, 20, "cliente_editor").await;
    let cliente = usuario(20, Rol::ClienteEditor, &[1]);
    let mut tx = transaccion_de_usuario(&pool, &cliente).await.unwrap();

    let eventos: i64 = sqlx::query_scalar("SELECT count(*) FROM bitacora_eventos")
        .fetch_one(tx.conexion())
        .await
        .unwrap();
    let cierres: i64 = sqlx::query_scalar("SELECT count(*) FROM cierres_de_tramo")
        .fetch_one(tx.conexion())
        .await
        .unwrap();
    assert_eq!(eventos, 0, "cliente_editor no debe leer bitacora_eventos");
    assert_eq!(cierres, 0, "cliente_editor no debe leer cierres_de_tramo");

    let err_insert = sqlx::query(
        "INSERT INTO bitacora_eventos (operacion_id, actor_id, actor_nombre, accion, entidad, entidad_id, cliente_id, viaje_id, folio) \
         VALUES ('00000000-0000-0000-0000-000000000002', 20, 'Cliente TN', 'nota_agregada', 'viaje', 1, 1, 1, 'F-1')",
    )
    .execute(tx.conexion())
    .await
    .expect_err("cliente_editor no debe insertar en bitacora_eventos");
    assert_eq!(codigo(&err_insert).as_deref(), Some("42501"));
    tx.rollback().await.unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_ninguna_tabla_con_cliente_o_legible_por_tracker_app_queda_fuera_de_la_lista(
    pool: PgPool,
) {
    let lista = tablas_con_rls();
    let excepciones: BTreeSet<&str> = EXCEPCIONES.iter().map(|(t, _)| *t).collect();
    let mut fuera = Vec::new();
    for tabla in tablas_propias(&pool).await {
        if lista.contains(tabla.as_str()) || excepciones.contains(tabla.as_str()) {
            continue;
        }
        let con_cliente: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM information_schema.columns \
                             WHERE table_schema = 'public' AND table_name = $1 \
                               AND column_name = 'cliente_id')",
        )
        .bind(&tabla)
        .fetch_one(&pool)
        .await
        .unwrap();
        let mut privilegios = privilegios_de_tabla(&pool, &tabla).await;
        for privilegio in ["SELECT", "INSERT", "UPDATE", "REFERENCES"] {
            if !columnas_con(&pool, &tabla, privilegio).await.is_empty() {
                privilegios.insert(format!("{privilegio} por columnas"));
            }
        }
        if con_cliente || !privilegios.is_empty() {
            fuera.push(format!(
                "{tabla} (cliente_id: {con_cliente}, {privilegios:?})"
            ));
        }
    }
    assert!(
        fuera.is_empty(),
        "tablas sin decidir su RLS (agréguenlas a R16 o a EXCEPCIONES con su motivo): {fuera:?}"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_sin_usuario_o_con_uno_inactivo_o_sin_rol_no_se_ve_ninguna_fila(pool: PgPool) {
    preparar_dos_clientes(&pool).await;
    preparar_usuarios(&pool).await;
    // 5 (editor del escenario) no tiene decisión: pendiente de revisión.
    let sin_rol = 5;
    for tabla in tablas_con_rls() {
        let consulta = if tabla == "usuarios" {
            "SELECT count(*) FROM (SELECT id FROM usuarios) x".to_owned()
        } else {
            format!("SELECT count(*) FROM {tabla}")
        };
        // Sin tracker.usuario_id.
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE tracker_app")
            .execute(&mut *tx)
            .await
            .unwrap();
        let n: i64 = sqlx::query_scalar(AssertSqlSafe(consulta.clone()))
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        tx.rollback().await.unwrap();
        assert_eq!(n, 0, "{tabla} sin tracker.usuario_id");

        for id in [INACTIVO, sin_rol, 999] {
            let (_, n, _) = lo_que_ve(&pool, &usuario(id, Rol::ClienteLector, &[]), tabla).await;
            assert_eq!(n, 0, "{tabla} con el usuario {id}");
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_una_fila_sin_cliente_solo_la_ve_monitoreo(pool: PgPool) {
    preparar_dos_clientes(&pool).await;
    preparar_usuarios(&pool).await;
    // Seguimiento: sin cliente ni despacho. Desde migracion-lectura-viajes
    // (R21), una fila sin cliente con un despacho visible sí la ve el cliente.
    for tabla in ["contactos", "seguimiento_despacho"] {
        let sin_despacho = if tabla == "seguimiento_despacho" {
            " AND despacho_id IS NULL"
        } else {
            ""
        };
        let sin_cliente: Vec<String> = sqlx::query_scalar(AssertSqlSafe(format!(
            "SELECT ctid::text FROM {tabla} WHERE cliente_id IS NULL{sin_despacho}"
        )))
        .fetch_all(&pool)
        .await
        .unwrap();
        assert!(
            !sin_cliente.is_empty(),
            "{tabla}: falta una fila sin cliente"
        );
        let (_, _, monitoreo) =
            lo_que_ve(&pool, &usuario(MONITORISTA, Rol::Monitorista, &[]), tabla).await;
        let (_, _, de_a_y_b) = lo_que_ve(
            &pool,
            &usuario(DE_A_Y_B, Rol::ClienteLector, &[CLIENTE_A, CLIENTE_B]),
            tabla,
        )
        .await;
        for fila in &sin_cliente {
            assert!(monitoreo.contains(fila), "{tabla}: monitoreo no ve {fila}");
            assert!(!de_a_y_b.contains(fila), "{tabla}: un cliente ve {fila}");
        }
    }
}

// ── R17 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_una_consulta_sin_filtro_solo_devuelve_lo_que_el_usuario_puede_ver(pool: PgPool) {
    preparar_dos_clientes(&pool).await;
    preparar_usuarios(&pool).await;
    let casos: [(&str, Usuario, Option<&[i64]>); 5] = [
        (
            "cliente_lector de A",
            usuario(LECTOR_DE_A, Rol::ClienteLector, &[CLIENTE_A]),
            Some(&[CLIENTE_A]),
        ),
        (
            "cliente_lector de B",
            usuario(LECTOR_DE_B, Rol::ClienteLector, &[CLIENTE_B]),
            Some(&[CLIENTE_B]),
        ),
        (
            "usuario de A y de B",
            usuario(DE_A_Y_B, Rol::ClienteLector, &[CLIENTE_A, CLIENTE_B]),
            Some(&[CLIENTE_A, CLIENTE_B]),
        ),
        (
            "monitorista",
            usuario(MONITORISTA, Rol::Monitorista, &[]),
            None,
        ),
        (
            "cliente_lector con su único cliente inactivo",
            usuario(SOLO_CLIENTE_INACTIVO, Rol::ClienteLector, &[]),
            Some(&[]),
        ),
    ];
    for (nombre, quien, clientes) in &casos {
        for tabla in tablas_importadas() {
            let esperado = lo_esperado(&pool, tabla, *clientes, quien.id).await;
            let (filas, cuenta, ids) = lo_que_ve(&pool, quien, tabla).await;
            assert_eq!(ids, esperado, "{nombre} en {tabla}");
            assert_eq!(filas, esperado.len(), "{nombre} en {tabla}: SELECT *");
            assert_eq!(
                usize::try_from(cuenta).unwrap(),
                esperado.len(),
                "{nombre} en {tabla}: count(*)"
            );
        }
    }
    // Lo que distingue a cada caso: A no cuenta ninguna fila de B, y el del
    // cliente inactivo no ve nada.
    for tabla in tablas_con_rls() {
        if de_los_clientes(tabla).is_none() {
            continue;
        }
        let de_b = lo_esperado(&pool, tabla, Some(&[CLIENTE_B]), 0).await;
        let (_, _, de_a) = lo_que_ve(
            &pool,
            &usuario(LECTOR_DE_A, Rol::ClienteLector, &[CLIENTE_A]),
            tabla,
        )
        .await;
        assert!(!de_b.is_empty(), "{tabla}: B no tiene filas");
        assert!(
            de_a.iter().all(|fila| !de_b.contains(fila)),
            "{tabla}: el lector de A ve filas de B"
        );
        let (_, n, _) = lo_que_ve(
            &pool,
            &usuario(SOLO_CLIENTE_INACTIVO, Rol::ClienteLector, &[]),
            tabla,
        )
        .await;
        assert_eq!(n, 0, "{tabla}: el del cliente inactivo ve filas");
    }
    let _ = CLIENTE_INACTIVO;
}

// ── R18 ─────────────────────────────────────────────────────────────────

/// `UPDATE` del nombre del cliente 1 con `tracker.importando = 'si'`, con el
/// rol actual `rol` (o el de la conexión si es `None`).
async fn actualizar_importando(pool: &PgPool, rol: Option<&str>) -> Result<u64, sqlx::Error> {
    let mut tx = pool.begin().await?;
    if let Some(rol) = rol {
        sqlx::query(AssertSqlSafe(format!("SET LOCAL ROLE \"{rol}\"")))
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("SELECT set_config('tracker.importando', 'si', true)")
        .execute(&mut *tx)
        .await?;
    let filas = sqlx::query("UPDATE clientes SET nombre = 'Cambiado a escondidas' WHERE id = 1")
        .execute(&mut *tx)
        .await?
        .rows_affected();
    tx.commit().await?;
    Ok(filas)
}

/// El nombre y el `updated_at` del cliente 1.
async fn cliente_1(pool: &PgPool) -> (String, String) {
    sqlx::query_as("SELECT nombre::text, updated_at::text FROM clientes WHERE id = 1")
        .fetch_one(pool)
        .await
        .unwrap()
}

fn codigo(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|e| e.code())
        .map(|c| c.into_owned())
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_quien_no_es_importador_no_puede_usar_tracker_importando(pool: PgPool) {
    sqlx::raw_sql(
        "INSERT INTO clientes (id, nombre, slug, updated_at) \
         VALUES (1, 'Transportes del Norte', 'tn', '2026-01-01 00:00:00+00')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let antes = cliente_1(&pool).await;

    // tracker_app no tiene UPDATE: 42501 antes de llegar al trigger.
    let error = actualizar_importando(&pool, Some("tracker_app"))
        .await
        .expect_err("tracker_app no debía poder actualizar");
    assert_eq!(codigo(&error).as_deref(), Some("42501"), "{error}");
    assert_eq!(cliente_1(&pool).await, antes);

    // Un rol con UPDATE y una política que le deja ver la fila: lo detiene
    // el trigger.
    let rol = format!("prueba_r18_{}", std::process::id());
    sqlx::raw_sql(AssertSqlSafe(format!(
        "DROP ROLE IF EXISTS \"{rol}\"; CREATE ROLE \"{rol}\" NOLOGIN; \
         GRANT SELECT, UPDATE ON clientes TO \"{rol}\"; \
         CREATE POLICY prueba_r18 ON clientes FOR ALL TO \"{rol}\" USING (true) WITH CHECK (true);"
    )))
    .execute(&pool)
    .await
    .unwrap();
    let resultado = actualizar_importando(&pool, Some(&rol)).await;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "DROP POLICY prueba_r18 ON clientes; DROP OWNED BY \"{rol}\"; DROP ROLE \"{rol}\";"
    )))
    .execute(&pool)
    .await
    .unwrap();
    let error = resultado.expect_err("el rol de prueba no debía poder usar tracker.importando");
    assert_eq!(codigo(&error).as_deref(), Some("42501"), "{error}");
    assert!(
        error.to_string().contains("tracker.importando"),
        "el error no nombra la variable: {error}"
    );
    assert_eq!(cliente_1(&pool).await, antes, "la fila cambió");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_el_importador_conserva_el_updated_at_con_tracker_importando(pool: PgPool) {
    sqlx::raw_sql(
        "INSERT INTO clientes (id, nombre, slug, updated_at) \
         VALUES (1, 'Transportes del Norte', 'tn', '2026-01-01 00:00:00+00')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let (_, updated_at) = cliente_1(&pool).await;

    // El rol de la conexión aplicó las migraciones: es miembro de
    // tracker_importador.
    assert_eq!(actualizar_importando(&pool, None).await.unwrap(), 1);
    assert_eq!(
        cliente_1(&pool).await,
        ("Cambiado a escondidas".to_owned(), updated_at)
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_el_importador_termina_con_codigo_0_con_rls_activado(pool: PgPool) {
    let base = BaseMaria::en_fecha_ancla(maria::CON_ESCENARIO).await;
    // correr_bien exige código 0: las huellas cuadraron.
    correr_bien(Modo::Completo, &pool, &base).await;
    base.ejecutar("UPDATE clientes SET nombre = 'Logística del Bajío' WHERE id = 2")
        .await;
    let reporte = correr_bien(Modo::Incremental, &pool, &base).await;
    assert!(reporte.texto().contains("clientes"), "{}", reporte.texto());
    let nombre: String = sqlx::query_scalar("SELECT nombre::text FROM clientes WHERE id = 2")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(nombre, "Logística del Bajío");
}
