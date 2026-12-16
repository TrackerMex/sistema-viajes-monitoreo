//! La fase de escritura cerca las tres vías de importación antes de llamar al origen.
#![allow(clippy::unwrap_used)]
mod comun;
use comun::{
    importador::{binario, todo},
    url_postgres_de,
};
use sqlx::PgPool;
use std::{net::TcpListener, time::Duration};
use tracker_api::config::ConfigImportador;

#[test]
fn r14_fuera_de_local_se_exige_tls_y_no_se_acepta_degradar_la_conexion() {
    for (host, esperado) in [
        ("localhost", true),
        ("127.0.0.1", true),
        ("[::1]", true),
        ("remoto.invalid", false),
        ("localhost.ejemplo.invalid", false),
    ] {
        for (ssl, seguro) in [
            ("", false),
            ("?ssl-mode=disabled", false),
            ("?ssl-mode=preferred", false),
            ("?ssl-mode=required", true),
            ("?ssl-mode=verify_ca", true),
            ("?ssl-mode=VERIFY_IDENTITY", true),
            ("?ssl-mode=required&ssl-mode=disabled", false),
        ] {
            let config = ConfigImportador::desde(|n| match n {
                "DATABASE_URL" => Some("postgres://localhost/prueba".into()),
                "LEGACY_DATABASE_URL" => Some(format!("mysql://{host}/prueba{ssl}")),
                _ => None,
            });
            assert_eq!(config.is_ok(), esperado || seguro, "{host} {ssl}");
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_todos_los_comandos_rechazan_el_corte_antes_de_tocar_clerk_y_maria(pool: PgPool) {
    let espia = TcpListener::bind("127.0.0.1:0").unwrap();
    espia.set_nonblocking(true).unwrap();
    let dir = espia.local_addr().unwrap();
    let pg = url_postgres_de(&pool);
    let maria = format!("mysql://{dir}/prueba");
    let clerk = format!("http://{dir}");
    let variables = [
        ("DATABASE_URL", pg.as_str()),
        ("LEGACY_DATABASE_URL", maria.as_str()),
        ("CLERK_SECRET_KEY", "sk_test_sintetica"),
        ("CLERK_API_URL", clerk.as_str()),
    ];
    let verificar = |codigo: i32, contenido: &str| {
        for args in [
            &["importar", "completo"][..],
            &["importar", "incremental"],
            &["clerk", "importar", "--usuario", "1", "--simular"],
            &["clerk", "sincronizar"],
            &["clerk", "sincronizar", "--simular"],
        ] {
            let salida = binario(args, &variables, Duration::from_secs(3));
            assert_eq!(salida.status.code(), Some(codigo), "{args:?}");
            assert!(todo(&salida).contains(contenido), "{args:?}");
            assert!(espia.accept().is_err());
        }
    };
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT tracker_cambiar_fase(true,'prueba')")
        .execute(&mut *tx)
        .await
        .unwrap();
    verificar(4, "Hay un cambio de fase en curso");
    tx.commit().await.unwrap();
    verificar(5, "este comando no corre después del corte");
    sqlx::query("DELETE FROM capacidad_escritura")
        .execute(&pool)
        .await
        .unwrap();
    verificar(1, "No se pudo leer la fase de escritura");
    assert_eq!(
        comun::importador::filas(&pool, "importador_corridas").await,
        0
    );
}

/// Detiene cada comando en la misma tabla, ya dentro de la fase protegida.
/// No se usa una pausa fija para adivinar si el proceso arrancó.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_el_corte_espera_al_importador_y_a_los_dos_comandos_de_clerk(pool: PgPool) {
    use comun::maria::{self, BaseMaria};
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let falso = comun::clerk::ClerkFalso::iniciar().await;
    for args in [
        &["importar", "completo"][..],
        &["clerk", "importar", "--usuario", "1"],
        &["clerk", "sincronizar", "--simular"],
    ] {
        sqlx::query("SELECT tracker_cambiar_fase(false,'prueba')")
            .execute(&pool)
            .await
            .unwrap();
        let mut pausa = pool.begin().await.unwrap();
        sqlx::query("LOCK TABLE usuarios, vinculos_clerk IN ACCESS EXCLUSIVE MODE")
            .execute(&mut *pausa)
            .await
            .unwrap();
        let pg = url_postgres_de(&pool);
        let origen = base.url_lector();
        let url = falso.url.clone();
        let clave = comun::clerk::clave_secreta_de_prueba();
        let ejecutar = move || {
            binario(
                args,
                &[
                    ("DATABASE_URL", &pg),
                    ("LEGACY_DATABASE_URL", &origen),
                    ("CLERK_SECRET_KEY", clave.as_str()),
                    ("CLERK_API_URL", url.as_str()),
                ],
                Duration::from_secs(20),
            )
        };
        let primera = tokio::task::spawn_blocking(ejecutar.clone());
        tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                let espera: bool = sqlx::query_scalar(
                    "SELECT EXISTS(
                       SELECT 1 FROM pg_locks
                       WHERE database=(SELECT oid FROM pg_database WHERE datname=current_database())
                         AND relation IN ('usuarios'::regclass, 'vinculos_clerk'::regclass)
                         AND NOT granted
                    )",
                )
                .fetch_one(&pool)
                .await
                .unwrap();
                if espera {
                    break;
                }
                assert!(
                    !primera.is_finished(),
                    "el comando terminó antes de alcanzar el bloqueo {args:?}"
                );
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
        })
        .await
        .unwrap();
        // La propia sesión que modifica la base debe proteger el corte.
        // Otra conexión ociosa podría desconectarse sin cancelar el trabajo.
        let misma_sesion: bool = sqlx::query_scalar(
            "SELECT EXISTS (
                SELECT 1 FROM pg_locks espera JOIN pg_locks fase USING (pid, database)
                WHERE espera.database=(SELECT oid FROM pg_database WHERE datname=current_database())
                  AND espera.relation IN ('usuarios'::regclass,'vinculos_clerk'::regclass)
                  AND NOT espera.granted AND fase.granted AND fase.locktype='advisory'
                  AND fase.mode='ShareLock' AND fase.objsubid=1
                  AND (fase.classid::bigint << 32) + fase.objid::bigint = $1
            )",
        )
        .bind(tracker_api::db::fase::CLAVE_FASE)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert!(
            misma_sesion,
            "el trabajo y su guarda se separaron en {args:?}"
        );
        let mut cambiar = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL lock_timeout='250ms'")
            .execute(&mut *cambiar)
            .await
            .unwrap();
        let error = sqlx::query("SELECT tracker_cambiar_fase(true,'prueba')")
            .execute(&mut *cambiar)
            .await
            .unwrap_err();
        assert_eq!(
            error.as_database_error().unwrap().code().as_deref(),
            Some("55P03")
        );
        cambiar.rollback().await.unwrap();
        pausa.rollback().await.unwrap();
        let salida = primera.await.unwrap();
        assert_eq!(salida.status.code(), Some(0), "{args:?}");
        sqlx::query("SELECT tracker_cambiar_fase(true,'prueba')")
            .execute(&pool)
            .await
            .unwrap();
        assert_eq!(ejecutar().status.code(), Some(5));
    }
}
