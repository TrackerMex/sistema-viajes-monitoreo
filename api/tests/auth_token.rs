//! migracion-auth-roles, R1–R5: configuración de Clerk y verificación del
//! token de sesión en la API. Sin Clerk real: las llaves se generan al
//! empezar y el JWKS lo sirve un servidor local (`comun::clerk`).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::cell::RefCell;
use std::collections::HashMap;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use axum::routing::get;
use comun::clerk::{
    JwksLocal, ORIGEN_WEB, RelojDePrueba, RespuestaJwks, SESION_CLERK, USUARIO_CLERK,
    capturar_trazas, estado, jwks, llave_ajena, llave_principal, pool_sin_base, reclamos,
    token_sin_firma,
};
use serde_json::{Value, json};
use tower::ServiceExt;
use tracker_api::clerk::verificador::{ErrorDeVerificacion, Motivo, SesionClerk, Verificador};
use tracker_api::config::{Config, ErrorConfig};

const BASE: &str = "postgres://tracker:tracker@localhost:5433/tracker";
const EMISOR: &str = "https://clerk.example.com";
const PARTES: &str = "http://localhost:5173";

fn entorno(variables: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let mapa: HashMap<String, String> = variables
        .iter()
        .map(|(clave, valor)| (clave.to_string(), valor.to_string()))
        .collect();
    move |clave| mapa.get(clave).cloned()
}

fn config_con(issuer: &str, partes: &str) -> Result<Config, ErrorConfig> {
    Config::desde(entorno(&[
        ("DATABASE_URL", BASE),
        ("CLERK_ISSUER", issuer),
        ("CLERK_AUTHORIZED_PARTIES", partes),
    ]))
}

// ── R5 ──────────────────────────────────────────────────────────────────

#[test]
fn r5_sin_las_variables_de_clerk_el_servidor_no_arranca_y_las_nombra() {
    for (variables, falta) in [
        (
            vec![("DATABASE_URL", BASE), ("CLERK_AUTHORIZED_PARTIES", PARTES)],
            "CLERK_ISSUER",
        ),
        (
            vec![("DATABASE_URL", BASE), ("CLERK_ISSUER", EMISOR)],
            "CLERK_AUTHORIZED_PARTIES",
        ),
        (
            vec![
                ("DATABASE_URL", BASE),
                ("CLERK_ISSUER", "  "),
                ("CLERK_AUTHORIZED_PARTIES", PARTES),
            ],
            "CLERK_ISSUER",
        ),
    ] {
        let salida = Command::new(env!("CARGO_BIN_EXE_tracker-api"))
            .env_clear()
            .envs(variables.iter().copied())
            // Un puerto libre por si llegara a arrancar: la prueba no se cuelga.
            .env("API_ADDR", "127.0.0.1:0")
            .output()
            .unwrap();
        assert!(!salida.status.success(), "arrancó sin {falta}");
        let error = String::from_utf8_lossy(&salida.stderr);
        assert!(error.contains(falta), "no nombra {falta}: {error}");
    }
}

#[test]
fn r5_un_valor_que_no_sirve_nombra_la_variable_sin_repetir_el_valor() {
    let issuers_invalidos = [
        "http://marcador.example.com",
        "https://marcador.example.com/ruta",
        "https://marcador.example.com//",
        "https://marcador.example.com?x=1",
        "https://marcador.example.com#marcador",
        "https://usuario:marcador@clerk.example.com",
        "ftp://marcador.example.com",
        "marcador.example.com",
        "http://marcador.localhost.example.com",
    ];
    for issuer in issuers_invalidos {
        let error = config_con(issuer, PARTES)
            .map(|_| ())
            .expect_err(&format!("aceptó CLERK_ISSUER={issuer}"));
        let texto = error.to_string();
        assert!(texto.contains("CLERK_ISSUER"), "{issuer}: {texto}");
        assert!(
            !texto.contains("marcador"),
            "{issuer}: repite el valor: {texto}"
        );
    }

    let partes_invalidas = [
        "http://marcador:5173/",
        "https://marcador.example.com/ruta",
        "marcador:5173",
        "http://localhost:5173,,https://marcador.example.com",
        ",",
        "https://marcador.example.com?x=1",
        "ftp://marcador.example.com",
        "http://usuario:marcador@localhost:5173",
    ];
    for partes in partes_invalidas {
        let error = config_con(EMISOR, partes)
            .map(|_| ())
            .expect_err(&format!("aceptó CLERK_AUTHORIZED_PARTIES={partes}"));
        let texto = error.to_string();
        assert!(
            texto.contains("CLERK_AUTHORIZED_PARTIES"),
            "{partes}: {texto}"
        );
        assert!(
            !texto.contains("marcador"),
            "{partes}: repite el valor: {texto}"
        );
    }
}

