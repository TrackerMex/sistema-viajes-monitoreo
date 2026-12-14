//! Escritura en PostgreSQL (R7, R10, R11, R19–R22, R24): todo dentro de la
//! transacción de la corrida.
//!
//! Las filas convertidas pasan primero por una tabla temporal `paso_<tabla>`
//! (`LIKE <tabla>`, con sus tipos y collations, sin claves), donde se buscan
//! duplicados antes de tocar las tablas reales. Los nombres de tablas y
//! columnas salen de `pg_catalog`; los valores van siempre como parámetros.

use std::collections::BTreeMap;

use sqlx::{AssertSqlSafe, PgConnection, Row};

use super::reporte::Reporte;
use super::{CLAVE_BLOQUEO, Codigo, MARGEN_VENTANA_MINUTOS};

/// Columna de una tabla de PostgreSQL.
#[derive(Debug, Clone)]
pub struct ColumnaPg {
    pub nombre: String,
    /// `format_type()`, p. ej. `character varying(150)` o `viajes_estado`.
    pub formato: String,
    pub obligatoria: bool,
    /// Tiene `DEFAULT` o es identity: puede faltar en el origen (R6).
    pub con_defecto: bool,
    pub identidad: bool,
    /// Collation explícita (`ci_ai`), o vacía.
    pub collation: String,
    /// Valores del tipo, si es un enum.
    pub valores_enum: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default)]
pub struct TablaPg {
    pub columnas: Vec<ColumnaPg>,
    pub primaria: Vec<String>,
    /// Índices únicos sobre columnas, parciales o no.
    pub unicas: Vec<Unica>,
    /// Nombres de los índices únicos sobre expresiones (R11 de
    /// migracion-esquema-produccion).
    pub de_expresion: Vec<String>,
}

/// Un índice único sobre columnas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unica {
    pub nombre: String,
    pub columnas: Vec<String>,
    /// El predicado de una única parcial, tal como lo da `pg_get_expr`: sale
    /// de `pg_catalog`, donde lo dejó una migración, no de los datos.
    pub predicado: Option<String>,
}

/// Qué hace una FK al borrar el padre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlBorrar {
    Cascada,
    Restringir,
    SinAccion,
    Nulo,
    Defecto,
}

#[derive(Debug, Clone)]
pub struct ForaneaPg {
    pub nombre: String,
    pub tabla: String,
    pub columnas: Vec<String>,
    pub referida: String,
    pub columnas_referidas: Vec<String>,
    pub al_borrar: AlBorrar,
}

#[derive(Debug, Clone, Default)]
pub struct EsquemaPg {
    pub tablas: BTreeMap<String, TablaPg>,
    /// FK entre tablas del catálogo.
    pub foraneas: Vec<ForaneaPg>,
    /// FK de tablas de fuera del catálogo hacia tablas del catálogo (R7).
    pub foraneas_ajenas: Vec<ForaneaPg>,
}

/// Identificador de PostgreSQL entre comillas dobles.
pub fn ident(nombre: &str) -> String {
    format!("\"{}\"", nombre.replace('"', "\"\""))
}

/// Nombre de la tabla de paso de `tabla`.
pub fn paso(tabla: &str) -> String {
    ident(&format!("paso_{tabla}"))
}

