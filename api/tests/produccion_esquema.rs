//! El esquema de PostgreSQL contra la estructura de producción
//! (specs/migracion-esquema-produccion, R4–R8).
//!
//! Carga `db/dev/produccion/estructura.sql` en una base vacía de MariaDB y
//! compara su `information_schema` con el `pg_catalog` de una base migrada,
//! solo en las tablas del catálogo del importador. Cada diferencia permitida
//! está en una lista con su motivo.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};

use comun::maria::{self, BaseMaria};
use comun::{
    ColumnaMaria, ColumnaPg, LlaveForanea, columnas_maria, columnas_pg, foraneas_maria,
    foraneas_pg, indices_maria, indices_pg, tablas_maria,
};
use sqlx::PgPool;
use tracker_api::importador::catalogo::TABLAS;

/// Lo que importa de la estructura de producción, ya filtrado a las tablas
/// del catálogo.
struct Produccion {
    tablas: BTreeSet<String>,
    columnas: Vec<ColumnaMaria>,
    unicas: Vec<comun::Indice>,
    foraneas: Vec<LlaveForanea>,
}

async fn produccion() -> Produccion {
    let base = BaseMaria::nueva(&[maria::PRODUCCION]).await;
    let mut conn = base.admin().await;
    let tablas: BTreeSet<String> = tablas_maria(&mut conn)
        .await
        .into_iter()
        .filter(|tabla| TABLAS.contains(&tabla.as_str()))
        .collect();
    let columnas = columnas_maria(&mut conn)
        .await
        .into_iter()
        .filter(|c| tablas.contains(&c.tabla))
        .collect();
    let unicas = indices_maria(&mut conn)
        .await
        .into_iter()
        .filter(|i| i.unico && tablas.contains(&i.tabla))
        .collect();
    let foraneas = foraneas_maria(&mut conn)
        .await
        .into_iter()
        .filter(|f| tablas.contains(&f.tabla) && tablas.contains(&f.referida))
        .collect();
    Produccion {
        tablas,
        columnas,
        unicas,
        foraneas,
    }
}

/// Las columnas de PostgreSQL por (tabla, columna).
async fn columnas_por_nombre(pool: &PgPool) -> BTreeMap<(String, String), ColumnaPg> {
    columnas_pg(pool)
        .await
        .into_iter()
        .map(|c| ((c.tabla.clone(), c.columna.clone()), c))
        .collect()
}

/// El `DEFAULT` sin la conversión de tipo que le agrega PostgreSQL
/// (`'x'::text` → `'x'`); `DEFAULT NULL` cuenta como no tener `DEFAULT`.
fn defecto(c: &ColumnaPg) -> Option<String> {
    let valor = c.defecto.as_deref()?;
    let valor = match valor.strip_prefix('\'') {
        Some(resto) => match resto.find('\'') {
            Some(fin) => format!("'{}'", &resto[..fin]),
            None => valor.to_owned(),
        },
        None => valor.split("::").next().unwrap_or(valor).to_owned(),
    };
    (valor != "NULL").then_some(valor)
}

// ── R4 ──────────────────────────────────────────────────────────────────

