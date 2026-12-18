//! migracion-lectura-viajes, R26 y R27. El contrato de la CLI, del router y de la web.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::HashSet;
use std::process::Command;

use axum::http::{StatusCode, header};
use comun::lectura::{Api, LECTOR_BAJIO, escenario};
use serde_json::{Value, json};
use sqlx::PgPool;

fn contrato_cli() -> String {
    let salida = Command::new(env!("CARGO_BIN_EXE_tracker-api"))
        .env_clear()
        .arg("openapi")
        .output()
        .unwrap();
    assert!(salida.status.success(), "{salida:?}");
    assert!(salida.stderr.is_empty());
    String::from_utf8(salida.stdout).unwrap()
}

#[test]
fn r26_openapi_31_con_operaciones_unicas_sesion_parametros_y_errores() {
    let contrato: Value = serde_json::from_str(&contrato_cli()).unwrap();
    assert!(contrato["openapi"].as_str().unwrap().starts_with("3.1."));
    let componentes = &contrato["components"];
    assert_eq!(componentes["securitySchemes"]["clerk"]["scheme"], "bearer");
    let rutas = &contrato["paths"];
    let mut ids = HashSet::new();
    for ruta in [
        "/api/v2/salud",
        "/api/v2/auth/yo",
        "/api/v2/fase",
        "/api/v2/bitacora",
        "/api/v2/viajes",
        "/api/v2/viajes/{id}",
        "/api/v2/unidades",
        "/api/v2/kpis/hoy",
        "/api/v2/despachos",
        "/api/v2/seguimiento",
        "/api/v2/origen-destino",
        "/api/v2/incidencias",
        "/api/v2/admin/resumen",
        "/api/v2/admin/clientes",
        "/api/v2/admin/usuarios",
        "/api/v2/viajes/{id}/enlaces",
        "/api/v2/viajes/{id}/mapa",
        "/api/v2/seguimiento-vivo",
        "/api/v2/ubicaciones",
        "/api/v2/openapi.json",
    ] {
        let operacion = &rutas[ruta]["get"];
        let id = operacion["operationId"].as_str().unwrap();
        assert!(ids.insert(id), "operationId repetido: {id}");
        let respuestas = &operacion["responses"];
        assert!(
            respuestas["200"]["content"]["application/json"]["schema"].is_object(),
            "{ruta}"
        );
        let seguridad = operacion.get("security").unwrap_or(&contrato["security"]);
        if ruta == "/api/v2/salud" {
            assert_eq!(seguridad, &json!([]));
            continue;
        }
        assert_eq!(seguridad, &json!([{"clerk": []}]));
        for estado in ["401", "403", "500", "503"] {
            assert_eq!(
                respuestas[estado]["content"]["application/json"]["schema"]["$ref"],
                "#/components/schemas/ErrorDeLaApi",
                "{ruta} {estado}"
            );
        }
    }
    let parametros = rutas["/api/v2/viajes"]["get"]["parameters"]
        .as_array()
        .unwrap();
    let esquema =
        |nombre: &str| &parametros.iter().find(|p| p["name"] == nombre).unwrap()["schema"];
    assert_eq!(esquema("desde")["format"], "date");
    assert_eq!(esquema("limite")["maximum"], 500);
    assert_eq!(esquema("q")["maxLength"], 100);
    let codigos = componentes["schemas"]["CodigoDeError"]["enum"]
        .as_array()
        .unwrap();
    for codigo in [
        "datos_invalidos",
        "sin_sesion",
        "sin_acceso",
        "doble_factor_requerido",
        "sin_permiso",
        "no_encontrado",
        "limite",
        "limite_excedido",
        "gps_no_autorizado",
        "metodo_no_permitido",
        "autenticacion_no_disponible",
        "base_no_disponible",
        "error_interno",
    ] {
        assert!(codigos.contains(&json!(codigo)), "{codigo}");
    }
}