fn lista(columnas: &[&str], prefijo: &str) -> String {
    columnas
        .iter()
        .map(|c| format!("{prefijo}{}", ident(c)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// R24: `false` si otra corrida tiene el bloqueo de esta base.
pub async fn tomar_bloqueo(conn: &mut PgConnection) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT pg_try_advisory_xact_lock($1)")
        .bind(CLAVE_BLOQUEO)
        .fetch_one(&mut *conn)
        .await
}

/// R11: dentro de esta transacción, `tocar_updated_at()` no toca
/// `updated_at` (`db/migrations/0002_importador.sql`).
pub async fn marcar_importando(conn: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT set_config('tracker.importando', 'si', true)")
        .execute(&mut *conn)
        .await
        .map(|_| ())
}

/// Tablas del catálogo en PostgreSQL, con sus columnas, claves y FK.
pub async fn leer_esquema(
    conn: &mut PgConnection,
    catalogo: &[&str],
) -> Result<EsquemaPg, sqlx::Error> {
    let catalogo: Vec<String> = catalogo.iter().map(|t| (*t).to_owned()).collect();
    let mut esquema = EsquemaPg::default();

    type FilaColumna = (
        String,
        String,
        String,
        bool,
        bool,
        bool,
        String,
        Option<Vec<String>>,
    );
    let columnas: Vec<FilaColumna> = sqlx::query_as(
        "SELECT c.relname::text, a.attname::text, format_type(a.atttypid, a.atttypmod), \
                a.attnotnull, (a.atthasdef OR a.attidentity <> ''), a.attidentity <> '', \
                COALESCE(co.collname::text, ''), \
                CASE WHEN t.typtype = 'e' THEN \
                     ARRAY(SELECT e.enumlabel::text FROM pg_enum e \
                            WHERE e.enumtypid = t.oid ORDER BY e.enumsortorder) END \
           FROM pg_attribute a \
           JOIN pg_class c ON c.oid = a.attrelid \
           JOIN pg_namespace n ON n.oid = c.relnamespace \
           JOIN pg_type t ON t.oid = a.atttypid \
           LEFT JOIN pg_collation co ON co.oid = a.attcollation AND co.collname <> 'default' \
          WHERE n.nspname = 'public' AND c.relkind = 'r' AND a.attnum > 0 \
            AND NOT a.attisdropped AND c.relname = ANY($1) \
          ORDER BY c.relname, a.attnum",
    )
    .bind(&catalogo)
    .fetch_all(&mut *conn)
    .await?;
    for (tabla, nombre, formato, obligatoria, con_defecto, identidad, collation, valores_enum) in
        columnas
    {
        esquema
            .tablas
            .entry(tabla)
            .or_default()
            .columnas
            .push(ColumnaPg {
                nombre,
                formato,
                obligatoria,
                con_defecto,
                identidad,
                collation,
                valores_enum,
            });
    }

    type FilaIndice = (String, String, bool, Vec<String>, Option<String>, bool);
    let indices: Vec<FilaIndice> = sqlx::query_as(
        "SELECT t.relname::text, i.relname::text, x.indisprimary, \
                ARRAY(SELECT a.attname::text \
                        FROM unnest(x.indkey::int2[]) WITH ORDINALITY AS k(attnum, orden) \
                        JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = k.attnum \
                       ORDER BY k.orden), \
                pg_get_expr(x.indpred, x.indrelid), x.indexprs IS NOT NULL \
           FROM pg_index x \
           JOIN pg_class i ON i.oid = x.indexrelid \
           JOIN pg_class t ON t.oid = x.indrelid \
           JOIN pg_namespace n ON n.oid = t.relnamespace \
          WHERE n.nspname = 'public' AND x.indisunique AND t.relname = ANY($1) \
          ORDER BY t.relname, i.relname",
    )
    .bind(&catalogo)
    .fetch_all(&mut *conn)
    .await?;
    for (tabla, nombre, primaria, columnas, predicado, de_expresion) in indices {
        let Some(t) = esquema.tablas.get_mut(&tabla) else {
            continue;
        };
        if de_expresion {
            t.de_expresion.push(nombre);
        } else if primaria {
            t.primaria = columnas;
        } else {
            t.unicas.push(Unica {
                nombre,
                columnas,
                predicado,
            });
        }
    }

    type FilaForanea = (String, String, Vec<String>, String, Vec<String>, String);
    let foraneas: Vec<FilaForanea> = sqlx::query_as(
        "SELECT c.conname::text, t.relname::text, \
                ARRAY(SELECT a.attname::text \
                        FROM unnest(c.conkey) WITH ORDINALITY AS k(attnum, orden) \
                        JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = k.attnum \
                       ORDER BY k.orden), \
                r.relname::text, \
                ARRAY(SELECT a.attname::text \
                        FROM unnest(c.confkey) WITH ORDINALITY AS k(attnum, orden) \
                        JOIN pg_attribute a ON a.attrelid = c.confrelid AND a.attnum = k.attnum \
                       ORDER BY k.orden), \
                c.confdeltype::text \
           FROM pg_constraint c \
           JOIN pg_class t ON t.oid = c.conrelid \
           JOIN pg_class r ON r.oid = c.confrelid \
           JOIN pg_namespace nr ON nr.oid = r.relnamespace \
          WHERE c.contype = 'f' AND nr.nspname = 'public' AND r.relname = ANY($1) \
          ORDER BY c.conname",
    )
    .bind(&catalogo)
    .fetch_all(&mut *conn)
    .await?;
    for (nombre, tabla, columnas, referida, columnas_referidas, al_borrar) in foraneas {
        let foranea = ForaneaPg {
            nombre,
            al_borrar: match al_borrar.as_str() {
                "c" => AlBorrar::Cascada,
                "r" => AlBorrar::Restringir,
                "n" => AlBorrar::Nulo,
                "d" => AlBorrar::Defecto,
                _ => AlBorrar::SinAccion,
            },
            columnas,
            referida,
            columnas_referidas,
            tabla,
        };
        if catalogo.contains(&foranea.tabla) && esquema.tablas.contains_key(&foranea.tabla) {
            esquema.foraneas.push(foranea);
        } else {
            esquema.foraneas_ajenas.push(foranea);
        }
    }
    Ok(esquema)
}

/// Crea (o vacía, si ya existe) la tabla de paso de `tabla`.
pub async fn preparar_paso(conn: &mut PgConnection, tabla: &str) -> Result<(), sqlx::Error> {
    let sql = format!(
        "CREATE TEMP TABLE IF NOT EXISTS {} (LIKE public.{} INCLUDING DEFAULTS) ON COMMIT DROP; \
         TRUNCATE {}",
        paso(tabla),
        ident(tabla),
        paso(tabla)
    );
    sqlx::raw_sql(AssertSqlSafe(sql))
        .execute(&mut *conn)
        .await
        .map(|_| ())
}

/// Inserta un lote en la tabla de paso: un arreglo de texto por columna, y
/// PostgreSQL convierte cada valor con un cast al tipo de la columna.
pub async fn insertar_lote(
    conn: &mut PgConnection,
    tabla: &str,
    columnas: &[(&str, &str)],
    valores: Vec<Vec<Option<String>>>,
) -> Result<(), sqlx::Error> {
    let nombres: Vec<&str> = columnas.iter().map(|(n, _)| *n).collect();
    let arreglos = (1..=columnas.len())
        .map(|i| format!("${i}::text[]"))
        .collect::<Vec<_>>()
        .join(", ");
    let casts = columnas
        .iter()
        .map(|(nombre, formato)| format!("u.{}::{formato}", ident(nombre)))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "INSERT INTO {} ({}) SELECT {casts} FROM unnest({arreglos}) AS u({})",
        paso(tabla),
        lista(&nombres, ""),
        lista(&nombres, ""),
    );
    let mut consulta = sqlx::query(AssertSqlSafe(sql));
    for columna in valores {
        consulta = consulta.bind(columna);
    }
    consulta.execute(&mut *conn).await.map(|_| ())
}

/// R13: grupos de filas que chocan en `columnas` (una clave primaria o única
/// de PostgreSQL, con su collation). Cada grupo trae las claves primarias de
/// sus filas, separadas por U+001F.
///
/// Sin `con_destino`, solo mira la tabla de paso: basta cuando el paso tiene
/// la tabla completa del origen. Con `con_destino` (el paso es solo la
/// ventana del incremental), también entran las filas que ya están en
/// PostgreSQL, no están en el paso y chocan con alguna del paso: el upsert
/// chocaría con ellas.
///
/// Con `predicado` (una única parcial, R11 de migracion-esquema-produccion),
/// solo chocan las filas que lo cumplen, de las dos ramas.
pub async fn duplicados(
    conn: &mut PgConnection,
    tabla: &str,
    columnas: &[&str],
    primaria: &[&str],
    predicado: Option<&str>,
    con_destino: bool,
) -> Result<Vec<Vec<Vec<String>>>, sqlx::Error> {
    let llenas = columnas
        .iter()
        .map(|c| format!("{} IS NOT NULL", ident(c)))
        .collect::<Vec<_>>()
        .join(" AND ");
    let cumple = predicado.map(|p| format!(" AND ({p})")).unwrap_or_default();
    let clave = primaria
        .iter()
        .map(|c| format!("{}::text", ident(c)))
        .collect::<Vec<_>>()
        .join(", ");
    let filas = if con_destino {
        let mut todas: Vec<&str> = primaria.to_vec();
        todas.extend(columnas.iter().filter(|c| !primaria.contains(c)));
        let igual = |de: &[&str], a: &str, b: &str| {
            de.iter()
                .map(|c| format!("{a}.{col} = {b}.{col}", col = ident(c)))
                .collect::<Vec<_>>()
                .join(" AND ")
        };
        format!(
            "(SELECT {sel} FROM {paso} WHERE TRUE{cumple} \
              UNION ALL \
              SELECT {sel_d} FROM public.{tabla} d \
               WHERE NOT EXISTS (SELECT 1 FROM {paso} q WHERE {misma_fila}) \
                 AND EXISTS (SELECT 1 FROM {paso} p WHERE {mismo_valor}){cumple}) AS filas",
            sel = lista(&todas, ""),
            sel_d = lista(&todas, "d."),
            paso = paso(tabla),
            tabla = ident(tabla),
            misma_fila = igual(primaria, "q", "d"),
            mismo_valor = igual(columnas, "p", "d"),
        )
    } else {
        format!(
            "(SELECT * FROM {} WHERE TRUE{cumple}) AS filas",
            paso(tabla)
        )
    };
    let sql = format!(
        "SELECT array_agg(concat_ws(chr(31), {clave}) ORDER BY {orden}) FROM {filas} \
          WHERE {llenas} GROUP BY {grupo} HAVING count(*) > 1",
        orden = lista(primaria, ""),
        grupo = lista(columnas, ""),
    );
    let grupos: Vec<Vec<String>> = sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_all(&mut *conn)
        .await?;
    Ok(grupos
        .into_iter()
        .map(|claves| {
            claves
                .iter()
                .map(|c| c.split('\u{1f}').map(str::to_owned).collect())
                .collect()
        })
        .collect())
}

pub async fn contar(conn: &mut PgConnection, tabla: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT count(*) FROM {}",
        ident(tabla)
    )))
    .fetch_one(&mut *conn)
    .await
}

