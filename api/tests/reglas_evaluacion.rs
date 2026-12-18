//! El job del motor (motor-reglas, R4–R8): evaluación por minuto como
//! `tracker_servicio`, dedupe del mismo disparo (R5), límites de R6,
//! auto-resolución (R7) y silencio con la capacidad apagada (R8).
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use comun::lectura::{BAJIO, escenario};
use sqlx::PgPool;
use tracker_api::casos::reglas::{ResultadoPasada, evaluar_reglas};

const AHORA: i64 = 1_769_904_000; // 2026-02-02 12:00:00 UTC

fn ahora() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(AHORA as u64)
}

async fn contar(pool: &PgPool, consulta: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(consulta.to_owned()))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn encender(pool: &PgPool) {
    sqlx::query("SELECT tracker_cambiar_fase(true, 'prueba del motor')")
        .execute(pool)
        .await
        .unwrap();
}

/// Un viaje en curso (cliente 2) con un tramo en curso cuya salida de carga
/// real llega `retraso_min` después de la programada. Devuelve (viaje, tramo).
async fn preparar(pool: &PgPool, retraso_min: i64) -> (i64, i64) {
    escenario(pool).await;
    let unidad: i64 =
        sqlx::query_scalar("SELECT id FROM unidades WHERE cliente_id = $1 AND activo LIMIT 1")
            .bind(BAJIO)
            .fetch_one(pool)
            .await
            .unwrap();
    let viaje: i64 = sqlx::query_scalar(
        "INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio, estado) \
         VALUES ($1, $2, 'TN-MOTOR-1', '2026-02-02', 'en_curso') RETURNING id",
    )
    .bind(BAJIO)
    .bind(unidad)
    .fetch_one(pool)
    .await
    .unwrap();
    let tramo: i64 = sqlx::query_scalar(
        "INSERT INTO viaje_tramos (viaje_id, tramo_numero, estado, operador_monitoreo, \
            salida_patio, cita_carga, salida_carga, salida_carga_real, lugar_carga) \
         VALUES ($1, 1, 'en_curso', 'GEO-01', to_timestamp($2), to_timestamp($3), \
            to_timestamp($4), to_timestamp($5), 'Planta Silao') RETURNING id",
    )
    .bind(viaje)
    .bind(AHORA - 3 * 3600)
    .bind(AHORA - 2 * 3600)
    .bind(AHORA - 7200)
    .bind(AHORA - 7200 + retraso_min * 60)
    .fetch_one(pool)
    .await
    .unwrap();
    (viaje, tramo)
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_un_disparo_crea_alerta_accion_y_evento_y_no_duplica(pool: PgPool) {
    preparar(&pool, 31).await;
    encender(&pool).await;

    let primera = evaluar_reglas(&pool, ahora()).await.unwrap();
    assert_eq!(primera.creadas, 1);
    assert_eq!(
        contar(
            &pool,
            "SELECT count(*) FROM alertas WHERE estado = 'activa'"
        )
        .await,
        1
    );
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM acciones_propuestas").await,
        1
    );
    let evento: (String, Option<i64>, Option<String>) = sqlx::query_as(
        "SELECT accion, actor_id, regla_proponente FROM bitacora_eventos \
          WHERE entidad = 'alerta'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        evento,
        (
            "alerta_creada".to_owned(),
            None,
            Some("salida_tarde".to_owned())
        )
    );

    // El mismo disparo persistente, otra pasada: ni segunda alerta ni acción.
    let segunda = evaluar_reglas(&pool, ahora()).await.unwrap();
    assert_eq!(segunda, ResultadoPasada::default());
    assert_eq!(contar(&pool, "SELECT count(*) FROM alertas").await, 1);
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM acciones_propuestas").await,
        1
    );
    assert_eq!(
        contar(
            &pool,
            "SELECT count(*) FROM bitacora_eventos WHERE entidad = 'alerta'"
        )
        .await,
        1
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_en_el_limite_exacto_no_dispara_y_un_minuto_arriba_si(pool: PgPool) {
    let (_viaje, tramo) = preparar(&pool, 30).await;
    encender(&pool).await;
    assert_eq!(evaluar_reglas(&pool, ahora()).await.unwrap().creadas, 0);

    sqlx::query(
        "UPDATE viaje_tramos SET salida_carga_real = salida_carga + INTERVAL '31 minutes' \
          WHERE id = $1",
    )
    .bind(tramo)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(evaluar_reglas(&pool, ahora()).await.unwrap().creadas, 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_al_limpiarse_la_condicion_la_alerta_se_resuelve_y_la_accion_queda(pool: PgPool) {
    let (_viaje, tramo) = preparar(&pool, 45).await;
    encender(&pool).await;
    assert_eq!(evaluar_reglas(&pool, ahora()).await.unwrap().creadas, 1);

    sqlx::query("UPDATE viaje_tramos SET salida_carga_real = salida_carga WHERE id = $1")
        .bind(tramo)
        .execute(&pool)
        .await
        .unwrap();
    let pasada = evaluar_reglas(&pool, ahora()).await.unwrap();
    assert_eq!(pasada.resueltas, 1);
    let (estado, por): (String, Option<String>) =
        sqlx::query_as("SELECT estado, resuelta_por FROM alertas")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        (estado.as_str(), por.as_deref()),
        ("resuelta", Some("auto"))
    );
    // La acción sigue pendiente y el historial no se borró (R7).
    assert_eq!(
        contar(
            &pool,
            "SELECT count(*) FROM acciones_propuestas WHERE estado = 'pendiente'"
        )
        .await,
        1
    );
    assert_eq!(
        contar(
            &pool,
            "SELECT count(*) FROM bitacora_eventos WHERE accion = 'alerta_resuelta'"
        )
        .await,
        1
    );

    // Tras limpiarse, la condición vuelve: es un disparo nuevo.
    sqlx::query(
        "UPDATE viaje_tramos SET salida_carga_real = salida_carga + INTERVAL '40 minutes' \
          WHERE id = $1",
    )
    .bind(tramo)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(evaluar_reglas(&pool, ahora()).await.unwrap().creadas, 1);
    assert_eq!(contar(&pool, "SELECT count(*) FROM alertas").await, 2);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_dos_pasadas_simultaneas_no_duplican(pool: PgPool) {
    // 31 min: solo dispara salida_tarde (el retraso acumulado suma 31 ≤ 45).
    preparar(&pool, 31).await;
    encender(&pool).await;
    let (a, b) = tokio::join!(
        evaluar_reglas(&pool, ahora()),
        evaluar_reglas(&pool, ahora())
    );
    let (a, b) = (a.unwrap(), b.unwrap());
    assert_eq!(
        a.creadas + b.creadas,
        1,
        "una crea y la otra omite o no encuentra disparo"
    );
    assert_eq!(contar(&pool, "SELECT count(*) FROM alertas").await, 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_sin_el_lock_la_pasada_omite_sin_error(pool: PgPool) {
    preparar(&pool, 31).await;
    encender(&pool).await;
    // Otra réplica con el lock del motor tomado a media pasada.
    let mut retenida = pool.begin().await.unwrap();
    let tomado: bool = sqlx::query_scalar("SELECT pg_try_advisory_xact_lock($1)")
        .bind(0x006d_6f74_6f72_i64) // CLAVE_MOTOR de casos/reglas/evaluar_reglas
        .fetch_one(&mut *retenida)
        .await
        .unwrap();
    assert!(tomado);

    assert_eq!(
        evaluar_reglas(&pool, ahora()).await.unwrap(),
        ResultadoPasada::default()
    );
    assert_eq!(contar(&pool, "SELECT count(*) FROM alertas").await, 0);
    retenida.rollback().await.unwrap();

    assert_eq!(evaluar_reglas(&pool, ahora()).await.unwrap().creadas, 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_con_la_capacidad_apagada_el_job_no_crea_nada(pool: PgPool) {
    preparar(&pool, 90).await;
    // Sin encender: la capacidad queda apagada tras la importación.
    assert_eq!(
        evaluar_reglas(&pool, ahora()).await.unwrap(),
        ResultadoPasada::default()
    );
    assert_eq!(contar(&pool, "SELECT count(*) FROM alertas").await, 0);
}