/// mapa-en-vivo, R2: el receptor no usa la sesión de Clerk. Y ningún
/// `operationId` se repite, tampoco entre métodos: con uno repetido no se
/// pueden generar los tipos de la web.
#[test]
fn r2_el_receptor_de_gps_pide_su_secreto_y_ninguna_operacion_se_repite() {
    let contrato: Value = serde_json::from_str(&contrato_cli()).unwrap();
    let receptor = &contrato["paths"]["/api/v2/gps/ingesta"]["post"];
    assert_eq!(receptor["security"], json!([{"gps": []}]));
    let esquema = &contrato["components"]["securitySchemes"]["gps"];
    assert_eq!(esquema["in"], "header");
    assert_eq!(esquema["name"], "X-Tracker-Gps-Token");

    let mut ids = HashSet::new();
    for (ruta, metodos) in contrato["paths"].as_object().unwrap() {
        for (metodo, operacion) in metodos.as_object().unwrap() {
            let Some(id) = operacion["operationId"].as_str() else {
                continue;
            };
            assert!(
                ids.insert(id),
                "operationId repetido: {id} ({metodo} {ruta})"
            );
        }
    }
    assert!(ids.len() > 40, "solo se leyeron {} operaciones", ids.len());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_cli_sin_entorno_y_http_con_sesion_entregan_el_mismo_documento(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    let respuesta = api.get("/api/v2/openapi.json", LECTOR_BAJIO).await;
    assert_eq!(respuesta.estado, StatusCode::OK);
    assert_eq!(respuesta.cabecera(header::CONTENT_TYPE), "application/json");
    assert_eq!(respuesta.texto, contrato_cli());
}

#[test]
fn r27_el_contrato_de_la_web_esta_al_dia() {
    let ruta = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../web/src/lib/api/openapi.json"
    );
    let guardado = std::fs::read_to_string(ruta).expect("ejecuta pnpm generar:api en web/");
    assert!(
        guardado == contrato_cli(),
        "ejecuta pnpm generar:api en web/"
    );
}

#[test]
fn r26_e3_campos_de_incidencia_omitidos_para_clientes_y_nulos_para_monitoreo() {
    let contrato: Value = serde_json::from_str(&contrato_cli()).unwrap();
    let esquemas = &contrato["components"]["schemas"];
    let incidencia = &esquemas["Incidencia"];
    let requeridos = incidencia["required"].as_array().unwrap();
    assert_eq!(requeridos.len(), 4);
    for campo in ["tipo", "severidad", "fecha", "estado"] {
        assert!(requeridos.contains(&json!(campo)));
    }
    let campos = &incidencia["properties"];
    for campo in ["id", "tramo_id"] {
        assert_eq!(campos[campo]["type"], "integer");
    }
    assert_eq!(campos["created_at"]["type"], "string");
    for esquema in ["Incidencia", "IncidenciaDeSeguimiento"] {
        let incidencia = &esquemas[esquema];
        assert!(
            !incidencia["required"]
                .as_array()
                .unwrap()
                .contains(&json!("direccion"))
        );
        assert_eq!(
            incidencia["properties"]["direccion"]["type"],
            json!(["string", "null"])
        );
    }
}
#[test]
fn r44_monitoreo_publica_cada_mutacion_con_cabeceras_cuerpo_y_errores() {
    let contrato: Value = serde_json::from_str(&contrato_cli()).unwrap();
    for (ruta, metodo) in [
        ("despachos/{id}/solicitudes-edicion", "post"),
        ("incidencias/{origen}/{incidencia_id}/anulaciones", "post"),
        ("incidencias/{origen}/{incidencia_id}/estado", "put"),
        ("papelera/{operacion}/restauraciones", "post"),
        ("solicitudes-edicion/{id}/aplicaciones", "post"),
        ("solicitudes-edicion/{id}/estado", "put"),
        ("viajes/{id}/estado", "put"),
        ("viajes/{id}/notas", "post"),
        ("viajes/{id}/papelera", "post"),
        ("viajes/{id}/reaperturas", "post"),
        ("viajes/{id}/tramos/{tramo_id}/estado", "put"),
        ("viajes/{id}/tramos/{tramo_id}/gps", "put"),
        ("viajes/{id}/tramos/{tramo_id}/incidencias", "post"),
        ("viajes/{id}/tramos/{tramo_id}/papelera", "post"),
        ("viajes/{id}/tramos/{tramo_id}/seguimiento", "patch"),
    ] {
        let path = format!("/api/v2/{ruta}");
        let op = &contrato["paths"][&path][metodo];
        assert!(
            op["requestBody"]["content"]["application/json"]["schema"].is_object(),
            "{path}"
        );
        for nombre in ["Idempotency-Key", "If-Match"] {
            assert!(
                op["parameters"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|p| p["name"] == nombre && p["in"] == "header" && p["required"] == true),
                "{path} {nombre}"
            );
        }
        for code in [
            "400", "401", "403", "404", "409", "413", "415", "500", "503",
        ] {
            assert!(op["responses"][code].is_object(), "{path} {code}");
        }
    }
}

