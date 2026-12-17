//! Paridad del esquema de PostgreSQL (db/migrations) con la MariaDB de
//! desarrollo (legacy/bitacora/docker/db/01_schema.sql, cargada en
//! `legacy-db` de compose.dev.yml).
//!
//! R1: mismas tablas, columnas, claves primarias, únicas y foráneas.
//! R2: tipos traducidos según specs/migracion-preparacion/design.md y que
//!     aceptan todas las filas del seed legacy.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};

use comun::{
    ColumnaMaria, ColumnaPg, TABLAS_SOLO_DE_POSTGRES, columnas_maria, columnas_pg, foraneas_maria,
    foraneas_pg, indices_maria, indices_pg, legacy, primarias_maria, primarias_pg, tablas_maria,
    tablas_pg,
};
use sqlx::{AssertSqlSafe, MySqlConnection, PgPool, Row};

// ── Diferencias esperadas ───────────────────────────────────────────────
// Lo que PostgreSQL tiene y 01_schema.sql no. Cada entrada está explicada en
// db/migrations/README.md, con el archivo y la línea del PHP de donde sale.

/// Tablas que el PHP usa y 01_schema.sql no crea (R4, R5).
const TABLAS_EXTRA: &[&str] = &["operadores"];

/// Columnas que el PHP usa y 01_schema.sql no crea (R4), con el tipo de
/// PostgreSQL, si admite NULL y su DEFAULT (normalizado como en R2).
const COLUMNAS_EXTRA: &[(&str, &str, &str, bool, Option<&str>)] = &[
    (
        "clientes",
        "permite_viajes_simultaneos",
        "boolean",
        false,
        Some("false"),
    ),
    (
        "despachos",
        "eliminado_motivo",
        "character varying(255)",
        true,
        None,
    ),
    (
        "despachos",
        "eliminado_por_usuario_id",
        "bigint",
        true,
        None,
    ),
    (
        "despachos",
        "planificador_campos_editados",
        "text",
        true,
        None,
    ),
    (
        "despachos",
        "planificador_creado_at",
        "timestamp with time zone",
        true,
        None,
    ),
    (
        "despachos",
        "planificador_editado_at",
        "timestamp with time zone",
        true,
        None,
    ),
    (
        "despachos",
        "planificador_editado_por_usuario_id",
        "bigint",
        true,
        None,
    ),
    (
        "directorio_monitoreo",
        "legacy_key",
        "character varying(190)",
        true,
        None,
    ),
    (
        "tramos_catalogo",
        "origen_tipo",
        "character varying(20)",
        false,
        Some("'manual'"),
    ),
    (
        "tramos_catalogo",
        "ultima_vez_usada",
        "timestamp with time zone",
        true,
        None,
    ),
    ("unidades", "operador_id", "bigint", true, None),
];

/// Claves foráneas de lo anterior (R5).
const FORANEAS_EXTRA: &[&str] = &["fk_operadores_cliente", "fk_unidades_operador"];

/// Índices de lo anterior: el listado de operadores por cliente y la FK de
/// unidades (PostgreSQL no indexa las FK solo).
const INDICES_EXTRA: &[&str] = &["idx_operadores_cliente_activo", "idx_unidades_operador"];

/// Tipos que se ensanchan respecto a 01_schema.sql: el DDL original del
/// Planificador (legacy/planificador/migracion_viajes.sql) es más ancho, y
/// las demás son más anchas en producción (migracion-esquema-produccion, R5).
const TIPOS_DISTINTOS: &[(&str, &str, &str)] = &[
    ("viaje_tramos", "ruta", "character varying(500)"),
    // Producción (R5).
    ("clientes", "slug", "character varying(160)"),
    ("despacho_origen_destino", "destino", "text"),
    ("despacho_origen_destino", "origen", "text"),
    (
        "despacho_origen_destino",
        "unidad",
        "character varying(100)",
    ),
    ("despachos", "destino", "text"),
    ("despachos", "lugar_carga", "text"),
    ("despachos", "origen", "text"),
    ("despachos", "ruta", "character varying(150)"),
    (
        "directorio_monitoreo",
        "prioridad",
        "character varying(190)",
    ),
    (
        "numeros_emergencia_estado",
        "estado",
        "character varying(255)",
    ),
    (
        "numeros_emergencia_estado",
        "municipio",
        "character varying(255)",
    ),
    ("seguimiento_incidencias", "direccion", "text"),
    ("seguimiento_incidencias", "tipo", "character varying(255)"),
    ("unidades", "economico", "character varying(100)"),
    ("unidades", "equipos", "text"),
    ("unidades", "placas", "character varying(100)"),
    ("unidades", "telefonos", "text"),
    ("usuario_tabs", "tab_index", "integer"),
];

// ── Diferencias por producción ──────────────────────────────────────────
// La 0003 sigue la estructura de producción (db/dev/produccion/estructura.sql)
// donde no coincide con 01_schema.sql. El motivo de todas es «producción»,
// con el R-id de specs/migracion-esquema-produccion; el detalle está en
// db/migrations/README.md, sección 0003.

/// Columnas que producción tiene y 01_schema.sql no (R4).
const COLUMNAS_DE_PRODUCCION: &[(&str, &str)] = &[
    ("contactos", "departamento"),
    ("despacho_origen_destino", "cliente_id"),
    ("despacho_origen_destino", "despacho_id"),
    ("despachos", "created_by"),
    ("informes_guardados", "created_at"),
    ("migration_map", "migrated_at"),
    ("usuario_tabs", "created_at"),
];