/// Las 7 columnas que producción tiene y `0001` no (el análisis, A.3–A.8):
/// tipo de PostgreSQL, si admite NULL y su `DEFAULT`.
const COLUMNAS_DE_PRODUCCION: &[(&str, &str, &str, bool, Option<&str>)] = &[
    (
        "usuario_tabs",
        "created_at",
        "timestamp with time zone",
        false,
        Some("now()"),
    ),
    ("despachos", "created_by", "bigint", true, None),
    (
        "despacho_origen_destino",
        "cliente_id",
        "bigint",
        true,
        None,
    ),
    (
        "despacho_origen_destino",
        "despacho_id",
        "bigint",
        true,
        None,
    ),
    (
        "informes_guardados",
        "created_at",
        "timestamp with time zone",
        false,
        Some("now()"),
    ),
    (
        "contactos",
        "departamento",
        "character varying(150)",
        true,
        None,
    ),
    (
        "migration_map",
        "migrated_at",
        "timestamp with time zone",
        true,
        Some("now()"),
    ),
];

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_las_columnas_de_produccion_existen_con_su_tipo_y_sus_restricciones(pool: PgPool) {
    let produccion = produccion().await;
    let pg = columnas_por_nombre(&pool).await;
    let mut errores = Vec::new();

    // Cada columna de producción existe en PostgreSQL.
    for c in &produccion.columnas {
        if !pg.contains_key(&(c.tabla.clone(), c.columna.clone())) {
            errores.push(format!("{}.{}: falta en PostgreSQL", c.tabla, c.columna));
        }
    }

    // Las 7 nuevas, con su tipo, NULL y DEFAULT.
    for (tabla, columna, tipo, nula, defecto_esperado) in COLUMNAS_DE_PRODUCCION {
        let Some(c) = pg.get(&((*tabla).to_owned(), (*columna).to_owned())) else {
            continue;
        };
        let real = (c.tipo.as_str(), c.nula, defecto(c));
        let esperado = (*tipo, *nula, defecto_esperado.map(str::to_owned));
        if real != esperado {
            errores.push(format!(
                "{tabla}.{columna}: {real:?} en vez de {esperado:?}"
            ));
        }
    }
    let nombre = pg.get(&("contactos".to_owned(), "nombre".to_owned()));
    if nombre.is_none_or(|c| c.nula) {
        errores.push("contactos.nombre: admite NULL; en producción es NOT NULL".to_owned());
    }

    // Sus restricciones, con el nombre de producción.
    let foraneas = foraneas_pg(&pool).await;
    for (nombre, tabla, columna, referida, al_borrar) in [
        (
            "fk_despachos_created_by",
            "despachos",
            "created_by",
            "usuarios",
            "SET NULL",
        ),
        (
            "fk_origen_destino_cliente",
            "despacho_origen_destino",
            "cliente_id",
            "clientes",
            "RESTRICT",
        ),
        (
            "fk_origen_destino_despacho",
            "despacho_origen_destino",
            "despacho_id",
            "despachos",
            "SET NULL",
        ),
    ] {
        let real = foraneas.iter().find(|f| f.nombre == nombre).map(|f| {
            (
                f.tabla.as_str(),
                f.columnas.as_str(),
                f.referida.as_str(),
                f.columnas_referidas.as_str(),
                f.al_borrar.as_str(),
            )
        });
        let esperada = (tabla, columna, referida, "id", al_borrar);
        if real != Some(esperada) {
            errores.push(format!("{nombre}: {real:?} en vez de {esperada:?}"));
        }
    }
    let unica = indices_pg(&pool)
        .await
        .into_iter()
        .find(|i| i.nombre == "uk_origen_destino_despacho_id")
        .map(|i| (i.tabla, i.columnas, i.unico));
    let esperada = (
        "despacho_origen_destino".to_owned(),
        "despacho_id".to_owned(),
        true,
    );
    if unica.as_ref() != Some(&esperada) {
        errores.push(format!(
            "uk_origen_destino_despacho_id: {unica:?} en vez de {esperada:?}"
        ));
    }

    assert!(
        produccion.tablas.len() >= 25,
        "la estructura de producción tiene {} tablas del catálogo",
        produccion.tablas.len()
    );
    assert!(errores.is_empty(), "{}", errores.join("\n"));
}

// ── R5 ──────────────────────────────────────────────────────────────────

