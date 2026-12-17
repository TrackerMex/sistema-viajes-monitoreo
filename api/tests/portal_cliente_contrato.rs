//! R49: el OpenAPI describe cada operación del portal del cliente con sus
//! parámetros, su cuerpo, sus respuestas y sus errores.
#![allow(clippy::unwrap_used)]

use std::process::Command;

use serde_json::Value;

const CON_CLAVE: &[&str] = &["Idempotency-Key"];
const CON_CLAVE_Y_VERSION: &[&str] = &["Idempotency-Key", "If-Match"];
const ERRORES_DE_ESCRITURA: &[&str] = &[
    "400", "401", "403", "404", "409", "413", "415", "500", "503",
];
const ERRORES_DE_LECTURA: &[&str] = &["400", "401", "403", "500", "503"];

/// Método, ruta, `operationId`, si lleva cuerpo, cabeceras y código de éxito.
type Escritura = (
    &'static str,
    &'static str,
    &'static str,
    bool,
    &'static [&'static str],
    &'static str,
);
#[rustfmt::skip]
const ESCRITURAS: [Escritura; 12] = [
    ("post", "/viajes", "programar_viaje", true, CON_CLAVE, "201"),
    ("patch", "/viajes/{id}", "corregir_programacion", true, CON_CLAVE_Y_VERSION, "200"),
    ("post", "/viajes/{id}/tramos", "agregar_tramo", true, CON_CLAVE_Y_VERSION, "201"),
    ("post", "/rutas-frecuentes/ocultar", "ocultar_ruta_frecuente", true, CON_CLAVE, "204"),
    ("post", "/operadores", "crear_operador", true, CON_CLAVE, "201"),
    ("patch", "/operadores/{id}", "cambiar_operador", true, CON_CLAVE_Y_VERSION, "200"),
    ("delete", "/operadores/{id}", "dar_de_baja_operador", false, CON_CLAVE_Y_VERSION, "204"),
    ("post", "/unidades", "crear_unidad", true, CON_CLAVE, "201"),
    ("patch", "/unidades/{id}", "cambiar_unidad", true, CON_CLAVE_Y_VERSION, "200"),
    ("post", "/contactos", "crear_contacto", true, CON_CLAVE, "201"),
    ("patch", "/contactos/{id}", "cambiar_contacto", true, CON_CLAVE_Y_VERSION, "200"),
    ("delete", "/contactos/{id}", "dar_de_baja_contacto", false, CON_CLAVE_Y_VERSION, "204"),
];

/// Ruta, `operationId`, parámetros obligatorios, opcionales y si da 404.
type Lectura = (
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
    bool,
);
#[rustfmt::skip]
const LECTURAS: [Lectura; 7] = [
    ("/empalmes", "consultar_empalmes", &["unidad", "inicio", "fin"],
        &["operador", "excluir_viaje"], true),
    ("/rutas-frecuentes", "listar_rutas_frecuentes", &["cliente"], &["q", "limite"], false),
    ("/operadores", "listar_operadores", &["cliente"], &[], false),
    ("/unidades", "listar_unidades", &["cliente"], &[], false),
    ("/contactos", "listar_contactos", &[], &[], false),
    ("/numeros-emergencia", "listar_numeros_emergencia", &[], &[], false),
    ("/viajes/{id}", "obtener", &["id"], &[], true),
];

fn contrato() -> Value {
    let salida = Command::new(env!("CARGO_BIN_EXE_tracker-api"))
        .env_clear()
        .arg("openapi")
        .output()
        .unwrap();
    assert!(salida.status.success(), "{salida:?}");
    assert!(salida.stderr.is_empty());
    serde_json::from_slice(&salida.stdout).unwrap()
}

/// Si la operación declara ese parámetro y si es obligatorio.
fn parametro(operacion: &Value, nombre: &str, lugar: &str) -> Option<bool> {
    operacion["parameters"]
        .as_array()?
        .iter()
        .find(|p| p["name"] == nombre && p["in"] == lugar)
        .map(|p| p["required"] == true)
}

#[test]
fn r49_el_openapi_publica_cada_operacion_del_portal() {
    let contrato = contrato();
    let operacion = |metodo: &str, ruta: &str| &contrato["paths"][format!("/api/v2{ruta}")][metodo];
    let responde = |operacion: &Value, codigos: &[&str]| {
        for codigo in codigos {
            assert!(
                operacion["responses"][*codigo].is_object(),
                "{} no declara {codigo}",
                operacion["operationId"]
            );
        }
    };
    for (metodo, ruta, id, con_cuerpo, cabeceras, exito) in ESCRITURAS {
        let op = operacion(metodo, ruta);
        assert_eq!(op["operationId"], id, "{metodo} {ruta}");
        for cabecera in cabeceras {
            assert_eq!(parametro(op, cabecera, "header"), Some(true), "{id}");
        }
        if ruta.contains("{id}") {
            assert_eq!(parametro(op, "id", "path"), Some(true), "{id}");
        }
        let cuerpo = &op["requestBody"]["content"]["application/json"]["schema"];
        assert_eq!(cuerpo.is_object(), con_cuerpo, "{id}");
        responde(op, &[exito]);
        responde(op, ERRORES_DE_ESCRITURA);
    }
    for (ruta, id, obligatorios, opcionales, con_404) in LECTURAS {
        let op = operacion("get", ruta);
        assert_eq!(op["operationId"], id, "{ruta}");
        let lugar = if ruta.contains("{id}") {
            "path"
        } else {
            "query"
        };
        for nombre in obligatorios {
            assert_eq!(parametro(op, nombre, lugar), Some(true), "{id} {nombre}");
        }
        for nombre in opcionales {
            assert_eq!(parametro(op, nombre, lugar), Some(false), "{id} {nombre}");
        }
        responde(op, &["200"]);
        responde(op, ERRORES_DE_LECTURA);
        if con_404 {
            responde(op, &["404"]);
        }
    }
}
