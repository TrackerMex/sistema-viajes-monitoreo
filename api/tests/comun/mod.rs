//! Ayudas compartidas por las pruebas del esquema: conexión a la MariaDB
//! legacy y lectura de la estructura de las dos bases desde sus catálogos.

#![allow(dead_code, clippy::expect_used, clippy::unwrap_used)]

pub mod administracion;
pub mod clerk;
pub mod enlaces;
pub mod importador;
pub mod importar;
pub mod inventario;
pub mod lectura;
pub mod legacy;
pub mod maria;
pub mod portal;
pub mod programar;

use std::collections::BTreeSet;

use sqlx::{Connection, MySqlConnection, PgPool};

/// Tablas que PostgreSQL tiene por infraestructura, no por el esquema
/// legacy: la de PostGIS, la de control de `sqlx migrate` y la de corridas
/// del importador (`0002_importador.sql`).
pub const TABLAS_DE_INFRAESTRUCTURA: &[&str] =
    &["spatial_ref_sys", "_sqlx_migrations", "importador_corridas"];

/// Tablas de la app nueva que el legacy no tiene, con su motivo: no entran
/// en la paridad de esquema ni en el catálogo del importador.
pub const TABLAS_SOLO_DE_POSTGRES: &[(&str, &str)] = &[
    (
        "bitacora_eventos",
        "historial inmutable por operación de la app nueva (0007)",
    ),
    (
        "recibos_escritura",
        "control de reintentos por actor de la app nueva (0007)",
    ),
    (
        "cierres_de_tramo",
        "primer cierre nativo para no duplicar usos de ruta (0008)",
    ),
    (
        "estados_incidencia",
        "estado y anulación nativos de cada incidencia (0009)",
    ),
    (
        "papelera_operaciones",
        "conjuntos y huellas para restauración nativa (0010)",
    ),
    (
        "capacidad_escritura",
        "fase local de convivencia (0006). No se importa del PHP",
    ),
    (
        "enlaces",
        "enlace público de un viaje, de la app nueva (0016). No se importa del PHP",
    ),
    (
        "importacion_lotes",
        "huellas y versiones de los lotes de la app nueva (0017)",
    ),
    (
        "importacion_diagnosticos",
        "errores y avisos de una vista previa (0017). El importador vacía import_lote_errores",
    ),
    (
        "informes_control",
        "autor, versión y retiro de cada copia de informe (0017)",
    ),
    (
        "informes_proyeccion",
        "lo que ven los clientes de una copia de informe (0017)",
    ),
    (
        "viaje_mensajes",
        "conversación de un viaje, de la app nueva (0018). No se importa del PHP",
    ),
    (
        "viaje_mensaje_lecturas",
        "hasta dónde leyó cada usuario la conversación (0018)",
    ),
    (
        "viaje_avisos_operador",
        "avisos de monitoreo al operador por WhatsApp (0018)",
    ),
    (
        "ubicaciones",
        "coordenadas de los lugares fijos, de la app nueva (0021). No se importa del PHP",
    ),
    (
        "posiciones_gps",
        "reportes GPS de las unidades, de la app nueva (0021). No se importa del PHP",
    ),
    (
        "gps_equipos",
        "equipo GPS confirmado por unidad, de la app nueva (0022). No se importa del PHP",
    ),
    (
        "reglas",
        "reglas del motor con umbral editable, de la app nueva (0019). No se importan del PHP",
    ),
    ("alertas", "disparos del motor por alcance estable (0019)"),
    (
        "acciones_propuestas",
        "acciones que una persona aprueba, edita o descarta (0019)",
    ),
    (
        "corte_ventanas",
        "ventana de corte del ensayo y la única autoridad (0020)",
    ),
    (
        "corte_cambios",
        "captura transaccional de la ventana nativa para la reversa (0020)",
    ),
    (
        "corte_recibos_reversa",
        "recibo único del paquete de reversa aplicado por ventana (0020)",
    ),
    (
        "motor_supresiones",
        "alcances descartados que no redisparan hasta limpiarse (0019)",
    ),
    (
        "vinculos_clerk",
        "usuario de Clerk de cada usuario (migracion-auth-roles, 0004_auth_roles.sql)",
    ),
    (
        "decisiones_rol",
        "rol nuevo decidido por una persona (migracion-auth-roles, 0004_auth_roles.sql)",
    ),
];

pub fn variable(nombre: &str) -> String {
    std::env::var(nombre)
        .unwrap_or_else(|_| panic!("falta {nombre}: ver .env.example y .cargo/config.toml"))
}