/// R7, R19: vacía las tablas del catálogo con un solo `TRUNCATE`, sin
/// `CASCADE`: nunca arrastra filas de tablas ajenas.
pub async fn truncar(conn: &mut PgConnection, tablas: &[&str]) -> Result<(), sqlx::Error> {
    let sql = format!("TRUNCATE TABLE {}", lista(tablas, "public."));
    sqlx::query(AssertSqlSafe(sql))
        .execute(&mut *conn)
        .await
        .map(|_| ())
}

/// Modo completo: copia toda la tabla de paso. Devuelve las filas insertadas.
pub async fn copiar_de_paso(
    conn: &mut PgConnection,
    tabla: &str,
    columnas: &[&str],
) -> Result<u64, sqlx::Error> {
    let nombres = lista(columnas, "");
    let sql = format!(
        "INSERT INTO public.{} ({nombres}) SELECT {nombres} FROM {}",
        ident(tabla),
        paso(tabla)
    );
    sqlx::query(AssertSqlSafe(sql))
        .execute(&mut *conn)
        .await
        .map(|r| r.rows_affected())
}

/// Modo incremental (R20): inserta las filas nuevas y actualiza las que
/// cambiaron; una fila igual (byte a byte, no con `ci_ai`) no se reescribe.
/// Devuelve (insertadas, actualizadas).
pub async fn upsert(
    conn: &mut PgConnection,
    tabla: &str,
    columnas: &[&str],
    primaria: &[&str],
) -> Result<(u64, u64), sqlx::Error> {
    let nombres = lista(columnas, "");
    let asignaciones = columnas
        .iter()
        .map(|c| format!("{0} = EXCLUDED.{0}", ident(c)))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "INSERT INTO public.{tabla} AS d ({nombres}) SELECT {nombres} FROM {paso} \
         ON CONFLICT ({pk}) DO UPDATE SET {asignaciones} \
         WHERE ROW({actuales})::text IS DISTINCT FROM ROW({nuevos})::text \
         RETURNING (xmax = 0)",
        tabla = ident(tabla),
        paso = paso(tabla),
        pk = lista(primaria, ""),
        actuales = lista(columnas, "d."),
        nuevos = lista(columnas, "EXCLUDED."),
    );
    let filas: Vec<bool> = sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_all(&mut *conn)
        .await?;
    let insertadas = filas.iter().filter(|nueva| **nueva).count() as u64;
    Ok((insertadas, filas.len() as u64 - insertadas))
}

