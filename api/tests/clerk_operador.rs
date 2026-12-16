//! migracion-administracion, R8, R9, R12 y R14–R17: los trámites de operador
//! `tracker-api clerk invitar|vincular|reconciliar|correo` contra un Clerk
//! falso (`comun::clerk::ClerkFalso`). Ninguna prueba llama a Clerk.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::time::Duration;

use comun::clerk::{ClerkFalso, InvitacionFalsa, MARCADOR_CLERK, clave_secreta_de_prueba};
use comun::importador::{binario, todo};
use serde_json::{Value, json};
use sqlx::PgPool;
use tracker_api::clerk::backend::{ClienteClerk, es_id_de_usuario};
use tracker_api::clerk::http::ClienteHttp;
use tracker_api::db::operador::{self, EventoDeOperador};

fn cliente(falso: &ClerkFalso) -> ClienteClerk {
    ClienteClerk::nuevo(
        falso.url.clone(),
        clave_secreta_de_prueba(),
        ClienteHttp::nuevo().unwrap(),
    )
}

// ── Cliente de la Backend API ───────────────────────────────────────────

#[tokio::test]
async fn r8_la_invitacion_envia_solo_el_correo_y_no_lee_el_enlace() {
    let falso = ClerkFalso::iniciar().await;
    let clerk = cliente(&falso);

    assert_eq!(
        clerk.hay_invitacion_pendiente("a+b@example.com").await,
        Ok(false)
    );
    assert_eq!(clerk.invitar("a+b@example.com").await, Ok(()));
    assert_eq!(
        clerk.hay_invitacion_pendiente("a+b@example.com").await,
        Ok(true)
    );

    let peticiones = falso.peticiones();
    assert_eq!(
        peticiones[0].ruta,
        "/v1/invitations?status=pending&query=a%2Bb%40example.com"
    );
    assert_eq!(peticiones[1].campos(), ["email_address"]);
    assert_eq!(
        falso.invitaciones(),
        [InvitacionFalsa {
            correo: "a+b@example.com".to_owned(),
            estado: "pending"
        }]
    );
}

#[tokio::test]
async fn r8_solo_cuenta_una_invitacion_pendiente_de_la_direccion_exacta() {
    let falso = ClerkFalso::iniciar().await;
    falso.con_invitacion("otra.nueva@example.com", "pending");
    falso.con_invitacion("nueva@example.com", "expired");
    falso.con_invitacion("nueva@example.com", "revoked");
    falso.con_invitacion("nueva@example.com", "accepted");
    let clerk = cliente(&falso);
    assert_eq!(
        clerk.hay_invitacion_pendiente("nueva@example.com").await,
        Ok(false)
    );
    falso.con_invitacion("Nueva@Example.com", "pending");
    assert_eq!(
        clerk.hay_invitacion_pendiente("nueva@example.com").await,
        Ok(true)
    );
}

#[tokio::test]
async fn r8_el_correo_principal_solo_esta_verificado_si_clerk_lo_dice() {
    let falso = ClerkFalso::iniciar().await;
    let id = falso.con_identidad("nueva@example.com");
    let clerk = cliente(&falso);
    for (estado, esperado) in [
        (Some("verified"), true),
        (Some("unverified"), false),
        (Some("expired"), false),
        (None, false),
    ] {
        falso.cambiar(&id, |usuario| usuario.verificacion = estado);
        let usuario = clerk.obtener(&id).await.unwrap();
        assert_eq!(usuario.principal_verificado, esperado, "{estado:?}");
        assert_eq!(usuario.external_id, None);
    }
    // Sin dirección principal no hay nada verificado.
    falso.cambiar(&id, |usuario| {
        usuario.verificacion = Some("verified");
        usuario.correo_principal = None;
    });
    let usuario = clerk.obtener(&id).await.unwrap();
    assert!(!usuario.principal_verificado && usuario.correo_principal.is_none());
}

#[test]
fn r8_un_id_de_clerk_tiene_la_forma_del_vinculo() {
    let largo = format!("user_{}", "a".repeat(101));
    for (texto, esperado) in [
        ("user_2pruebaLector", true),
        ("user_", false),
        ("sess_2prueba", false),
        ("user_con/ruta", false),
        ("user_con?query=1", false),
        ("user_con espacio", false),
        (" user_2prueba", false),
        (largo.as_str(), false),
    ] {
        assert_eq!(es_id_de_usuario(texto), esperado, "{texto}");
    }
}

// ── Argumentos ──────────────────────────────────────────────────────────

