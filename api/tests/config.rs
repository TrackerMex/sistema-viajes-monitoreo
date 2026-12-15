//! R11: si falta una variable de entorno obligatoria al arrancar, la API
//! termina con código distinto de cero y un mensaje que nombra la variable.
//! Desde migracion-auth-roles (R5) también son obligatorias CLERK_ISSUER y
//! CLERK_AUTHORIZED_PARTIES: las configuraciones completas las llevan.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::collections::HashMap;
use std::process::{Command, Output};

use tracker_api::config::{Config, ErrorConfig};

/// Lanza el binario sin ninguna variable de entorno salvo las indicadas.
fn arrancar_con(variables: &[(&str, &str)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_tracker-api"))
        .env_clear()
        .envs(variables.iter().copied())
        .output()
        .expect("no se pudo lanzar el binario tracker-api")
}

fn entorno(variables: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let mapa: HashMap<String, String> = variables
        .iter()
        .map(|(clave, valor)| (clave.to_string(), valor.to_string()))
        .collect();
    move |clave| mapa.get(clave).cloned()
}

#[test]
fn r11_sin_database_url_el_binario_termina_con_error_que_nombra_la_variable() {
    let salida = arrancar_con(&[]);

    assert!(
        !salida.status.success(),
        "el binario debía fallar sin DATABASE_URL"
    );
    let error = String::from_utf8_lossy(&salida.stderr);
    assert!(
        error.contains("DATABASE_URL"),
        "el mensaje no nombra la variable: {error}"
    );
}

#[test]
fn r11_database_url_vacia_cuenta_como_faltante() {
    let salida = arrancar_con(&[("DATABASE_URL", "  ")]);

    assert!(!salida.status.success());
    assert!(String::from_utf8_lossy(&salida.stderr).contains("DATABASE_URL"));
}

#[test]
fn r11_database_url_que_no_es_de_postgres_falla_y_nombra_la_variable() {
    let salida = arrancar_con(&[(
        "DATABASE_URL",
        "mysql://bitacora:bitacora@localhost/bitacora",
    )]);

    assert!(!salida.status.success());
    assert!(String::from_utf8_lossy(&salida.stderr).contains("DATABASE_URL"));
}

#[test]
fn r11_config_sin_database_url_devuelve_el_error_con_el_nombre() {
    let error = Config::desde(entorno(&[])).expect_err("debía fallar sin DATABASE_URL");

    assert_eq!(error, ErrorConfig::Falta("DATABASE_URL"));
    assert!(error.to_string().contains("DATABASE_URL"));
}

#[test]
fn r11_config_api_addr_invalida_nombra_la_variable() {
    let error = Config::desde(entorno(&[
        (
            "DATABASE_URL",
            "postgres://tracker:tracker@localhost:5433/tracker",
        ),
        ("API_ADDR", "puerto-8080"),
    ]))
    .expect_err("debía rechazar API_ADDR");

    assert!(error.to_string().contains("API_ADDR"), "{error}");
}

#[test]
fn r11_config_completa_usa_127_0_0_1_8080_si_no_hay_api_addr() {
    let config = Config::desde(entorno(&[
        (
            "DATABASE_URL",
            "postgres://tracker:tracker@localhost:5433/tracker",
        ),
        ("CLERK_ISSUER", "https://clerk.example.com"),
        ("CLERK_AUTHORIZED_PARTIES", "http://localhost:5173"),
    ]))
    .expect("configuración válida");

    assert_eq!(config.direccion.to_string(), "127.0.0.1:8080");
}
