//! Lectura de la MariaDB legacy (R4): una conexión, una transacción de solo
//! lectura con snapshot consistente y la sesión en `-06:00`.
//!
//! Todo lo que lee la corrida (esquema, filas, huérfanas, conteos y huellas)
//! sale de esa misma vista. Basta una cuenta con solo `SELECT`. Las consultas
//! se arman en tiempo de ejecución con nombres que vienen de los catálogos
//! (`information_schema` y `pg_catalog`), nunca con valores: los valores van
//! como parámetros.

use std::collections::BTreeMap;

use sqlx::{AssertSqlSafe, MySqlConnection};

/// Columna de una tabla del origen.
#[derive(Debug, Clone)]
pub struct ColumnaOrigen {
    pub nombre: String,
    /// `data_type` de `information_schema.columns` (`datetime`, `int`…).
    pub tipo: String,
}

/// Tabla del origen, con sus columnas en orden.
#[derive(Debug, Clone)]
pub struct TablaOrigen {
    pub columnas: Vec<ColumnaOrigen>,
    /// `AUTO_INCREMENT` de `information_schema.tables` (R10).
    pub auto_increment: Option<i64>,
}

impl TablaOrigen {
    pub fn tiene(&self, columna: &str) -> bool {
        self.columnas.iter().any(|c| c.nombre == columna)
    }
}

pub type EsquemaOrigen = BTreeMap<String, TablaOrigen>;

/// Prepara la sesión y abre el snapshot. Devuelve la marca: la hora de
/// MariaDB dentro del snapshot, en `-06:00` (`AAAA-MM-DD HH:MM:SS`).
pub async fn abrir_snapshot(conn: &mut MySqlConnection) -> Result<String, sqlx::Error> {
    // El mismo SET que hace el PHP (legacy/bitacora/src/db/db.php:58 y
    // legacy/planificador/src/db.php:30). Protocolo de texto: START
    // TRANSACTION no se puede preparar.
    sqlx::raw_sql(
        "SET NAMES utf8mb4; \
         SET time_zone = '-06:00'; \
         START TRANSACTION WITH CONSISTENT SNAPSHOT, READ ONLY;",
    )
    .execute(&mut *conn)
    .await?;
    sqlx::query_scalar("SELECT CAST(NOW() AS CHAR)")
        .fetch_one(&mut *conn)
        .await
}

/// Tablas y columnas del origen (`information_schema` de la base de la URL).
pub async fn leer_esquema(conn: &mut MySqlConnection) -> Result<EsquemaOrigen, sqlx::Error> {
    let tablas: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT CAST(table_name AS CHAR), CAST(auto_increment AS CHAR) \
           FROM information_schema.tables \
          WHERE table_schema = DATABASE() AND table_type = 'BASE TABLE'",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut esquema: EsquemaOrigen = tablas
        .into_iter()
        .map(|(tabla, auto_increment)| {
            let tabla_origen = TablaOrigen {
                columnas: Vec::new(),
                auto_increment: auto_increment.and_then(|n| n.parse().ok()),
            };
            (tabla, tabla_origen)
        })
        .collect();

    let columnas: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT CAST(table_name AS CHAR), CAST(column_name AS CHAR), \
                CAST(LOWER(data_type) AS CHAR) \
           FROM information_schema.columns \
          WHERE table_schema = DATABASE() \
          ORDER BY table_name, ordinal_position",
    )
    .fetch_all(&mut *conn)
    .await?;
    for (tabla, nombre, tipo) in columnas {
        if let Some(t) = esquema.get_mut(&tabla) {
            t.columnas.push(ColumnaOrigen { nombre, tipo });
        }
    }
    Ok(esquema)
}

/// Identificador de MariaDB entre comillas invertidas.
pub fn ident(nombre: &str) -> String {
    format!("`{}`", nombre.replace('`', "``"))
}

/// `SELECT` de las filas de una tabla, todas las columnas como texto y en
/// orden de clave primaria. Con `con_ventana`, solo las de `updated_at` igual
/// o posterior al primer parámetro (hora `-06:00` del origen, R20).
pub fn sql_filas(tabla: &str, columnas: &[&str], primaria: &[&str], con_ventana: bool) -> String {
    let lista = columnas
        .iter()
        .map(|c| format!("CAST({} AS CHAR)", ident(c)))
        .collect::<Vec<_>>()
        .join(", ");
    let filtro = if con_ventana {
        format!(" WHERE {} >= ?", ident(super::catalogo::COLUMNA_SONDEO))
    } else {
        String::new()
    };
    let orden = primaria
        .iter()
        .map(|c| ident(c))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "SELECT {lista} FROM {}{filtro} ORDER BY {orden}",
        ident(tabla)
    )
}

/// Una página de [`sql_filas`]: con `con_cursor`, solo las filas posteriores a
/// la clave primaria de la última fila leída (`(a > ?) OR (a = ? AND b > ?)`,
/// los parámetros van después del de la ventana), y como mucho `limite`.
pub fn sql_pagina(
    tabla: &str,
    columnas: &[&str],
    primaria: &[&str],
    con_ventana: bool,
    con_cursor: bool,
    limite: usize,
) -> String {
    let mut sql = sql_filas(tabla, columnas, primaria, con_ventana);
    let orden = sql.rfind(" ORDER BY ").unwrap_or(sql.len());
    let resto = sql.split_off(orden);
    if con_cursor {
        let niveles = (0..primaria.len())
            .map(|nivel| {
                primaria[..=nivel]
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        let operador = if i == nivel { ">" } else { "=" };
                        format!("{} {operador} ?", ident(c))
                    })
                    .collect::<Vec<_>>()
                    .join(" AND ")
            })
            .map(|nivel| format!("({nivel})"))
            .collect::<Vec<_>>()
            .join(" OR ");
        let enlace = if con_ventana { " AND " } else { " WHERE " };
        sql.push_str(&format!("{enlace}({niveles})"));
    }
    format!("{sql}{resto} LIMIT {limite}")
}