#[test]
fn r8_argumentos_invalidos_terminan_con_1_y_el_uso_sin_conectarse() {
    let por_largo = "x".repeat(101);
    let correo_largo = format!("{}@example.com", "x".repeat(190));
    let ok = ["--usuario", "7", "--control", "1", "--por", "Ana"];
    let con = |subcomando: &str, resto: &[&str]| {
        let mut todos = vec!["clerk".to_owned(), subcomando.to_owned()];
        todos.extend(resto.iter().map(|a| (*a).to_owned()));
        todos
    };
    let mas = |resto: &[&str]| -> Vec<String> {
        ok.iter().chain(resto).map(|a| (*a).to_owned()).collect()
    };
    let textos = |lista: Vec<String>, subcomando: &str| {
        con(
            subcomando,
            &lista.iter().map(String::as_str).collect::<Vec<_>>(),
        )
    };
    let casos = [
        con("invitar", &[]),
        con("invitar", &["--usuario", "7", "--control", "1"]),
        con("invitar", &["--usuario", "7", "--por", "Ana"]),
        con("invitar", &["--control", "1", "--por", "Ana"]),
        con(
            "invitar",
            &["--usuario", "0", "--control", "1", "--por", "Ana"],
        ),
        con(
            "invitar",
            &["--usuario", "7", "--control", "x", "--por", "Ana"],
        ),
        con(
            "invitar",
            &["--usuario", "7", "--control", "1", "--por", "  "],
        ),
        con(
            "invitar",
            &["--usuario", "7", "--control", "1", "--por", &por_largo],
        ),
        // La cuenta de control es otra cuenta.
        con(
            "invitar",
            &["--usuario", "7", "--control", "7", "--por", "Ana"],
        ),
        textos(mas(&["--usuario", "8"]), "invitar"),
        textos(mas(&["--simular"]), "invitar"),
        textos(mas(&["--clerk", "user_2prueba"]), "invitar"),
        textos(mas(&[]), "vincular"),
        textos(mas(&["--clerk", "marcadorvalor"]), "vincular"),
        textos(mas(&["--clerk", "user_2/marcadorvalor"]), "vincular"),
        textos(mas(&["--correo", "nuevo@example.com"]), "vincular"),
        textos(mas(&[]), "correo"),
        textos(mas(&["--correo", "marcadorvalor"]), "correo"),
        textos(mas(&["--correo", "marcadorvalor@@example.com"]), "correo"),
        textos(mas(&["--correo", &correo_largo]), "correo"),
        textos(mas(&["--clerk", "user_2prueba"]), "reconciliar"),
    ];
    for argumentos in casos {
        let argumentos: Vec<&str> = argumentos.iter().map(String::as_str).collect();
        // Sin variables: si leyera el entorno, el mensaje hablaría de ellas.
        let salida = binario(&argumentos, &[], Duration::from_secs(10));
        let texto = todo(&salida);
        assert_eq!(salida.status.code(), Some(1), "{argumentos:?}: {texto}");
        assert!(texto.contains("uso:"), "{argumentos:?}: {texto}");
        assert!(!texto.contains("DATABASE_URL"), "{argumentos:?}: {texto}");
        assert!(
            !texto.contains("marcadorvalor") && !texto.contains(MARCADOR_CLERK),
            "{argumentos:?} repite el valor: {texto}"
        );
    }
}

// ── Trámites ────────────────────────────────────────────────────────────

/// Fichas de las pruebas:
/// - 1: la cuenta de control, admin vinculado (su hash no es importable);
/// - 10: nativa pendiente de vincular; 11: otra igual, con acento;
/// - 12: nativa inactiva; 13: del PHP, sin vínculo.
const FICHAS: &str = "
INSERT INTO clientes (id, nombre, slug) VALUES (1, 'Norte', 'norte');
INSERT INTO usuarios (id, email, password_hash, nombre, role, activo, origen) VALUES
  (1,  'control@example.com',  'hash-marcador-que-nunca-se-imprime', 'Control', 'admin', true, 'legacy'),
  (10, 'nueva@example.com',    NULL, 'Nueva',    'editor', true,  'nativo'),
  (11, 'jose@example.com',     NULL, 'José',     'editor', true,  'nativo'),
  (12, 'baja@example.com',     NULL, 'De baja',  'editor', false, 'nativo'),
  (13, 'heredada@example.com', 'hash-marcador-que-nunca-se-imprime', 'Heredada', 'lector', true, 'legacy');
INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (10, 1), (12, 1), (13, 1);
INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) VALUES
  (1, 'admin', 'admin', 'prueba'), (10, 'cliente_editor', 'editor', 'usuario:1'),
  (11, 'monitorista', 'editor', 'usuario:1'), (12, 'cliente_lector', 'editor', 'usuario:1');
";

async fn fase(pool: &PgPool, encendida: bool) {
    sqlx::query("SELECT tracker_cambiar_fase($1, 'prueba')")
        .bind(encendida)
        .execute(pool)
        .await
        .unwrap();
}

/// Las fichas, la cuenta de control vinculada y la escritura encendida.
async fn preparar(pool: &PgPool) -> ClerkFalso {
    sqlx::raw_sql(FICHAS).execute(pool).await.unwrap();
    let falso = ClerkFalso::iniciar().await;
    let control = falso.con_usuario("1", "control@example.com");
    unir(pool, 1, &control, "control@example.com").await;
    fase(pool, true).await;
    falso
}

async fn unir(pool: &PgPool, id: i64, clerk: &str, correo: &str) {
    sqlx::query(
        "INSERT INTO vinculos_clerk (usuario_id, clerk_user_id, correo_enviado) \
         VALUES ($1, $2, $3)",
    )
    .bind(id)
    .bind(clerk)
    .bind(correo)
    .execute(pool)
    .await
    .unwrap();
}

/// Corre el trámite con la cuenta de control 1 y `--por Ana Operadora`, y
/// revisa que la salida no lleve nada de lo prohibido (R15).
async fn tramitar(pool: &PgPool, falso: &ClerkFalso, argumentos: &[&str]) -> (i32, String) {
    let mut todos = vec!["clerk".to_owned()];
    todos.extend(argumentos.iter().map(|a| (*a).to_owned()));
    if !argumentos.contains(&"--control") {
        todos.extend(["--control", "1"].map(str::to_owned));
    }
    todos.extend(["--por", "Ana Operadora"].map(str::to_owned));
    let variables = falso.variables(&comun::url_postgres_de(pool));
    let salida = tokio::task::spawn_blocking(move || {
        let argumentos: Vec<&str> = todos.iter().map(String::as_str).collect();
        let variables: Vec<(&str, &str)> = variables
            .iter()
            .map(|(n, v)| (n.as_str(), v.as_str()))
            .collect();
        binario(&argumentos, &variables, Duration::from_secs(60))
    })
    .await
    .unwrap();
    let texto = todo(&salida);
    for prohibido in [
        "@example.com",
        "hash-marcador",
        "clerk.invalid",
        &clave_secreta_de_prueba(),
        MARCADOR_CLERK,
    ] {
        assert!(!texto.contains(prohibido), "salió «{prohibido}»: {texto}");
    }
    (salida.status.code().unwrap(), texto)
}

