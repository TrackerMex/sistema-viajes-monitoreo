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
    ColumnaMaria, ColumnaPg, columnas_maria, columnas_pg, foraneas_pg, indices_pg, tablas_maria,
};
use sqlx::PgPool;
use tracker_api::importador::catalogo::TABLAS;

/// Lo que importa de la estructura de producción, ya filtrado a las tablas
/// del catálogo.
struct Produccion {
    tablas: BTreeSet<String>,
    columnas: Vec<ColumnaMaria>,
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
    Produccion { tablas, columnas }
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
