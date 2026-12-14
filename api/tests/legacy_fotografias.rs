//! Prueba estática de `casos.json` y de las fotografías del PHP legacy, y del
//! escenario importable (specs/migracion-inventario-legacy, R17–R19, R21,
//! R22 y R24).
//!
//! R24 necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::importador::{correr_bien, filas};
use comun::maria::{self, BaseMaria};
use sqlx::PgPool;
use tracker_api::importador::Modo;

// ── R24: el escenario con la fecha ancla se importa ─────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_el_escenario_con_la_fecha_ancla_se_importa_completo(pool: PgPool) {
    let base = BaseMaria::en_fecha_ancla(maria::CON_ESCENARIO).await;
    // Los DATETIME se guardan en la hora de la sesión que cargó (-06:00).
    let en_ancla = "SELECT CAST(MIN(created_at) = '2026-12-11 12:00:00' \
                    AND MAX(created_at) = '2026-12-11 12:00:00' AS SIGNED) FROM usuarios";
    assert_eq!(
        base.numero(en_ancla).await,
        1,
        "el escenario no se cargó con el reloj en la fecha ancla"
    );
    correr_bien(Modo::Completo, &pool, &base).await;
    // Llegó el escenario, no solo el seed.
    for (tabla, esperadas) in [
        ("usuarios", 7),
        ("viajes", 11),
        ("viaje_tramos", 21),
        ("solicitudes_edicion_tramo", 9),
        ("informes_guardados", 4),
    ] {
        assert_eq!(filas(&pool, tabla).await, esperadas, "filas de {tabla}");
    }
}