/// Tablas de recarga (R20, R21): borra las filas cuya clave ya no está en la
/// tabla de paso. Devuelve las borradas.
pub async fn borrar_ausentes(
    conn: &mut PgConnection,
    tabla: &str,
    primaria: &[&str],
) -> Result<u64, sqlx::Error> {
    let union = primaria
        .iter()
        .map(|c| format!("p.{0} = d.{0}", ident(c)))
        .collect::<Vec<_>>()
        .join(" AND ");
    let sql = format!(
        "DELETE FROM public.{} d WHERE NOT EXISTS (SELECT 1 FROM {} p WHERE {union})",
        ident(tabla),
        paso(tabla)
    );
    sqlx::query(AssertSqlSafe(sql))
        .execute(&mut *conn)
        .await
        .map(|r| r.rows_affected())
}

/// R10: la identidad de la tabla queda para que el siguiente `INSERT` sin
/// `id` reciba el mayor entre `max(id) + 1` y el `AUTO_INCREMENT` del origen.
///
/// Con `ALTER SEQUENCE … RESTART` y no con `setval`, porque `setval` no se
/// deshace con el `ROLLBACK`. Una corrida que no se confirma tiene que dejar
/// las identidades como estaban, falle donde falle, aunque sea en el propio
/// `COMMIT` (R3, R18). `ALTER SEQUENCE` bloquea solo la secuencia, no la
/// tabla, y tampoco choca con eventos de triggers diferidos pendientes en la
/// tabla, como sí lo haría `ALTER TABLE … RESTART`. Solo se usa si el valor
/// cambia.
pub async fn ajustar_identidad(
    conn: &mut PgConnection,
    tabla: &str,
    columna: &str,
    auto_increment: Option<i64>,
) -> Result<(), sqlx::Error> {
    let secuencia: Option<String> = sqlx::query_scalar("SELECT pg_get_serial_sequence($1, $2)")
        .bind(format!("public.{}", ident(tabla)))
        .bind(columna)
        .fetch_one(&mut *conn)
        .await?;
    let Some(secuencia) = secuencia else {
        return Ok(());
    };
    let siguiente: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT GREATEST(COALESCE(max({col}), 0) + 1, $1, 1)::bigint FROM public.{tabla}",
        col = ident(columna),
        tabla = ident(tabla),
    )))
    .bind(auto_increment.unwrap_or(1))
    .fetch_one(&mut *conn)
    .await?;
    // El nombre viene de pg_get_serial_sequence, ya entre comillas si hace falta.
    let (ultimo, llamada, incremento): (i64, bool, i64) = sqlx::query_as(AssertSqlSafe(format!(
        "SELECT q.last_value, q.is_called, s.seqincrement \
           FROM {secuencia} q, pg_catalog.pg_sequence s \
          WHERE s.seqrelid = $1::regclass"
    )))
    .bind(&secuencia)
    .fetch_one(&mut *conn)
    .await?;
    let actual = if llamada { ultimo + incremento } else { ultimo };
    if actual == siguiente {
        return Ok(());
    }
    sqlx::query(AssertSqlSafe(format!(
        "ALTER SEQUENCE {secuencia} RESTART WITH {siguiente}"
    )))
    .execute(&mut *conn)
    .await
    .map(|_| ())
}

