//! Verificación del proceso real de refresco con bases y usuarios por prueba.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::clerk::{ClerkFalso, MARCADOR_CLERK, clave_secreta_de_prueba};
use comun::importador::{binario, filas, todo};
use comun::maria::{BaseMaria, CON_SEED};
use comun::url_postgres_de;
use sqlx::PgPool;
use std::process::Output;
use std::time::Duration;

fn variables(pool: &PgPool, maria: &BaseMaria, clerk: &ClerkFalso) -> Vec<(String, String)> {
    let mut variables = clerk.variables(&url_postgres_de(pool));
    variables.push(("LEGACY_DATABASE_URL".into(), maria.url_lector()));
    variables
}

async fn refrescar(pool: &PgPool, maria: &BaseMaria, clerk: &ClerkFalso, codigo: i32) -> Output {
    let variables = variables(pool, maria, clerk);
    let salida = tokio::task::spawn_blocking(move || {
        let entorno: Vec<_> = variables
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        binario(&["refrescar"], &entorno, Duration::from_secs(25))
    })
    .await
    .unwrap();
    let texto = todo(&salida);
    for prohibido in [
        "@bitacora.local",
        "PruebaHash",
        MARCADOR_CLERK,
        &clave_secreta_de_prueba(),
        &maria.usuario,
    ] {
        assert!(!texto.contains(prohibido), "datos privados en la salida");
    }
    assert_eq!(salida.status.code(), Some(codigo), "{texto}");
    salida
}

#[test]
fn r14_valida_antes_de_conectar_y_no_repite_valores() {
    let clave = clave_secreta_de_prueba();
    let entorno = [
        ("DATABASE_URL", "postgres://localhost:1/db"),
        ("LEGACY_DATABASE_URL", "mysql://localhost:1/base"),
        ("CLERK_SECRET_KEY", &clave),
        ("CLERK_API_URL", "http://127.0.0.1:1"),
        ("SENTRY_DSN", "https://sentry.invalid/1"),
    ];
    for argumentos in [
        vec!["refrescar", "--cada"],
        vec!["refrescar", "--cada", "0"],
        vec!["refrescar", "--cada", "61"],
        vec!["refrescar", "--cada", "3.5"],
        vec!["refrescar", "--cada", "1", "--cada", "2"],
        vec!["refrescar", "NO_REPETIR"],
    ] {
        let salida = binario(&argumentos, &[], Duration::from_secs(3));
        assert_eq!(salida.status.code(), Some(1));
        let texto = todo(&salida);
        assert!(texto.contains("tracker-api refrescar [--cada <minutos>]"));
        assert!(!texto.contains("NO_REPETIR"));
    }
    for (indice, valor) in [
        (0, "NO_REPETIR"),
        (1, "NO_REPETIR"),
        (2, "NO_REPETIR"),
        (3, "NO_REPETIR"),
        (4, "http://NO_REPETIR.invalid"),
        (1, "mysql://NO_REPETIR.invalid/base?ssl-mode=preferred"),
    ] {
        let mut prueba = entorno;
        prueba[indice].1 = valor;
        let salida = binario(&["refrescar"], &prueba, Duration::from_secs(3));
        assert_eq!(salida.status.code(), Some(1));
        let texto = todo(&salida);
        assert!(texto.contains(prueba[indice].0));
        assert!(!texto.contains("NO_REPETIR"));
        if valor.starts_with("mysql") {
            assert!(texto.contains("fuera del equipo local"));
        }
    }
}

