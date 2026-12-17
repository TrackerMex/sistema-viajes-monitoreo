//! Permisos y RLS del motor (motor-reglas, R26) y denegación del DML directo
//! sin sesión: `reglas` solo las escribe `admin`; alertas y acciones solo
//! las ve y decide monitoreo; un cliente no lee ni escribe nada; el job
//! escribe solo por sus funciones acotadas.
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::time::{Duration, UNIX_EPOCH};

use comun::lectura::{ADMIN, BAJIO, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, escenario};
use sqlx::PgPool;
use tracker_api::casos::reglas::evaluar_reglas;
use tracker_api::db::sesion::{TransaccionDeUsuario, transaccion_de_usuario};
use tracker_api::domain::roles::{Rol, Usuario};

const AHORA: i64 = 1_769_904_000;

async fn preparar(pool: &PgPool) {
    escenario(pool).await;
    sqlx::query("SELECT tracker_cambiar_fase(true, 'prueba del motor')")
        .execute(pool)
        .await
        .unwrap();
    // Un disparo real para que haya una alerta y su acción que proteger.
    let unidad: i64 =
        sqlx::query_scalar("SELECT id FROM unidades WHERE cliente_id = $1 AND activo LIMIT 1")
            .bind(BAJIO)
            .fetch_one(pool)
            .await
            .unwrap();
    let viaje: i64 = sqlx::query_scalar(
        "INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio, estado) \
         VALUES ($1, $2, 'TN-MOTOR-A', '2026-02-02', 'en_curso') RETURNING id",
    )
    .bind(BAJIO)
    .bind(unidad)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO viaje_tramos (viaje_id, tramo_numero, estado, operador_monitoreo, \
            salida_carga, salida_carga_real) \
         VALUES ($1, 1, 'en_curso', 'GEO-01', to_timestamp($2), to_timestamp($3))",
    )
    .bind(viaje)
    .bind(AHORA - 7200)
    .bind(AHORA - 7200 + 45 * 60)
    .execute(pool)
    .await
    .unwrap();
    evaluar_reglas(pool, UNIX_EPOCH + Duration::from_secs(AHORA as u64))
        .await
        .unwrap();
}

/// Una transacción como `tracker_app` de un usuario del escenario.
async fn como(pool: &PgPool, usuario: i64) -> TransaccionDeUsuario {
    let (rol, clientes) = match usuario {
        ADMIN => (Rol::Admin, vec![]),
        MONITORISTA => (Rol::Monitorista, vec![]),
        EDITOR_BAJIO => (Rol::ClienteEditor, vec![BAJIO]),
        _ => (Rol::ClienteLector, vec![BAJIO]),
    };
    transaccion_de_usuario(
        pool,
        &Usuario {
            id: usuario,
            rol,
            clientes,
        },
    )
    .await
    .unwrap()
}

