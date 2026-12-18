//! Conteos y huellas por tabla (R16), calculados dentro de cada base: la
//! verificación no transfiere filas (specs/migracion-importador/design.md,
//! «Huella y verificación»).
//!
//! - Por fila: MD5 del texto canónico de sus columnas, unidas con U+001F;
//!   NULL lleva la marca U+001E.
//! - Por tabla: `COUNT(*)` y la suma de los primeros 60 bits (15 dígitos
//!   hexadecimales) de cada MD5, que no depende del orden. Las dos bases dan
//!   un decimal exacto que se compara como texto.
//! - El lado de MariaDB aplica las correcciones de R14: una corrección
//!   documentada no descuadra la huella y una no documentada sí.
//! - Y no cuenta las filas omitidas (R10 de migracion-esquema-produccion): ni
//!   en el conteo y la huella de su tabla, ni como padre en la corrección (d).
//! - Las columnas JSON se comparan aparte, como valores ya interpretados:
//!   MariaDB y PostgreSQL escriben el mismo JSON con distinto texto.

use std::collections::BTreeMap;

use sqlx::{AssertSqlSafe, MySqlConnection, PgConnection, Row};

use super::conversion::TipoDestino;
use super::destino::{self, ident as ident_pg};
use super::origen::{self, ident as ident_maria};
use super::plan::{ColumnaPlan, Plan, TablaPlan};
use super::reporte::Reporte;
use super::{Modo, Omitidas};

/// Texto canónico de una columna en MariaDB (sesión en `-06:00`), o `None`
/// si es JSON.
fn expr_maria(columna: &ColumnaPlan, plan: &Plan, omitidas: &Omitidas) -> Option<String> {
    let c = format!("t.{}", ident_maria(&columna.nombre));
    let expr = match &columna.tipo {
        TipoDestino::Json => return None,
        // R14 b.
        TipoDestino::Booleano => {
            format!("CASE WHEN {c} IS NULL THEN NULL WHEN {c} <> 0 THEN '1' ELSE '0' END")
        }
        // R14 c: DATE_ADD de 0 da NULL con una fecha cero o inválida.
        TipoDestino::Fecha => format!(
            "IF(YEAR(DATE_ADD({c}, INTERVAL 0 DAY)) >= 1, \
                DATE_FORMAT(DATE_ADD({c}, INTERVAL 0 DAY), '%Y-%m-%d'), NULL)"
        ),
        // Segundos UTC: el texto en -06:00 más 6 horas (R8).
        TipoDestino::Instante => format!(
            "IF(YEAR(DATE_ADD({c}, INTERVAL 0 SECOND)) >= 1, \
                CAST(TIMESTAMPDIFF(SECOND, '1970-01-01 00:00:00', {c}) + 21600 AS CHAR), NULL)"
        ),
        // R14 a.
        TipoDestino::Texto { ci_ai: true, .. } => format!("TRIM(TRAILING ' ' FROM {c})"),
        TipoDestino::Texto { ci_ai: false, .. } => c.clone(),
        TipoDestino::Entero { .. } | TipoDestino::Decimal { .. } | TipoDestino::Enum(_) => {
            format!("CAST({c} AS CHAR)")
        }
    };
    // R14 d: la huérfana de una FK SET NULL cuenta como NULL, y también la
    // fila que apunta así a una omitida (R10).
    Some(match &columna.padre_con_nulo {
        None => expr,
        Some(padre) if !padre.en_origen => "CAST(NULL AS CHAR)".to_owned(),
        Some(padre) => {
            let sin_omitidas = match (plan.tabla(&padre.tabla), omitidas.get(&padre.tabla)) {
                (Some(tabla), Some(claves)) if !claves.is_empty() => {
                    format!(" AND {}", tabla.filtro_claves("p", claves, true))
                }
                _ => String::new(),
            };
            format!(
                "IF({c} IS NULL OR EXISTS (SELECT 1 FROM {} p WHERE p.{} = {c}{sin_omitidas}), \
                    {expr}, NULL)",
                ident_maria(&padre.tabla),
                ident_maria(&padre.columna)
            )
        }
    })
}