/// Conexión a la MariaDB legacy de compose.dev.yml (`legacy-db`).
pub async fn legacy() -> MySqlConnection {
    MySqlConnection::connect(&variable("LEGACY_DATABASE_URL"))
        .await
        .expect("MariaDB de compose.dev.yml (puerto 3307) no responde")
}

/// `DATABASE_URL` que apunta a la base de un `#[sqlx::test]` (mismo servidor
/// y credenciales que `DATABASE_URL`, otra base).
pub fn url_postgres_de(pool: &PgPool) -> String {
    let base = pool
        .connect_options()
        .get_database()
        .expect("la base de prueba no tiene nombre")
        .to_owned();
    let servidor = variable("DATABASE_URL");
    let (sin_base, _) = servidor
        .rsplit_once('/')
        .expect("DATABASE_URL sin nombre de base");
    format!("{sin_base}/{base}")
}

fn es_de_infraestructura(tabla: &str) -> bool {
    TABLAS_DE_INFRAESTRUCTURA.contains(&tabla)
        || TABLAS_SOLO_DE_POSTGRES.iter().any(|(t, _)| *t == tabla)
}

// ── Tablas ──────────────────────────────────────────────────────────────

pub async fn tablas_maria(conn: &mut MySqlConnection) -> BTreeSet<String> {
    sqlx::query_scalar(
        "SELECT CAST(table_name AS CHAR) FROM information_schema.tables \
         WHERE table_schema = DATABASE() AND table_type = 'BASE TABLE'",
    )
    .fetch_all(conn)
    .await
    .unwrap()
    .into_iter()
    .collect()
}

pub async fn tablas_pg(pool: &PgPool) -> BTreeSet<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT table_name::text FROM information_schema.tables \
         WHERE table_schema = 'public' AND table_type = 'BASE TABLE'",
    )
    .fetch_all(pool)
    .await
    .unwrap()
    .into_iter()
    .filter(|tabla| !es_de_infraestructura(tabla))
    .collect()
}

// ── Columnas ────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct ColumnaMaria {
    pub tabla: String,
    pub columna: String,
    /// `column_type` en minúsculas, p. ej. `int(10) unsigned`, `enum('a','b')`.
    pub tipo: String,
    pub nula: bool,
    /// `column_default` tal como lo reporta MariaDB (`'texto'`, `0`, `NULL`…).
    pub defecto: Option<String>,
    pub extra: String,
    /// MariaDB guarda JSON como LONGTEXT con un CHECK `json_valid(col)`.
    pub es_json: bool,
}

pub async fn columnas_maria(conn: &mut MySqlConnection) -> Vec<ColumnaMaria> {
    let json: BTreeSet<(String, String)> = sqlx::query_as(
        "SELECT CAST(table_name AS CHAR), CAST(constraint_name AS CHAR) \
         FROM information_schema.check_constraints \
         WHERE constraint_schema = DATABASE() AND check_clause LIKE 'json_valid(%'",
    )
    .fetch_all(&mut *conn)
    .await
    .unwrap()
    .into_iter()
    .collect();

    let filas: Vec<(String, String, String, String, Option<String>, String)> = sqlx::query_as(
        "SELECT CAST(table_name AS CHAR), CAST(column_name AS CHAR), \
                CAST(LOWER(column_type) AS CHAR), CAST(is_nullable AS CHAR), \
                CAST(column_default AS CHAR), CAST(LOWER(extra) AS CHAR) \
           FROM information_schema.columns \
          WHERE table_schema = DATABASE() \
          ORDER BY table_name, ordinal_position",
    )
    .fetch_all(&mut *conn)
    .await
    .unwrap();

    filas
        .into_iter()
        .map(
            |(tabla, columna, tipo, nula, defecto, extra)| ColumnaMaria {
                // El CHECK de JSON se llama como la columna.
                es_json: json.contains(&(tabla.clone(), columna.clone())),
                tabla,
                columna,
                tipo,
                nula: nula == "YES",
                defecto,
                extra,
            },
        )
        .collect()
}

#[derive(Debug, Clone)]
pub struct ColumnaPg {
    pub tabla: String,
    pub columna: String,
    /// `format_type`, p. ej. `bigint`, `character varying(150)`, `viajes_estado`.
    pub tipo: String,
    pub nula: bool,
    /// `d` = GENERATED BY DEFAULT AS IDENTITY, `a` = ALWAYS, vacío = no.
    pub identidad: String,
    /// Expresión del DEFAULT (`pg_get_expr`), p. ej. `now()`, `'lector'::usuarios_role`.
    pub defecto: Option<String>,
    /// Collation explícita de la columna (vacía si usa la de la base).
    pub collation: String,
}

