//! migracion-auth-roles, R1–R5: configuración de Clerk y verificación del
//! token de sesión en la API. Sin Clerk real: las llaves se generan al
//! empezar y el JWKS lo sirve un servidor local (`comun::clerk`).

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::process::Command;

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
