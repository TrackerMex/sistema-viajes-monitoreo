//! migracion-auth-roles, R19–R25: `tracker-api clerk importar|sincronizar`
//! contra un Clerk falso (`comun::clerk::ClerkFalso`). El CI no llama a
//! Clerk: la única prueba contra Clerk real está marcada `#[ignore]` y la
//! corre el humano con su instancia de desarrollo.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeMap;
use std::process::Output;
use std::time::{Duration, Instant};

use comun::clerk::{ClerkFalso, MARCADOR_CLERK, clave_secreta_de_prueba};
use comun::importador::{binario, todo};
use serde_json::json;
use sqlx::{AssertSqlSafe, PgPool};
use tracker_api::clerk::backend::espera_de_retry_after;
use tracker_api::clerk::digest::{digest_bcrypt, huella};

/// Un hash bcrypt con la forma de los del PHP (`$2y$`), inventado.
const HASH_A: &str = "$2y$10$PruebaSalPruebaSalPrueaPruebaHashPruebaHashPruebaHash";
const HASH_B: &str = "$2y$10$OtraSalOtraSalOtraSalOOtroHashOtroHashOtroHashOtroHas";

/// Clientes y usuarios de las pruebas de `clerk`. Los correos y hashes no
/// deben salir nunca en la salida (R23).
fn usuarios_sql() -> String {
    format!(
        "INSERT INTO usuarios (id, email, password_hash, nombre, role, activo) VALUES
           (1, 'uno@example.com', '{HASH_A}', 'Uno', 'lector', true),
           (2, 'dos@example.com', '{HASH_A}', 'Dos', 'lector', true),
           (3, 'tres.nuevo@example.com', '{HASH_A}', 'Tres', 'editor', true),
           (4, 'cuatro@example.com', '{HASH_B}', 'Cuatro', 'admin', true),
           (5, 'cinco@example.com', '{HASH_A}', 'Cinco', 'lector', false),
           (7, 'siete@example.com', '{HASH_A}', 'Siete', 'lector', true),
           (8, 'ocho@example.com', '{HASH_A}', 'Ocho', 'lector', false);"
    )
}

/// Ejecuta `tracker-api clerk …` sin bloquear el hilo del Clerk falso.
async fn clerk(argumentos: &[&str], variables: Vec<(String, String)>) -> Output {
    let mut todos = vec!["clerk".to_owned()];
    todos.extend(argumentos.iter().map(|a| (*a).to_owned()));
    tokio::task::spawn_blocking(move || {
        let argumentos: Vec<&str> = todos.iter().map(String::as_str).collect();
        let variables: Vec<(&str, &str)> = variables
            .iter()
            .map(|(n, v)| (n.as_str(), v.as_str()))
            .collect();
        binario(&argumentos, &variables, Duration::from_secs(60))
    })
    .await
    .unwrap()
}

fn url(pool: &PgPool) -> String {
    comun::url_postgres_de(pool)
}

/// `usuario → resultados` de las líneas `usuario <id> <clerk>: <resultados>`.
fn resultados(salida: &Output) -> BTreeMap<i64, (String, String)> {
    String::from_utf8_lossy(&salida.stdout)
        .lines()
        .filter_map(|linea| linea.strip_prefix("usuario "))
        .map(|resto| {
            let (cabeza, resultados) = resto.split_once(": ").unwrap();
            let (id, clerk) = cabeza.split_once(' ').unwrap();
            (
                id.parse().unwrap(),
                (clerk.to_owned(), resultados.to_owned()),
            )
        })
        .collect()
}

/// (clerk_user_id, correo_enviado, huella_clave, baneado) de un vínculo.
type FilaVinculo = (String, Option<String>, Option<String>, bool);

/// Variables de una corrida del binario.
type Variables = Vec<(String, String)>;