#[sqlx::test(migrations = false)]
async fn r15_migra_antes_de_importar_y_rechaza_cuentas_con_escritura(pool: PgPool) {
    let maria = BaseMaria::nueva(CON_SEED).await;
    let clerk = ClerkFalso::iniciar().await;
    refrescar(&pool, &maria, &clerk, 0).await;
    assert_eq!(filas(&pool, "importador_corridas").await, 1);
    let original = maria.checksums().await;
    for permisos in ["INSERT", "ALL PRIVILEGES"] {
        maria
            .ejecutar(&format!(
                "GRANT {permisos} ON `{}`.* TO '{}'@'%'",
                maria.nombre, maria.usuario
            ))
            .await;
        let salida = refrescar(&pool, &maria, &clerk, 1).await;
        assert!(todo(&salida).contains("cuenta de MariaDB con permisos de escritura"));
        assert_eq!(filas(&pool, "importador_corridas").await, 1);
    }
    assert!(clerk.peticiones().is_empty());
    assert_eq!(original, maria.checksums().await);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_un_ciclo_sin_vinculos_purga_corridas_y_omite_clerk(pool: PgPool) {
    let maria = BaseMaria::nueva(CON_SEED).await;
    let clerk = ClerkFalso::iniciar().await;
    sqlx::query(
        "INSERT INTO importador_corridas (modo, iniciada_at, terminada_at, codigo_salida, resumen)
         VALUES ('completo', now() - interval '31 days', now(), 1, '{}')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let salida = refrescar(&pool, &maria, &clerk, 0).await;
    assert!(todo(&salida).contains("vinculos_clerk"));
    assert!(clerk.peticiones().is_empty());
    let corridas: Vec<(String, i16)> =
        sqlx::query_as("SELECT modo,codigo_salida FROM importador_corridas ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(corridas, [("incremental".into(), 0)]);
    assert_eq!(filas(&pool, "viajes").await, 4);
}

/// El bloqueo exclusivo de la fase puede tomarse si no hay ningún comando
/// en curso. Postgres lo suelta al terminar esta consulta sin transacción.
async fn corte_disponible(pool: &PgPool) -> bool {
    sqlx::query_scalar("SELECT pg_try_advisory_xact_lock($1)")
        .bind(tracker_api::db::fase::CLAVE_FASE)
        .fetch_one(pool)
        .await
        .unwrap()
}

struct Proceso(std::process::Child);

impl Proceso {
    fn lanzar(pool: &PgPool, maria: &BaseMaria, clerk: &ClerkFalso) -> Self {
        Self(
            std::process::Command::new(env!("CARGO_BIN_EXE_tracker-api"))
                .args(["refrescar", "--cada", "60"])
                .env_clear()
                .envs(variables(pool, maria, clerk))
                .spawn()
                .unwrap(),
        )
    }

    async fn esperar(&mut self, mut listo: impl AsyncFnMut() -> bool) {
        tokio::time::timeout(Duration::from_secs(20), async {
            while !listo().await {
                assert!(
                    self.0.try_wait().unwrap().is_none(),
                    "refresco terminó antes del punto de corte"
                );
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("no se alcanzó el punto de corte");
    }

    async fn terminar(mut self, pool: &PgPool) {
        let pid = self.0.id();
        assert!(
            std::process::Command::new("kill")
                .arg("-TERM")
                .arg(pid.to_string())
                .status()
                .unwrap()
                .success()
        );
        let estado = tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if let Some(estado) = self.0.try_wait().unwrap() {
                    return estado;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .unwrap();
        assert_eq!(estado.code(), Some(0));
        tokio::time::timeout(Duration::from_secs(2), async {
            while !corte_disponible(pool).await {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("el proceso dejó bloqueado el corte");
    }
}
impl Drop for Proceso {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_sigterm_antes_de_commit_revierte_despues_conserva_y_suelta_bloqueos(pool: PgPool) {
    let maria = BaseMaria::nueva(CON_SEED).await;
    let clerk = ClerkFalso::iniciar().await;
    sqlx::raw_sql(
        "CREATE FUNCTION pausar() RETURNS trigger LANGUAGE plpgsql AS $$
       BEGIN PERFORM pg_advisory_xact_lock(118118); RETURN NEW; END $$;
       CREATE TRIGGER antes_de_commit BEFORE INSERT ON importador_corridas
       FOR EACH ROW EXECUTE FUNCTION pausar()",
    )
    .execute(&pool)
    .await
    .unwrap();
    let mut bloqueo = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(118118)")
        .execute(&mut *bloqueo)
        .await
        .unwrap();
    let mut proceso = Proceso::lanzar(&pool, &maria, &clerk);
    proceso
        .esperar(async || {
            sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM pg_locks
              WHERE locktype='advisory'
                AND database=(SELECT oid FROM pg_database WHERE datname=current_database())
                AND objid=118118 AND NOT granted)",
            )
            .fetch_one(&pool)
            .await
            .unwrap()
        })
        .await;
    assert!(!corte_disponible(&pool).await);
    proceso.terminar(&pool).await;
    bloqueo.rollback().await.unwrap();
    assert_eq!(filas(&pool, "importador_corridas").await, 0);
    assert_eq!(filas(&pool, "viajes").await, 0);
    let mut proceso = Proceso::lanzar(&pool, &maria, &clerk);
    proceso
        .esperar(async || {
            filas(&pool, "importador_corridas").await == 1 && corte_disponible(&pool).await
        })
        .await;
    proceso.terminar(&pool).await;
    assert_eq!(filas(&pool, "viajes").await, 4);
    refrescar(&pool, &maria, &clerk, 0).await;
    assert_eq!(filas(&pool, "importador_corridas").await, 2);
}

const HASH: &str = "$2y$10$PruebaSalPruebaSalPrueaPruebaHashPruebaHashPruebaHash";

async fn preparar_clerk(pool: &PgPool, maria: &BaseMaria, clerk: &ClerkFalso) {
    maria
        .ejecutar(&format!(
            "UPDATE usuarios SET password_hash='{HASH}', activo=1,
         email=CONCAT('lector',id,'@example.com')"
        ))
        .await;
    let id = clerk.con_usuario("3", "lector3@example.com");
    sqlx::query(
        "INSERT INTO vinculos_clerk (usuario_id,clerk_user_id,correo_enviado,huella_clave)
         VALUES (3,$1,'lector3@example.com',$2)",
    )
    .bind(id)
    .bind(tracker_api::clerk::digest::huella(HASH))
    .execute(pool)
    .await
    .unwrap();
}

async fn comprobar_conciliacion(pool: &PgPool, maria: &BaseMaria, clerk: &ClerkFalso) {
    refrescar(pool, maria, clerk, 0).await;
    assert_eq!(filas(pool, "vinculos_clerk").await, 3);
    let mut ids: Vec<String> = clerk
        .usuarios()
        .into_iter()
        .map(|usuario| usuario.external_id.unwrap())
        .collect();
    ids.sort();
    assert_eq!(ids, ["1", "2", "3"]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_sigterm_entre_usuarios_conserva_vinculos(pool: PgPool) {
    let maria = BaseMaria::nueva(CON_SEED).await;
    let clerk = ClerkFalso::iniciar().await;
    preparar_clerk(&pool, &maria, &clerk).await;
    clerk.demorar("external_id=2", Duration::from_secs(30), 1);
    let mut proceso = Proceso::lanzar(&pool, &maria, &clerk);
    proceso
        .esperar(async || {
            clerk
                .peticiones()
                .iter()
                .any(|p| p.ruta.contains("external_id=2"))
        })
        .await;
    assert!(!corte_disponible(&pool).await);
    proceso.terminar(&pool).await;
    assert_eq!(filas(&pool, "vinculos_clerk").await, 2);
    comprobar_conciliacion(&pool, &maria, &clerk).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_sigterm_con_alta_aceptada_y_respuesta_perdida_concilia_por_external_id(pool: PgPool) {
    use axum::{Json, Router, routing::get};
    use serde_json::{Value, json};
    let maria = BaseMaria::nueva(CON_SEED).await;
    let clerk = ClerkFalso::iniciar().await;
    preparar_clerk(&pool, &maria, &clerk).await;
    // La primera alta se ejecuta en el doble pero el cliente jamás ve la respuesta.
    let registrado = clerk.clone();
    let app = Router::new().route(
        "/v1/users",
        get(async || Json(json!([]))).post(async move |Json(cuerpo): Json<Value>| {
            registrado.con_usuario(
                cuerpo["external_id"].as_str().unwrap(),
                cuerpo["email_address"][0].as_str().unwrap(),
            );
            std::future::pending::<()>().await
        }),
    );
    let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut sin_respuesta = clerk.clone();
    sin_respuesta.url = format!("http://{}", socket.local_addr().unwrap());
    let servidor = tokio::spawn(async move { axum::serve(socket, app).await.unwrap() });
    let mut proceso = Proceso::lanzar(&pool, &maria, &sin_respuesta);
    proceso.esperar(async || clerk.usuarios().len() == 2).await;
    assert!(!corte_disponible(&pool).await);
    // Ni otro refresco ni el importador manual deben poder desplazar
    // esta corrida en el historial mientras Clerk responde (R16 y R17).
    let mut competencia = pool.begin().await.unwrap();
    assert!(
        !tracker_api::importador::destino::tomar_bloqueo(&mut competencia)
            .await
            .unwrap()
    );
    competencia.rollback().await.unwrap();
    proceso.terminar(&pool).await;
    servidor.abort();
    assert_eq!(filas(&pool, "vinculos_clerk").await, 1);
    comprobar_conciliacion(&pool, &maria, &clerk).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_clerk_con_errores_solo_informa_conteos(pool: PgPool) {
    let maria = BaseMaria::nueva(CON_SEED).await;
    let clerk = ClerkFalso::iniciar().await;
    preparar_clerk(&pool, &maria, &clerk).await;
    clerk.fallar("POST /v1/users", 422, "mal", 1);
    let salida = refrescar(&pool, &maria, &clerk, 0).await;
    let texto = todo(&salida);
    assert!(
        texto.contains("error=1") && texto.contains("creado=1"),
        "{texto}"
    );
    assert!(!texto.contains("@example.com"));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_r17_choque_fuera_de_ventana_reintenta_y_solo_alerta_si_falla_el_completo(
    pool: PgPool,
) {
    let maria = BaseMaria::nueva(CON_SEED).await;
    let clerk = ClerkFalso::iniciar().await;
    maria
        .ejecutar("UPDATE clientes SET slug='anterior',updated_at='2020-01-01' WHERE id=1")
        .await;
    refrescar(&pool, &maria, &clerk, 0).await;
    // El cambio de la primera fila no entra en la ventana. En PostgreSQL
    // el slug aún está ocupado al recibir la segunda fila por incremental.
    maria
        .ejecutar(
            "UPDATE clientes SET slug='nuevo',updated_at=updated_at WHERE id=1;
        INSERT INTO clientes (id,nombre,slug,activo) VALUES(33,'Ejemplo','anterior',1)",
        )
        .await;
    let salida = refrescar(&pool, &maria, &clerk, 0).await;
    assert!(!todo(&salida).contains("incremental con código 2"));
    let corridas: Vec<(String, i16)> =
        sqlx::query_as("SELECT modo,codigo_salida FROM importador_corridas ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        corridas,
        [
            ("incremental".into(), 0),
            ("incremental".into(), 2),
            ("completo".into(), 0)
        ]
    );
    assert_eq!(filas(&pool, "clientes").await, 3);
    // Una columna obligatoria ausente tampoco se resuelve con el completo.
    maria
        .ejecutar("ALTER TABLE clientes DROP COLUMN nombre")
        .await;
    let salida = refrescar(&pool, &maria, &clerk, 2).await;
    assert!(todo(&salida).contains("incremental con código 2 y completo con código 2"));
    assert_eq!(filas(&pool, "clientes").await, 3);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_r17_tras_el_corte_no_sincroniza_no_purga_y_avisa_con_codigo_5(pool: PgPool) {
    let maria = BaseMaria::nueva(CON_SEED).await;
    let clerk = ClerkFalso::iniciar().await;
    sqlx::raw_sql(
        "INSERT INTO importador_corridas (modo,iniciada_at,terminada_at,codigo_salida,resumen)
       VALUES ('completo', now()-interval '31 days',now(),1,'{}');
       SELECT tracker_cambiar_fase(true,'prueba');",
    )
    .execute(&pool)
    .await
    .unwrap();
    let salida = refrescar(&pool, &maria, &clerk, 5).await;
    assert!(todo(&salida).contains("código 5"));
    assert_eq!(filas(&pool, "importador_corridas").await, 1);
    assert_eq!(filas(&pool, "viajes").await, 0);
    assert!(clerk.peticiones().is_empty());
}