#[test]
fn r5_clerk_issuer_acepta_https_y_http_solo_en_local_y_quita_la_barra_final() {
    for (issuer, esperado) in [
        (
            "https://feliz-gato-12.clerk.accounts.dev",
            "https://feliz-gato-12.clerk.accounts.dev",
        ),
        ("https://clerk.example.com/", "https://clerk.example.com"),
        (
            "https://clerk.example.com:8443",
            "https://clerk.example.com:8443",
        ),
        ("http://127.0.0.1:4010", "http://127.0.0.1:4010"),
        ("http://[::1]:4010/", "http://[::1]:4010"),
        ("http://localhost:4010", "http://localhost:4010"),
    ] {
        let config = config_con(issuer, PARTES).unwrap_or_else(|e| panic!("{issuer}: {e}"));
        assert_eq!(config.clerk.emisor, esperado, "{issuer}");
    }
}

#[test]
fn r5_las_partes_autorizadas_son_origenes_separados_por_comas() {
    let config = config_con(
        EMISOR,
        "http://localhost:5173, https://tracker.example.com,https://app.example.com:8443",
    )
    .unwrap();
    assert_eq!(
        config.clerk.partes_autorizadas,
        [
            "http://localhost:5173",
            "https://tracker.example.com",
            "https://app.example.com:8443"
        ]
    );
}

#[test]
fn r5_el_servidor_no_lee_clerk_secret_key() {
    let pedidas = RefCell::new(Vec::new());
    let leer = |variable: &str| {
        pedidas.borrow_mut().push(variable.to_owned());
        match variable {
            "DATABASE_URL" => Some(BASE.to_owned()),
            "CLERK_ISSUER" => Some(EMISOR.to_owned()),
            "CLERK_AUTHORIZED_PARTIES" => Some(PARTES.to_owned()),
            _ => None,
        }
    };
    Config::desde(leer).unwrap();
    let pedidas = pedidas.into_inner();
    assert!(pedidas.iter().any(|v| v == "CLERK_ISSUER"), "{pedidas:?}");
    assert!(
        !pedidas.iter().any(|v| v == "CLERK_SECRET_KEY"),
        "{pedidas:?}"
    );
}

// ── R2 ──────────────────────────────────────────────────────────────────

const CUERPO_401: &str = r#"{"error":{"code":"sin_sesion","message":"Tu sesión no es válida o ya venció. Vuelve a iniciar sesión."}}"#;
const CUERPO_503: &str = r#"{"error":{"code":"autenticacion_no_disponible","message":"No se pudo comprobar tu sesión. Vuelve a intentarlo en unos minutos."}}"#;