/// (clerk_user_id, correo_enviado, huella_clave, baneado) por usuario.
async fn vinculos(pool: &PgPool) -> BTreeMap<i64, FilaVinculo> {
    #[allow(clippy::type_complexity)]
    let filas: Vec<(i64, String, Option<String>, Option<String>, bool)> = sqlx::query_as(
        "SELECT usuario_id, clerk_user_id, correo_enviado::text, huella_clave::text, baneado \
           FROM vinculos_clerk ORDER BY usuario_id",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    filas
        .into_iter()
        .map(|(id, clerk, correo, huella, baneado)| (id, (clerk, correo, huella, baneado)))
        .collect()
}

async fn vincular(pool: &PgPool, id: i64, clerk: &str, correo: &str, hash: &str, baneado: bool) {
    sqlx::query(
        "INSERT INTO vinculos_clerk (usuario_id, clerk_user_id, correo_enviado, huella_clave, \
                                     baneado, sincronizado_at) \
         VALUES ($1, $2, $3, $4, $5, now())",
    )
    .bind(id)
    .bind(clerk)
    .bind(correo)
    .bind(huella(hash))
    .bind(baneado)
    .execute(pool)
    .await
    .unwrap();
}

/// Lo que nunca debe salir (R23).
fn sin_secretos(salida: &Output) {
    let texto = todo(salida);
    for prohibido in [
        HASH_A,
        HASH_B,
        &HASH_A[7..],
        &HASH_B[7..],
        "@example.com",
        &clave_secreta_de_prueba(),
        MARCADOR_CLERK,
    ] {
        assert!(!texto.contains(prohibido), "salió «{prohibido}»: {texto}");
    }
}

// ── R21 ─────────────────────────────────────────────────────────────────

#[test]
fn r21_solo_acepta_bcrypt_2y_2a_2b_coste_04_a_15_y_53_caracteres() {
    let cuerpo = &HASH_A[7..];
    assert_eq!(cuerpo.len(), 53);
    for (hash, esperado) in [
        (format!("$2y$10${cuerpo}"), Some(format!("$2b$10${cuerpo}"))),
        (format!("$2a$04${cuerpo}"), Some(format!("$2a$04${cuerpo}"))),
        (format!("$2b$15${cuerpo}"), Some(format!("$2b$15${cuerpo}"))),
        (format!("$2x$10${cuerpo}"), None),
        (format!("$2y$03${cuerpo}"), None),
        (format!("$2y$16${cuerpo}"), None),
        (format!("$2y$1${cuerpo}"), None),
        (format!("$2y$10${}", &cuerpo[1..]), None),
        (format!("$2y$10${cuerpo}x"), None),
        (format!("$2y$10${}+", &cuerpo[1..]), None),
        (format!(" $2y$10${cuerpo}"), None),
        (
            "$argon2id$v=19$m=65536,t=4,p=1$c2FsdA$aGFzaA".to_owned(),
            None,
        ),
        ("5f4dcc3b5aa765d61d8327deb882cf99".to_owned(), None),
        (String::new(), None),
    ] {
        assert_eq!(digest_bcrypt(&hash), esperado, "{hash}");
    }
}

#[test]
fn r21_la_huella_es_el_sha256_en_hexadecimal_del_hash() {
    assert_eq!(
        huella("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_un_hash_no_importable_no_llama_a_clerk_y_marca_el_usuario(pool: PgPool) {
    sqlx::raw_sql(AssertSqlSafe(usuarios_sql()))
        .execute(&pool)
        .await
        .unwrap();
    sqlx::raw_sql("UPDATE usuarios SET password_hash = 'md5-sin-sal' WHERE id = 1")
        .execute(&pool)
        .await
        .unwrap();
    let falso = ClerkFalso::iniciar().await;

    let salida = clerk(
        &["importar", "--usuario", "1"],
        falso.variables(&url(&pool)),
    )
    .await;

    assert_eq!(salida.status.code(), Some(2), "{}", todo(&salida));
    assert_eq!(
        resultados(&salida).get(&1).map(|(_, r)| r.as_str()),
        Some("error clave_no_importable")
    );
    assert!(falso.peticiones().is_empty(), "{:?}", falso.peticiones());
    assert!(vinculos(&pool).await.is_empty());
}

// ── R25 ─────────────────────────────────────────────────────────────────

#[tokio::test]
async fn r25_variables_y_argumentos_invalidos_terminan_con_1_sin_conectarse() {
    let falso = ClerkFalso::iniciar().await;
    // Una base que nadie escucha: si se conectara, tardaría o fallaría distinto.
    let base = "postgres://tracker:tracker@127.0.0.1:9/tracker".to_owned();
    let clave = clave_secreta_de_prueba();
    let con = |cambios: &[(&str, Option<&str>)]| {
        let mut variables: BTreeMap<String, String> = falso.variables(&base).into_iter().collect();
        for (nombre, valor) in cambios {
            match valor {
                Some(valor) => variables.insert((*nombre).to_owned(), (*valor).to_owned()),
                None => variables.remove(*nombre),
            };
        }
        variables.into_iter().collect::<Vec<_>>()
    };

    let casos: Vec<(Vec<&str>, Variables, &str)> = vec![
        (
            vec!["sincronizar"],
            con(&[("DATABASE_URL", None)]),
            "DATABASE_URL",
        ),
        (
            vec!["sincronizar"],
            con(&[("CLERK_SECRET_KEY", None)]),
            "CLERK_SECRET_KEY",
        ),
        (
            vec!["sincronizar"],
            con(&[("CLERK_SECRET_KEY", Some("pk_test_marcadorvalor"))]),
            "CLERK_SECRET_KEY",
        ),
        (
            vec!["sincronizar"],
            con(&[("CLERK_API_URL", Some("http://marcadorvalor.example.com"))]),
            "CLERK_API_URL",
        ),
        (
            vec!["sincronizar"],
            con(&[(
                "CLERK_API_URL",
                Some("https://api.clerk.com/v1?marcadorvalor"),
            )]),
            "CLERK_API_URL",
        ),
        (vec![], con(&[]), "uso:"),
        (vec!["borrar"], con(&[]), "uso:"),
        (vec!["sincronizar", "--todo"], con(&[]), "uso:"),
        (
            vec!["sincronizar", "--simular", "--simular"],
            con(&[]),
            "uso:",
        ),
        (vec!["importar"], con(&[]), "uso:"),
        (vec!["importar", "--usuario"], con(&[]), "uso:"),
        (vec!["importar", "--usuario", "uno"], con(&[]), "uso:"),
        (vec!["importar", "--usuario", "0"], con(&[]), "uso:"),
        (
            vec!["importar", "--usuario", "1", "--usuario", "2"],
            con(&[]),
            "uso:",
        ),
        (
            vec!["importar", "--usuario", "1", "extra"],
            con(&[]),
            "uso:",
        ),
    ];
    for (argumentos, variables, se_espera) in casos {
        let inicio = Instant::now();
        let salida = clerk(&argumentos, variables).await;
        let texto = todo(&salida);
        assert_eq!(salida.status.code(), Some(1), "{argumentos:?}: {texto}");
        assert!(texto.contains(se_espera), "{argumentos:?}: {texto}");
        assert!(
            !texto.contains("marcadorvalor"),
            "{argumentos:?} repite el valor: {texto}"
        );
        assert!(!texto.contains(&clave), "{argumentos:?}: {texto}");
        assert!(inicio.elapsed() < Duration::from_secs(5), "{argumentos:?}");
    }
    assert!(falso.peticiones().is_empty(), "{:?}", falso.peticiones());
}

// ── R19 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_importar_crea_el_usuario_con_external_id_correo_y_digest_y_lo_vincula(pool: PgPool) {
    sqlx::raw_sql(AssertSqlSafe(usuarios_sql()))
        .execute(&pool)
        .await
        .unwrap();
    let falso = ClerkFalso::iniciar().await;

    let salida = clerk(
        &["importar", "--usuario", "1"],
        falso.variables(&url(&pool)),
    )
    .await;

    assert_eq!(salida.status.code(), Some(0), "{}", todo(&salida));
    let (clerk_id, resultado) = resultados(&salida).remove(&1).unwrap();
    assert_eq!(resultado, "creado");
    let peticiones = falso.peticiones();
    let metodos: Vec<String> = peticiones
        .iter()
        .map(|p| format!("{} {}", p.metodo, p.ruta))
        .collect();
    assert_eq!(metodos, ["GET /v1/users?external_id=1", "POST /v1/users"]);
    assert_eq!(
        peticiones[1].cuerpo,
        Some(json!({
            "external_id": "1",
            "email_address": ["uno@example.com"],
            "password_digest": format!("$2b${}", &HASH_A[4..]),
            "password_hasher": "bcrypt",
        }))
    );
    let creado = falso.usuario(&clerk_id).unwrap();
    assert_eq!(creado.external_id.as_deref(), Some("1"));
    assert_eq!(
        vinculos(&pool).await,
        BTreeMap::from([(
            1,
            (
                clerk_id,
                Some("uno@example.com".to_owned()),
                Some(huella(HASH_A)),
                false
            )
        )])
    );
    sin_secretos(&salida);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_si_ya_existe_en_clerk_lo_vincula_sin_crear_otro(pool: PgPool) {
    sqlx::raw_sql(AssertSqlSafe(usuarios_sql()))
        .execute(&pool)
        .await
        .unwrap();
    let falso = ClerkFalso::iniciar().await;
    let existente = falso.con_usuario("1", "uno@example.com");

    let salida = clerk(
        &["importar", "--usuario", "1"],
        falso.variables(&url(&pool)),
    )
    .await;

    assert_eq!(salida.status.code(), Some(0), "{}", todo(&salida));
    let (clerk_id, resultado) = resultados(&salida).remove(&1).unwrap();
    assert_eq!(clerk_id, existente);
    assert!(resultado.starts_with("vinculado"), "{resultado}");
    assert!(
        !falso
            .peticiones()
            .iter()
            .any(|p| p.metodo == "POST" && p.ruta == "/v1/users"),
        "creó otro: {:?}",
        falso.peticiones()
    );
    assert_eq!(falso.usuarios().len(), 1);
    let vinculo = vinculos(&pool).await.remove(&1).unwrap();
    assert_eq!(vinculo.0, existente);
    sin_secretos(&salida);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_con_simular_no_cambia_clerk_ni_la_base(pool: PgPool) {
    sqlx::raw_sql(AssertSqlSafe(usuarios_sql()))
        .execute(&pool)
        .await
        .unwrap();
    let falso = ClerkFalso::iniciar().await;

    let salida = clerk(
        &["importar", "--usuario", "1", "--simular"],
        falso.variables(&url(&pool)),
    )
    .await;

    assert_eq!(salida.status.code(), Some(0), "{}", todo(&salida));
    assert!(
        resultados(&salida)[&1].1.contains("creado"),
        "{}",
        todo(&salida)
    );
    assert!(todo(&salida).contains("simulación"), "{}", todo(&salida));
    assert!(falso.peticiones().iter().all(|p| !p.cambia()));
    assert!(falso.usuarios().is_empty());
    assert!(vinculos(&pool).await.is_empty());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_usuario_inexistente_inactivo_o_ya_vinculado_termina_con_2(pool: PgPool) {
    sqlx::raw_sql(AssertSqlSafe(usuarios_sql()))
        .execute(&pool)
        .await
        .unwrap();
    vincular(
        &pool,
        7,
        "user_yaVinculado",
        "siete@example.com",
        HASH_A,
        false,
    )
    .await;
    let falso = ClerkFalso::iniciar().await;

    for (id, se_espera) in [("99", "no existe"), ("5", "inactivo"), ("7", "ya tiene")] {
        let salida = clerk(&["importar", "--usuario", id], falso.variables(&url(&pool))).await;
        assert_eq!(salida.status.code(), Some(2), "{id}: {}", todo(&salida));
        assert!(todo(&salida).contains(se_espera), "{id}: {}", todo(&salida));
    }
    assert!(falso.peticiones().is_empty());
    assert_eq!(vinculos(&pool).await.len(), 1);
}

// ── R20 ─────────────────────────────────────────────────────────────────

/// Clerk y vínculos de partida de R20:
/// - 1: activo sin vínculo → `creado`;
/// - 2: activo, baneado en Clerk → `reactivado`;
/// - 3: activo, correo distinto del enviado → `correo_actualizado`;
/// - 4: activo, hash distinto del enviado → `clave_actualizada`;
/// - 5: inactivo sin banear → `baneado`;
/// - 6: vínculo sin usuario → `baneado`;
/// - 7: sin cambios → `sin_cambios`;
/// - 8: inactivo sin vínculo: no está en Clerk, no aparece.
async fn preparar_r20(pool: &PgPool, falso: &ClerkFalso) -> BTreeMap<i64, String> {
    sqlx::raw_sql(AssertSqlSafe(usuarios_sql()))
        .execute(pool)
        .await
        .unwrap();
    let mut ids = BTreeMap::new();
    for (id, correo_en_clerk, hash, baneado) in [
        (2, "dos@example.com", HASH_A, true),
        (3, "tres.viejo@example.com", HASH_A, false),
        (4, "cuatro@example.com", HASH_A, false),
        (5, "cinco@example.com", HASH_A, false),
        (6, "seis@example.com", HASH_A, false),
        (7, "siete@example.com", HASH_A, false),
    ] {
        let clerk_id = falso.con_usuario(&id.to_string(), correo_en_clerk);
        if baneado {
            falso.marcar_baneado(&clerk_id);
        }
        vincular(pool, id, &clerk_id, correo_en_clerk, hash, baneado).await;
        ids.insert(id, clerk_id);
    }
    ids
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r20_sincronizar_hace_en_clerk_solo_lo_que_cambio(pool: PgPool) {
    let falso = ClerkFalso::iniciar().await;
    let ids = preparar_r20(&pool, &falso).await;

    let salida = clerk(&["sincronizar"], falso.variables(&url(&pool))).await;

    assert_eq!(salida.status.code(), Some(0), "{}", todo(&salida));
    let resultados = resultados(&salida);
    let solo: BTreeMap<i64, &str> = resultados
        .iter()
        .map(|(id, (_, r))| (*id, r.as_str()))
        .collect();
    assert_eq!(
        solo,
        BTreeMap::from([
            (1, "creado"),
            (2, "reactivado"),
            (3, "correo_actualizado"),
            (4, "clave_actualizada"),
            (5, "baneado"),
            (6, "baneado"),
            (7, "sin_cambios"),
        ])
    );
    let texto = String::from_utf8_lossy(&salida.stdout).into_owned();
    assert!(
        texto.contains(
            "resumen: baneado 2, clave_actualizada 1, correo_actualizado 1, creado 1, \
             reactivado 1, sin_cambios 1"
        ),
        "{texto}"
    );

    // En Clerk.
    assert!(!falso.usuario(&ids[&2]).unwrap().baneado);
    let tres = falso.usuario(&ids[&3]).unwrap();
    assert_eq!(
        tres.correos
            .iter()
            .map(|(_, c)| c.as_str())
            .collect::<Vec<_>>(),
        ["tres.nuevo@example.com"]
    );
    assert_eq!(
        tres.correo_principal.as_deref(),
        Some(tres.correos[0].0.as_str())
    );
    assert_eq!(
        falso.usuario(&ids[&4]).unwrap().digest,
        Some(format!("$2b${}", &HASH_B[4..]))
    );
    assert!(falso.usuario(&ids[&5]).unwrap().baneado);
    assert!(falso.usuario(&ids[&6]).unwrap().baneado);
    let siete = falso.usuario(&ids[&7]).unwrap();
    assert!(!siete.baneado && siete.digest.is_none());

    // Las peticiones llevan solo los campos de R19 y R20.
    for peticion in falso.peticiones() {
        let campos = peticion.campos();
        let esperados: &[&str] = match (peticion.metodo.as_str(), peticion.ruta.as_str()) {
            ("POST", "/v1/users") => &[
                "email_address",
                "external_id",
                "password_digest",
                "password_hasher",
            ],
            ("POST", "/v1/email_addresses") => &["email_address", "primary", "user_id", "verified"],
            ("PATCH", _) => &["password_digest", "password_hasher"],
            _ => &[],
        };
        assert_eq!(campos, esperados, "{peticion:?}");
    }

    // Los vínculos quedan al día.
    let despues = vinculos(&pool).await;
    assert_eq!(despues[&1].1.as_deref(), Some("uno@example.com"));
    assert_eq!(despues[&1].2, Some(huella(HASH_A)));
    assert!(!despues[&2].3);
    assert_eq!(despues[&3].1.as_deref(), Some("tres.nuevo@example.com"));
    assert_eq!(despues[&4].2, Some(huella(HASH_B)));
    assert!(despues[&5].3 && despues[&6].3);
    assert!(!despues.contains_key(&8));
    sin_secretos(&salida);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r20_sin_vinculos_termina_con_1_sin_llamar_a_clerk(pool: PgPool) {
    sqlx::raw_sql(AssertSqlSafe(usuarios_sql()))
        .execute(&pool)
        .await
        .unwrap();
    let falso = ClerkFalso::iniciar().await;

    let salida = clerk(&["sincronizar"], falso.variables(&url(&pool))).await;

    assert_eq!(salida.status.code(), Some(1), "{}", todo(&salida));
    assert!(
        todo(&salida).contains(
            "Primero importa y prueba un usuario con `tracker-api clerk importar --usuario <id>`"
        ),
        "{}",
        todo(&salida)
    );
    assert!(falso.peticiones().is_empty());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r20_con_simular_no_cambia_clerk_ni_la_base(pool: PgPool) {
    let falso = ClerkFalso::iniciar().await;
    preparar_r20(&pool, &falso).await;
    let antes = vinculos(&pool).await;
    let clerk_antes = format!("{:?}", falso.usuarios());

    let salida = clerk(&["sincronizar", "--simular"], falso.variables(&url(&pool))).await;

    assert_eq!(salida.status.code(), Some(0), "{}", todo(&salida));
    assert_eq!(resultados(&salida).len(), 7, "{}", todo(&salida));
    assert!(todo(&salida).contains("simulación"));
    assert!(falso.peticiones().iter().all(|p| !p.cambia()));
    assert_eq!(format!("{:?}", falso.usuarios()), clerk_antes);
    assert_eq!(vinculos(&pool).await, antes);
}

// ── R22 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_la_segunda_corrida_seguida_no_cambia_nada_en_clerk(pool: PgPool) {
    let falso = ClerkFalso::iniciar().await;
    preparar_r20(&pool, &falso).await;
    let primera = clerk(&["sincronizar"], falso.variables(&url(&pool))).await;
    assert_eq!(primera.status.code(), Some(0), "{}", todo(&primera));
    falso.olvidar_peticiones();

    let segunda = clerk(&["sincronizar"], falso.variables(&url(&pool))).await;

    assert_eq!(segunda.status.code(), Some(0), "{}", todo(&segunda));
    assert!(
        resultados(&segunda)
            .values()
            .all(|(_, r)| r == "sin_cambios"),
        "{}",
        todo(&segunda)
    );
    assert!(
        falso.peticiones().iter().all(|p| !p.cambia()),
        "{:?}",
        falso.peticiones()
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_un_usuario_creado_sin_vinculo_se_vincula_sin_crear_otro(pool: PgPool) {
    let falso = ClerkFalso::iniciar().await;
    preparar_r20(&pool, &falso).await;
    // La corrida anterior creó a 1 en Clerk y se cortó antes de guardar su vínculo.
    let huerfano = falso.con_usuario("1", "uno@example.com");

    let salida = clerk(&["sincronizar"], falso.variables(&url(&pool))).await;

    assert_eq!(salida.status.code(), Some(0), "{}", todo(&salida));
    let (clerk_id, resultado) = resultados(&salida).remove(&1).unwrap();
    assert_eq!(clerk_id, huerfano);
    assert!(resultado.starts_with("vinculado"), "{resultado}");
    assert_eq!(
        falso
            .usuarios()
            .iter()
            .filter(|u| u.external_id.as_deref() == Some("1"))
            .count(),
        1
    );
    falso.olvidar_peticiones();
    let otra = clerk(&["sincronizar"], falso.variables(&url(&pool))).await;
    assert!(resultados(&otra).values().all(|(_, r)| r == "sin_cambios"));
    assert!(falso.peticiones().iter().all(|p| !p.cambia()));
}

// ── R23 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r23_ni_hashes_ni_correos_ni_la_clave_ni_respuestas_de_clerk_en_la_salida(pool: PgPool) {
    let falso = ClerkFalso::iniciar().await;
    preparar_r20(&pool, &falso).await;
    falso.fallar("PATCH /v1/users", 422, "form_password_digest_invalid", 1);
    let mut variables = falso.variables(&url(&pool));
    variables.push(("RUST_LOG".to_owned(), "trace".to_owned()));

    let salida = clerk(&["sincronizar"], variables).await;

    assert_eq!(salida.status.code(), Some(2), "{}", todo(&salida));
    assert_eq!(
        resultados(&salida)[&4].1,
        "error 422 form_password_digest_invalid"
    );
    sin_secretos(&salida);
}

// ── R24 ─────────────────────────────────────────────────────────────────

#[test]
fn r24_retry_after_se_respeta_hasta_30_segundos() {
    for (valor, esperado) in [
        (Some("0"), 0),
        (Some("2"), 2),
        (Some("30"), 30),
        (Some("120"), 30),
        (Some("no-es-numero"), 1),
        (None, 1),
    ] {
        assert_eq!(
            espera_de_retry_after(valor),
            Duration::from_secs(esperado),
            "{valor:?}"
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_con_429_espera_y_reintenta_hasta_3_veces(pool: PgPool) {
    sqlx::raw_sql(AssertSqlSafe(usuarios_sql()))
        .execute(&pool)
        .await
        .unwrap();
    let falso = ClerkFalso::iniciar().await;
    falso.limitar("POST /v1/users", 1, 2);

    let inicio = Instant::now();
    let salida = clerk(
        &["importar", "--usuario", "1"],
        falso.variables(&url(&pool)),
    )
    .await;

    assert_eq!(salida.status.code(), Some(0), "{}", todo(&salida));
    assert_eq!(resultados(&salida)[&1].1, "creado");
    assert!(
        inicio.elapsed() >= Duration::from_secs(2),
        "{:?}",
        inicio.elapsed()
    );
    let posts = falso
        .peticiones()
        .iter()
        .filter(|p| p.metodo == "POST")
        .count();
    assert_eq!(posts, 3);

    // Cuatro 429 seguidos: error, sin crear ni vincular.
    falso.limitar("POST /v1/users", 0, 4);
    let salida = clerk(
        &["importar", "--usuario", "2"],
        falso.variables(&url(&pool)),
    )
    .await;
    assert_eq!(salida.status.code(), Some(2), "{}", todo(&salida));
    assert_eq!(resultados(&salida)[&2].1, "error 429 too_many_requests");
    assert!(!vinculos(&pool).await.contains_key(&2));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_otro_estado_marca_el_usuario_y_sigue_con_los_demas(pool: PgPool) {
    let falso = ClerkFalso::iniciar().await;
    let ids = preparar_r20(&pool, &falso).await;
    falso.fallar("POST /v1/email_addresses", 422, "form_identifier_exists", 1);
    let antes = vinculos(&pool).await;

    let salida = clerk(&["sincronizar"], falso.variables(&url(&pool))).await;

    assert_eq!(salida.status.code(), Some(2), "{}", todo(&salida));
    let resultados = resultados(&salida);
    assert_eq!(resultados[&3].1, "error 422 form_identifier_exists");
    assert_eq!(resultados[&4].1, "clave_actualizada");
    assert_eq!(resultados[&5].1, "baneado");
    assert_eq!(
        vinculos(&pool).await[&3],
        antes[&3],
        "cambió el vínculo con error"
    );
    assert!(String::from_utf8_lossy(&salida.stdout).contains("error 1"));
    let _ = ids;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_un_404_con_vinculo_es_vinculo_no_encontrado_y_no_crea_otro(pool: PgPool) {
    sqlx::raw_sql(AssertSqlSafe(usuarios_sql()))
        .execute(&pool)
        .await
        .unwrap();
    // Vínculos de otra instancia de Clerk: este Clerk no los conoce.
    vincular(
        &pool,
        5,
        "user_deOtraInstancia5",
        "cinco@example.com",
        HASH_A,
        false,
    )
    .await;
    vincular(
        &pool,
        4,
        "user_deOtraInstancia4",
        "cuatro@example.com",
        HASH_A,
        false,
    )
    .await;
    let falso = ClerkFalso::iniciar().await;
    let antes = vinculos(&pool).await;

    let salida = clerk(&["sincronizar"], falso.variables(&url(&pool))).await;

    assert_eq!(salida.status.code(), Some(2), "{}", todo(&salida));
    let resultados = resultados(&salida);
    assert_eq!(resultados[&5].1, "error vinculo_no_encontrado");
    assert_eq!(resultados[&4].1, "error vinculo_no_encontrado");
    let despues = vinculos(&pool).await;
    assert_eq!(despues[&5], antes[&5]);
    assert_eq!(despues[&4], antes[&4]);
    assert!(
        !falso
            .usuarios()
            .iter()
            .any(|u| matches!(u.external_id.as_deref(), Some("4" | "5"))),
        "creó otro"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_si_clerk_no_responde_se_detiene_con_1_y_guarda_lo_terminado(pool: PgPool) {
    let falso = ClerkFalso::iniciar().await;
    preparar_r20(&pool, &falso).await;
    // 1 se crea; al banear a 5, Clerk deja de responder (más de 10 s).
    falso.demorar("/ban", Duration::from_secs(15), 1);

    let inicio = Instant::now();
    let salida = clerk(&["sincronizar"], falso.variables(&url(&pool))).await;

    assert_eq!(salida.status.code(), Some(1), "{}", todo(&salida));
    let tardo = inicio.elapsed();
    assert!(
        tardo >= Duration::from_secs(10) && tardo < Duration::from_secs(14),
        "{tardo:?}"
    );
    assert!(
        todo(&salida).contains("Clerk no respondió"),
        "{}",
        todo(&salida)
    );
    let despues = vinculos(&pool).await;
    assert!(despues.contains_key(&1), "no guardó al usuario terminado");
    assert!(!despues[&5].3, "marcó baneado sin respuesta");
    sin_secretos(&salida);

    // Clerk apagado: conexión rechazada.
    let mut variables = falso.variables(&url(&pool));
    variables.retain(|(n, _)| n != "CLERK_API_URL");
    variables.push(("CLERK_API_URL".to_owned(), "http://127.0.0.1:9".to_owned()));
    let salida = clerk(&["sincronizar"], variables).await;
    assert_eq!(salida.status.code(), Some(1), "{}", todo(&salida));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_otra_corrida_en_curso_termina_con_4_sin_llamar_a_clerk(pool: PgPool) {
    let falso = ClerkFalso::iniciar().await;
    preparar_r20(&pool, &falso).await;
    let mut otra = pool.acquire().await.unwrap();
    sqlx::query("SELECT pg_advisory_lock($1)")
        .bind(tracker_api::db::vinculos::CLAVE_DEL_BLOQUEO)
        .execute(&mut *otra)
        .await
        .unwrap();

    for argumentos in [vec!["sincronizar"], vec!["importar", "--usuario", "1"]] {
        let salida = clerk(&argumentos, falso.variables(&url(&pool))).await;
        assert_eq!(
            salida.status.code(),
            Some(4),
            "{argumentos:?}: {}",
            todo(&salida)
        );
    }
    assert!(falso.peticiones().is_empty());
    drop(otra);
}

// ── Prueba real (a mano, con permiso del humano) ────────────────────────

/// Importa al usuario 4 del escenario (`lector.bajio`, contraseña `lector123`
/// de `legacy/bitacora/docker/db/02_seed.sql`) a la instancia de desarrollo
/// de Clerk, comprueba con la Backend API que su contraseña de siempre entra
/// y lo borra de Clerk al terminar. Necesita `CLERK_SECRET_KEY` (`sk_test_…`)
/// y `TRACKER_PRUEBA_CORREO` (un buzón real: Clerk no acepta `.local`) en el
/// entorno. Ver `scripts/clerk-prueba-real`.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
#[ignore = "llama a la instancia de desarrollo de Clerk: scripts/clerk-prueba-real"]
async fn r19_real_importa_un_usuario_y_su_contrasena_entra(pool: PgPool) {
    use axum::http::{Request, header};
    use comun::maria::{self, BaseMaria};
    use http_body_util::Full;
    use tracker_api::clerk::http::ClienteHttp;
    use tracker_api::config::url_de_clerk;

    let clave = std::env::var("CLERK_SECRET_KEY").expect("falta CLERK_SECRET_KEY");
    assert!(
        clave.starts_with("sk_test_"),
        "solo con la instancia de desarrollo"
    );
    let correo = std::env::var("TRACKER_PRUEBA_CORREO").expect("falta TRACKER_PRUEBA_CORREO");
    let api = std::env::var("CLERK_API_URL")
        .ok()
        .and_then(|u| url_de_clerk(&u))
        .unwrap_or_else(|| "https://api.clerk.com".to_owned());

    let base = BaseMaria::en_fecha_ancla(maria::CON_ESCENARIO).await;
    comun::importador::correr_bien(tracker_api::importador::Modo::Completo, &pool, &base).await;
    sqlx::query("UPDATE usuarios SET email = $1 WHERE id = 4")
        .bind(&correo)
        .execute(&pool)
        .await
        .unwrap();
    let variables = vec![
        ("DATABASE_URL".to_owned(), url(&pool)),
        ("CLERK_SECRET_KEY".to_owned(), clave.clone()),
        ("CLERK_API_URL".to_owned(), api.clone()),
    ];

    let salida = clerk(&["importar", "--usuario", "4"], variables).await;
    println!("{}", String::from_utf8_lossy(&salida.stdout));
    assert_eq!(salida.status.code(), Some(0), "{}", todo(&salida));
    let (clerk_id, ..) = vinculos(&pool).await.remove(&4).unwrap();

    let http = ClienteHttp::nuevo().unwrap();
    let pedir = |metodo: &str, ruta: String, cuerpo: Option<serde_json::Value>| {
        let mut peticion = Request::builder()
            .method(metodo)
            .uri(format!("{api}{ruta}"))
            .header(header::AUTHORIZATION, format!("Bearer {clave}"));
        if cuerpo.is_some() {
            peticion = peticion.header(header::CONTENT_TYPE, "application/json");
        }
        peticion
            .body(Full::from(
                cuerpo.map(|c| c.to_string()).unwrap_or_default(),
            ))
            .unwrap()
    };
    let verificada = http
        .pedir(
            pedir(
                "POST",
                format!("/v1/users/{clerk_id}/verify_password"),
                Some(json!({"password": "lector123"})),
            ),
            Duration::from_secs(10),
            64 * 1024,
        )
        .await
        .unwrap();
    let borrado = http
        .pedir(
            pedir("DELETE", format!("/v1/users/{clerk_id}"), None),
            Duration::from_secs(10),
            64 * 1024,
        )
        .await
        .unwrap();
    println!("verify_password: {}", verificada.estado);
    println!("borrar el usuario de prueba: {}", borrado.estado);
    assert_eq!(
        verificada.estado.as_u16(),
        200,
        "Clerk no aceptó la contraseña"
    );
    let cuerpo: serde_json::Value = serde_json::from_slice(&verificada.cuerpo).unwrap();
    assert_eq!(cuerpo["verified"], json!(true));
}
