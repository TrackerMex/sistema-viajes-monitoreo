//! Claves e identidades, fechas de control y datos que no se importan tal
//! cual (R10, R11, R12, R13, R14, R15).
//!
//! Necesitan las bases de compose.dev.yml arriba (ver AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::importador::{correr_bien, filas};
use comun::maria::{self, BaseMaria};
use sqlx::{AssertSqlSafe, PgPool};
use tracker_api::importador::Modo;

/// El valor que recibiría el siguiente `INSERT` sin `id`.
async fn siguiente_id(pool: &PgPool, tabla: &str) -> i64 {
    sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT nextval(pg_get_serial_sequence('public.{tabla}', 'id'))"
    )))
    .fetch_one(pool)
    .await
    .unwrap()
}

/// `(id, epoch de created_at, epoch de updated_at)` de una tabla de PostgreSQL.
async fn fechas_pg(pool: &PgPool, tabla: &str) -> Vec<(i64, i64, i64)> {
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT id, extract(epoch FROM created_at)::bigint, \
                extract(epoch FROM updated_at)::bigint \
           FROM \"{tabla}\" ORDER BY id"
    )))
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Lo mismo en el origen, leído con -06:00 fijo.
async fn fechas_maria(base: &BaseMaria, tabla: &str) -> Vec<(i64, i64, i64)> {
    let mut conn = base.admin().await;
    sqlx::raw_sql("SET time_zone = '-06:00'")
        .execute(&mut conn)
        .await
        .unwrap();
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT CAST(id AS SIGNED), \
                TIMESTAMPDIFF(SECOND, '1970-01-01 00:00:00', created_at) + 21600, \
                TIMESTAMPDIFF(SECOND, '1970-01-01 00:00:00', updated_at) + 21600 \
           FROM `{tabla}` ORDER BY id"
    )))
    .fetch_all(&mut conn)
    .await
    .unwrap()
}

// ── R10 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_mismas_claves_e_identidades_que_siguen_al_origen(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    // AUTO_INCREMENT de viajes en 51 aunque el mayor id sea 4.
    base.ejecutar(
        "INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio) \
         VALUES (50, 1, 1, 'TEMPORAL', '2026-12-11'); \
         DELETE FROM viajes WHERE id = 50;",
    )
    .await;

    correr_bien(Modo::Completo, &pool, &base).await;

    let ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM viajes ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(ids, [1, 2, 3, 4]);
    assert_eq!(
        siguiente_id(&pool, "viajes").await,
        51,
        "AUTO_INCREMENT del origen"
    );
    assert_eq!(siguiente_id(&pool, "viaje_tramos").await, 12, "max(id) + 1");
    assert_eq!(siguiente_id(&pool, "contactos").await, 1, "tabla vacía");
    assert_eq!(siguiente_id(&pool, "operadores").await, 3);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_sin_auto_increment_en_el_origen_usa_max_mas_uno(pool: PgPool) {
    // Sin la tabla operadores en el origen, su identidad queda en 1; con filas
    // en PostgreSQL de una corrida anterior, el completo las borra igual.
    let base = BaseMaria::nueva(maria::SEED_SIN_PLANIFICADOR).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    assert_eq!(siguiente_id(&pool, "operadores").await, 1);
    assert_eq!(siguiente_id(&pool, "clientes").await, 3);
}

// ── R11 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_created_at_y_updated_at_llegan_tal_cual(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    base.ejecutar(
        "UPDATE clientes SET created_at = '2020-01-02 03:04:05', \
                             updated_at = '2021-06-07 08:09:10' WHERE id = 1;",
    )
    .await;

    correr_bien(Modo::Completo, &pool, &base).await;
    for tabla in [
        "clientes",
        "usuarios",
        "viajes",
        "viaje_tramos",
        "operadores",
    ] {
        assert_eq!(
            fechas_pg(&pool, tabla).await,
            fechas_maria(&base, tabla).await,
            "{tabla}"
        );
    }

    // La fila cambia en el origen sin que cambie su updated_at: el
    // incremental la actualiza y conserva el updated_at del origen.
    base.ejecutar(
        "UPDATE clientes SET nombre = 'Otro nombre', updated_at = updated_at WHERE id = 1;",
    )
    .await;
    correr_bien(Modo::Incremental, &pool, &base).await;
    let nombre: String = sqlx::query_scalar("SELECT nombre FROM clientes WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(nombre, "Otro nombre");
    assert_eq!(
        fechas_pg(&pool, "clientes").await,
        fechas_maria(&base, "clientes").await
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_fuera_de_una_corrida_tocar_updated_at_sigue_funcionando(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    base.ejecutar("UPDATE clientes SET updated_at = '2021-06-07 08:09:10' WHERE id = 1;")
        .await;
    correr_bien(Modo::Completo, &pool, &base).await;

    let (antes, despues): (bool, bool) = sqlx::query_as(
        "WITH previo AS (SELECT updated_at FROM clientes WHERE id = 1), \
              cambio AS (UPDATE clientes SET nombre = 'Cambio en la app' WHERE id = 1 \
                         RETURNING updated_at) \
         SELECT (SELECT updated_at < now() - interval '1 year' FROM previo), \
                (SELECT updated_at = now() FROM cambio)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        antes && despues,
        "el trigger no puso now() fuera de una corrida"
    );
    assert!(filas(&pool, "clientes").await > 0);
}
