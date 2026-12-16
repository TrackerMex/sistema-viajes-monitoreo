//! migracion-convivencia-lectura: capacidad, exclusión con el corte y marca de origen.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use sqlx::{Executor, PgPool};
use std::time::Duration;
use tracker_api::db::{fase, sesion};
use tracker_api::domain::roles::{Rol, Usuario};
use tracker_api::error::AppError;

fn codigo(error: sqlx::Error, esperado: &str) {
    assert_eq!(
        error.as_database_error().unwrap().code().as_deref(),
        Some(esperado),
        "{error}"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_fila_unica_apagada_y_cambio_auditado_solo_por_el_dueno(pool: PgPool) {
    let filas: Vec<(bool, bool, String)> =
        sqlx::query_as("SELECT unica, encendida, cambiada_por FROM capacidad_escritura")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(filas, [(true, false, "instalación".into())]);
    codigo(
        pool.execute("INSERT INTO capacidad_escritura DEFAULT VALUES")
            .await
            .unwrap_err(),
        "23505",
    );
    codigo(
        pool.execute("INSERT INTO capacidad_escritura(unica) VALUES(false)")
            .await
            .unwrap_err(),
        "23514",
    );

    for rol in [
        "SET LOCAL ROLE tracker_app",
        "SET LOCAL ROLE tracker_servicio",
    ] {
        let mut tx = pool.begin().await.unwrap();
        tx.execute(rol).await.unwrap();
        assert!(
            !sqlx::query_scalar::<_, bool>("SELECT encendida FROM capacidad_escritura")
                .fetch_one(&mut *tx)
                .await
                .unwrap()
        );
        tx.rollback().await.unwrap();
        for sql in [
            "UPDATE capacidad_escritura SET encendida = true",
            "DELETE FROM capacidad_escritura",
            "INSERT INTO capacidad_escritura DEFAULT VALUES",
            "SELECT tracker_cambiar_fase(true, 'sin permiso')",
        ] {
            let mut tx = pool.begin().await.unwrap();
            tx.execute(rol).await.unwrap();
            codigo(tx.execute(sql).await.unwrap_err(), "42501");
            tx.rollback().await.unwrap();
        }
    }

    for (encender, actor) in [(true, "corte"), (false, "vuelta")] {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SELECT tracker_cambiar_fase($1, $2)")
            .bind(encender)
            .bind(actor)
            .execute(&mut *tx)
            .await
            .unwrap();
        let fila: (bool, String, bool) = sqlx::query_as(
            "SELECT encendida, cambiada_por, cambiada_at BETWEEN now() AND clock_timestamp()
             FROM capacidad_escritura",
        )
        .fetch_one(&mut *tx)
        .await
        .unwrap();
        assert_eq!(fila, (encender, actor.into(), true));
        tx.commit().await.unwrap();
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_r12_el_corte_espera_al_commit_o_rollback_y_el_escritor_relee(pool: PgPool) {
    let usuario = Usuario {
        id: 1,
        rol: Rol::Admin,
        clientes: vec![],
    };
    for confirmar in [true, false] {
        pool.execute("SELECT tracker_cambiar_fase(true, 'corte')")
            .await
            .unwrap();
        let mut escritura = sesion::transaccion_de_usuario(&pool, &usuario)
            .await
            .unwrap();
        fase::confirmar_escritura(&mut escritura).await.unwrap();
        let mut cambio = pool.begin().await.unwrap();
        // Es el lado compartido, compatible con otros escritores y con R13.
        assert!(
            sqlx::query_scalar::<_, bool>("SELECT pg_try_advisory_xact_lock_shared($1)")
                .bind(fase::CLAVE_FASE)
                .fetch_one(&mut *cambio)
                .await
                .unwrap()
        );
        cambio
            .execute("SET LOCAL lock_timeout = '150ms'")
            .await
            .unwrap();
        codigo(
            cambio
                .execute("SELECT tracker_cambiar_fase(false, 'vuelta')")
                .await
                .unwrap_err(),
            "55P03",
        );
        cambio.rollback().await.unwrap();
        if confirmar {
            escritura.commit().await.unwrap();
        } else {
            escritura.rollback().await.unwrap();
        }
        pool.execute("SELECT tracker_cambiar_fase(false, 'vuelta')")
            .await
            .unwrap();
        let mut siguiente = sesion::transaccion_de_usuario(&pool, &usuario)
            .await
            .unwrap();
        assert_eq!(
            fase::confirmar_escritura(&mut siguiente).await,
            Err(AppError::SoloLectura)
        );
        siguiente.rollback().await.unwrap();
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_la_tarea_en_cola_lee_la_fase_confirmada_despues_de_la_espera(pool: PgPool) {
    pool.execute("SELECT tracker_cambiar_fase(true, 'corte')")
        .await
        .unwrap();
    let mut vuelta = pool.begin().await.unwrap();
    vuelta
        .execute("SELECT tracker_cambiar_fase(false, 'vuelta')")
        .await
        .unwrap();
    let mut tarea = pool.begin().await.unwrap();
    tarea
        .execute("SET LOCAL ROLE tracker_servicio")
        .await
        .unwrap();
    let pid: i32 = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(&mut *tarea)
        .await
        .unwrap();

    // No confirmar la vuelta hasta observar la espera real del otro lado.
    // Leer la fila en la misma sentencia que toma el bloqueo daría la foto anterior.
    let confirmar_vuelta = async {
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let esperando: bool = sqlx::query_scalar(
                    "SELECT EXISTS (SELECT 1 FROM pg_locks
                        WHERE pid = $1 AND locktype = 'advisory' AND NOT granted)",
                )
                .bind(pid)
                .fetch_one(&mut *vuelta)
                .await
                .unwrap();
                if esperando {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("la tarea no esperó el bloqueo exclusivo");
        vuelta.commit().await.unwrap();
    };
    let (resultado, ()) = tokio::join!(fase::confirmar_escritura(&mut tarea), confirmar_vuelta);
    assert_eq!(resultado, Err(AppError::SoloLectura));
    tarea.rollback().await.unwrap();

    // Si el servicio pierde permiso de lectura tampoco se confirma nada.
    pool.execute(
        "SELECT tracker_cambiar_fase(true, 'corte');
                  REVOKE SELECT ON capacidad_escritura FROM tracker_servicio",
    )
    .await
    .unwrap();
    let mut tarea = pool.begin().await.unwrap();
    tarea
        .execute("SET LOCAL ROLE tracker_servicio")
        .await
        .unwrap();
    assert_eq!(
        fase::confirmar_escritura(&mut tarea).await,
        Err(AppError::SoloLectura)
    );
    tarea.rollback().await.unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r20_r25_solo_la_marca_del_ultimo_exito_por_inicio(pool: PgPool) {
    let vacia: bool = sqlx::query_scalar("SELECT tracker_ultimo_refresco() IS NULL")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(vacia);
    pool.execute(
        "INSERT INTO importador_corridas(modo, iniciada_at, terminada_at, codigo_salida, marca_origen, resumen)
         VALUES ('incremental','2026-12-12 11:00Z','2026-12-12 11:05Z',0,'2026-12-12 11:01Z','{}'),
                ('completo','2026-12-12 10:00Z','2026-12-12 10:05Z',0,'2026-12-12 10:01Z','{}'),
                ('incremental','2026-12-12 12:00Z','2026-12-12 12:05Z',1,NULL,'{}')",
    ).await.unwrap();
    for rol in [
        "SET LOCAL ROLE tracker_app",
        "SET LOCAL ROLE tracker_servicio",
    ] {
        let mut tx = pool.begin().await.unwrap();
        tx.execute(rol).await.unwrap();
        assert!(
            sqlx::query_scalar::<_, bool>(
                "SELECT tracker_ultimo_refresco() = '2026-12-12 11:01Z'::timestamptz"
            )
            .fetch_one(&mut *tx)
            .await
            .unwrap()
        );
        codigo(
            tx.execute("SELECT resumen FROM importador_corridas")
                .await
                .unwrap_err(),
            "42501",
        );
        tx.rollback().await.unwrap();
    }
}