/// migracion-administracion, R15: cada alta lleva su clave y cada cambio su
/// versión, nunca las dos, con los errores que puede dar.
#[test]
fn r15_administracion_publica_cada_mutacion_con_su_cabecera_y_sus_errores() {
    let contrato: Value = serde_json::from_str(&contrato_cli()).unwrap();
    for (ruta, metodo, cabecera, ajena, propios) in [
        (
            "clientes",
            "post",
            "Idempotency-Key",
            "If-Match",
            &["201"][..],
        ),
        ("usuarios", "post", "Idempotency-Key", "If-Match", &["201"]),
        (
            "cliente-usuario",
            "post",
            "Idempotency-Key",
            "If-Match",
            &["201"],
        ),
        (
            "clientes/{id}",
            "patch",
            "If-Match",
            "Idempotency-Key",
            &["200", "404", "412", "428"],
        ),
        (
            "usuarios/{id}",
            "patch",
            "If-Match",
            "Idempotency-Key",
            &["200", "404", "412", "428"],
        ),
        (
            "usuarios/{id}/clientes",
            "put",
            "If-Match",
            "Idempotency-Key",
            &["200", "404", "412", "428"],
        ),
    ] {
        let path = format!("/api/v2/admin/{ruta}");
        let op = &contrato["paths"][&path][metodo];
        assert!(
            op["requestBody"]["content"]["application/json"]["schema"].is_object(),
            "{path}"
        );
        let parametros = op["parameters"].as_array().unwrap();
        assert!(
            parametros
                .iter()
                .any(|p| p["name"] == cabecera && p["in"] == "header" && p["required"] == true),
            "{path} {cabecera}"
        );
        assert!(
            !parametros.iter().any(|p| p["name"] == ajena),
            "{path} {ajena}"
        );
        for code in ["400", "401", "403", "409", "413", "415", "500", "503"]
            .iter()
            .chain(propios)
        {
            assert!(op["responses"][code].is_object(), "{path} {code}");
        }
    }
    let codigos = contrato["components"]["schemas"]["CodigoDeError"]["enum"]
        .as_array()
        .unwrap();
    for codigo in [
        "version_requerida",
        "ficha_actualizada",
        "cliente_ya_existe",
        "correo_ya_registrado",
        "cliente_inactivo",
        "sin_cliente_activo",
        "reservado_al_operador",
        "ultimo_admin",
    ] {
        assert!(codigos.contains(&json!(codigo)), "{codigo}");
    }
}

/// enlace-publico-seguimiento, R1–R8: las cuatro rutas con sesión, sin
/// `If-Match`, y la pública sin sesión.
#[test]
fn r1_r8_el_enlace_publica_sus_cinco_rutas_y_solo_la_publica_va_sin_sesion() {
    let contrato: Value = serde_json::from_str(&contrato_cli()).unwrap();
    let rutas = &contrato["paths"];
    for (metodo, id, exito, con_clave) in [
        ("post", "crear_enlace", "201", true),
        ("get", "ver_enlace", "200", false),
        ("patch", "actualizar_enlace", "200", true),
        ("delete", "revocar_enlace", "204", false),
    ] {
        let op = &rutas["/api/v2/viajes/{id}/enlaces"][metodo];
        assert_eq!(op["operationId"], id);
        assert!(op.get("security").is_none(), "{metodo} hereda la sesión");
        let parametros = op["parameters"].as_array().unwrap();
        let tiene = |nombre: &str| parametros.iter().any(|p| p["name"] == nombre);
        assert_eq!(tiene("Idempotency-Key"), con_clave, "{metodo}");
        assert!(!tiene("If-Match"), "{metodo}");
        assert_eq!(op["requestBody"].is_object(), con_clave, "{metodo}");
        for estado in [exito, "400", "401", "403", "404", "500", "503"] {
            assert!(op["responses"][estado].is_object(), "{metodo} {estado}");
        }
        for estado in ["409", "413", "415"] {
            assert_eq!(
                op["responses"][estado].is_object(),
                con_clave,
                "{metodo} {estado}"
            );
        }
    }
    // Las dos únicas rutas sin sesión.
    let mut sin_sesion = Vec::new();
    for (ruta, metodos) in rutas.as_object().unwrap() {
        for (metodo, op) in metodos.as_object().unwrap() {
            if op.get("security") == Some(&json!([])) {
                sin_sesion.push(format!("{metodo} {ruta}"));
            }
        }
    }
    sin_sesion.sort();
    assert_eq!(sin_sesion, ["get /api/v2/s/{token}", "get /api/v2/salud"]);
    // Ningún esquema del enlace público pisa uno del detalle.
    let esquemas = &contrato["components"]["schemas"];
    assert!(esquemas["Tramo"]["properties"]["id"].is_object());
    assert!(esquemas["TramoDelEnlace"]["properties"]["id"].is_null());
}