/// Columnas cuyo tipo en PostgreSQL no sigue la regla de ancho, con su
/// motivo. Además, por regla: los `TINYINT(1)` son `boolean` (R14 b de
/// migracion-importador) y las columnas JSON son `jsonb` (R9).
const EXCEPCIONES_DE_ANCHO: &[(&str, &str, &str)] = &[
    (
        "numeros_emergencia_estado",
        "numero",
        "bigint en el origen; en varchar(50) cabe cualquier bigint",
    ),
    (
        "migration_map",
        "id",
        "bigint unsigned en el origen; PostgreSQL no tiene enteros sin signo. Es un \
         AUTO_INCREMENT: un valor de más de 2^63 - 1 da código 2 en el importador (R12 de \
         migracion-importador)",
    ),
    (
        "migration_map",
        "target_id",
        "bigint unsigned en el origen; guarda el id de otra tabla, que es int unsigned y \
         cabe en bigint. Un valor mayor da código 2 en el importador",
    ),
    (
        "usuarios",
        "role",
        "varchar(40) en el origen; en PostgreSQL queda como el enum usuarios_role del rol \
         legacy (admin, editor, lector). El rol de la app nueva vive aparte (vista \
         accesos_efectivos de migracion-auth-roles), y un valor fuera del enum da \
         enum_invalido, código 2, en el importador",
    ),
];

/// Rango de un entero de MariaDB (`int(10) unsigned`, `tinyint(3)`…).
fn rango_maria(tipo: &str) -> Option<(i128, i128)> {
    let sin_signo = tipo.contains("unsigned");
    let base = tipo.split(['(', ' ']).next()?;
    let bits = match base {
        "tinyint" => 8,
        "smallint" => 16,
        "mediumint" => 24,
        "int" | "integer" => 32,
        "bigint" => 64,
        _ => return None,
    };
    Some(if sin_signo {
        (0, (1i128 << bits) - 1)
    } else {
        (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1)
    })
}

/// Rango de un entero de PostgreSQL.
fn rango_pg(tipo: &str) -> Option<(i128, i128)> {
    let bits = match tipo {
        "smallint" => 16,
        "integer" => 32,
        "bigint" => 64,
        _ => return None,
    };
    Some((-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1))
}

/// Longitud de `varchar(n)` o `char(n)`; `tinytext` guarda 255 caracteres.
fn largo_maria(tipo: &str) -> Option<u32> {
    if tipo == "tinytext" {
        return Some(255);
    }
    let resto = tipo
        .strip_prefix("varchar(")
        .or_else(|| tipo.strip_prefix("char("))?;
    resto.trim_end_matches(')').parse().ok()
}

/// Longitud de `character varying(n)`, o `None` si no es varchar.
fn largo_pg(tipo: &str) -> Option<u32> {
    tipo.strip_prefix("character varying(")?
        .trim_end_matches(')')
        .parse()
        .ok()
}

/// Precisión y escala de `decimal(p,s)` o `numeric(p,s)`.
fn precision(tipo: &str, prefijo: &str) -> Option<(u32, u32)> {
    let (p, s) = tipo
        .strip_prefix(prefijo)?
        .trim_end_matches(')')
        .split_once(',')?;
    Some((p.trim().parse().ok()?, s.trim().parse().ok()?))
}