/// (tabla, columna, tipo, nula, identidad, default, collation)
type FilaColumnaPg = (String, String, String, bool, String, Option<String>, String);

pub async fn columnas_pg(pool: &PgPool) -> Vec<ColumnaPg> {
    let filas: Vec<FilaColumnaPg> = sqlx::query_as(
        "SELECT c.relname::text, a.attname::text, format_type(a.atttypid, a.atttypmod), \
                    NOT a.attnotnull, a.attidentity::text, pg_get_expr(d.adbin, d.adrelid), \
                    COALESCE(co.collname::text, '') \
               FROM pg_attribute a \
               JOIN pg_class c ON c.oid = a.attrelid \
               JOIN pg_namespace n ON n.oid = c.relnamespace \
               LEFT JOIN pg_attrdef d ON d.adrelid = a.attrelid AND d.adnum = a.attnum \
               LEFT JOIN pg_collation co \
                      ON co.oid = a.attcollation AND co.collname <> 'default' \
              WHERE n.nspname = 'public' AND c.relkind = 'r' \
                AND a.attnum > 0 AND NOT a.attisdropped \
              ORDER BY c.relname, a.attnum",
    )
    .fetch_all(pool)
    .await
    .unwrap();

    filas
        .into_iter()
        .filter(|fila| !es_de_infraestructura(&fila.0))
        .map(
            |(tabla, columna, tipo, nula, identidad, defecto, collation)| ColumnaPg {
                tabla,
                columna,
                tipo,
                nula,
                identidad,
                defecto,
                collation,
            },
        )
        .collect()
}

// ── Índices y claves ────────────────────────────────────────────────────

/// Índice o clave: (tabla, nombre, columnas en orden, único).
/// Las claves primarias se comparan por tabla y columnas: el nombre cambia
/// por motor (`PRIMARY` en MariaDB, `<tabla>_pkey` en PostgreSQL).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Indice {
    pub tabla: String,
    pub nombre: String,
    pub columnas: String,
    pub unico: bool,
}

pub async fn primarias_maria(conn: &mut MySqlConnection) -> BTreeSet<(String, String)> {
    sqlx::query_as(
        "SELECT CAST(table_name AS CHAR), \
                CAST(GROUP_CONCAT(column_name ORDER BY seq_in_index) AS CHAR) \
           FROM information_schema.statistics \
          WHERE table_schema = DATABASE() AND index_name = 'PRIMARY' \
          GROUP BY table_name",
    )
    .fetch_all(conn)
    .await
    .unwrap()
    .into_iter()
    .collect()
}

pub async fn indices_maria(conn: &mut MySqlConnection) -> BTreeSet<Indice> {
    let filas: Vec<(String, String, String, i64)> = sqlx::query_as(
        "SELECT CAST(table_name AS CHAR), CAST(index_name AS CHAR), \
                CAST(GROUP_CONCAT(column_name ORDER BY seq_in_index) AS CHAR), \
                CAST(MIN(non_unique) AS SIGNED) \
           FROM information_schema.statistics \
          WHERE table_schema = DATABASE() AND index_name <> 'PRIMARY' \
          GROUP BY table_name, index_name",
    )
    .fetch_all(conn)
    .await
    .unwrap();
    filas
        .into_iter()
        .map(|(tabla, nombre, columnas, no_unico)| Indice {
            tabla,
            nombre,
            columnas,
            unico: no_unico == 0,
        })
        .collect()
}

const INDICES_PG: &str = "\
    SELECT t.relname::text, i.relname::text, \
           string_agg(a.attname::text, ',' ORDER BY k.orden), x.indisunique, x.indisprimary \
      FROM pg_index x \
      JOIN pg_class i ON i.oid = x.indexrelid \
      JOIN pg_class t ON t.oid = x.indrelid \
      JOIN pg_namespace n ON n.oid = t.relnamespace \
     CROSS JOIN LATERAL unnest(x.indkey::int2[]) WITH ORDINALITY AS k(attnum, orden) \
      JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = k.attnum \
     WHERE n.nspname = 'public' \
     GROUP BY t.relname, i.relname, x.indisunique, x.indisprimary";

pub async fn primarias_pg(pool: &PgPool) -> BTreeSet<(String, String)> {
    let filas: Vec<(String, String, String, bool, bool)> =
        sqlx::query_as(INDICES_PG).fetch_all(pool).await.unwrap();
    filas
        .into_iter()
        .filter(|fila| fila.4 && !es_de_infraestructura(&fila.0))
        .map(|(tabla, _, columnas, _, _)| (tabla, columnas))
        .collect()
}