/// migracion-importar-informes, R41: el contrato publicado incluye las
/// operaciones de importación e informes con sus cabeceras de operación y
/// los errores de archivo y límites de esta feature.
#[test]
fn r41_el_contrato_publica_importacion_e_informes_con_sus_errores() {
    let contrato: Value = serde_json::from_str(&contrato_cli()).unwrap();
    let rutas = &contrato["paths"];
    for (ruta, metodo, exito) in [
        ("/api/v2/importaciones/hojas", "post", "200"),
        ("/api/v2/importaciones/plantillas", "get", "200"),
        ("/api/v2/importaciones/plantillas", "put", "201"),
        ("/api/v2/importaciones/vistas-previas", "post", "200"),
        (
            "/api/v2/importaciones/vistas-previas/{id}/confirmaciones",
            "post",
            "201",
        ),
        ("/api/v2/importaciones/lotes/{id}/errores.csv", "get", "200"),
        ("/api/v2/informes", "get", "200"),
        ("/api/v2/informes", "post", "201"),
        ("/api/v2/informes/{id}", "get", "200"),
        ("/api/v2/informes/{id}", "put", "200"),
        ("/api/v2/informes/{id}", "delete", "200"),
        ("/api/v2/informes/{id}/pdf", "get", "200"),
        ("/api/v2/informes/{id}/csv", "get", "200"),
    ] {
        let op = &rutas[ruta][metodo];
        assert!(
            op["operationId"].is_string(),
            "{ruta} {metodo} sin operación"
        );
        assert!(
            op["responses"][exito].is_object(),
            "{ruta} {metodo} sin {exito}"
        );
        for estado in ["400", "401", "403", "500", "503"] {
            assert!(
                op["responses"][estado].is_object(),
                "{ruta} {metodo} {estado}"
            );
        }
    }
    // Cabeceras de las mutaciones: clave en el alta y versión al reemplazar
    // o retirar; la descarga del periodo consulta lleva `If-Match`.
    let parametro = |ruta: &str, metodo: &str, nombre: &str| {
        rutas[ruta][metodo]["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["name"] == nombre && p["in"] == "header")
    };
    assert!(parametro("/api/v2/informes", "post", "Idempotency-Key"));
    assert!(parametro("/api/v2/informes/{id}", "put", "Idempotency-Key"));
    assert!(parametro("/api/v2/informes/{id}", "put", "If-Match"));
    assert!(parametro("/api/v2/informes/{id}", "delete", "If-Match"));
    assert!(parametro(
        "/api/v2/importaciones/vistas-previas",
        "post",
        "Idempotency-Key"
    ));
    assert!(parametro(
        "/api/v2/importaciones/vistas-previas/{id}/confirmaciones",
        "post",
        "If-Match"
    ));
    let viajes = &rutas["/api/v2/viajes"]["get"]["parameters"];
    for nombre in ["vista_informe", "formato", "categoria"] {
        assert!(
            viajes
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["name"] == nombre),
            "viajes sin {nombre}"
        );
    }
    assert!(parametro("/api/v2/viajes", "get", "If-Match"));
    // Los archivos de salida declaran su tipo y los límites de esta feature
    // tienen código propio en el contrato.
    assert!(
        rutas["/api/v2/informes/{id}/pdf"]["get"]["responses"]["200"]["content"]["application/pdf"]
            ["schema"]
            .is_object()
    );
    let codigos = contrato["components"]["schemas"]["CodigoDeError"]["enum"]
        .as_array()
        .unwrap();
    for codigo in ["limite_excedido", "archivo_invalido"] {
        assert!(codigos.contains(&json!(codigo)), "{codigo}");
    }
}