/// Qué le falta a la columna de PostgreSQL para guardar cualquier valor de la
/// de MariaDB, o `None` si cabe.
fn estrechez(
    origen: &ColumnaMaria,
    destino: &ColumnaPg,
    enums: &BTreeMap<String, Vec<String>>,
) -> Option<String> {
    let t = origen.tipo.as_str();
    let d = destino.tipo.as_str();
    let cabe = if origen.es_json {
        d == "jsonb"
    } else if t == "tinyint(1)" {
        d == "boolean"
    } else if let Some((min, max)) = rango_maria(t) {
        rango_pg(d).is_some_and(|(pmin, pmax)| pmin <= min && max <= pmax)
    } else if let Some((p, s)) = precision(t, "decimal(") {
        precision(d, "numeric(").is_some_and(|(dp, ds)| ds >= s && dp - ds >= p - s)
    } else if let Some(n) = largo_maria(t) {
        d == "text" || largo_pg(d).is_some_and(|m| m >= n)
    } else if matches!(t, "text" | "mediumtext" | "longtext") {
        d == "text"
    } else if let Some(valores) = t.strip_prefix("enum(") {
        let valores: Vec<&str> = valores
            .trim_end_matches(')')
            .split(',')
            .map(|v| v.trim_matches('\''))
            .collect();
        let mas_largo = valores.iter().map(|v| v.chars().count()).max().unwrap_or(0);
        d == "text"
            || largo_pg(d).is_some_and(|m| m as usize >= mas_largo)
            || enums
                .get(d)
                .is_some_and(|de_pg| valores.iter().all(|v| de_pg.iter().any(|p| p == v)))
    } else if matches!(t, "datetime" | "timestamp") {
        d == "timestamp with time zone"
    } else if t == "date" {
        d == "date"
    } else {
        return Some(format!("tipo de MariaDB sin regla: {t}"));
    };
    (!cabe).then(|| format!("{t} no cabe en {d}"))
}