/// Claves foráneas que producción tiene y 01_schema.sql no (R4, R8).
const FORANEAS_DE_PRODUCCION: &[&str] = &[
    "fk_despachos_created_by",
    "fk_origen_destino_cliente",
    "fk_origen_destino_despacho",
    "fk_contactos_cliente",
    "fk_informes_cliente",
    "fk_informes_created_by_usuario",
    "fk_seguimiento_cliente",
    "fk_viajes_created_by",
];

/// Claves foráneas de 01_schema.sql cuyo `ON DELETE` sigue a producción (R8).
const ON_DELETE_DE_PRODUCCION: &[(&str, &str)] = &[("fk_unidades_cliente", "RESTRICT")];

/// Claves únicas que producción tiene y 01_schema.sql no (R4, R7).
const UNICAS_DE_PRODUCCION: &[&str] = &[
    "uk_origen_destino_despacho_id",
    "uq_directorio_monitoreo_legacy_key",
    "uk_migration_map_source",
    // Parcial (WHERE activo): pregunta 3 de la spec.
    "uk_cliente_nombre",
    "uq_viaje_tramo",
];

/// Claves únicas de 01_schema.sql que la 0003 reemplaza (R7):
/// `uq_migration_map_source` es más estricta que la de producción, que
/// también lleva `target_table` (`uk_migration_map_source`).
const UNICAS_REEMPLAZADAS: &[&str] = &["uq_migration_map_source"];

/// Índices de las claves foráneas de la 0003 que producción tiene y
/// 01_schema.sql no; los agrega la 0005 con su nombre de producción
/// (migracion-lectura-viajes, R24: toda clave foránea con su índice).
const INDICES_DE_PRODUCCION: &[&str] = &[
    "idx_despachos_created_by",
    "idx_origen_destino_cliente",
    "fk_viajes_created_by",
    "idx_informes_cliente",
];

/// Índices de 01_schema.sql que la 0005 quita (migracion-lectura-viajes,
/// R24): `idx_viaje_tramos_viaje_numero` (viaje_id, tramo_numero) repite a la
/// única `uq_viaje_tramo` de la 0003, con las mismas columnas.
const INDICES_QUITADOS: &[&str] = &["idx_viaje_tramos_viaje_numero"];

/// Columnas de 01_schema.sql cuya nulidad y `DEFAULT` siguen a producción:
/// (tabla, columna, admite NULL, `DEFAULT` normalizado).
const NULIDAD_DE_PRODUCCION: &[(&str, &str, bool, Option<&str>)] = &[
    // R4: NOT NULL en producción.
    ("contactos", "nombre", false, None),
    // R6: producción no tiene estas columnas; quedan NULL sin DEFAULT.
    ("contactos", "activo", true, None),
    ("contactos", "created_at", true, None),
    ("despacho_origen_destino", "created_at", true, None),
    ("migration_map", "created_at", true, None),
    ("migration_map", "updated_at", true, None),
    ("seguimiento_incidencias", "created_at", true, None),
];

// ── Diferencias por la app nueva ────────────────────────────────────────
// Escritura nativa que el PHP no conoce; el motivo está en la migración.

/// Columnas que solo usa la app nueva: `usuarios.origen` (0012).
const COLUMNAS_NATIVAS: &[(&str, &str)] = &[("usuarios", "origen")];

/// Columnas que la app nueva deja nulas y el PHP no: una cuenta nativa no
/// tiene contraseña local (0012, `ck_usuarios_password_hash`).
const NULAS_EN_LO_NATIVO: &[(&str, &str)] = &[("usuarios", "password_hash")];

fn es_columna_extra(tabla: &str, columna: &str) -> bool {
    TABLAS_EXTRA.contains(&tabla)
        || COLUMNAS_NATIVAS.contains(&(tabla, columna))
        || COLUMNAS_EXTRA
            .iter()
            .any(|extra| extra.0 == tabla && extra.1 == columna)
        || COLUMNAS_DE_PRODUCCION.contains(&(tabla, columna))
}