async fn contar_como(pool: &PgPool, usuario: i64, tabla: &str) -> i64 {
    let mut tx = como(pool, usuario).await;
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {tabla}")))
        .fetch_one(tx.conexion())
        .await
        .unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_un_cliente_no_lee_alertas_acciones_ni_reglas(pool: PgPool) {
    preparar(&pool).await;
    for usuario in [LECTOR_BAJIO, EDITOR_BAJIO] {
        for tabla in ["alertas", "acciones_propuestas", "reglas"] {
            assert_eq!(
                contar_como(&pool, usuario, tabla).await,
                0,
                "{usuario} en {tabla}"
            );
        }
    }
    // Monitoreo sí ve la alerta, su acción y las 4 reglas.
    assert_eq!(contar_como(&pool, MONITORISTA, "alertas").await, 1);
    assert_eq!(
        contar_como(&pool, MONITORISTA, "acciones_propuestas").await,
        1
    );
    assert_eq!(contar_como(&pool, MONITORISTA, "reglas").await, 4);
    assert_eq!(contar_como(&pool, ADMIN, "alertas").await, 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_sin_usuario_no_se_ve_ninguna_fila(pool: PgPool) {
    preparar(&pool).await;
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *tx)
        .await
        .unwrap();
    for tabla in ["alertas", "acciones_propuestas", "reglas"] {
        let n: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {tabla}")))
                .fetch_one(&mut *tx)
                .await
                .unwrap();
        assert_eq!(n, 0, "sin filtro en {tabla}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_solo_admin_efectivo_escribe_reglas(pool: PgPool) {
    preparar(&pool).await;
    for usuario in [MONITORISTA, EDITOR_BAJIO, LECTOR_BAJIO] {
        let mut tx = como(&pool, usuario).await;
        let resultado = sqlx::query(
            "UPDATE reglas SET umbral = 31, updated_at = now() WHERE clave = 'salida_tarde'",
        )
        .execute(tx.conexion())
        .await
        .unwrap();
        assert_eq!(
            resultado.rows_affected(),
            0,
            "usuario {usuario} no debe tocar reglas"
        );
    }
    let mut tx = como(&pool, ADMIN).await;
    let resultado = sqlx::query(
        "UPDATE reglas SET umbral = 31, updated_at = now() WHERE clave = 'salida_tarde'",
    )
    .execute(tx.conexion())
    .await
    .unwrap();
    assert_eq!(resultado.rows_affected(), 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_el_servicio_sin_sesion_no_escribe_directo(pool: PgPool) {
    preparar(&pool).await;
    for sentencia in [
        "INSERT INTO alertas (regla_id, alcance) VALUES (1, 'viaje:999')",
        "UPDATE alertas SET estado = 'resuelta', resuelta_por = 'auto', resuelta_en = now()",
        "INSERT INTO acciones_propuestas (alerta_id, tipo) VALUES (1, 'tarea')",
        "UPDATE reglas SET umbral = 1",
        "UPDATE viajes SET folio = 'X'",
    ] {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE tracker_servicio")
            .execute(&mut *tx)
            .await
            .unwrap();
        let error = sqlx::query(sqlx::AssertSqlSafe(sentencia.to_owned()))
            .execute(&mut *tx)
            .await
            .unwrap_err();
        let codigo = error.as_database_error().and_then(|b| b.code());
        assert_eq!(codigo.as_deref(), Some("42501"), "{sentencia}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_tracker_app_sin_permiso_no_inserta_alertas_ni_acciones(pool: PgPool) {
    preparar(&pool).await;
    for sentencia in [
        "INSERT INTO alertas (regla_id, alcance) VALUES (1, 'viaje:999')",
        "INSERT INTO acciones_propuestas (alerta_id, tipo) VALUES (1, 'tarea')",
        "INSERT INTO reglas (clave, nombre, umbral, unidad, severidad) \
         VALUES ('otra', 'Otra', 1, 'min', 'baja')",
    ] {
        let mut tx = como(&pool, MONITORISTA).await;
        let error = sqlx::query(sqlx::AssertSqlSafe(sentencia.to_owned()))
            .execute(tx.conexion())
            .await
            .unwrap_err();
        let codigo = error.as_database_error().and_then(|b| b.code());
        assert_eq!(codigo.as_deref(), Some("42501"), "{sentencia}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_avisar_cliente_solo_desde_monitoreo_y_solo_pendiente(pool: PgPool) {
    preparar(&pool).await;
    // La acción creada es abrir_incidencia: este tipo no publica avisos.
    let mut tx = como(&pool, MONITORISTA).await;
    let id: Option<i64> = sqlx::query_scalar(
        "SELECT tracker_publicar_aviso_de_accion(1, 'Aviso de prueba del motor.')",
    )
    .fetch_one(tx.conexion())
    .await
    .unwrap();
    assert_eq!(
        id, None,
        "una acción que no es avisar_cliente no publica nada"
    );

    // Un cliente ni siquiera puede llamarla.
    let mut tx = como(&pool, LECTOR_BAJIO).await;
    let error = sqlx::query("SELECT tracker_publicar_aviso_de_accion(1, 'Aviso')")
        .execute(tx.conexion())
        .await
        .unwrap_err();
    assert_eq!(
        error.as_database_error().and_then(|b| b.code()).as_deref(),
        Some("42501")
    );
}