/// ` WHERE <sin las filas omitidas>` de la tabla, o nada si no tiene.
fn sin_omitidas(tabla: &TablaPlan, omitidas: &Omitidas) -> String {
    match omitidas.get(&tabla.nombre) {
        Some(claves) if !claves.is_empty() => {
            format!(" WHERE {}", tabla.filtro_claves("t", claves, true))
        }
        _ => String::new(),
    }
}

/// Texto canónico de una columna en PostgreSQL, o `None` si es JSON.
fn expr_pg(columna: &ColumnaPlan) -> Option<String> {
    let c = format!("t.{}", ident_pg(&columna.nombre));
    Some(match &columna.tipo {
        TipoDestino::Json => return None,
        TipoDestino::Booleano => {
            format!("CASE WHEN {c} IS NULL THEN NULL WHEN {c} THEN '1' ELSE '0' END")
        }
        TipoDestino::Fecha => format!("to_char({c}, 'YYYY-MM-DD')"),
        TipoDestino::Instante => format!("trunc(extract(epoch FROM {c}))::bigint::text"),
        TipoDestino::Texto { .. } | TipoDestino::Enum(_) => format!("({c}::text COLLATE \"C\")"),
        TipoDestino::Entero { .. } | TipoDestino::Decimal { .. } => format!("{c}::text"),
    })
}

/// La fila canónica de MariaDB, como bytes (sin mezcla de collations).
fn fila_maria(tabla: &TablaPlan, plan: &Plan, omitidas: &Omitidas) -> String {
    let partes = tabla
        .columnas
        .iter()
        .filter_map(|c| expr_maria(c, plan, omitidas))
        .map(|e| format!("COALESCE(CAST({e} AS BINARY), CHAR(30))"))
        .collect::<Vec<_>>()
        .join(", ");
    // Sin columnas en común (tabla ausente del origen, R6) solo cuenta el conteo.
    if partes.is_empty() {
        return "''".to_owned();
    }
    format!("CONCAT_WS(CHAR(31), {partes})")
}

fn fila_pg(tabla: &TablaPlan) -> String {
    let partes = tabla
        .columnas
        .iter()
        .filter_map(expr_pg)
        .map(|e| format!("COALESCE({e}, chr(30))"))
        .collect::<Vec<_>>()
        .join(", ");
    if partes.is_empty() {
        return "''".to_owned();
    }
    format!("concat_ws(chr(31), {partes})")
}