/// (usuario, clerk, correo enviado, si tiene huella, baneado)
type Vinculo = (i64, String, Option<String>, bool, bool);

async fn vinculos(pool: &PgPool) -> Vec<Vinculo> {
    sqlx::query_as(
        "SELECT usuario_id, clerk_user_id, correo_enviado::text, huella_clave IS NOT NULL, \
                baneado \
           FROM vinculos_clerk WHERE usuario_id <> 1 ORDER BY usuario_id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn correo_de(pool: &PgPool, id: i64) -> String {
    sqlx::query_scalar("SELECT email::text FROM usuarios WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Los eventos como JSON, sin id, hora ni operación.
async fn eventos(pool: &PgPool) -> Vec<Value> {
    sqlx::query_scalar::<_, String>(
        "SELECT (to_jsonb(b) - ARRAY['id', 'instante', 'operacion_id'])::text \
           FROM bitacora_eventos b ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
    .iter()
    .map(|texto| serde_json::from_str(texto).unwrap())
    .collect()
}

/// Las peticiones a Clerk que cambian algo.
fn cambios_en_clerk(falso: &ClerkFalso) -> Vec<String> {
    falso
        .peticiones()
        .iter()
        .filter(|peticion| peticion.metodo != "GET")
        .map(|peticion| format!("{} {}", peticion.metodo, peticion.ruta))
        .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_invitar_manda_una_invitacion_y_repetir_no_manda_otra(pool: PgPool) {
    let falso = preparar(&pool).await;

    let (codigo, texto) = tramitar(&pool, &falso, &["invitar", "--usuario", "10"]).await;
    assert_eq!(codigo, 0, "{texto}");
    assert!(texto.contains("usuario 10 -: invitado"), "{texto}");
    let (codigo, texto) = tramitar(&pool, &falso, &["invitar", "--usuario", "10"]).await;
    assert_eq!(codigo, 0, "{texto}");
    assert!(
        texto.contains("usuario 10 -: invitacion_pendiente"),
        "{texto}"
    );

    assert_eq!(cambios_en_clerk(&falso), ["POST /v1/invitations"]);
    // Invitar no da acceso: ni vínculo ni evento de una mutación local.
    assert_eq!(vinculos(&pool).await, []);
    assert_eq!(eventos(&pool).await, Vec::<Value>::new());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_una_invitacion_vencida_o_revocada_se_vuelve_a_emitir(pool: PgPool) {
    let falso = preparar(&pool).await;
    for (id, correo, estado) in [
        ("10", "nueva@example.com", "expired"),
        ("11", "jose@example.com", "revoked"),
    ] {
        falso.con_invitacion(correo, estado);
        let (codigo, texto) = tramitar(&pool, &falso, &["invitar", "--usuario", id]).await;
        assert_eq!(codigo, 0, "{texto}");
        assert!(texto.contains(": invitado"), "{estado}: {texto}");
    }
    let fichas: i64 = sqlx::query_scalar("SELECT count(*) FROM usuarios")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(fichas, 5, "invitar no crea fichas");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_invitar_acepta_el_conflicto_de_clerk_y_dice_si_ya_hay_cuenta(pool: PgPool) {
    let falso = preparar(&pool).await;
    // Otra invitación entró después de consultar las pendientes.
    falso.fallar("POST /v1/invitations", 400, "duplicate_record", 1);
    let (codigo, texto) = tramitar(&pool, &falso, &["invitar", "--usuario", "10"]).await;
    assert_eq!(codigo, 0, "{texto}");
    assert!(texto.contains("invitacion_pendiente"), "{texto}");

    falso.con_identidad("nueva@example.com");
    let (codigo, texto) = tramitar(&pool, &falso, &["invitar", "--usuario", "10"]).await;
    assert_eq!(codigo, 2, "{texto}");
    assert!(texto.contains("ya tiene cuenta en Clerk"), "{texto}");

    falso.fallar("POST /v1/invitations", 422, "otro_error", 1);
    let (codigo, texto) = tramitar(&pool, &falso, &["invitar", "--usuario", "11"]).await;
    assert_eq!(codigo, 2, "{texto}");
    assert!(texto.contains("Clerk respondió 422 otro_error"), "{texto}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_invitar_solo_admite_fichas_activas_y_sin_vinculo(pool: PgPool) {
    let falso = preparar(&pool).await;
    unir(&pool, 11, "user_2yaVinculada", "jose@example.com").await;
    for (id, motivo) in [
        ("99", "no existe"),
        ("12", "inactiva"),
        ("11", "ya está vinculada"),
    ] {
        let (codigo, texto) = tramitar(&pool, &falso, &["invitar", "--usuario", id]).await;
        assert_eq!(codigo, 2, "{id}: {texto}");
        assert!(texto.contains(motivo), "{id}: {texto}");
    }
    assert!(falso.peticiones().is_empty(), "se llamó a Clerk");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_sin_una_cuenta_de_control_valida_no_se_tramita(pool: PgPool) {
    let falso = preparar(&pool).await;
    let nueva = falso.con_identidad("nueva@example.com");
    let control = falso.usuarios()[0].id.clone();
    let vincular = ["vincular", "--usuario", "10", "--clerk", nueva.as_str()];

    // La referencia no existe o no está vinculada.
    for id in ["99", "13"] {
        let mut argumentos = vincular.to_vec();
        argumentos.extend(["--control", id]);
        let (codigo, texto) = tramitar(&pool, &falso, &argumentos).await;
        assert_eq!(codigo, 2, "{texto}");
        assert!(texto.contains("--control"), "{texto}");
    }
    assert!(falso.peticiones().is_empty(), "se llamó a Clerk");

    // Clerk la conoce con otro correo, sin verificar o no la conoce: la clave
    // es de otra instancia.
    falso.cambiar_correo(&control, "otra@example.com");
    let (codigo, texto) = tramitar(&pool, &falso, &vincular).await;
    assert_eq!(codigo, 2, "{texto}");
    assert!(texto.contains("otra instancia"), "{texto}");
    falso.cambiar_correo(&control, "control@example.com");
    falso.cambiar(&control, |u| u.verificacion = Some("unverified"));
    let (codigo, texto) = tramitar(&pool, &falso, &vincular).await;
    assert_eq!(codigo, 2, "{texto}");
    falso.cambiar(&control, |u| u.id = "user_2deOtraInstancia".to_owned());
    for argumentos in [
        &vincular[..],
        &["invitar", "--usuario", "10"],
        &["correo", "--usuario", "13", "--correo", "nuevo@example.com"],
        &["reconciliar", "--usuario", "13"],
    ] {
        // 13 se une aquí para que correo y reconciliar lleguen al control.
        if argumentos[2] == "13" && vinculos(&pool).await.is_empty() {
            unir(&pool, 13, "user_2heredada", "heredada@example.com").await;
        }
        let (codigo, texto) = tramitar(&pool, &falso, argumentos).await;
        assert_eq!(codigo, 2, "{argumentos:?}: {texto}");
        assert!(texto.contains("otra instancia"), "{argumentos:?}: {texto}");
    }
    assert_eq!(cambios_en_clerk(&falso), Vec::<String>::new());
    assert_eq!(eventos(&pool).await, Vec::<Value>::new());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_r16_vincular_da_acceso_registra_el_evento_y_se_puede_repetir(pool: PgPool) {
    let falso = preparar(&pool).await;
    // El correo se compara recortado y en minúsculas.
    let clerk = falso.con_identidad("Nueva@Example.com");
    let argumentos = ["vincular", "--usuario", "10", "--clerk", clerk.as_str()];

    let (codigo, texto) = tramitar(&pool, &falso, &argumentos).await;
    assert_eq!(codigo, 0, "{texto}");
    assert!(
        texto.contains(&format!("usuario 10 {clerk}: vinculado")),
        "{texto}"
    );
    let esperado = [(
        10,
        clerk.clone(),
        Some("nueva@example.com".to_owned()),
        false,
        false,
    )];
    assert_eq!(vinculos(&pool).await, esperado);
    let evento = json!({
        "actor_id": null, "actor_nombre": "Operador: Ana Operadora",
        "accion": "usuario_vinculado", "entidad": "usuario", "entidad_id": 10,
        "cliente_id": null, "viaje_id": null, "folio": null, "tramo_numero": null,
        "antes": {"clerk_user_id": null}, "despues": {"clerk_user_id": clerk},
        "motivo": null, "regla_proponente": null,
    });
    assert_eq!(eventos(&pool).await, std::slice::from_ref(&evento));
    // Desde ya valen su rol y sus clientes de PostgreSQL.
    let rol: String = sqlx::query_scalar("SELECT rol::text FROM tracker_acceso_por_clerk($1)")
        .bind(&clerk)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rol, "cliente_editor");

    falso.olvidar_peticiones();
    let (codigo, texto) = tramitar(&pool, &falso, &argumentos).await;
    assert_eq!(codigo, 0, "{texto}");
    assert!(texto.contains(": sin_cambios"), "{texto}");
    assert!(falso.peticiones().is_empty(), "se llamó a Clerk");
    assert_eq!(vinculos(&pool).await, esperado);
    assert_eq!(eventos(&pool).await, [evento]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_vincular_exige_el_correo_principal_verificado_y_exacto(pool: PgPool) {
    let falso = preparar(&pool).await;
    // `usuarios.email` ignora acentos; el trámite no.
    let acento = falso.con_identidad("josé@example.com");
    let alias = falso.con_identidad("jose+1@example.com");
    let sin_verificar = falso.con_identidad("jose@example.com");
    falso.cambiar(&sin_verificar, |u| u.verificacion = Some("unverified"));
    // El correo de la ficha está, pero no es el principal.
    let secundario = falso.con_identidad("otro@example.com");
    falso.cambiar(&secundario, |u| {
        u.correos
            .push(("idn_segundo".to_owned(), "jose@example.com".to_owned()));
    });
    let baneada = falso.con_identidad("jose@example.com");
    falso.cambiar(&baneada, |u| u.baneado = true);
    for (clerk, motivo) in [
        (acento.as_str(), "no es exactamente"),
        (&alias, "no es exactamente"),
        (&sin_verificar, "verificado"),
        (&secundario, "no es exactamente"),
        (&baneada, "bloqueada"),
        ("user_2noExiste", "no existe en la instancia"),
    ] {
        let argumentos = ["vincular", "--usuario", "11", "--clerk", clerk];
        let (codigo, texto) = tramitar(&pool, &falso, &argumentos).await;
        assert_eq!(codigo, 2, "{clerk}: {texto}");
        assert!(texto.contains(motivo), "{clerk}: {texto}");
    }
    assert_eq!(vinculos(&pool).await, []);
    assert_eq!(eventos(&pool).await, Vec::<Value>::new());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_un_vinculo_en_conflicto_no_se_reasigna(pool: PgPool) {
    let falso = preparar(&pool).await;
    let de_10 = falso.con_identidad("nueva@example.com");
    let otra = falso.con_identidad("nueva@example.com");
    let del_php = falso.con_usuario("13", "jose@example.com");
    unir(&pool, 10, &de_10, "nueva@example.com").await;
    let antes = vinculos(&pool).await;
    for (id, clerk, motivo) in [
        // La ficha ya tiene otra identidad.
        ("10", otra.as_str(), "ya está vinculada"),
        // La identidad ya tiene otra ficha.
        ("11", &de_10, "es de otra cuenta"),
        // Clerk dice que la creó `clerk importar` para el usuario 13.
        ("11", &del_php, "es de otra cuenta"),
        ("12", &otra, "inactiva"),
        ("99", &otra, "no existe"),
    ] {
        let argumentos = ["vincular", "--usuario", id, "--clerk", clerk];
        let (codigo, texto) = tramitar(&pool, &falso, &argumentos).await;
        assert_eq!(codigo, 2, "{id}: {texto}");
        assert!(texto.contains(motivo), "{id}: {texto}");
    }
    assert_eq!(vinculos(&pool).await, antes);
    assert_eq!(eventos(&pool).await, Vec::<Value>::new());
}

/// Lo que hace la web: el admin 1 da de baja o reactiva la ficha 13.
async fn activar_13(pool: &PgPool, activo: bool) {
    let mut tx = pool.begin().await.unwrap();
    sqlx::raw_sql("SET LOCAL ROLE tracker_app; SELECT set_config('tracker.usuario_id', '1', true)")
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query(
        "SELECT tracker_admin_activar_usuario(13, \
                (SELECT version FROM tracker_admin_usuarios(13)), $1, gen_random_uuid())",
    )
    .bind(activo)
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_una_importada_inactiva_al_corte_se_reactiva_se_invita_y_se_vincula(pool: PgPool) {
    let falso = preparar(&pool).await;
    activar_13(&pool, false).await;
    let (codigo, texto) = tramitar(&pool, &falso, &["invitar", "--usuario", "13"]).await;
    assert_eq!(codigo, 2, "{texto}");
    assert!(texto.contains("inactiva"), "{texto}");

    activar_13(&pool, true).await;
    let (codigo, texto) = tramitar(&pool, &falso, &["invitar", "--usuario", "13"]).await;
    assert_eq!(codigo, 0, "{texto}");
    assert!(texto.contains("usuario 13 -: invitado"), "{texto}");
    // La persona se registró con el correo de la invitación.
    let clerk = falso.con_identidad("heredada@example.com");
    let vincular = ["vincular", "--usuario", "13", "--clerk", clerk.as_str()];
    for resultado in ["vinculado", "sin_cambios"] {
        let (codigo, texto) = tramitar(&pool, &falso, &vincular).await;
        assert_eq!(codigo, 0, "{texto}");
        let linea = format!("usuario 13 {clerk}: {resultado}");
        assert!(texto.contains(&linea), "{texto}");
    }
    // Sin huella: la contraseña del PHP no viajó a Clerk.
    assert_eq!(
        vinculos(&pool).await,
        [(
            13,
            clerk.clone(),
            Some("heredada@example.com".to_owned()),
            false,
            false
        )]
    );
    let rol: String = sqlx::query_scalar("SELECT rol::text FROM tracker_acceso_por_clerk($1)")
        .bind(&clerk)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rol, "cliente_lector");
    let acciones: Vec<Value> = eventos(&pool)
        .await
        .iter()
        .map(|evento| evento["accion"].clone())
        .collect();
    assert_eq!(
        acciones,
        [
            "usuario_desactivado",
            "usuario_reactivado",
            "usuario_vinculado"
        ]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_una_importada_pasa_por_las_mismas_comprobaciones(pool: PgPool) {
    let falso = preparar(&pool).await;
    let ajena = falso.con_usuario("10", "heredada@example.com");
    let otro_correo = falso.con_identidad("otra@example.com");
    let sin_verificar = falso.con_identidad("heredada@example.com");
    falso.cambiar(&sin_verificar, |u| u.verificacion = Some("unverified"));
    let de_10 = falso.con_identidad("heredada@example.com");
    unir(&pool, 10, &de_10, "nueva@example.com").await;
    for (clerk, motivo) in [
        (&ajena, "es de otra cuenta"),
        (&otro_correo, "no es exactamente"),
        (&sin_verificar, "verificado"),
        (&de_10, "es de otra cuenta"),
    ] {
        let argumentos = ["vincular", "--usuario", "13", "--clerk", clerk.as_str()];
        let (codigo, texto) = tramitar(&pool, &falso, &argumentos).await;
        assert_eq!(codigo, 2, "{texto}");
        assert!(texto.contains(motivo), "{texto}");
    }
    assert_eq!(vinculos(&pool).await.len(), 1);

    // La que creó `clerk importar` para ella misma sí es suya.
    let propia = falso.con_usuario("13", "heredada@example.com");
    let argumentos = ["vincular", "--usuario", "13", "--clerk", propia.as_str()];
    let (codigo, texto) = tramitar(&pool, &falso, &argumentos).await;
    assert_eq!(codigo, 0, "{texto}");

    // Ya vinculada, se sigue rechazando.
    let nueva = falso.con_identidad("heredada@example.com");
    let antes = vinculos(&pool).await;
    for argumentos in [
        &["invitar", "--usuario", "13"][..],
        &["vincular", "--usuario", "13", "--clerk", &nueva],
    ] {
        let (codigo, texto) = tramitar(&pool, &falso, argumentos).await;
        assert_eq!(codigo, 2, "{texto}");
        assert!(texto.contains("ya está vinculada"), "{texto}");
    }
    assert_eq!(vinculos(&pool).await, antes);
    assert_eq!(eventos(&pool).await.len(), 1);
}

/// Corre el trámite con Clerk detenido en `patron` y hace `cambio` en la base
/// cuando la petición ya llegó.
async fn con_cambio_a_la_mitad(
    pool: &PgPool,
    falso: &ClerkFalso,
    argumentos: &[&str],
    ruta: &str,
    cambio: &'static str,
) -> (i32, String) {
    falso.olvidar_peticiones();
    falso.demorar(ruta, Duration::from_millis(1500), 1);
    let cambiar = async {
        for _ in 0..400 {
            if falso.peticiones().iter().any(|p| p.ruta == ruta) {
                sqlx::raw_sql(cambio).execute(pool).await.unwrap();
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("Clerk no recibió {ruta}");
    };
    let (hecho, ()) = tokio::join!(tramitar(pool, falso, argumentos), cambiar);
    hecho
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_si_la_ficha_cambia_mientras_clerk_responde_no_se_vincula(pool: PgPool) {
    let falso = preparar(&pool).await;
    let clerk = falso.con_identidad("nueva@example.com");
    let ruta = format!("/v1/users/{clerk}");
    let argumentos = ["vincular", "--usuario", "10", "--clerk", clerk.as_str()];
    for (cambio, motivo) in [
        (
            "UPDATE usuarios SET email = 'cambiada@example.com' WHERE id = 10",
            "cambió durante el trámite",
        ),
        (
            "UPDATE usuarios SET activo = false WHERE id = 10",
            "inactiva",
        ),
        (
            "INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) VALUES (10, 'user_2otra')",
            "ya está vinculada",
        ),
    ] {
        sqlx::query("UPDATE usuarios SET activo = true, email = 'nueva@example.com' WHERE id = 10")
            .execute(&pool)
            .await
            .unwrap();
        let (codigo, texto) =
            con_cambio_a_la_mitad(&pool, &falso, &argumentos, &ruta, cambio).await;
        assert_eq!(codigo, 2, "{texto}");
        assert!(texto.contains(motivo), "{texto}");
    }
    assert_eq!(vinculos(&pool).await[0].1, "user_2otra");
    assert_eq!(eventos(&pool).await, Vec::<Value>::new());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_si_la_auditoria_falla_el_vinculo_se_revierte(pool: PgPool) {
    let falso = preparar(&pool).await;
    let clerk = falso.con_identidad("nueva@example.com");
    sqlx::raw_sql("ALTER TABLE bitacora_eventos ADD CHECK (entidad <> 'usuario')")
        .execute(&pool)
        .await
        .unwrap();
    let argumentos = ["vincular", "--usuario", "10", "--clerk", clerk.as_str()];
    let (codigo, texto) = tramitar(&pool, &falso, &argumentos).await;
    assert_eq!(codigo, 1, "{texto}");
    assert_eq!(vinculos(&pool).await, []);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_reconciliar_lleva_a_clerk_solo_el_baneo_pendiente(pool: PgPool) {
    let falso = preparar(&pool).await;
    let clerk = falso.con_identidad("nueva@example.com");
    unir(&pool, 10, &clerk, "nueva@example.com").await;
    let ban = format!("POST /v1/users/{clerk}/ban");
    let unban = format!("POST /v1/users/{clerk}/unban");
    let reconciliar = ["reconciliar", "--usuario", "10"];
    for (activo, resultado, peticiones) in [
        (true, "sin_cambios", vec![]),
        (false, "baneado", vec![ban]),
        (false, "sin_cambios", vec![]),
        (true, "reactivado", vec![unban]),
        (true, "sin_cambios", vec![]),
    ] {
        sqlx::query("UPDATE usuarios SET activo = $1 WHERE id = 10")
            .bind(activo)
            .execute(&pool)
            .await
            .unwrap();
        falso.olvidar_peticiones();
        let (codigo, texto) = tramitar(&pool, &falso, &reconciliar).await;
        assert_eq!(codigo, 0, "{texto}");
        let linea = format!("usuario 10 {clerk}: {resultado}");
        assert!(texto.contains(&linea), "{texto}");
        assert_eq!(cambios_en_clerk(&falso), peticiones);
        assert_eq!(falso.usuario(&clerk).unwrap().baneado, !activo);
        assert_eq!(vinculos(&pool).await[0].4, !activo);
    }
    let (codigo, texto) = tramitar(&pool, &falso, &["reconciliar", "--usuario", "11"]).await;
    assert_eq!(codigo, 2, "{texto}");
    assert!(texto.contains("no está vinculada"), "{texto}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_un_error_de_clerk_conserva_la_baja_y_permite_repetir(pool: PgPool) {
    let falso = preparar(&pool).await;
    let clerk = falso.con_identidad("nueva@example.com");
    unir(&pool, 10, &clerk, "nueva@example.com").await;
    sqlx::query("UPDATE usuarios SET activo = false WHERE id = 10")
        .execute(&pool)
        .await
        .unwrap();
    falso.fallar(&format!("POST /v1/users/{clerk}/ban"), 500, "fallo", 1);
    let reconciliar = ["reconciliar", "--usuario", "10"];
    let (codigo, texto) = tramitar(&pool, &falso, &reconciliar).await;
    assert_eq!(codigo, 2, "{texto}");
    assert!(texto.contains("se puede repetir"), "{texto}");
    assert!(
        !vinculos(&pool).await[0].4,
        "se anotó un baneo no confirmado"
    );
    let activo: bool = sqlx::query_scalar("SELECT activo FROM usuarios WHERE id = 10")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!activo);

    let (codigo, texto) = tramitar(&pool, &falso, &reconciliar).await;
    assert_eq!(codigo, 0, "{texto}");
    assert!(falso.usuario(&clerk).unwrap().baneado && vinculos(&pool).await[0].4);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_si_el_estado_cambia_mientras_clerk_responde_manda_el_ultimo(pool: PgPool) {
    let falso = preparar(&pool).await;
    let clerk = falso.con_identidad("nueva@example.com");
    unir(&pool, 10, &clerk, "nueva@example.com").await;
    sqlx::query("UPDATE usuarios SET activo = false WHERE id = 10")
        .execute(&pool)
        .await
        .unwrap();
    let (codigo, texto) = con_cambio_a_la_mitad(
        &pool,
        &falso,
        &["reconciliar", "--usuario", "10"],
        &format!("/v1/users/{clerk}/ban"),
        "UPDATE usuarios SET activo = true WHERE id = 10",
    )
    .await;
    assert_eq!(codigo, 0, "{texto}");
    assert!(texto.contains(": baneado, reactivado"), "{texto}");
    assert!(!falso.usuario(&clerk).unwrap().baneado);
    assert!(!vinculos(&pool).await[0].4);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_r16_el_correo_cambia_solo_con_la_misma_identidad_verificada(pool: PgPool) {
    let falso = preparar(&pool).await;
    let clerk = falso.con_identidad("nueva@example.com");
    unir(&pool, 10, &clerk, "nueva@example.com").await;
    let correo = |nuevo: &'static str| ["correo", "--usuario", "10", "--correo", nuevo];

    // La persona todavía no lo cambia en Clerk, o no lo verifica.
    let (codigo, texto) = tramitar(&pool, &falso, &correo("cambiada@example.com")).await;
    assert_eq!(codigo, 2, "{texto}");
    assert!(texto.contains("no es exactamente"), "{texto}");
    falso.cambiar_correo(&clerk, "cambiada@example.com");
    falso.cambiar(&clerk, |u| u.verificacion = Some("unverified"));
    let (codigo, texto) = tramitar(&pool, &falso, &correo("cambiada@example.com")).await;
    assert_eq!(codigo, 2, "{texto}");
    assert_eq!(correo_de(&pool, 10).await, "nueva@example.com");
    assert_eq!(eventos(&pool).await, Vec::<Value>::new());

    falso.cambiar(&clerk, |u| u.verificacion = Some("verified"));
    for (nuevo, resultado) in [
        (" Cambiada@Example.com ", "correo_actualizado"),
        ("cambiada@example.com", "sin_cambios"),
    ] {
        let (codigo, texto) = tramitar(&pool, &falso, &correo(nuevo)).await;
        assert_eq!(codigo, 0, "{texto}");
        let linea = format!("usuario 10 {clerk}: {resultado}");
        assert!(texto.contains(&linea), "{texto}");
    }
    assert_eq!(correo_de(&pool, 10).await, "cambiada@example.com");
    assert_eq!(
        vinculos(&pool).await,
        [(
            10,
            clerk.clone(),
            Some("cambiada@example.com".to_owned()),
            false,
            false
        )]
    );
    // Un solo evento, y sin los correos.
    let eventos = eventos(&pool).await;
    assert_eq!(eventos.len(), 1);
    assert_eq!(eventos[0]["accion"], "correo_cambiado");
    assert_eq!(eventos[0]["entidad_id"], 10);
    assert_eq!(eventos[0]["actor_nombre"], "Operador: Ana Operadora");
    assert!(!eventos[0].to_string().contains("example.com"));
    assert_eq!(cambios_en_clerk(&falso), Vec::<String>::new());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_el_correo_no_cambia_si_es_de_otra_ficha_o_no_hay_vinculo_activo(pool: PgPool) {
    let falso = preparar(&pool).await;
    // `josé` y `jose` son la misma dirección para la restricción única.
    let clerk = falso.con_identidad("josé@example.com");
    unir(&pool, 10, &clerk, "nueva@example.com").await;
    unir(&pool, 12, "user_2deBaja", "baja@example.com").await;
    for (id, nuevo, motivo) in [
        ("10", "josé@example.com", "ya es de otra ficha"),
        ("11", "otro@example.com", "no está vinculada"),
        ("12", "otro@example.com", "inactiva"),
        ("99", "otro@example.com", "no existe"),
    ] {
        let argumentos = ["correo", "--usuario", id, "--correo", nuevo];
        let (codigo, texto) = tramitar(&pool, &falso, &argumentos).await;
        assert_eq!(codigo, 2, "{id}: {texto}");
        assert!(texto.contains(motivo), "{id}: {texto}");
    }
    assert_eq!(correo_de(&pool, 10).await, "nueva@example.com");
    assert_eq!(eventos(&pool).await, Vec::<Value>::new());
}

/// Los cuatro trámites sobre la ficha 10, ya vinculada con `clerk`.
fn los_cuatro(clerk: &str) -> [Vec<String>; 4] {
    [
        vec!["invitar", "--usuario", "11"],
        vec!["vincular", "--usuario", "11", "--clerk", clerk],
        vec!["reconciliar", "--usuario", "10"],
        vec![
            "correo",
            "--usuario",
            "10",
            "--correo",
            "cambiada@example.com",
        ],
    ]
    .map(|argumentos| argumentos.into_iter().map(str::to_owned).collect())
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_con_la_escritura_apagada_o_cambiando_no_se_llama_a_clerk(pool: PgPool) {
    let falso = preparar(&pool).await;
    let verificar = async |codigo: i32, motivo: &str| {
        for argumentos in los_cuatro("user_2prueba") {
            let argumentos: Vec<&str> = argumentos.iter().map(String::as_str).collect();
            let (obtenido, texto) = tramitar(&pool, &falso, &argumentos).await;
            assert_eq!(obtenido, codigo, "{argumentos:?}: {texto}");
            assert!(texto.contains(motivo), "{argumentos:?}: {texto}");
        }
        assert!(falso.peticiones().is_empty(), "se llamó a Clerk");
    };
    fase(&pool, false).await;
    verificar(5, "solo lectura").await;

    let mut cambio = pool.begin().await.unwrap();
    sqlx::query("SELECT tracker_cambiar_fase(true, 'prueba')")
        .execute(&mut *cambio)
        .await
        .unwrap();
    verificar(4, "cambio de fase en curso").await;
    cambio.rollback().await.unwrap();

    sqlx::query("DELETE FROM capacidad_escritura")
        .execute(&pool)
        .await
        .unwrap();
    verificar(1, "No se pudo leer la fase").await;
    assert_eq!(eventos(&pool).await, Vec::<Value>::new());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_el_tramite_conserva_el_bloqueo_de_fase_y_el_de_clerk_hasta_terminar(pool: PgPool) {
    let falso = preparar(&pool).await;
    let clerk = falso.con_identidad("nueva@example.com");
    unir(&pool, 10, &clerk, "nueva@example.com").await;
    let ruta = format!("/v1/users/{clerk}");
    falso.demorar(&ruta, Duration::from_millis(2500), 1);
    let durante = async {
        for _ in 0..400 {
            if falso.peticiones().iter().any(|p| p.ruta == ruta) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        // Mientras Clerk responde, la fase no puede cambiar...
        let mut cambio = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL lock_timeout = '250ms'")
            .execute(&mut *cambio)
            .await
            .unwrap();
        let error = sqlx::query("SELECT tracker_cambiar_fase(false, 'prueba')")
            .execute(&mut *cambio)
            .await
            .unwrap_err();
        assert_eq!(
            error.as_database_error().unwrap().code().as_deref(),
            Some("55P03")
        );
        cambio.rollback().await.unwrap();
        // ...ni correr otro trámite, pero la web sí puede escribir.
        let (codigo, texto) = tramitar(&pool, &falso, &["invitar", "--usuario", "11"]).await;
        assert_eq!(codigo, 4, "{texto}");
        let mut web = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL lock_timeout = '250ms'")
            .execute(&mut *web)
            .await
            .unwrap();
        sqlx::query("SELECT tracker_bloquear_administracion()")
            .execute(&mut *web)
            .await
            .unwrap();
    };
    let reconciliar = ["reconciliar", "--usuario", "10"];
    let ((codigo, texto), ()) = tokio::join!(tramitar(&pool, &falso, &reconciliar), durante);
    assert_eq!(codigo, 0, "{texto}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_si_clerk_no_responde_termina_con_1_y_no_cambia_nada(pool: PgPool) {
    let falso = preparar(&pool).await;
    falso.demorar("/v1/invitations", Duration::from_secs(30), 1);
    let (codigo, texto) = tramitar(&pool, &falso, &["invitar", "--usuario", "10"]).await;
    assert_eq!(codigo, 1, "{texto}");
    assert!(texto.contains("Clerk no respondió"), "{texto}");
    assert_eq!(vinculos(&pool).await, []);
}

/// En producción el operador entra con el dueño de las tablas, que no es
/// superusuario y por eso sí pasa por RLS donde no es dueño.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_r16_el_operador_trabaja_con_un_rol_dueno_sin_superusuario(pool: PgPool) {
    sqlx::raw_sql(FICHAS).execute(&pool).await.unwrap();
    unir(&pool, 1, "user_2control", "control@example.com").await;
    // Los roles son globales: este solo existe dentro de la transacción.
    let mut tx = pool.begin().await.unwrap();
    sqlx::raw_sql(
        "DO $$
         DECLARE
             rol text := 'operador_' || replace(gen_random_uuid()::text, '-', '');
             objeto record;
         BEGIN
             EXECUTE format('CREATE ROLE %I NOSUPERUSER NOBYPASSRLS', rol);
             EXECUTE format('GRANT USAGE, CREATE ON SCHEMA public TO %I', rol);
             FOR objeto IN
                 SELECT c.oid::regclass AS nombre FROM pg_class c
                  WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'v')
                    AND NOT EXISTS (SELECT FROM pg_depend d
                                     WHERE d.objid = c.oid AND d.deptype = 'e')
             LOOP
                 EXECUTE format('ALTER TABLE %s OWNER TO %I', objeto.nombre, rol);
             END LOOP;
             FOR objeto IN
                 SELECT p.oid::regprocedure AS nombre FROM pg_proc p
                  WHERE p.pronamespace = 'public'::regnamespace AND starts_with(p.proname, 'tracker_')
                    AND p.proowner = current_user::regrole
             LOOP
                 EXECUTE format('ALTER FUNCTION %s OWNER TO %I', objeto.nombre, rol);
             END LOOP;
             PERFORM set_config('role', rol, true);
         END
         $$",
    )
    .execute(&mut *tx)
    .await
    .unwrap();
    let restringido: bool = sqlx::query_scalar(
        "SELECT NOT (rolsuper OR rolbypassrls) FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_one(&mut *tx)
    .await
    .unwrap();
    assert!(restringido);

    operador::bloquear_administracion(&mut tx).await.unwrap();
    assert!(operador::es_ultimo_admin(&mut tx, 1).await.unwrap());
    let ficha = operador::ficha(&mut tx, 10).await.unwrap().unwrap();
    assert!(ficha.activo && !ficha.es_admin && ficha.clerk_user_id.is_none());
    operador::vincular(&mut tx, 10, "user_2nueva", "nueva@example.com")
        .await
        .unwrap();
    operador::guardar_correo(&mut tx, 10, "cambiada@example.com")
        .await
        .unwrap();
    operador::guardar_estado(&mut tx, 10, false).await.unwrap();
    operador::guardar_baneo(&mut tx, 10, true).await.unwrap();
    let operacion = operador::nueva_operacion(&mut tx).await.unwrap();
    for accion in ["usuario_vinculado", "correo_cambiado"] {
        operador::registrar_evento(
            &mut tx,
            &EventoDeOperador {
                operacion: &operacion,
                operador: "Ana",
                accion,
                usuario_id: 10,
                antes: None,
                despues: None,
                motivo: None,
            },
        )
        .await
        .unwrap();
    }
    let ficha = operador::ficha(&mut tx, 10).await.unwrap().unwrap();
    assert_eq!(ficha.correo, "cambiada@example.com");
    assert!(!ficha.activo && ficha.baneado);
    assert_eq!(
        operador::usuario_de_identidad(&mut tx, "user_2nueva")
            .await
            .unwrap(),
        Some(10)
    );
    tx.rollback().await.unwrap();
}