// ── R1 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_las_migraciones_crean_las_mismas_tablas_que_01_schema(pool: PgPool) {
    let maria = tablas_maria(&mut legacy().await).await;
    let pg: BTreeSet<String> = tablas_pg(&pool)
        .await
        .into_iter()
        .filter(|tabla| !TABLAS_EXTRA.contains(&tabla.as_str()))
        .collect();

    assert_eq!(maria.len(), 28, "01_schema.sql crea 28 tablas");
    assert_eq!(pg, maria);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_cada_tabla_tiene_las_mismas_columnas(pool: PgPool) {
    let maria: BTreeSet<(String, String)> = columnas_maria(&mut legacy().await)
        .await
        .into_iter()
        .map(|c| (c.tabla, c.columna))
        .collect();
    let pg: BTreeSet<(String, String)> = columnas_pg(&pool)
        .await
        .into_iter()
        .filter(|c| !es_columna_extra(&c.tabla, &c.columna))
        .map(|c| (c.tabla, c.columna))
        .collect();

    assert_eq!(
        pg.difference(&maria).collect::<Vec<_>>(),
        Vec::<&(String, String)>::new(),
        "columnas en PostgreSQL que no están en 01_schema.sql ni en la lista de R4"
    );
    assert_eq!(
        maria.difference(&pg).collect::<Vec<_>>(),
        Vec::<&(String, String)>::new(),
        "columnas de 01_schema.sql que faltan en PostgreSQL"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_las_mismas_claves_primarias(pool: PgPool) {
    let maria = primarias_maria(&mut legacy().await).await;
    let pg: BTreeSet<(String, String)> = primarias_pg(&pool)
        .await
        .into_iter()
        .filter(|(tabla, _)| !TABLAS_EXTRA.contains(&tabla.as_str()))
        .collect();

    assert_eq!(pg, maria);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_las_mismas_claves_unicas_e_indices_con_su_nombre(pool: PgPool) {
    let maria: BTreeSet<_> = indices_maria(&mut legacy().await)
        .await
        .into_iter()
        .filter(|i| {
            !UNICAS_REEMPLAZADAS.contains(&i.nombre.as_str())
                && !INDICES_QUITADOS.contains(&i.nombre.as_str())
        })
        .collect();
    let pg: BTreeSet<_> = indices_pg(&pool)
        .await
        .into_iter()
        .filter(|i| {
            !INDICES_EXTRA.contains(&i.nombre.as_str())
                && !UNICAS_DE_PRODUCCION.contains(&i.nombre.as_str())
                && !INDICES_DE_PRODUCCION.contains(&i.nombre.as_str())
                // Índice parcial propio de la lectura del día (R25, probado en esquema_indices).
                && !(i.tabla == "viajes" && i.nombre == "idx_viajes_fin")
                // El folio normalizado de cada cliente (migracion-portal-cliente,
                // R19, probado en esquema_indices).
                && !(i.tabla == "viajes" && i.nombre == "idx_viajes_cliente_folio_normalizado")
                // La lista de informes, del más reciente (migracion-importar-informes,
                // R23, probado en esquema_indices).
                && !(i.tabla == "informes_guardados"
                    && i.nombre == "idx_informes_guardados_creacion")
        })
        .collect();

    assert_eq!(
        pg.difference(&maria).collect::<Vec<_>>(),
        Vec::<&comun::Indice>::new(),
        "índices en PostgreSQL que no están en MariaDB"
    );
    assert_eq!(
        maria.difference(&pg).collect::<Vec<_>>(),
        Vec::<&comun::Indice>::new(),
        "índices de MariaDB que faltan en PostgreSQL"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_las_mismas_claves_foraneas_con_su_on_delete(pool: PgPool) {
    let maria: BTreeSet<_> = foraneas_maria(&mut legacy().await)
        .await
        .into_iter()
        .map(|mut f| {
            if let Some((_, al_borrar)) = ON_DELETE_DE_PRODUCCION
                .iter()
                .find(|(nombre, _)| *nombre == f.nombre)
            {
                f.al_borrar = (*al_borrar).to_owned();
            }
            f
        })
        .collect();
    let pg: BTreeSet<_> = foraneas_pg(&pool)
        .await
        .into_iter()
        .filter(|f| {
            !FORANEAS_EXTRA.contains(&f.nombre.as_str())
                && !FORANEAS_DE_PRODUCCION.contains(&f.nombre.as_str())
        })
        .collect();

    assert_eq!(
        pg.difference(&maria).collect::<Vec<_>>(),
        Vec::<&comun::LlaveForanea>::new(),
        "claves foráneas en PostgreSQL que no están en MariaDB"
    );
    assert_eq!(
        maria.difference(&pg).collect::<Vec<_>>(),
        Vec::<&comun::LlaveForanea>::new(),
        "claves foráneas de MariaDB que faltan en PostgreSQL"
    );
}

// ── R2 ──────────────────────────────────────────────────────────────────

/// Tipo de PostgreSQL que le toca a una columna de MariaDB (tabla de
/// traducción de design.md).
fn tipo_esperado(c: &ColumnaMaria) -> String {
    if let Some((_, _, tipo)) = TIPOS_DISTINTOS
        .iter()
        .find(|(tabla, columna, _)| *tabla == c.tabla && *columna == c.columna)
    {
        return (*tipo).to_owned();
    }
    let t = c.tipo.as_str();
    if c.es_json {
        "jsonb".to_owned()
    } else if t == "tinyint(1)" {
        "boolean".to_owned()
    } else if t.starts_with("tinyint") || t.starts_with("smallint") {
        "smallint".to_owned()
    } else if t.starts_with("int") && t.ends_with("unsigned") {
        "bigint".to_owned()
    } else if t.starts_with("int") {
        "integer".to_owned()
    } else if t.starts_with("bigint") && !t.ends_with("unsigned") {
        "bigint".to_owned()
    } else if let Some(largo) = t.strip_prefix("varchar(") {
        format!("character varying({}", largo)
    } else if t == "text" || t == "longtext" {
        "text".to_owned()
    } else if t == "datetime" || t == "timestamp" {
        "timestamp with time zone".to_owned()
    } else if t == "date" {
        "date".to_owned()
    } else if let Some(precision) = t.strip_prefix("decimal(") {
        format!("numeric({}", precision)
    } else if t.starts_with("enum(") {
        format!("{}_{}", c.tabla, c.columna)
    } else {
        panic!(
            "{}.{}: tipo de MariaDB sin traducción: {t}",
            c.tabla, c.columna
        )
    }
}

/// DEFAULT que le toca en PostgreSQL, ya normalizado (ver `normalizar`).
fn defecto_esperado(c: &ColumnaMaria) -> Option<String> {
    match c.defecto.as_deref() {
        None | Some("NULL") => None,
        Some("current_timestamp()") => Some("now()".to_owned()),
        Some("1") if c.tipo == "tinyint(1)" => Some("true".to_owned()),
        Some("0") if c.tipo == "tinyint(1)" => Some("false".to_owned()),
        Some(valor) => Some(valor.to_owned()),
    }
}

/// Quita la conversión de tipo que PostgreSQL agrega al DEFAULT:
/// `'lector'::usuarios_role` → `'lector'`. `DEFAULT NULL` equivale a no
/// tener DEFAULT (PostgreSQL lo guarda como `NULL::character varying`).
fn normalizar(defecto: &str) -> Option<String> {
    let valor = match defecto.strip_prefix('\'') {
        Some(resto) => match resto.find('\'') {
            Some(fin) => format!("'{}'", &resto[..fin]),
            None => defecto.to_owned(),
        },
        None => defecto.split("::").next().unwrap_or(defecto).to_owned(),
    };
    (valor != "NULL").then_some(valor)
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_cada_columna_tiene_el_tipo_traducido_su_nulidad_y_su_default(pool: PgPool) {
    let pg: BTreeMap<(String, String), ColumnaPg> = columnas_pg(&pool)
        .await
        .into_iter()
        .map(|c| ((c.tabla.clone(), c.columna.clone()), c))
        .collect();

    let mut errores = Vec::new();
    for c in columnas_maria(&mut legacy().await).await {
        let Some(p) = pg.get(&(c.tabla.clone(), c.columna.clone())) else {
            errores.push(format!("{}.{}: falta en PostgreSQL", c.tabla, c.columna));
            continue;
        };
        let nombre = format!("{}.{} ({})", c.tabla, c.columna, c.tipo);
        let de_produccion = NULIDAD_DE_PRODUCCION
            .iter()
            .find(|(tabla, columna, ..)| *tabla == c.tabla && *columna == c.columna);
        let (nula, defecto_esperado) = match de_produccion {
            Some((_, _, nula, defecto)) => (*nula, defecto.map(str::to_owned)),
            None => (
                c.nula || NULAS_EN_LO_NATIVO.contains(&(c.tabla.as_str(), c.columna.as_str())),
                defecto_esperado(&c),
            ),
        };
        if p.tipo != tipo_esperado(&c) {
            errores.push(format!(
                "{nombre}: tipo {} en vez de {}",
                p.tipo,
                tipo_esperado(&c)
            ));
        }
        if p.nula != nula {
            errores.push(format!("{nombre}: nula = {} en vez de {nula}", p.nula));
        }
        let identidad = c.extra.contains("auto_increment");
        if (p.identidad == "d") != identidad {
            errores.push(format!(
                "{nombre}: identity BY DEFAULT = {} en vez de {identidad}",
                p.identidad == "d"
            ));
        }
        let defecto = p.defecto.as_deref().and_then(normalizar);
        if defecto != defecto_esperado {
            errores.push(format!(
                "{nombre}: DEFAULT {defecto:?} en vez de {defecto_esperado:?}"
            ));
        }
    }
    assert!(errores.is_empty(), "{}", errores.join("\n"));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_los_enum_tienen_los_mismos_valores_en_el_mismo_orden(pool: PgPool) {
    let enums: Vec<ColumnaMaria> = columnas_maria(&mut legacy().await)
        .await
        .into_iter()
        .filter(|c| c.tipo.starts_with("enum("))
        .collect();
    assert_eq!(enums.len(), 5, "01_schema.sql tiene 5 columnas ENUM");

    for c in enums {
        let esperados: Vec<String> = c.tipo["enum(".len()..c.tipo.len() - 1]
            .split(',')
            .map(|valor| valor.trim_matches('\'').to_owned())
            .collect();
        let tipo = format!("{}_{}", c.tabla, c.columna);
        let valores: Vec<String> = sqlx::query_scalar(
            "SELECT enumlabel::text FROM pg_enum \
              WHERE enumtypid = $1::text::regtype ORDER BY enumsortorder",
        )
        .bind(&tipo)
        .fetch_all(&pool)
        .await
        .unwrap_or_else(|error| panic!("no existe el tipo {tipo}: {error}"));
        assert_eq!(valores, esperados, "valores del tipo {tipo}");
    }
}

/// Tablas en un orden que respeta las claves foráneas (padres primero).
async fn orden_por_foraneas(pool: &PgPool, tablas: &BTreeSet<String>) -> Vec<String> {
    let mut padres: BTreeMap<String, BTreeSet<String>> = tablas
        .iter()
        .map(|t| (t.clone(), BTreeSet::new()))
        .collect();
    for f in foraneas_pg(pool).await {
        if f.tabla != f.referida
            && tablas.contains(&f.referida)
            && let Some(de_la_tabla) = padres.get_mut(&f.tabla)
        {
            de_la_tabla.insert(f.referida);
        }
    }
    let mut orden = Vec::new();
    while !padres.is_empty() {
        let listas: Vec<String> = padres
            .iter()
            .filter(|(_, suyos)| suyos.iter().all(|p| orden.contains(p)))
            .map(|(tabla, _)| tabla.clone())
            .collect();
        assert!(!listas.is_empty(), "ciclo de claves foráneas: {padres:?}");
        for tabla in listas {
            padres.remove(&tabla);
            orden.push(tabla);
        }
    }
    orden
}

/// Copia todas las filas de `tabla` de MariaDB a PostgreSQL. Los nombres de
/// tablas y columnas salen de los catálogos de las bases (`AssertSqlSafe`). La conversión
/// es la mínima para probar los tipos (el importador es otra feature): todo
/// viaja como texto, `DATETIME` con el desfase fijo `-06:00` de legacy y
/// `TIMESTAMP` en UTC (la sesión de SQLx con MariaDB usa `+00:00`).
async fn copiar_tabla(
    maria: &mut MySqlConnection,
    pool: &PgPool,
    tabla: &str,
    columnas: &[&ColumnaMaria],
    tipos_pg: &BTreeMap<(String, String), ColumnaPg>,
) -> usize {
    let select = format!(
        "SELECT {} FROM `{tabla}`",
        columnas
            .iter()
            .map(|c| format!("CAST(`{}` AS CHAR)", c.columna))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let insert = format!(
        "INSERT INTO {tabla} ({}) VALUES ({})",
        columnas
            .iter()
            .map(|c| c.columna.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        columnas
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let tipo = &tipos_pg[&(tabla.to_owned(), c.columna.clone())].tipo;
                format!("${}::text::{tipo}", i + 1)
            })
            .collect::<Vec<_>>()
            .join(", ")
    );

    let filas = sqlx::query(AssertSqlSafe(select.as_str()))
        .fetch_all(&mut *maria)
        .await
        .unwrap();
    for fila in &filas {
        let mut consulta = sqlx::query(AssertSqlSafe(insert.as_str()));
        for (i, c) in columnas.iter().enumerate() {
            let valor: Option<String> = fila.try_get(i).unwrap();
            let valor = valor.map(|v| match c.tipo.as_str() {
                "datetime" => format!("{v}-06:00"),
                "timestamp" => format!("{v}+00:00"),
                _ => v,
            });
            consulta = consulta.bind(valor);
        }
        consulta.execute(pool).await.unwrap_or_else(|error| {
            panic!("{tabla}: PostgreSQL rechazó una fila del seed: {error}")
        });
    }
    filas.len()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_las_tablas_aceptan_todas_las_filas_del_seed_legacy(pool: PgPool) {
    let mut maria = legacy().await;
    let columnas = columnas_maria(&mut maria).await;
    let tipos_pg: BTreeMap<(String, String), ColumnaPg> = columnas_pg(&pool)
        .await
        .into_iter()
        .map(|c| ((c.tabla.clone(), c.columna.clone()), c))
        .collect();
    let tablas = tablas_maria(&mut maria).await;

    let mut copiadas = 0;
    for tabla in orden_por_foraneas(&pool, &tablas).await {
        let de_la_tabla: Vec<&ColumnaMaria> =
            columnas.iter().filter(|c| c.tabla == tabla).collect();
        let filas = copiar_tabla(&mut maria, &pool, &tabla, &de_la_tabla, &tipos_pg).await;

        let en_pg: i64 = sqlx::query_scalar(AssertSqlSafe(format!("SELECT count(*) FROM {tabla}")))
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(en_pg as usize, filas, "{tabla}: filas copiadas");
        copiadas += filas;
    }
    assert!(
        copiadas > 40,
        "el seed legacy tiene más de 40 filas; se copiaron {copiadas}"
    );
}

// ── R3 ──────────────────────────────────────────────────────────────────

/// Tablas con un trigger `BEFORE UPDATE … FOR EACH ROW` que llama a
/// `tocar_updated_at()`. Bits de `pg_trigger.tgtype`: 1 = ROW,
/// 2 = BEFORE, 16 = UPDATE.
async fn tablas_con_tocar_updated_at(pool: &PgPool) -> BTreeSet<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT c.relname::text \
           FROM pg_trigger t \
           JOIN pg_class c ON c.oid = t.tgrelid \
           JOIN pg_proc p ON p.oid = t.tgfoid \
          WHERE NOT t.tgisinternal AND p.proname = 'tocar_updated_at' \
            AND t.tgtype & 1 = 1 AND t.tgtype & 2 = 2 AND t.tgtype & 16 = 16",
    )
    .fetch_all(pool)
    .await
    .unwrap()
    .into_iter()
    .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_cada_updated_at_con_on_update_en_mariadb_tiene_su_trigger(pool: PgPool) {
    let con_on_update: Vec<ColumnaMaria> = columnas_maria(&mut legacy().await)
        .await
        .into_iter()
        .filter(|c| c.extra.contains("on update current_timestamp"))
        .collect();
    assert!(
        con_on_update.iter().all(|c| c.columna == "updated_at"),
        "solo updated_at tiene ON UPDATE en 01_schema.sql: {con_on_update:?}"
    );
    let maria: BTreeSet<String> = con_on_update.into_iter().map(|c| c.tabla).collect();
    assert_eq!(maria.len(), 14, "01_schema.sql tiene 14 columnas ON UPDATE");

    let pg: BTreeSet<String> = tablas_con_tocar_updated_at(&pool)
        .await
        .into_iter()
        // Las tablas nativas (p. ej. ubicaciones, 0021) no tienen contraparte
        // con ON UPDATE en MariaDB: su trigger no cuenta en esta paridad.
        .filter(|tabla| {
            !TABLAS_EXTRA.contains(&tabla.as_str())
                && !TABLAS_SOLO_DE_POSTGRES
                    .iter()
                    .any(|(solo, _)| *solo == tabla.as_str())
        })
        .collect();
    assert_eq!(pg, maria);
}

/// Inserta un cliente con `updated_at` en 2020 y devuelve su id.
async fn cliente_de_2020(pool: &PgPool) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO clientes (nombre, slug, updated_at) \
         VALUES ('Fletes Ana', 'fletes-ana', '2020-01-01T00:00:00Z') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_actualizar_una_fila_pone_updated_at_a_la_hora_de_la_actualizacion(pool: PgPool) {
    let id = cliente_de_2020(&pool).await;

    let es_la_hora_del_update: bool = sqlx::query_scalar(
        "UPDATE clientes SET activo = false WHERE id = $1 RETURNING updated_at = now()",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(es_la_hora_del_update);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_cambiar_solo_mayusculas_tambien_cuenta_como_cambio(pool: PgPool) {
    // MariaDB compara la fila byte a byte para decidir si cambió, aunque la
    // columna sea utf8mb4_unicode_ci (y aquí ci_ai, R7).
    let id = cliente_de_2020(&pool).await;

    let es_la_hora_del_update: bool = sqlx::query_scalar(
        "UPDATE clientes SET nombre = 'FLETES ANA' WHERE id = $1 RETURNING updated_at = now()",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(es_la_hora_del_update);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_un_update_que_no_cambia_nada_no_toca_updated_at(pool: PgPool) {
    let id = cliente_de_2020(&pool).await;

    let sigue_en_2020: bool = sqlx::query_scalar(
        "UPDATE clientes SET activo = true WHERE id = $1 \
         RETURNING updated_at = '2020-01-01T00:00:00Z'",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        sigue_en_2020,
        "MariaDB no toca updated_at si la fila no cambia"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_un_updated_at_explicito_y_distinto_se_respeta(pool: PgPool) {
    let id = cliente_de_2020(&pool).await;

    let se_respeta: bool = sqlx::query_scalar(
        "UPDATE clientes SET activo = false, updated_at = '2021-05-05T16:00:00Z' \
          WHERE id = $1 RETURNING updated_at = '2021-05-05T16:00:00Z'",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(se_respeta);
}

// ── R4 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_las_columnas_que_usa_el_php_existen_con_su_tipo(pool: PgPool) {
    let pg: BTreeMap<(String, String), ColumnaPg> = columnas_pg(&pool)
        .await
        .into_iter()
        .map(|c| ((c.tabla.clone(), c.columna.clone()), c))
        .collect();

    let mut errores = Vec::new();
    for (tabla, columna, tipo, nula, defecto) in COLUMNAS_EXTRA {
        let Some(c) = pg.get(&((*tabla).to_owned(), (*columna).to_owned())) else {
            errores.push(format!("{tabla}.{columna}: falta en PostgreSQL"));
            continue;
        };
        let real = (
            c.tipo.as_str(),
            c.nula,
            c.defecto.as_deref().and_then(normalizar),
        );
        let esperado = (*tipo, *nula, defecto.map(str::to_owned));
        if real != esperado {
            errores.push(format!(
                "{tabla}.{columna}: {real:?} en vez de {esperado:?}"
            ));
        }
    }
    for tabla in TABLAS_EXTRA {
        if !tablas_pg(&pool).await.contains(*tabla) {
            errores.push(format!("{tabla}: falta la tabla en PostgreSQL"));
        }
    }
    assert!(errores.is_empty(), "{}", errores.join("\n"));
    assert_eq!(
        TABLAS_EXTRA.len() + COLUMNAS_EXTRA.len(),
        12,
        "las 12 diferencias de progress/explore_migracion-preparacion.md"
    );
}

/// Referencias `legacy/<repo>/<ruta>.php:<línea>` dentro de un texto.
fn referencias_php(texto: &str) -> Vec<(String, usize)> {
    let mut refs = Vec::new();
    let mut resto = texto;
    while let Some(inicio) = resto.find("legacy/") {
        resto = &resto[inicio..];
        let fin = resto
            .find(|c: char| c == '`' || c.is_whitespace() || c == '|' || c == ',')
            .unwrap_or(resto.len());
        if let Some((archivo, linea)) = resto[..fin].rsplit_once(".php:")
            && let Ok(linea) = linea.parse()
        {
            refs.push((format!("{archivo}.php"), linea));
        }
        resto = &resto[fin..];
    }
    refs
}

#[test]
fn r4_el_readme_lista_cada_diferencia_con_su_archivo_y_linea_php() {
    let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let readme = std::fs::read_to_string(raiz.join("db/migrations/README.md"))
        .expect("falta db/migrations/README.md");

    let diferencias = TABLAS_EXTRA
        .iter()
        .map(|tabla| ((*tabla).to_owned(), (*tabla).to_owned()))
        .chain(
            COLUMNAS_EXTRA
                .iter()
                .map(|(tabla, columna, ..)| (format!("{tabla}.{columna}"), (*columna).to_owned())),
        );
    for (nombre, buscado) in diferencias {
        let fila = readme
            .lines()
            .find(|linea| {
                // oxfmt alinea las tablas: la celda puede traer espacios de relleno.
                linea
                    .strip_prefix(&format!("| `{nombre}`"))
                    .is_some_and(|resto| resto.trim_start().starts_with('|'))
            })
            .unwrap_or_else(|| panic!("README.md no tiene la fila de `{nombre}`"));
        let refs = referencias_php(fila);
        assert!(
            !refs.is_empty(),
            "`{nombre}`: la fila no cita archivo y línea PHP"
        );
        for (archivo, linea) in refs {
            let fuente = std::fs::read_to_string(raiz.join(&archivo))
                .unwrap_or_else(|_| panic!("`{nombre}`: no existe {archivo}"));
            let texto = fuente.lines().nth(linea - 1).unwrap_or_default();
            assert!(
                texto.contains(&buscado),
                "`{nombre}`: {archivo}:{linea} no menciona {buscado}: {texto:?}"
            );
        }
    }
}

// ── R5 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_operadores_tiene_sus_columnas_y_activo_es_verdadero_por_defecto(pool: PgPool) {
    let columnas: Vec<(String, String, bool, String, Option<String>)> = columnas_pg(&pool)
        .await
        .into_iter()
        .filter(|c| c.tabla == "operadores")
        .map(|c| {
            let defecto = c.defecto.as_deref().and_then(normalizar);
            (c.columna, c.tipo, c.nula, c.identidad, defecto)
        })
        .collect();

    let esperadas = [
        ("id", "bigint", false, "d", None),
        ("cliente_id", "bigint", false, "", None),
        ("nombre", "character varying(150)", false, "", None),
        ("telefonos", "character varying(255)", true, "", None),
        ("activo", "boolean", false, "", Some("true")),
        (
            "created_at",
            "timestamp with time zone",
            false,
            "",
            Some("now()"),
        ),
        (
            "updated_at",
            "timestamp with time zone",
            false,
            "",
            Some("now()"),
        ),
    ]
    .map(|(columna, tipo, nula, identidad, defecto)| {
        (
            columna.to_owned(),
            tipo.to_owned(),
            nula,
            identidad.to_owned(),
            defecto.map(str::to_owned),
        )
    });
    assert_eq!(columnas, esperadas);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_operadores_pertenece_a_clientes_y_unidades_apunta_a_operadores(pool: PgPool) {
    let foraneas = foraneas_pg(&pool).await;
    let fk = |nombre: &str| {
        foraneas
            .iter()
            .find(|f| f.nombre == nombre)
            .map(|f| {
                (
                    f.tabla.as_str(),
                    f.columnas.as_str(),
                    f.referida.as_str(),
                    f.columnas_referidas.as_str(),
                    f.al_borrar.as_str(),
                    f.al_actualizar.as_str(),
                )
            })
            .unwrap_or_else(|| panic!("falta la FK {nombre}"))
    };
    assert_eq!(
        fk("fk_operadores_cliente"),
        (
            "operadores",
            "cliente_id",
            "clientes",
            "id",
            "CASCADE",
            "CASCADE"
        )
    );
    assert_eq!(
        fk("fk_unidades_operador"),
        (
            "unidades",
            "operador_id",
            "operadores",
            "id",
            "SET NULL",
            "CASCADE"
        )
    );

    let primarias = primarias_pg(&pool).await;
    assert!(primarias.contains(&("operadores".to_owned(), "id".to_owned())));

    let indices: BTreeSet<(String, String, String, bool)> = indices_pg(&pool)
        .await
        .into_iter()
        .filter(|i| INDICES_EXTRA.contains(&i.nombre.as_str()))
        .map(|i| (i.nombre, i.tabla, i.columnas, i.unico))
        .collect();
    let esperados = [
        (
            "idx_operadores_cliente_activo",
            "operadores",
            "cliente_id,activo",
        ),
        ("idx_unidades_operador", "unidades", "operador_id"),
    ]
    .map(|(nombre, tabla, columnas)| {
        (
            nombre.to_owned(),
            tabla.to_owned(),
            columnas.to_owned(),
            false,
        )
    })
    .into_iter()
    .collect();
    assert_eq!(indices, esperados);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_un_operador_nuevo_queda_activo_y_su_updated_at_se_toca_solo(pool: PgPool) {
    let cliente = cliente_de_2020(&pool).await;
    // El mismo INSERT que planificador/src/api/viajes.php:4071.
    let (operador, activo): (i64, bool) = sqlx::query_as(
        "INSERT INTO operadores (cliente_id, nombre, telefonos) \
         VALUES ($1, 'José Pérez', '55 1234 5678') RETURNING id, activo",
    )
    .bind(cliente)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(activo);

    sqlx::query("UPDATE operadores SET updated_at = '2020-01-01T00:00:00Z' WHERE id = $1")
        .bind(operador)
        .execute(&pool)
        .await
        .unwrap();
    let es_la_hora_del_update: bool = sqlx::query_scalar(
        "UPDATE operadores SET activo = false WHERE id = $1 RETURNING updated_at = now()",
    )
    .bind(operador)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        es_la_hora_del_update,
        "operadores.updated_at se toca solo (R3)"
    );
}

// ── R6 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_postgis_queda_habilitada_al_migrar_una_base_vacia(pool: PgPool) {
    let version: Option<String> =
        sqlx::query_scalar("SELECT extversion::text FROM pg_extension WHERE extname = 'postgis'")
            .fetch_optional(&pool)
            .await
            .unwrap();
    let version = version.expect("la extensión postgis no está habilitada");
    assert!(version.starts_with("3.7"), "PostGIS {version}");

    // El Zócalo de la Ciudad de México, en WGS 84.
    let punto: String =
        sqlx::query_scalar("SELECT ST_AsText(ST_SetSRID(ST_MakePoint(-99.1332, 19.4326), 4326))")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(punto, "POINT(-99.1332 19.4326)");
}

// ── R7 ──────────────────────────────────────────────────────────────────

/// Columnas que el PHP compara con `= ?` o `LIKE ?` contra lo que escribe el
/// usuario y no están en ninguna clave única (esas ya llevan ci_ai por la
/// regla general). MariaDB las compara con utf8mb4_unicode_ci.
const COLUMNAS_BUSCADAS: &[(&str, &str)] = &[
    // legacy/bitacora/src/admin/admin_common.php:117 (= ?) y
    // legacy/bitacora/src/despachos/obtener_viajes.php:321 (LIKE)
    ("clientes", "nombre"),
    // legacy/planificador/src/api/viajes.php:4057 (= ?)
    ("operadores", "nombre"),
    // legacy/bitacora/src/despachos/obtener_viajes.php:319-320 (LIKE)
    ("unidades", "operador"),
    ("unidades", "placas"),
    // legacy/bitacora/src/despachos/obtener_viajes.php:325-326 (LIKE)
    ("viaje_tramos", "destino"),
    ("viaje_tramos", "instrucciones"),
    ("viaje_tramos", "lugar_carga"),
    ("viaje_tramos", "origen"),
    ("viaje_tramos", "ruta"),
    // legacy/bitacora/src/despachos/obtener_viajes.php:317 (LIKE) y búsquedas por folio
    ("viajes", "folio"),
];

/// Columnas de texto que forman parte de una clave primaria o única.
async fn columnas_de_texto_en_claves_unicas(pool: &PgPool) -> BTreeSet<(String, String)> {
    let texto: BTreeSet<(String, String)> = columnas_pg(pool)
        .await
        .into_iter()
        .filter(|c| c.tipo.starts_with("character varying") || c.tipo == "text")
        .map(|c| (c.tabla, c.columna))
        .collect();
    let primarias = primarias_pg(pool).await.into_iter();
    let unicas = indices_pg(pool)
        .await
        .into_iter()
        .filter(|i| i.unico)
        .map(|i| (i.tabla, i.columnas));
    primarias
        .chain(unicas)
        .flat_map(|(tabla, columnas)| {
            columnas
                .split(',')
                .map(|columna| (tabla.clone(), columna.to_owned()))
                .collect::<Vec<_>>()
        })
        .filter(|columna| texto.contains(columna))
        .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_la_collation_ci_ai_ignora_mayusculas_y_acentos(pool: PgPool) {
    let (proveedor, determinista, locale): (String, bool, String) = sqlx::query_as(
        "SELECT collprovider::text, collisdeterministic, colllocale \
           FROM pg_collation WHERE collname = 'ci_ai'",
    )
    .fetch_optional(&pool)
    .await
    .unwrap()
    .expect("falta la collation ci_ai");
    assert_eq!(
        (proveedor.as_str(), determinista, locale.as_str()),
        ("i", false, "und-u-ks-level1")
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_las_columnas_unicas_o_buscadas_por_texto_usan_ci_ai(pool: PgPool) {
    let mut esperadas = columnas_de_texto_en_claves_unicas(&pool).await;
    esperadas.extend(
        COLUMNAS_BUSCADAS
            .iter()
            .map(|(tabla, columna)| ((*tabla).to_owned(), (*columna).to_owned())),
    );
    assert!(esperadas.contains(&("usuarios".to_owned(), "email".to_owned())));

    let con_ci_ai: BTreeSet<(String, String)> = columnas_pg(&pool)
        .await
        .into_iter()
        .filter(|c| c.collation == "ci_ai")
        .map(|c| (c.tabla, c.columna))
        .collect();
    assert_eq!(con_ci_ai, esperadas);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_dos_correos_que_solo_difieren_en_mayusculas_chocan_en_la_clave_unica(pool: PgPool) {
    let alta = "INSERT INTO usuarios (email, password_hash) VALUES ($1, 'x')";
    sqlx::query(alta)
        .bind("ana.lopez@tracker.mx")
        .execute(&pool)
        .await
        .unwrap();

    let error = sqlx::query(alta)
        .bind("Ana.Lopez@TRACKER.mx")
        .execute(&pool)
        .await
        .expect_err("el segundo correo debió chocar con uq_usuarios_email");
    let error = error.as_database_error().expect("error de la base");
    assert_eq!(error.code().as_deref(), Some("23505"));
    assert_eq!(error.constraint(), Some("uq_usuarios_email"));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_buscar_con_igual_o_like_ignora_mayusculas_y_acentos(pool: PgPool) {
    sqlx::query(
        "INSERT INTO clientes (nombre, slug) VALUES ('Logística Ñandú', 'logistica-nandu')",
    )
    .execute(&pool)
    .await
    .unwrap();

    let cuenta = |sql: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(sql)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    assert_eq!(
        cuenta("SELECT count(*) FROM clientes WHERE nombre = 'LOGISTICA NANDU'").await,
        1
    );
    assert_eq!(
        cuenta("SELECT count(*) FROM clientes WHERE nombre LIKE '%gistica ña%'").await,
        1
    );
    assert_eq!(
        cuenta("SELECT count(*) FROM clientes WHERE slug = 'LOGÍSTICA-ÑANDÚ'").await,
        1
    );
}