/// Un valor de clave como literal de MariaDB: un entero tal cual si la
/// columna es entera, y lo demás como cadena en hexadecimal, que no puede
/// salirse de la cadena.
pub fn literal(valor: &str, entero: bool) -> String {
    if entero && valor.parse::<i128>().is_ok() {
        return valor.to_owned();
    }
    let hex: String = valor.bytes().map(|b| format!("{b:02X}")).collect();
    format!("CONVERT(X'{hex}' USING utf8mb4)")
}

/// `alias.a IN (1, 2)`, o `(alias.a, alias.b) IN ((1, 'x'), …)` si la clave
/// es compuesta, sobre `claves` (con `negado`, `NOT IN`). `enteras` dice, por
/// columna de la clave, si es entera (ver [`literal`]). Sin claves, `TRUE` o
/// `FALSE`, según lo que daría la lista vacía.
pub fn en_claves<'a>(
    alias: &str,
    primaria: &[&str],
    enteras: &[bool],
    claves: impl IntoIterator<Item = &'a Vec<String>>,
    negado: bool,
) -> String {
    let tupla = |partes: Vec<String>| {
        if partes.len() == 1 {
            partes.concat()
        } else {
            format!("({})", partes.join(", "))
        }
    };
    let lista: Vec<String> = claves
        .into_iter()
        .map(|clave| {
            tupla(
                clave
                    .iter()
                    .zip(enteras)
                    .map(|(valor, &entero)| literal(valor, entero))
                    .collect(),
            )
        })
        .collect();
    if lista.is_empty() {
        return if negado { "TRUE" } else { "FALSE" }.to_owned();
    }
    let columnas = tupla(
        primaria
            .iter()
            .map(|c| format!("{alias}.{}", ident(c)))
            .collect(),
    );
    let operador = if negado { "NOT IN" } else { "IN" };
    format!("{columnas} {operador} ({})", lista.join(", "))
}

/// Las claves primarias de `filas`, que traen en sus primeras `n` columnas
/// la clave como texto.
fn claves_de(filas: &[sqlx::mysql::MySqlRow], n: usize) -> Result<Vec<Vec<String>>, sqlx::Error> {
    filas
        .iter()
        .map(|fila| {
            (0..n)
                .map(|i| {
                    sqlx::Row::try_get::<Option<String>, _>(fila, i).map(Option::unwrap_or_default)
                })
                .collect()
        })
        .collect()
}

/// Claves primarias de las filas de `hija` que apuntan, por `columnas`, a
/// una fila de `padre` (por `referidas`) que cumple `filtro_padre`, una
/// condición sobre el alias `p` (migracion-esquema-produccion, R10).
pub async fn dependientes(
    conn: &mut MySqlConnection,
    hija: &str,
    primaria: &[&str],
    columnas: &[&str],
    padre: &str,
    referidas: &[&str],
    filtro_padre: &str,
) -> Result<Vec<Vec<String>>, sqlx::Error> {
    let claves = primaria
        .iter()
        .map(|c| format!("CAST(h.{} AS CHAR)", ident(c)))
        .collect::<Vec<_>>()
        .join(", ");
    let union = columnas
        .iter()
        .zip(referidas)
        .map(|(c, r)| format!("p.{} = h.{}", ident(r), ident(c)))
        .collect::<Vec<_>>()
        .join(" AND ");
    let sql = format!(
        "SELECT {claves} FROM {} h JOIN {} p ON {union} WHERE {filtro_padre}",
        ident(hija),
        ident(padre)
    );
    let filas: Vec<sqlx::mysql::MySqlRow> = sqlx::query(AssertSqlSafe(sql))
        .fetch_all(&mut *conn)
        .await?;
    claves_de(&filas, primaria.len())
}

/// Claves primarias (cada una como lista de textos) de las filas de `hija`
/// cuya FK no encuentra a su padre. Sin padre en el origen, toda fila con la
/// FK llena es huérfana.
pub async fn huerfanas(
    conn: &mut MySqlConnection,
    hija: &str,
    primaria: &[&str],
    columnas: &[&str],
    padre: Option<(&str, &[&str])>,
) -> Result<Vec<Vec<String>>, sqlx::Error> {
    let claves = primaria
        .iter()
        .map(|c| format!("CAST(h.{} AS CHAR)", ident(c)))
        .collect::<Vec<_>>()
        .join(", ");
    let llenas = columnas
        .iter()
        .map(|c| format!("h.{} IS NOT NULL", ident(c)))
        .collect::<Vec<_>>()
        .join(" AND ");
    let sin_padre = match padre {
        None => String::new(),
        Some((padre, referidas)) => {
            let union = columnas
                .iter()
                .zip(referidas)
                .map(|(c, r)| format!("p.{} = h.{}", ident(r), ident(c)))
                .collect::<Vec<_>>()
                .join(" AND ");
            format!(
                " AND NOT EXISTS (SELECT 1 FROM {} p WHERE {union})",
                ident(padre)
            )
        }
    };
    let sql = format!(
        "SELECT {claves} FROM {} h WHERE {llenas}{sin_padre}",
        ident(hija)
    );
    let filas: Vec<sqlx::mysql::MySqlRow> = sqlx::query(AssertSqlSafe(sql))
        .fetch_all(&mut *conn)
        .await?;
    claves_de(&filas, primaria.len())
}
