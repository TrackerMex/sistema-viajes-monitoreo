//! Modos completo e incremental, registro de corridas e idempotencia
//! (R19, R20, R21, R22, R23).
//!
//! Necesitan las bases de compose.dev.yml arriba (ver AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::importador::{correr_bien, filas};
use comun::maria::{self, BaseMaria};
use sqlx::{AssertSqlSafe, ConnectOptions, PgPool};
use tracker_api::importador::Modo;
use tracker_api::importador::catalogo::TABLAS;
use tracker_api::importador::verificacion::filas_canonicas;

/// Cada tabla del catálogo tiene en PostgreSQL exactamente las filas del
/// origen, columna por columna (texto canónico de la huella).
async fn igual_al_origen(pool: &PgPool, base: &BaseMaria) {
    let mut maria = base.lector().connect().await.unwrap();
    let mut pg = pool.acquire().await.unwrap();
    let todas = filas_canonicas(&mut maria, &mut pg).await.unwrap();
    assert_eq!(todas.len(), TABLAS.len());
    for (tabla, (de_maria, de_pg)) in todas {
        assert_eq!(de_maria, de_pg, "{tabla} no quedó igual al origen");
    }
}

/// Ids de una tabla de PostgreSQL, en orden.
async fn ids(pool: &PgPool, tabla: &str) -> Vec<i64> {
    sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT id FROM \"{tabla}\" ORDER BY id"
    )))
    .fetch_all(pool)
    .await
    .unwrap()
}

// ── R19 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_completo_deja_exactamente_las_filas_del_snapshot(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    igual_al_origen(&pool, &base).await;

    // En el origen: se borra un viaje (y en cascada sus tramos), cambia otro y llega uno
    // nuevo. En PostgreSQL: una fila que el origen no tiene.
    base.ejecutar(
        "SET FOREIGN_KEY_CHECKS = 1; \
         DELETE FROM viajes WHERE id = 4; \
         UPDATE viajes SET notas = 'cambió' WHERE id = 1; \
         INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio) \
         VALUES (10, 1, 1, 'NUEVO-10', '2026-12-12');",
    )
    .await;
    sqlx::query("INSERT INTO clientes (id, nombre, slug) VALUES (99, 'Solo en PG', 'solo-pg')")
        .execute(&pool)
        .await
        .unwrap();

    let reporte = correr_bien(Modo::Completo, &pool, &base).await;

    assert_eq!(ids(&pool, "viajes").await, [1, 2, 3, 10]);
    assert_eq!(ids(&pool, "clientes").await, [1, 2]);
    assert!(reporte.tablas.iter().all(|t| t.recargada));
    let clientes = reporte
        .tablas
        .iter()
        .find(|t| t.tabla == "clientes")
        .unwrap();
    assert_eq!((clientes.borradas, clientes.insertadas), (3, 2));
    igual_al_origen(&pool, &base).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_completo_sobre_un_origen_vacio_vacia_el_catalogo(pool: PgPool) {
    let con_datos = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &con_datos).await;
    assert!(filas(&pool, "viaje_tramos").await > 0);

    let vacia = BaseMaria::nueva(maria::SOLO_ESQUEMA).await;
    correr_bien(Modo::Completo, &pool, &vacia).await;
    // 01_schema.sql solo inserta la fila de notificaciones_estado.
    for tabla in TABLAS {
        let esperadas = i64::from(tabla == "notificaciones_estado");
        assert_eq!(filas(&pool, tabla).await, esperadas, "{tabla}");
    }
    igual_al_origen(&pool, &vacia).await;
}