/// R20: la ventana del modo incremental, en hora `-06:00` del origen: la marca
/// de la última corrida correcta menos el margen. `None` si no hay ninguna.
pub async fn ventana(conn: &mut PgConnection) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT to_char((marca_origen - make_interval(mins => $1)) AT TIME ZONE 'UTC' \
                        - interval '6 hours', 'YYYY-MM-DD HH24:MI:SS') \
           FROM importador_corridas \
          WHERE codigo_salida = 0 \
          ORDER BY id DESC \
          LIMIT 1",
    )
    .bind(MARGEN_VENTANA_MINUTOS)
    .fetch_optional(&mut *conn)
    .await
}

/// R22: registra la corrida en `importador_corridas`. La marca solo se guarda
/// si la corrida se confirmó: la de una fallida no cuenta para R20.
pub async fn registrar_corrida(
    conn: &mut PgConnection,
    reporte: &Reporte,
) -> Result<(), sqlx::Error> {
    let marca = (reporte.codigo() == Codigo::Confirmada)
        .then(|| reporte.marca_origen.clone())
        .flatten();
    sqlx::query(
        "INSERT INTO importador_corridas \
            (modo, iniciada_at, terminada_at, codigo_salida, marca_origen, resumen) \
         VALUES ($1, $2::timestamptz, $3::timestamptz, $4, $5::timestamptz, $6::jsonb)",
    )
    .bind(reporte.modo.nombre())
    .bind(&reporte.inicio)
    .bind(&reporte.fin)
    .bind(i16::from(reporte.codigo_salida))
    .bind(marca)
    .bind(reporte.resumen().to_string())
    .execute(&mut *conn)
    .await
    .map(|_| ())
}

/// Lee una fila genérica como textos (para las ayudas de verificación).
pub fn textos(fila: &sqlx::postgres::PgRow, n: usize) -> Result<Vec<Option<String>>, sqlx::Error> {
    (0..n).map(|i| fila.try_get(i)).collect()
}
