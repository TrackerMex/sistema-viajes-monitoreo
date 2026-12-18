//! INFRASTRUCTURE: lectura pública de un enlace por su huella
//! (specs/enlace-publico-seguimiento, R7–R9).
//!
//! La ruta no tiene sesión: entra con el rol de servicio y llama a la función
//! acotada `tracker_enlace_publico` de la migración `0016` (parte 1), que
//! recibe la huella sha256 del token y devuelve el viaje ya recortado, o
//! ninguna fila si el token no tiene formato válido en la ruta, no existe,
//! está revocado o venció, o el viaje está en la papelera. El contrato de la
//! función (columnas de vuelta) es el que fija este módulo al llamarla:
//! `folio`, `economico`, `estado`, `con_retraso`, `mostrar_operador`,
//! `mostrar_horarios`, `mostrar_mapa`, `operador_nombre` y `tramos` (jsonb,
//! con los horarios
//! ya como texto RFC 3339 en la zona de la transacción). Ningún rol de la API
//! lee `token_hash` fuera de la función.

use serde_json::Value;
use sqlx::{FromRow, PgConnection, PgPool, Postgres, Transaction};

use crate::db::mapa::{FilaLugares, FilaMedidas};

/// El viaje recortado que devuelve la función, con sus tramos en JSON.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct FilaPublica {
    pub folio: String,
    pub economico: String,
    pub estado: String,
    pub con_retraso: bool,
    pub mostrar_operador: bool,
    pub mostrar_horarios: bool,
    pub mostrar_mapa: bool,
    pub operador_nombre: Option<String>,
    pub tramos: Value,
}

/// El mapa del viaje de un enlace, como lo devuelve `tracker_enlace_mapa`.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct FilaMapaPublico {
    #[sqlx(flatten)]
    pub lugares: FilaLugares,
    #[sqlx(flatten)]
    pub medidas: FilaMedidas,
}

/// La transacción de una petición pública: con el rol de servicio, de solo
/// lectura, con la misma foto para la vista y su mapa, y con la zona horaria
/// de las rutas de lectura.
pub async fn transaccion(pool: &PgPool) -> Result<Transaction<'static, Postgres>, sqlx::Error> {
    pool.begin_with(
        "BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY; SET LOCAL ROLE tracker_servicio; \
         SET LOCAL TIME ZONE 'America/Mexico_City'",
    )
    .await
}

/// Busca el enlace por la huella sha256 (hex) de su token, como servicio.
pub async fn por_huella(
    conexion: &mut PgConnection,
    huella: &str,
) -> Result<Option<FilaPublica>, sqlx::Error> {
    sqlx::query_as::<_, FilaPublica>(
        "SELECT folio, economico, estado, con_retraso, mostrar_operador, \
                mostrar_horarios, mostrar_mapa, operador_nombre, tramos \
         FROM tracker_enlace_publico($1)",
    )
    .bind(huella)
    .fetch_optional(conexion)
    .await
}

/// El mapa del mismo enlace (mapa-en-vivo, R12). La función comprueba otra vez
/// que esté activo, que tenga `mostrar_mapa` y que el viaje esté en curso.
pub async fn mapa_por_huella(
    conexion: &mut PgConnection,
    huella: &str,
) -> Result<Option<FilaMapaPublico>, sqlx::Error> {
    sqlx::query_as::<_, FilaMapaPublico>("SELECT * FROM tracker_enlace_mapa($1)")
        .bind(huella)
        .fetch_optional(conexion)
        .await
}
