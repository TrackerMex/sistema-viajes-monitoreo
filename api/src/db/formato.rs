//! Formato de las columnas de las rutas de lectura (specs/migracion-lectura-viajes,
//! R4) y «ahora» del reloj de la API como parámetro.
//!
//! PostgreSQL da el formato con la zona horaria de la transacción de lectura
//! (`db::sesion::transaccion_de_lectura`): así no entra un crate de fechas.

use std::time::{SystemTime, UNIX_EPOCH};

use sqlx::{AssertSqlSafe, PgConnection, Postgres, QueryBuilder};

use crate::domain::viajes::FiltroDeCliente;

/// El filtro explícito de cliente de una consulta, además de RLS
/// (`docs/conventions.md`): agrega ` AND <columna> = ANY(...)` con los
/// clientes del usuario. Con `Todos` (monitoreo) no agrega nada.
pub(crate) fn solo_de(
    consulta: &mut QueryBuilder<Postgres>,
    columna: &str,
    clientes: &FiltroDeCliente,
) {
    if let FiltroDeCliente::Clientes(ids) = clientes {
        consulta.push(format!(" AND {columna} = ANY("));
        consulta.push_bind(ids.clone());
        consulta.push(")");
    }
}

/// Versión opaca de una fila para `If-Match` (migracion-portal-cliente, R9):
/// `partes` son la fila entera y lo que también deba cambiarla. El formato
/// binario de PostgreSQL no depende de la zona horaria de la transacción.
pub(crate) fn version(partes: &str) -> String {
    format!("encode(sha256(record_send(ROW({partes}))), 'hex')")
}

/// `to_char` de un instante en RFC 3339 con segundos y el desfase de la zona
/// de la transacción, p. ej. `2026-12-11T05:00:00-06:00`.
pub(crate) fn instante(expresion: &str) -> String {
    format!(r#"to_char({expresion}, 'YYYY-MM-DD"T"HH24:MI:SSTZH:TZM')"#)
}

/// Segundos Unix como [`instante`], en el mismo orden. Para los que calcula la
/// API, como la ETA: la zona horaria la pone la transacción.
pub(crate) async fn instantes(
    conexion: &mut PgConnection,
    segundos: &[Option<i64>],
) -> Result<Vec<Option<String>>, sqlx::Error> {
    let sql = format!(
        "SELECT {} FROM unnest($1::bigint[]) WITH ORDINALITY AS i (segundos, n) ORDER BY n",
        instante("to_timestamp(i.segundos::float8)")
    );
    sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(segundos)
        .fetch_all(conexion)
        .await
}

/// `to_char` de una fecha como `AAAA-MM-DD`.
pub(crate) fn fecha(expresion: &str) -> String {
    format!("to_char({expresion}, 'YYYY-MM-DD')")
}

/// Segundos Unix de `ahora`, con fracción, para `to_timestamp($n::float8)`.
/// Ninguna consulta de lectura usa `now()`: «ahora» es el reloj de la API.
pub(crate) fn segundos(ahora: SystemTime) -> f64 {
    ahora
        .duration_since(UNIX_EPOCH)
        .map(|duracion| duracion.as_secs_f64())
        .unwrap_or_default()
}

/// `texto` como patrón de `LIKE` que lo busca en cualquier parte, con `%`,
/// `_` y `\` como caracteres y no como comodines (R7). Va con `ESCAPE '\'`.
pub(crate) fn patron_que_contiene(texto: &str) -> String {
    let mut patron = String::with_capacity(texto.len() + 2);
    patron.push('%');
    for caracter in texto.chars() {
        if matches!(caracter, '%' | '_' | '\\') {
            patron.push('\\');
        }
        patron.push(caracter);
    }
    patron.push('%');
    patron
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r7_los_comodines_de_like_se_buscan_como_caracteres() {
        assert_eq!(patron_que_contiene("bajio"), "%bajio%");
        assert_eq!(patron_que_contiene(r"50%_a\b"), r"%50\%\_a\\b%");
    }

    #[test]
    fn r10_ahora_viaja_como_segundos_unix() {
        let ahora = UNIX_EPOCH + std::time::Duration::from_millis(1_797_012_000_500);
        assert!((segundos(ahora) - 1_797_012_000.5).abs() < 1e-6);
    }
}