pub async fn indices_pg(pool: &PgPool) -> BTreeSet<Indice> {
    let filas: Vec<(String, String, String, bool, bool)> =
        sqlx::query_as(INDICES_PG).fetch_all(pool).await.unwrap();
    filas
        .into_iter()
        .filter(|fila| !fila.4 && !es_de_infraestructura(&fila.0))
        .map(|(tabla, nombre, columnas, unico, _)| Indice {
            tabla,
            nombre,
            columnas,
            unico,
        })
        .collect()
}

/// Clave foránea con sus reglas `ON DELETE` y `ON UPDATE` en el vocabulario
/// de MariaDB (`CASCADE`, `SET NULL`, `RESTRICT`, `NO ACTION`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LlaveForanea {
    pub nombre: String,
    pub tabla: String,
    pub columnas: String,
    pub referida: String,
    pub columnas_referidas: String,
    pub al_borrar: String,
    pub al_actualizar: String,
}

pub async fn foraneas_maria(conn: &mut MySqlConnection) -> BTreeSet<LlaveForanea> {
    let filas: Vec<(String, String, String, String, String, String, String)> = sqlx::query_as(
        "SELECT CAST(rc.constraint_name AS CHAR), CAST(rc.table_name AS CHAR), \
                CAST(GROUP_CONCAT(k.column_name ORDER BY k.ordinal_position) AS CHAR), \
                CAST(rc.referenced_table_name AS CHAR), \
                CAST(GROUP_CONCAT(k.referenced_column_name ORDER BY k.ordinal_position) AS CHAR), \
                CAST(rc.delete_rule AS CHAR), CAST(rc.update_rule AS CHAR) \
           FROM information_schema.referential_constraints rc \
           JOIN information_schema.key_column_usage k \
             ON k.constraint_schema = rc.constraint_schema \
            AND k.constraint_name = rc.constraint_name \
            AND k.table_name = rc.table_name \
          WHERE rc.constraint_schema = DATABASE() \
          GROUP BY rc.constraint_name, rc.table_name, rc.referenced_table_name, \
                   rc.delete_rule, rc.update_rule",
    )
    .fetch_all(conn)
    .await
    .unwrap();
    filas.into_iter().map(LlaveForanea::from).collect()
}

pub async fn foraneas_pg(pool: &PgPool) -> BTreeSet<LlaveForanea> {
    let filas: Vec<(String, String, String, String, String, String, String)> = sqlx::query_as(
        "SELECT c.conname::text, t.relname::text, \
                (SELECT string_agg(a.attname::text, ',' ORDER BY k.orden) \
                   FROM unnest(c.conkey) WITH ORDINALITY AS k(attnum, orden) \
                   JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = k.attnum), \
                r.relname::text, \
                (SELECT string_agg(a.attname::text, ',' ORDER BY k.orden) \
                   FROM unnest(c.confkey) WITH ORDINALITY AS k(attnum, orden) \
                   JOIN pg_attribute a ON a.attrelid = c.confrelid AND a.attnum = k.attnum), \
                CASE c.confdeltype WHEN 'c' THEN 'CASCADE' WHEN 'n' THEN 'SET NULL' \
                     WHEN 'r' THEN 'RESTRICT' WHEN 'a' THEN 'NO ACTION' ELSE 'SET DEFAULT' END, \
                CASE c.confupdtype WHEN 'c' THEN 'CASCADE' WHEN 'n' THEN 'SET NULL' \
                     WHEN 'r' THEN 'RESTRICT' WHEN 'a' THEN 'NO ACTION' ELSE 'SET DEFAULT' END \
           FROM pg_constraint c \
           JOIN pg_class t ON t.oid = c.conrelid \
           JOIN pg_class r ON r.oid = c.confrelid \
           JOIN pg_namespace n ON n.oid = t.relnamespace \
          WHERE c.contype = 'f' AND n.nspname = 'public'",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    filas.into_iter().map(LlaveForanea::from).collect()
}

impl From<(String, String, String, String, String, String, String)> for LlaveForanea {
    fn from(fila: (String, String, String, String, String, String, String)) -> Self {
        let (nombre, tabla, columnas, referida, columnas_referidas, al_borrar, al_actualizar) =
            fila;
        Self {
            nombre,
            tabla,
            columnas,
            referida,
            columnas_referidas,
            al_borrar,
            al_actualizar,
        }
    }
}