/// Los valores de cada enum de PostgreSQL.
async fn enums_pg(pool: &PgPool) -> BTreeMap<String, Vec<String>> {
    let filas: Vec<(String, String)> = sqlx::query_as(
        "SELECT t.typname::text, e.enumlabel::text FROM pg_enum e \
           JOIN pg_type t ON t.oid = e.enumtypid ORDER BY t.typname, e.enumsortorder",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let mut enums: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (tipo, valor) in filas {
        enums.entry(tipo).or_default().push(valor);
    }
    enums
}

#[test]
fn r5_la_regla_de_ancho_distingue_lo_que_cabe_de_lo_que_no() {
    let origen = |tipo: &str| ColumnaMaria {
        tabla: "t".to_owned(),
        columna: "c".to_owned(),
        tipo: tipo.to_owned(),
        nula: true,
        defecto: None,
        extra: String::new(),
        es_json: false,
    };
    let destino = |tipo: &str| ColumnaPg {
        tabla: "t".to_owned(),
        columna: "c".to_owned(),
        tipo: tipo.to_owned(),
        nula: true,
        identidad: String::new(),
        defecto: None,
        collation: String::new(),
    };
    let enums = BTreeMap::from([("t_c".to_owned(), vec!["a".to_owned(), "bb".to_owned()])]);
    let casos = [
        ("varchar(160)", "character varying(160)", true),
        ("varchar(160)", "character varying(150)", false),
        ("varchar(160)", "text", true),
        ("text", "character varying(10000)", false),
        ("longtext", "text", true),
        ("int(10) unsigned", "bigint", true),
        ("int(10) unsigned", "integer", false),
        ("int(11)", "smallint", false),
        ("int(11)", "integer", true),
        ("tinyint(3) unsigned", "smallint", true),
        ("bigint(20) unsigned", "bigint", false),
        ("tinyint(1)", "boolean", true),
        ("decimal(5,2)", "numeric(5,2)", true),
        ("decimal(5,2)", "numeric(4,2)", false),
        ("enum('a','bb')", "t_c", true),
        ("enum('a','bb','ccc')", "t_c", false),
        ("enum('a','bb')", "character varying(2)", true),
        ("datetime", "timestamp with time zone", true),
        ("date", "date", true),
    ];
    for (maria, pg, cabe) in casos {
        let resultado = estrechez(&origen(maria), &destino(pg), &enums);
        assert_eq!(resultado.is_none(), cabe, "{maria} en {pg}: {resultado:?}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_ninguna_columna_es_mas_estrecha_que_en_produccion(pool: PgPool) {
    let produccion = produccion().await;
    let pg = columnas_por_nombre(&pool).await;
    let enums = enums_pg(&pool).await;

    let mut errores = Vec::new();
    for c in &produccion.columnas {
        let excepcion = EXCEPCIONES_DE_ANCHO
            .iter()
            .any(|(tabla, columna, _)| *tabla == c.tabla && *columna == c.columna);
        let Some(destino) = pg.get(&(c.tabla.clone(), c.columna.clone())) else {
            continue; // R4
        };
        if excepcion {
            continue;
        }
        if let Some(motivo) = estrechez(c, destino, &enums) {
            errores.push(format!("{}.{}: {motivo}", c.tabla, c.columna));
        }
    }
    // Las que se ensanchan conservan su collation.
    for (tabla, columna) in [
        ("clientes", "slug"),
        ("unidades", "economico"),
        ("unidades", "placas"),
        ("despacho_origen_destino", "unidad"),
    ] {
        let collation = pg
            .get(&(tabla.to_owned(), columna.to_owned()))
            .map(|c| c.collation.as_str());
        if collation != Some("ci_ai") {
            errores.push(format!(
                "{tabla}.{columna}: collation {collation:?}, no ci_ai"
            ));
        }
    }
    assert!(errores.is_empty(), "{}", errores.join("\n"));
}

// ── R6 ──────────────────────────────────────────────────────────────────

/// Columnas que PostgreSQL tiene y producción no, en tablas que producción
/// sí tiene (pregunta 4 de la spec): vienen de 01_schema.sql y quedan NULL
/// sin `DEFAULT` hasta migracion-limpieza, para que al importar producción
/// no lleven un valor inventado.
const SOLO_EN_POSTGRES: &[(&str, &str)] = &[
    ("contactos", "activo"),
    ("contactos", "correo"),
    ("contactos", "created_at"),
    ("contactos", "notas"),
    ("contactos", "telefono"),
    // De una migración del repo que producción todavía no aplicó.
    ("despacho_origen_destino", "lugar_carga"),
    ("despacho_origen_destino", "created_at"),
    ("migration_map", "created_at"),
    ("migration_map", "updated_at"),
    ("seguimiento_incidencias", "created_at"),
];

/// Columnas propias de la app nueva, que el importador no busca en el origen:
/// llevan el DEFAULT que describe a una fila importada (0012).
const NATIVAS: &[(&str, &str)] = &[("usuarios", "origen")];

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_las_columnas_que_produccion_no_tiene_admiten_null_sin_default(pool: PgPool) {
    let produccion = produccion().await;
    let de_produccion: BTreeSet<(&str, &str)> = produccion
        .columnas
        .iter()
        .map(|c| (c.tabla.as_str(), c.columna.as_str()))
        .collect();
    let pg = columnas_por_nombre(&pool).await;

    let solo_en_pg: BTreeSet<(&str, &str)> = pg
        .keys()
        .map(|(tabla, columna)| (tabla.as_str(), columna.as_str()))
        .filter(|(tabla, _)| produccion.tablas.contains(*tabla))
        .filter(|columna| !de_produccion.contains(columna) && !NATIVAS.contains(columna))
        .collect();
    assert_eq!(
        solo_en_pg,
        SOLO_EN_POSTGRES.iter().copied().collect(),
        "columnas de PostgreSQL que producción no tiene"
    );

    let errores: Vec<String> = solo_en_pg
        .iter()
        .filter_map(|(tabla, columna)| {
            let c = &pg[&((*tabla).to_owned(), (*columna).to_owned())];
            (!c.nula || defecto(c).is_some()).then(|| {
                format!(
                    "{tabla}.{columna}: admite NULL = {}, DEFAULT {:?}",
                    c.nula,
                    defecto(c)
                )
            })
        })
        .collect();
    assert!(errores.is_empty(), "{}", errores.join("\n"));
}

// ── R7 ──────────────────────────────────────────────────────────────────

/// Únicas parciales de PostgreSQL que en producción son completas:
/// (tabla, columnas, predicado, motivo).
const UNICAS_PARCIALES: &[(&str, &str, &str, &str)] = &[(
    "operadores",
    "cliente_id,nombre",
    "activo",
    "pregunta 3: el nombre de operador es único solo entre los activos, como valida el PHP; \
     así se puede reutilizar el de un operador borrado",
)];

/// Únicas que producción tiene repetidas y PostgreSQL una sola vez:
/// (tabla, columnas, motivo).
const UNICAS_REPETIDAS: &[(&str, &str, &str)] = &[(
    "tramos_catalogo",
    "cliente_id,firma_ruta",
    "uniq_firma_cliente y unique_tramos_catalogo_firma son idénticas en producción",
)];

/// Una única de PostgreSQL: tabla, columnas en orden alfabético, predicado
/// (si es parcial) y si es sobre expresiones.
struct UnicaPg {
    tabla: String,
    nombre: String,
    columnas: String,
    predicado: Option<String>,
    de_expresion: bool,
}

/// (tabla, índice, columnas, predicado, sobre expresiones)
type FilaUnica = (String, String, Option<String>, Option<String>, bool);

async fn unicas_pg(pool: &PgPool) -> Vec<UnicaPg> {
    let filas: Vec<FilaUnica> = sqlx::query_as(
        "SELECT t.relname::text, i.relname::text, \
                (SELECT string_agg(a.attname::text, ',' ORDER BY a.attname::text) \
                   FROM unnest(x.indkey::int2[]) AS k(attnum) \
                   JOIN pg_attribute a ON a.attrelid = x.indrelid AND a.attnum = k.attnum), \
                pg_get_expr(x.indpred, x.indrelid), x.indexprs IS NOT NULL \
           FROM pg_index x \
           JOIN pg_class i ON i.oid = x.indexrelid \
           JOIN pg_class t ON t.oid = x.indrelid \
           JOIN pg_namespace n ON n.oid = t.relnamespace \
          WHERE n.nspname = 'public' AND x.indisunique AND NOT x.indisprimary",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    filas
        .into_iter()
        .map(
            |(tabla, nombre, columnas, predicado, de_expresion)| UnicaPg {
                tabla,
                nombre,
                columnas: columnas.unwrap_or_default(),
                predicado,
                de_expresion,
            },
        )
        .collect()
}

/// Las columnas en orden alfabético: una única no depende del orden.
fn ordenadas(columnas: &str) -> String {
    let mut lista: Vec<&str> = columnas.split(',').collect();
    lista.sort_unstable();
    lista.join(",")
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_las_mismas_unicas_que_produccion_con_el_texto_en_ci_ai(pool: PgPool) {
    let produccion = produccion().await;

    let mut en_produccion: BTreeMap<(String, String), usize> = BTreeMap::new();
    for unica in &produccion.unicas {
        *en_produccion
            .entry((unica.tabla.clone(), ordenadas(&unica.columnas)))
            .or_default() += 1;
    }
    for (tabla, columnas, _) in UNICAS_REPETIDAS {
        let clave = ((*tabla).to_owned(), ordenadas(columnas));
        assert_eq!(
            en_produccion.insert(clave, 1),
            Some(2),
            "{tabla} ({columnas}) ya no está repetida en producción"
        );
    }

    let unicas = unicas_pg(&pool).await;
    let mut en_pg: BTreeMap<(String, String), usize> = BTreeMap::new();
    for unica in unicas
        .iter()
        .filter(|u| produccion.tablas.contains(&u.tabla))
    {
        let permitida = UNICAS_PARCIALES
            .iter()
            .any(|(tabla, columnas, predicado, _)| {
                *tabla == unica.tabla
                    && ordenadas(columnas) == unica.columnas
                    && unica.predicado.as_deref() == Some(*predicado)
            });
        let mut columnas = unica.columnas.clone();
        if unica.de_expresion {
            columnas.push_str(" (sobre expresiones)");
        }
        if let Some(predicado) = unica.predicado.as_deref().filter(|_| !permitida) {
            columnas.push_str(&format!(" WHERE {predicado}"));
        }
        *en_pg.entry((unica.tabla.clone(), columnas)).or_default() += 1;
    }

    let mut errores = Vec::new();
    for (clave, cuantas) in &en_produccion {
        if en_pg.get(clave) != Some(cuantas) {
            errores.push(format!("falta en PostgreSQL: {clave:?} ×{cuantas}"));
        }
    }
    for (clave, cuantas) in &en_pg {
        if en_produccion.get(clave) != Some(cuantas) {
            errores.push(format!("producción no la tiene: {clave:?} ×{cuantas}"));
        }
    }

    // Toda columna de texto de esas únicas usa ci_ai.
    let pg = columnas_por_nombre(&pool).await;
    for unica in unicas
        .iter()
        .filter(|u| produccion.tablas.contains(&u.tabla))
    {
        for columna in unica.columnas.split(',') {
            let c = &pg[&(unica.tabla.clone(), columna.to_owned())];
            let es_texto = c.tipo.starts_with("character varying") || c.tipo == "text";
            if es_texto && c.collation != "ci_ai" {
                errores.push(format!(
                    "{}: {}.{columna} no usa ci_ai",
                    unica.nombre, unica.tabla
                ));
            }
        }
    }
    assert!(errores.is_empty(), "{}", errores.join("\n"));
}

// ── R8 ──────────────────────────────────────────────────────────────────

/// Claves foráneas de PostgreSQL que producción no tiene, con su motivo. En
/// el análisis (D) ninguna tiene huérfanas en producción.
const FORANEAS_SOLO_EN_POSTGRES: &[(&str, &str)] = &[
    (
        "fk_unidades_operador",
        "la pidió el leader en migracion-preparacion (db/migrations/README.md); en producción \
         unidades.operador_id no tiene FK",
    ),
    (
        "fk_directorio_monitoreo_cliente",
        "viene de 01_schema.sql; en producción directorio_monitoreo.cliente_id es int con \
         signo y no tiene FK",
    ),
];

/// Una FK sin su nombre: tabla, columnas, tabla referida, sus columnas y
/// `ON DELETE`. Algunas se llaman distinto en producción, y renombrarlas no
/// cambia nada.
fn sin_nombre(f: &LlaveForanea) -> (String, String, String, String, String) {
    (
        f.tabla.clone(),
        f.columnas.clone(),
        f.referida.clone(),
        f.columnas_referidas.clone(),
        f.al_borrar.clone(),
    )
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_las_mismas_foraneas_que_produccion_con_su_on_delete(pool: PgPool) {
    let produccion = produccion().await;
    let en_produccion: BTreeSet<_> = produccion.foraneas.iter().map(sin_nombre).collect();
    assert_eq!(
        en_produccion.len(),
        produccion.foraneas.len(),
        "producción tiene dos FK iguales"
    );

    let de_pg: Vec<LlaveForanea> = foraneas_pg(&pool)
        .await
        .into_iter()
        .filter(|f| produccion.tablas.contains(&f.tabla))
        .collect();
    for (nombre, _) in FORANEAS_SOLO_EN_POSTGRES {
        assert!(
            de_pg.iter().any(|f| f.nombre == *nombre),
            "{nombre} ya no existe: sácala de la lista"
        );
    }
    let en_pg: BTreeSet<_> = de_pg
        .iter()
        .filter(|f| {
            !FORANEAS_SOLO_EN_POSTGRES
                .iter()
                .any(|(nombre, _)| *nombre == f.nombre)
        })
        .map(sin_nombre)
        .collect();

    let mut errores: Vec<String> = en_produccion
        .difference(&en_pg)
        .map(|f| format!("falta en PostgreSQL: {f:?}"))
        .collect();
    errores.extend(
        en_pg
            .difference(&en_produccion)
            .map(|f| format!("producción no la tiene: {f:?}")),
    );
    assert!(errores.is_empty(), "{}", errores.join("\n"));
}