/// Cabeceras de una petición de prueba (nombre, valor).
type Cabeceras = Vec<(&'static str, String)>;

/// Una ruta de prueba que solo pide sesión de Clerk y devuelve el `sub`.
fn app(verificador: Arc<Verificador>) -> Router {
    Router::new()
        .route(
            "/prueba",
            get(|sesion: SesionClerk| async move { sesion.usuario_clerk }),
        )
        .with_state(estado(pool_sin_base(), verificador))
}

/// Pide `/prueba` con las cabeceras dadas; devuelve estado y cuerpo.
async fn pedir(app: &Router, cabeceras: &[(&str, &str)]) -> (StatusCode, String) {
    let mut peticion = Request::get("/prueba");
    for (nombre, valor) in cabeceras {
        peticion = peticion.header(*nombre, *valor);
    }
    let respuesta = app
        .clone()
        .oneshot(peticion.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let estado = respuesta.status();
    let cuerpo = to_bytes(respuesta.into_body(), 64 * 1024).await.unwrap();
    (estado, String::from_utf8(cuerpo.to_vec()).unwrap())
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

/// `reclamos` con `cambios` aplicados (`null` quita el reclamo).
fn con(mut base: Value, cambios: Value) -> Value {
    for (clave, valor) in cambios.as_object().unwrap() {
        if valor.is_null() {
            base.as_object_mut().unwrap().remove(clave);
        } else {
            base[clave] = valor.clone();
        }
    }
    base
}

#[tokio::test]
async fn r2_un_token_valido_pasa_con_bearer_sin_importar_mayusculas() {
    let jwks = JwksLocal::con_la_principal().await;
    let reloj = RelojDePrueba::nuevo();
    let app = app(jwks.verificador(reloj.clone()));
    let base = reclamos(&jwks.emisor, &reloj);

    for (autorizacion, reclamos) in [
        (
            format!("Bearer {}", llave_principal().firmar(&base)),
            base.clone(),
        ),
        (
            format!("bearer {}", llave_principal().firmar(&base)),
            base.clone(),
        ),
        (
            format!("BEARER {}", llave_principal().firmar(&base)),
            base.clone(),
        ),
        // azp y sts son opcionales; exp y nbf, con 5 s de tolerancia.
        (
            bearer(
                &llave_principal().firmar(&con(base.clone(), json!({"azp": null, "sts": null}))),
            ),
            base.clone(),
        ),
        (
            bearer(&llave_principal().firmar(&con(
                base.clone(),
                json!({"exp": reloj.segundos() - 4, "nbf": reloj.segundos() + 4}),
            ))),
            base.clone(),
        ),
    ] {
        let (estado, cuerpo) = pedir(&app, &[("authorization", &autorizacion)]).await;
        assert_eq!(estado, StatusCode::OK, "{reclamos}: {cuerpo}");
        assert_eq!(cuerpo, USUARIO_CLERK);
    }
}

#[tokio::test]
async fn r2_todo_token_que_no_cumple_recibe_401_con_el_motivo_en_la_traza_y_sin_el_token() {
    let jwks = JwksLocal::con_la_principal().await;
    let reloj = RelojDePrueba::nuevo();
    let app = app(jwks.verificador(reloj.clone()));
    let base = reclamos(&jwks.emisor, &reloj);
    let ahora = reloj.segundos();
    let firmar = |cambios: Value| llave_principal().firmar(&con(base.clone(), cambios));

    let casos: Vec<(&str, Cabeceras, &str)> = vec![
        ("sin cabecera", vec![], "sin_cabecera"),
        (
            "esquema Basic",
            vec![("authorization", format!("Basic {}", firmar(json!({}))))],
            "sin_cabecera",
        ),
        (
            "solo la cookie __session",
            vec![("cookie", format!("__session={}", firmar(json!({}))))],
            "sin_cabecera",
        ),
        (
            "dos cabeceras Authorization",
            vec![
                ("authorization", bearer(&firmar(json!({})))),
                ("authorization", bearer(&firmar(json!({})))),
            ],
            "formato",
        ),
        (
            "no es un JWS",
            vec![("authorization", bearer("esto.no-es-un-jws"))],
            "formato",
        ),
        (
            "vencido hace 6 s",
            vec![("authorization", bearer(&firmar(json!({"exp": ahora - 6}))))],
            "vencido",
        ),
        (
            "nbf dentro de 6 s",
            vec![("authorization", bearer(&firmar(json!({"nbf": ahora + 6}))))],
            "aun_no_valido",
        ),
        (
            "otra llave con el mismo kid",
            vec![(
                "authorization",
                bearer(&llave_ajena().firmar_con_kid(llave_principal().kid, &base)),
            )],
            "firma",
        ),
        (
            "kid desconocido",
            vec![("authorization", bearer(&llave_ajena().firmar(&base)))],
            "kid_desconocido",
        ),
        (
            "alg none",
            vec![(
                "authorization",
                bearer(&token_sin_firma(llave_principal().kid, &base)),
            )],
            "algoritmo",
        ),
        (
            "HS256 con la llave pública como secreto",
            vec![(
                "authorization",
                bearer(&llave_principal().firmar_hs256_con_la_publica(&base)),
            )],
            "algoritmo",
        ),
        (
            "iss de otra instancia",
            vec![(
                "authorization",
                bearer(&firmar(
                    json!({"iss": "https://otra-instancia.clerk.accounts.dev"}),
                )),
            )],
            "emisor",
        ),
        (
            "azp de otro origen",
            vec![(
                "authorization",
                bearer(&firmar(json!({"azp": "https://sitio-ajeno.example.com"}))),
            )],
            "azp",
        ),
        (
            "sin sub",
            vec![("authorization", bearer(&firmar(json!({"sub": null}))))],
            "sin_sub",
        ),
        (
            "sub vacío",
            vec![("authorization", bearer(&firmar(json!({"sub": ""}))))],
            "sin_sub",
        ),
        (
            "sin sid",
            vec![("authorization", bearer(&firmar(json!({"sid": null}))))],
            "sin_sub",
        ),
        (
            "sts pending",
            vec![("authorization", bearer(&firmar(json!({"sts": "pending"}))))],
            "sesion_pendiente",
        ),
    ];

    for (caso, cabeceras, motivo) in casos {
        let (trazas, guarda) = capturar_trazas();
        let referencias: Vec<(&str, &str)> =
            cabeceras.iter().map(|(n, v)| (*n, v.as_str())).collect();
        let (estado, cuerpo) = pedir(&app, &referencias).await;
        drop(guarda);
        assert_eq!(estado, StatusCode::UNAUTHORIZED, "{caso}");
        assert_eq!(cuerpo, CUERPO_401, "{caso}");
        let texto = trazas.texto();
        assert!(
            texto.contains(&format!("motivo=\"{motivo}\""))
                || texto.contains(&format!("motivo={motivo}")),
            "{caso}: la traza no nombra {motivo}: {texto}"
        );
        for (_, valor) in &cabeceras {
            let token = valor.rsplit([' ', '=']).next().unwrap();
            for parte in token.split('.').filter(|p| p.len() > 3) {
                assert!(
                    !texto.contains(parte),
                    "{caso}: la traza lleva el token: {texto}"
                );
            }
        }
    }
}

#[tokio::test]
async fn r2_el_verificador_entrega_sub_sid_y_el_segundo_factor() {
    let jwks = JwksLocal::con_la_principal().await;
    let reloj = RelojDePrueba::nuevo();
    let verificador = jwks.verificador(reloj.clone());
    let base = reclamos(&jwks.emisor, &reloj);

    for (fva, segundo_factor) in [
        (json!([3, 3]), true),
        (json!([3, 0]), true),
        (json!([3, -1]), false),
        (json!(null), false),
    ] {
        let token = llave_principal().firmar(&con(base.clone(), json!({ "fva": fva })));
        let mut cabeceras = axum::http::HeaderMap::new();
        cabeceras.insert(header::AUTHORIZATION, bearer(&token).parse().unwrap());
        let sesion = verificador.verificar(&cabeceras).await.unwrap();
        assert_eq!(
            sesion,
            SesionClerk {
                usuario_clerk: USUARIO_CLERK.to_owned(),
                sesion: SESION_CLERK.to_owned(),
                segundo_factor,
            },
            "fva {fva}"
        );
    }
    let mut cabeceras = axum::http::HeaderMap::new();
    cabeceras.insert(header::AUTHORIZATION, "Bearer x.y.z".parse().unwrap());
    assert_eq!(
        verificador.verificar(&cabeceras).await,
        Err(ErrorDeVerificacion::Invalido(Motivo::Formato))
    );
}

// ── R3 ──────────────────────────────────────────────────────────────────

fn cabeceras_con(token: &str) -> axum::http::HeaderMap {
    let mut cabeceras = axum::http::HeaderMap::new();
    cabeceras.insert(header::AUTHORIZATION, bearer(token).parse().unwrap());
    cabeceras
}

#[tokio::test]
async fn r3_cincuenta_peticiones_piden_el_jwks_una_vez_y_otra_a_los_61_minutos() {
    // Con un poco de espera, las 20 simultáneas llegan con la petición en curso.
    let jwks = JwksLocal::iniciar(RespuestaJwks::Tarda(
        Duration::from_millis(200),
        jwks(&[llave_principal().jwk()]),
    ))
    .await;
    let reloj = RelojDePrueba::nuevo();
    let verificador = jwks.verificador(reloj.clone());
    let token = llave_principal().firmar(&reclamos(&jwks.emisor, &reloj));

    let mut simultaneas = tokio::task::JoinSet::new();
    for _ in 0..20 {
        let verificador = verificador.clone();
        let cabeceras = cabeceras_con(&token);
        simultaneas.spawn(async move { verificador.verificar(&cabeceras).await });
    }
    while let Some(resultado) = simultaneas.join_next().await {
        assert!(resultado.unwrap().is_ok());
    }
    for _ in 0..30 {
        assert!(verificador.verificar(&cabeceras_con(&token)).await.is_ok());
    }
    assert_eq!(jwks.peticiones(), 1, "50 peticiones");

    reloj.avanzar(Duration::from_secs(59 * 60));
    let token = llave_principal().firmar(&reclamos(&jwks.emisor, &reloj));
    assert!(verificador.verificar(&cabeceras_con(&token)).await.is_ok());
    assert_eq!(jwks.peticiones(), 1, "a los 59 min");

    reloj.avanzar(Duration::from_secs(2 * 60));
    let token = llave_principal().firmar(&reclamos(&jwks.emisor, &reloj));
    assert!(verificador.verificar(&cabeceras_con(&token)).await.is_ok());
    assert_eq!(jwks.peticiones(), 2, "a los 61 min");
}

#[tokio::test]
async fn r3_cien_kid_desconocidos_en_un_minuto_piden_el_jwks_como_mucho_una_vez_mas() {
    let jwks = JwksLocal::con_la_principal().await;
    let reloj = RelojDePrueba::nuevo();
    let verificador = jwks.verificador(reloj.clone());
    let base = reclamos(&jwks.emisor, &reloj);
    assert!(
        verificador
            .verificar(&cabeceras_con(&llave_principal().firmar(&base)))
            .await
            .is_ok()
    );
    assert_eq!(jwks.peticiones(), 1);

    reloj.avanzar(Duration::from_secs(61));
    let base = reclamos(&jwks.emisor, &reloj);
    for i in 0..100 {
        let token = llave_ajena().firmar_con_kid(&format!("kid_inventado_{i}"), &base);
        assert_eq!(
            verificador.verificar(&cabeceras_con(&token)).await,
            Err(ErrorDeVerificacion::Invalido(Motivo::KidDesconocido))
        );
        reloj.avanzar(Duration::from_millis(500));
    }
    assert!(jwks.peticiones() <= 2, "{} peticiones", jwks.peticiones());
}

#[tokio::test]
async fn r3_si_clerk_rota_sus_llaves_el_token_nuevo_se_acepta() {
    let jwks = JwksLocal::con_la_principal().await;
    let reloj = RelojDePrueba::nuevo();
    let verificador = jwks.verificador(reloj.clone());
    let base = reclamos(&jwks.emisor, &reloj);
    assert!(
        verificador
            .verificar(&cabeceras_con(&llave_principal().firmar(&base)))
            .await
            .is_ok()
    );

    // Clerk publica la llave nueva junto a la anterior y firma con la nueva.
    jwks.responder(RespuestaJwks::Llaves(jwks_de(&[
        llave_principal().jwk(),
        llave_ajena().jwk(),
    ])));
    reloj.avanzar(Duration::from_secs(61));
    let base = reclamos(&jwks.emisor, &reloj);
    let sesion = verificador
        .verificar(&cabeceras_con(&llave_ajena().firmar(&base)))
        .await;
    assert!(sesion.is_ok(), "{sesion:?}");
    assert_eq!(jwks.peticiones(), 2);
}

fn jwks_de(llaves: &[Value]) -> Value {
    jwks(llaves)
}

#[tokio::test]
async fn r3_del_jwks_solo_usa_llaves_rsa_de_firma_rs256_con_kid() {
    let principal = llave_principal();
    let mut sin_kid = principal.jwk();
    sin_kid.as_object_mut().unwrap().remove("kid");
    let mut sin_use_ni_alg = principal.jwk_con_kid("sin_use_ni_alg");
    sin_use_ni_alg.as_object_mut().unwrap().remove("use");
    sin_use_ni_alg.as_object_mut().unwrap().remove("alg");
    let llaves = vec![
        json!({"kty": "EC", "kid": "ec", "crv": "P-256", "x": "AAAA", "y": "AAAA", "use": "sig"}),
        con(principal.jwk_con_kid("cifrado"), json!({"use": "enc"})),
        con(principal.jwk_con_kid("rs512"), json!({"alg": "RS512"})),
        con(principal.jwk_con_kid("oct"), json!({"kty": "oct"})),
        sin_kid,
        sin_use_ni_alg,
    ];
    let jwks = JwksLocal::iniciar(RespuestaJwks::Llaves(jwks(&llaves))).await;
    let reloj = RelojDePrueba::nuevo();
    let verificador = jwks.verificador(reloj.clone());
    let base = reclamos(&jwks.emisor, &reloj);

    for kid in ["ec", "cifrado", "rs512", "oct"] {
        assert_eq!(
            verificador
                .verificar(&cabeceras_con(&principal.firmar_con_kid(kid, &base)))
                .await,
            Err(ErrorDeVerificacion::Invalido(Motivo::KidDesconocido)),
            "{kid}"
        );
    }
    assert!(
        verificador
            .verificar(&cabeceras_con(
                &principal.firmar_con_kid("sin_use_ni_alg", &base)
            ))
            .await
            .is_ok()
    );
}

// ── R4 ──────────────────────────────────────────────────────────────────

/// Las formas en que puede fallar el JWKS (salvo la espera, que tiene su
/// propia prueba).
fn fallas_del_jwks(emisor_bueno: &str) -> Vec<(&'static str, RespuestaJwks)> {
    let enorme = json!({
        "keys": [llave_principal().jwk()],
        "relleno": "x".repeat(70 * 1024),
    });
    vec![
        ("estado 500", RespuestaJwks::Estado(500)),
        ("estado 404", RespuestaJwks::Estado(404)),
        ("más de 64 KiB", RespuestaJwks::Texto(enorme.to_string())),
        (
            "JSON inválido",
            RespuestaJwks::Texto("{\"keys\": [".to_owned()),
        ),
        (
            "sin llaves útiles",
            RespuestaJwks::Llaves(json!({"keys": []})),
        ),
        (
            "redirección",
            RespuestaJwks::Redirige(format!("{emisor_bueno}/.well-known/jwks.json")),
        ),
    ]
}

#[tokio::test]
async fn r4_sin_llaves_y_con_el_jwks_fallando_responde_503_nunca_401() {
    let bueno = JwksLocal::con_la_principal().await;
    for (caso, falla) in fallas_del_jwks(&bueno.emisor) {
        let jwks = JwksLocal::iniciar(falla).await;
        let reloj = RelojDePrueba::nuevo();
        let app = app(jwks.verificador(reloj.clone()));
        let token = llave_principal().firmar(&reclamos(&jwks.emisor, &reloj));

        for cabeceras in [
            vec![("authorization", bearer(&token))],
            vec![],
            vec![("authorization", "Bearer basura".to_owned())],
        ] {
            let referencias: Vec<(&str, &str)> =
                cabeceras.iter().map(|(n, v)| (*n, v.as_str())).collect();
            let (estado, cuerpo) = pedir(&app, &referencias).await;
            assert_eq!(estado, StatusCode::SERVICE_UNAVAILABLE, "{caso}");
            assert_eq!(cuerpo, CUERPO_503, "{caso}");
        }
    }
    assert_eq!(bueno.peticiones(), 0, "siguió una redirección");
}

#[tokio::test]
async fn r4_si_el_jwks_no_responde_en_3_segundos_se_rinde() {
    let jwks = JwksLocal::iniciar(RespuestaJwks::Tarda(
        Duration::from_secs(10),
        jwks(&[llave_principal().jwk()]),
    ))
    .await;
    let reloj = RelojDePrueba::nuevo();
    let app = app(jwks.verificador(reloj.clone()));
    let token = llave_principal().firmar(&reclamos(&jwks.emisor, &reloj));

    let inicio = Instant::now();
    let (estado, cuerpo) = pedir(&app, &[("authorization", &bearer(&token))]).await;
    let tardo = inicio.elapsed();
    assert_eq!(estado, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(cuerpo, CUERPO_503);
    assert!(
        tardo >= Duration::from_millis(2_900) && tardo < Duration::from_millis(4_500),
        "tardó {tardo:?}"
    );
}

#[tokio::test]
async fn r4_con_llaves_de_menos_de_24_horas_sigue_verificando_y_avisa() {
    let bueno = JwksLocal::con_la_principal().await;
    for (caso, falla) in fallas_del_jwks(&bueno.emisor) {
        let jwks = JwksLocal::con_la_principal().await;
        let reloj = RelojDePrueba::nuevo();
        let app = app(jwks.verificador(reloj.clone()));
        let token = llave_principal().firmar(&reclamos(&jwks.emisor, &reloj));
        let (estado, _) = pedir(&app, &[("authorization", &bearer(&token))]).await;
        assert_eq!(estado, StatusCode::OK, "{caso}");

        jwks.responder(falla);
        reloj.avanzar(Duration::from_secs(23 * 3600));
        let token = llave_principal().firmar(&reclamos(&jwks.emisor, &reloj));
        let (trazas, guarda) = capturar_trazas();
        let (estado, cuerpo) = pedir(&app, &[("authorization", &bearer(&token))]).await;
        drop(guarda);
        assert_eq!(estado, StatusCode::OK, "{caso}: {cuerpo}");
        assert!(
            trazas.texto().contains("WARN"),
            "{caso}: sin aviso: {}",
            trazas.texto()
        );
        assert_eq!(jwks.peticiones(), 2, "{caso}");

        reloj.avanzar(Duration::from_secs(3600 + 31));
        let token = llave_principal().firmar(&reclamos(&jwks.emisor, &reloj));
        let (estado, cuerpo) = pedir(&app, &[("authorization", &bearer(&token))]).await;
        assert_eq!(
            estado,
            StatusCode::SERVICE_UNAVAILABLE,
            "{caso}: a las 24 h"
        );
        assert_eq!(cuerpo, CUERPO_503, "{caso}");
    }
}

#[tokio::test]
async fn r4_tras_una_falla_no_insiste_en_cada_peticion() {
    let jwks = JwksLocal::iniciar(RespuestaJwks::Estado(500)).await;
    let reloj = RelojDePrueba::nuevo();
    let app = app(jwks.verificador(reloj.clone()));
    let token = llave_principal().firmar(&reclamos(&jwks.emisor, &reloj));
    for _ in 0..10 {
        let (estado, _) = pedir(&app, &[("authorization", &bearer(&token))]).await;
        assert_eq!(estado, StatusCode::SERVICE_UNAVAILABLE);
    }
    assert_eq!(jwks.peticiones(), 1);

    // Clerk vuelve: pasados 30 s, la siguiente lo intenta y entra.
    jwks.responder(RespuestaJwks::Llaves(jwks_de(&[llave_principal().jwk()])));
    reloj.avanzar(Duration::from_secs(31));
    let token = llave_principal().firmar(&reclamos(&jwks.emisor, &reloj));
    let (estado, _) = pedir(&app, &[("authorization", &bearer(&token))]).await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(jwks.peticiones(), 2);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_la_salud_no_pide_sesion_ni_depende_de_clerk(pool: sqlx::PgPool) {
    let jwks = JwksLocal::iniciar(RespuestaJwks::Estado(500)).await;
    let reloj = RelojDePrueba::nuevo();
    let respuesta = tracker_api::routes::router(estado(pool, jwks.verificador(reloj)))
        .oneshot(Request::get("/api/v2/salud").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(respuesta.status(), StatusCode::OK);
    let cuerpo = to_bytes(respuesta.into_body(), 1024).await.unwrap();
    assert_eq!(&cuerpo[..], br#"{"estado":"ok","base":"ok"}"#);
    assert_eq!(jwks.peticiones(), 0);
    let _ = ORIGEN_WEB;
}