/// (filas, suma) de la tabla en el snapshot de MariaDB, sin sus filas
/// omitidas.
pub async fn huella_maria(
    conn: &mut MySqlConnection,
    tabla: &TablaPlan,
    plan: &Plan,
    omitidas: &Omitidas,
) -> Result<(i64, String), sqlx::Error> {
    if !tabla.en_origen {
        return Ok((0, "0".to_owned()));
    }
    let sql = format!(
        "SELECT COUNT(*), CAST(COALESCE(SUM(CAST(CONV(LEFT(MD5({}), 15), 16, 10) AS UNSIGNED)), 0) \
                AS CHAR) FROM {} t{}",
        fila_maria(tabla, plan, omitidas),
        ident_maria(&tabla.nombre),
        sin_omitidas(tabla, omitidas)
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .fetch_one(&mut *conn)
        .await
}

/// (filas, suma) de la tabla en PostgreSQL, dentro de la transacción.
pub async fn huella_pg(
    conn: &mut PgConnection,
    tabla: &TablaPlan,
) -> Result<(i64, String), sqlx::Error> {
    let sql = format!(
        "SELECT count(*), COALESCE(sum(('x' || left(md5({}), 15))::bit(60)::bigint), 0)::text \
           FROM public.{} t",
        fila_pg(tabla),
        ident_pg(&tabla.nombre)
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .fetch_one(&mut *conn)
        .await
}

type ValoresJson = BTreeMap<Vec<String>, Vec<Option<serde_json::Value>>>;

fn interpretar(texto: Option<String>) -> Option<serde_json::Value> {
    texto.map(|t| serde_json::from_str(&t).unwrap_or(serde_json::Value::String(t)))
}

/// Las columnas JSON de la tabla, por clave primaria, en las dos bases (en
/// MariaDB, sin las filas omitidas).
async fn json_de(
    maria: &mut MySqlConnection,
    pg: &mut PgConnection,
    tabla: &TablaPlan,
    omitidas: &Omitidas,
) -> Result<Option<(ValoresJson, ValoresJson)>, sqlx::Error> {
    let json: Vec<&str> = tabla
        .columnas
        .iter()
        .filter(|c| c.tipo == TipoDestino::Json)
        .map(|c| c.nombre.as_str())
        .collect();
    if json.is_empty() {
        return Ok(None);
    }
    let primaria = tabla.primaria();
    let n = primaria.len();
    let todas: Vec<&str> = primaria.iter().chain(&json).copied().collect();

    let mut de_maria = ValoresJson::new();
    if tabla.en_origen {
        let sql = origen::sql_filas(&tabla.nombre, &todas, &primaria, false);
        for fila in sqlx::query(AssertSqlSafe(sql))
            .fetch_all(&mut *maria)
            .await?
        {
            let valores: Vec<Option<String>> = (0..todas.len())
                .map(|i| fila.try_get(i))
                .collect::<Result<_, _>>()?;
            let (clave, resto) = valores.split_at(n);
            let clave: Vec<String> = clave
                .iter()
                .map(|v| v.clone().unwrap_or_default())
                .collect();
            if omitidas
                .get(&tabla.nombre)
                .is_some_and(|o| o.contains(&clave))
            {
                continue;
            }
            de_maria.insert(clave, resto.iter().cloned().map(interpretar).collect());
        }
    }

    let sql = format!(
        "SELECT {} FROM public.{}",
        todas
            .iter()
            .map(|c| format!("{}::text", ident_pg(c)))
            .collect::<Vec<_>>()
            .join(", "),
        ident_pg(&tabla.nombre)
    );
    let mut de_pg = ValoresJson::new();
    for fila in sqlx::query(AssertSqlSafe(sql)).fetch_all(&mut *pg).await? {
        let valores = destino::textos(&fila, todas.len())?;
        let (clave, resto) = valores.split_at(n);
        de_pg.insert(
            clave
                .iter()
                .map(|v| v.clone().unwrap_or_default())
                .collect(),
            resto.iter().cloned().map(interpretar).collect(),
        );
    }
    Ok(Some((de_maria, de_pg)))
}

/// R16: compara conteo, huella y JSON de cada tabla del plan y los anota en
/// el reporte. Devuelve las tablas que no cuadran.
pub async fn verificar(
    maria: &mut MySqlConnection,
    pg: &mut PgConnection,
    plan: &Plan,
    omitidas: &Omitidas,
    reporte: &mut Reporte,
) -> Result<Vec<String>, Falla> {
    let mut no_cuadran = Vec::new();
    for tabla in &plan.tablas {
        let (filas_origen, suma_origen) = huella_maria(maria, tabla, plan, omitidas)
            .await
            .map_err(Falla::Origen)?;
        let (filas_pg, suma_pg) = huella_pg(pg, tabla).await.map_err(Falla::Destino)?;
        let (json_cuadra, hubo_json) = match json_de(maria, pg, tabla, omitidas).await {
            Ok(None) => (true, false),
            Ok(Some((de_maria, de_pg))) => (de_maria == de_pg, true),
            Err(error) => return Err(Falla::Ambas(error)),
        };
        let cuadra = filas_origen == filas_pg && suma_origen == suma_pg && json_cuadra;
        if let Some(resumen) = reporte.tabla_mut(&tabla.nombre) {
            resumen.filas_origen = Some(filas_origen);
            resumen.filas_postgres = Some(filas_pg);
            resumen.huella_cuadra = Some(cuadra);
            // R18: ambas sumas y el JSON en la evidencia, sin valores de fila.
            resumen.suma_origen = Some(suma_origen.clone());
            resumen.suma_destino = Some(suma_pg.clone());
            resumen.json_cuadra = hubo_json.then_some(json_cuadra);
        }
        if !cuadra {
            no_cuadran.push(tabla.nombre.clone());
        }
    }
    Ok(no_cuadran)
}

/// Error de una consulta de verificación, con la base que falló.
#[derive(Debug)]
pub enum Falla {
    Origen(sqlx::Error),
    Destino(sqlx::Error),
    /// La comparación de JSON consulta las dos bases.
    Ambas(sqlx::Error),
}

/// Conteo y huella de una tabla.
pub type Huella = (i64, String);

/// Abre un snapshot en MariaDB y arma el plan de las dos bases tal como están.
async fn plan_actual(
    maria: &mut MySqlConnection,
    pg: &mut PgConnection,
) -> Result<Plan, sqlx::Error> {
    origen::abrir_snapshot(maria).await?;
    let esquema_origen = origen::leer_esquema(maria).await?;
    let esquema_pg = destino::leer_esquema(pg, &super::catalogo::TABLAS).await?;
    let mut reporte = Reporte::nuevo(Modo::Completo);
    Ok(super::plan::armar(
        &esquema_origen,
        &esquema_pg,
        Modo::Completo,
        &mut reporte,
    ))
}

/// Conteo y huella de cada tabla del catálogo en las dos bases:
/// (MariaDB, PostgreSQL). Para diagnósticos y pruebas; no escribe nada. No
/// busca filas omitidas (R10): en MariaDB cuentan todas.
pub async fn huellas(
    maria: &mut MySqlConnection,
    pg: &mut PgConnection,
) -> Result<BTreeMap<String, (Huella, Huella)>, sqlx::Error> {
    let plan = plan_actual(maria, pg).await?;
    let mut todas = BTreeMap::new();
    for tabla in &plan.tablas {
        let de_maria = huella_maria(maria, tabla, &plan, &Omitidas::new()).await?;
        let de_pg = huella_pg(pg, tabla).await?;
        todas.insert(tabla.nombre.clone(), (de_maria, de_pg));
    }
    Ok(todas)
}

/// El texto canónico de cada fila de cada tabla del catálogo en las dos
/// bases, por clave primaria: (MariaDB, PostgreSQL). Si una huella no cuadra,
/// esto señala la fila y la columna. Abre su propio snapshot en MariaDB. Como
/// [`huellas`], no busca filas omitidas.
pub async fn filas_canonicas(
    maria: &mut MySqlConnection,
    pg: &mut PgConnection,
) -> Result<BTreeMap<String, (BTreeMap<String, String>, BTreeMap<String, String>)>, sqlx::Error> {
    let plan = plan_actual(maria, pg).await?;

    let mut todas = BTreeMap::new();
    for tabla in &plan.tablas {
        let clave_maria = tabla
            .primaria
            .iter()
            .map(|c| format!("CAST(t.{} AS CHAR)", ident_maria(c)))
            .collect::<Vec<_>>()
            .join(", ");
        let mut de_maria = BTreeMap::new();
        if tabla.en_origen {
            let sql = format!(
                "SELECT CONCAT_WS(',', {clave_maria}), CONVERT({} USING utf8mb4) FROM {} t",
                fila_maria(tabla, &plan, &Omitidas::new()),
                ident_maria(&tabla.nombre)
            );
            for fila in sqlx::query(AssertSqlSafe(sql))
                .fetch_all(&mut *maria)
                .await?
            {
                de_maria.insert(fila.try_get(0)?, fila.try_get(1)?);
            }
        }
        let clave_pg = tabla
            .primaria
            .iter()
            .map(|c| format!("t.{}::text", ident_pg(c)))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT concat_ws(',', {clave_pg}), {} FROM public.{} t",
            fila_pg(tabla),
            ident_pg(&tabla.nombre)
        );
        let mut de_pg = BTreeMap::new();
        for fila in sqlx::query(AssertSqlSafe(sql)).fetch_all(&mut *pg).await? {
            de_pg.insert(fila.try_get(0)?, fila.try_get(1)?);
        }
        todas.insert(tabla.nombre.clone(), (de_maria, de_pg));
    }
    Ok(todas)
}
