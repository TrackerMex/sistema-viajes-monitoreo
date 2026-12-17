//! Paridad de la importación desde Excel con el PHP (migracion-importar-informes,
//! R40) y el contrato publicado (R41). Las expectativas salen de las
//! fotografías del PHP y de las reglas de la spec; cada diferencia deliberada
//! está escrita aquí con su R-id y en `docs/api-v2.md` con su motivo.
//!
//! Mientras las rutas de importación sigan provisionales (`error_interno`),
//! las comparaciones contra la API quedan rojas por eso: no se marcan
//! `#[ignore]` ni se aflojan.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::path::Path;
use std::process::Command;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use comun::inventario;
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, Respuesta, escenario};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

// ── Fotografías y libro de prueba ───────────────────────────────────────

fn leer_json(ruta: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(ruta).unwrap_or_else(|error| panic!("{ruta:?}: {error}")))
        .unwrap_or_else(|error| panic!("{ruta:?} no es JSON: {error}"))
}

/// La foto de una lectura del PHP (`paridad/…`).
fn foto_de_lectura(accion: &str, caso: &str) -> Value {
    leer_json(
        &inventario::raiz()
            .join("api/tests/fixtures/paridad/bitacora/src/importaciones/importar_viajes")
            .join(format!("POST_action-{accion}"))
            .join(format!("{caso}.json")),
    )
}

/// La foto de una escritura del PHP (`escrituras/…`), hoy siempre del admin.
fn foto_de_escritura(accion: &str) -> Value {
    leer_json(
        &inventario::raiz()
            .join("api/tests/fixtures/escrituras/bitacora/src/importaciones/importar_viajes")
            .join(format!("POST_action-{accion}"))
            .join("admin.json"),
    )
}

/// El libro real generado por `scripts/generar-libro-preview` (R8/R9).
fn libro_de_preview() -> Vec<u8> {
    std::fs::read(inventario::raiz().join("api/tests/fixtures/importaciones/preview-rows.xlsx"))
        .expect("falta api/tests/fixtures/importaciones/preview-rows.xlsx")
}

fn filas_del_libro() -> Value {
    leer_json(&inventario::raiz().join("api/tests/fixtures/importaciones/filas.json"))
}

/// Los 20 destinos del contrato (`DestinoDeImportacion`), en snake_case.
const DESTINOS: [&str; 20] = [
    "folio",
    "unidad",
    "placas",
    "id_equipos",
    "operador",
    "telefono",
    "fecha_inicio",
    "fecha_fin",
    "tramo_numero",
    "ruta",
    "origen",
    "lugar_carga",
    "destino",
    "salida_patio",
    "cita_carga",
    "salida_carga",
    "descarga_programada",
    "requiere_regreso_origen",
    "regreso_origen_programado",
    "instrucciones",
];

/// El mapeo del libro: cada encabezado que es un destino se mapea a sí mismo.
/// `source_row` no es un dato del viaje y queda fuera.
fn mapeo_del_libro() -> Value {
    let mut mapeo = serde_json::Map::new();
    for encabezado in filas_del_libro()["encabezados"].as_array().unwrap() {
        let nombre = encabezado.as_str().unwrap();
        if DESTINOS.contains(&nombre) {
            mapeo.insert(nombre.to_string(), json!(nombre));
        }
    }
    Value::Object(mapeo)
}

// ── De la foto del PHP a la forma de la v2 ──────────────────────────────

/// La fecha del PHP («2026-12-10 12:00:00»), en hora de México, como instante
/// RFC 3339 con su desfase.
fn instante_de(php: &Value) -> Value {
    json!(format!("{}-06:00", php.as_str().unwrap().replace(' ', "T")))
}

/// Lo que la foto de `plantillas_listar` dice, en la forma de
/// `PlantillaDeImportacion` (sin `version` ni `solo_lectura`, que son de la v2).
fn plantillas_esperadas(foto: &Value) -> Value {
    Value::Array(
        foto["respuesta"]["cuerpo"]["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|plantilla| {
                json!({
                    "id": plantilla["id"],
                    "cliente_id": plantilla["cliente_id"],
                    "nombre": plantilla["nombre"],
                    "encabezados": plantilla["encabezados"],
                    "mapeo": plantilla["mapeo"],
                    "actualizado_en": instante_de(&plantilla["updated_at"]),
                })
            })
            .collect(),
    )
}

// ── Comparación que nombra el id, el campo y la diferencia ──────────────

fn comparar(id: &str, esperado: &Value, real: &Value) -> Vec<String> {
    fn andar(ruta: &str, esperado: &Value, real: &Value, salida: &mut Vec<String>) {
        match (esperado, real) {
            (Value::Object(esperados), Value::Object(reales)) => {
                for (clave, valor) in esperados {
                    match reales.get(clave) {
                        Some(otro) => andar(&format!("{ruta}.{clave}"), valor, otro, salida),
                        None => salida.push(format!("{ruta}.{clave}: falta (esperado {valor})")),
                    }
                }
                for clave in reales
                    .keys()
                    .filter(|clave| !esperados.contains_key(*clave))
                {
                    salida.push(format!("{ruta}.{clave}: sobra ({})", reales[clave]));
                }
            }
            (Value::Array(esperados), Value::Array(reales)) => {
                if esperados.len() != reales.len() {
                    salida.push(format!(
                        "{ruta}: {} esperados, {} reales",
                        esperados.len(),
                        reales.len()
                    ));
                }
                for (i, (uno, otro)) in esperados.iter().zip(reales).enumerate() {
                    andar(&format!("{ruta}[{i}]"), uno, otro, salida);
                }
            }
            (uno, otro) if uno != otro => {
                salida.push(format!("{ruta}: esperado {uno}, real {otro}"))
            }
            _ => {}
        }
    }
    let mut diferencias = Vec::new();
    andar(id, esperado, real, &mut diferencias);
    diferencias
}

// ── Peticiones con cuerpo ───────────────────────────────────────────────

const LIMITE_MULTIPART: &str = "limite-de-prueba-de-la-16";

/// `multipart/form-data` con el libro y las opciones de la vista previa.
fn multipart(libro: &[u8], opciones: &Value) -> (String, Vec<u8>) {
    let mut cuerpo = Vec::new();
    cuerpo.extend_from_slice(
        format!(
            "--{LIMITE_MULTIPART}\r\nContent-Disposition: form-data; name=\"archivo\"; \
             filename=\"preview-rows.xlsx\"\r\nContent-Type: \
             application/vnd.openxmlformats-officedocument.spreadsheetml.sheet\r\n\r\n"
        )
        .as_bytes(),
    );
    cuerpo.extend_from_slice(libro);
    cuerpo.extend_from_slice(b"\r\n");
    cuerpo.extend_from_slice(
        format!(
            "--{LIMITE_MULTIPART}\r\nContent-Disposition: form-data; name=\"opciones\"\r\n\
             Content-Type: application/json\r\n\r\n{opciones}\r\n"
        )
        .as_bytes(),
    );
    cuerpo.extend_from_slice(format!("--{LIMITE_MULTIPART}--\r\n").as_bytes());
    (
        format!("multipart/form-data; boundary={LIMITE_MULTIPART}"),
        cuerpo,
    )
}

async fn responder(api: &Api, peticion: Request<Body>) -> Respuesta {
    let (partes, contenido) = api
        .app
        .clone()
        .oneshot(peticion)
        .await
        .expect("el router responde")
        .into_parts();
    let texto = axum::body::to_bytes(contenido, usize::MAX).await.unwrap();
    Respuesta {
        estado: partes.status,
        cabeceras: partes.headers,
        texto: String::from_utf8_lossy(&texto).into_owned(),
    }
}

/// Con la sesión de `usuario` (o sin ella, con `None`).
fn peticion(usuario: Option<&str>, metodo: Method, ruta: &str) -> axum::http::request::Builder {
    let constructor = Request::builder().method(metodo).uri(ruta);
    match usuario {
        Some(token) => constructor.header(header::AUTHORIZATION, format!("Bearer {token}")),
        None => constructor,
    }
}

async fn enviar_multipart(
    api: &Api,
    usuario: Option<&str>,
    ruta: &str,
    libro: &[u8],
    opciones: &Value,
    cabeceras: &[(&str, &str)],
) -> Respuesta {
    let (tipo, cuerpo) = multipart(libro, opciones);
    let mut constructor = peticion(usuario, Method::POST, ruta).header(header::CONTENT_TYPE, tipo);
    for (nombre, valor) in cabeceras {
        constructor = constructor.header(*nombre, *valor);
    }
    responder(api, constructor.body(Body::from(cuerpo)).unwrap()).await
}

async fn enviar_json(
    api: &Api,
    usuario: Option<&str>,
    metodo: Method,
    ruta: &str,
    cabeceras: &[(&str, &str)],
    cuerpo: &Value,
) -> Respuesta {
    let mut constructor =
        peticion(usuario, metodo, ruta).header(header::CONTENT_TYPE, "application/json");
    for (nombre, valor) in cabeceras {
        constructor = constructor.header(*nombre, *valor);
    }
    let peticion = constructor.body(Body::from(cuerpo.to_string())).unwrap();
    responder(api, peticion).await
}

// ── Pruebas sin API: la foto y el libro ─────────────────────────────────

/// El mapeo se lee de las fotos y del libro versionado; si se rompe, esta
/// prueba lo dice antes de llegar a la API.
#[test]
fn r40_mapeo_de_plantillas_y_del_libro() {
    // plantillas_listar: de la foto a la forma de la v2, campo por campo.
    let esperadas = plantillas_esperadas(&foto_de_lectura("plantillas_listar", "admin"));
    assert_eq!(
        esperadas,
        json!([
            {
                "id": 2, "cliente_id": 2, "nombre": "Plantilla diciembre",
                "encabezados": ["Unidad", "Folio", "Fecha de salida", "Ruta"],
                "mapeo": {"unidad": "Unidad", "folio": "Folio",
                          "fecha_inicio": "Fecha de salida", "ruta": "Ruta"},
                "actualizado_en": "2026-12-10T12:00:00-06:00"
            },
            {
                "id": 1, "cliente_id": 2, "nombre": "Plantilla principal",
                "encabezados": ["Económico", "Fecha", "Origen", "Destino"],
                "mapeo": {"unidad": "Económico", "fecha_inicio": "Fecha",
                          "origen": "Origen", "destino": "Destino"},
                "actualizado_en": "2026-12-09T12:00:00-06:00"
            }
        ])
    );

    // El libro real reproduce, fila por fila, lo que la foto de preview le dio
    // al PHP como `rows` (C16-11: la paridad debe ejercer el lector de calamine).
    let filas = filas_del_libro();
    let del_php = foto_de_lectura("preview", "admin")["solicitud"]["cuerpo"]["rows"]
        .as_array()
        .unwrap()
        .clone();
    let del_libro = filas["filas"].as_array().unwrap();
    assert_eq!(
        del_libro.len(),
        del_php.len(),
        "filas del libro y de la foto"
    );
    for (numero, (libro, php)) in del_libro.iter().zip(&del_php).enumerate() {
        for (campo, valor) in php.as_object().unwrap() {
            assert_eq!(
                libro.get(campo),
                Some(valor),
                "fila {} ({numero}): el libro y la foto difieren en {campo}",
                php["source_row"]
            );
        }
    }

    // El mapeo cubre todos los destinos que traen las filas.
    let mapeo = mapeo_del_libro();
    for destino in [
        "folio",
        "unidad",
        "fecha_inicio",
        "tramo_numero",
        "ruta",
        "origen",
        "lugar_carga",
        "destino",
        "salida_patio",
        "cita_carga",
        "descarga_programada",
        "requiere_regreso_origen",
        "regreso_origen_programado",
    ] {
        assert_eq!(mapeo[destino], json!(destino), "{destino}");
    }
    assert!(
        mapeo.get("source_row").is_none(),
        "source_row no es un destino"
    );
}

// ── R40 contra la API ──────────────────────────────────────────────────

/// Enciende la escritura nativa: las fotos del PHP no conocen la fase y la
/// vista previa y la confirmación la exigen (R3).
async fn encender_escritura(pool: &PgPool) {
    sqlx::raw_sql("SELECT tracker_cambiar_fase(true, 'paridad de la 16')")
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r40_paridad_plantillas_preview_y_commit(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let token_admin = api.token_de(ADMIN, true);

    // ── plantillas_listar ──────────────────────────────────────────────
    let ruta = "/api/v2/importaciones/plantillas?cliente=2";
    for (caso, usuario) in [
        ("sin-sesion", None),
        ("lector-un-cliente", Some(LECTOR_BAJIO)),
        ("editor-un-cliente", Some(EDITOR_BAJIO)),
    ] {
        let foto = foto_de_lectura("plantillas_listar", caso);
        let respuesta = match usuario {
            Some(usuario) => api.get(ruta, usuario).await,
            None => api.pedir(Method::GET, ruta, None).await,
        };
        assert_eq!(
            foto["respuesta"]["estado"].as_u64().unwrap() as u16,
            respuesta.estado.as_u16(),
            "plantillas_listar {caso}: {}",
            respuesta.texto
        );
    }
    let foto = foto_de_lectura("plantillas_listar", "admin");
    let respuesta = api.get(ruta, ADMIN).await;
    assert_eq!(
        respuesta.estado,
        StatusCode::OK,
        "plantillas_listar admin (la ruta aún provisional responde error_interno): {}",
        respuesta.texto
    );
    let cuerpo = respuesta.json();
    // La `version` opaca es lo único que la v2 agrega a la foto; se compara aparte.
    let mut reales = cuerpo["plantillas"].clone();
    for plantilla in reales.as_array_mut().unwrap() {
        plantilla.as_object_mut().unwrap().remove("version");
    }
    let diferencias = comparar(
        "plantillas_listar admin",
        &plantillas_esperadas(&foto),
        &reales,
    );
    assert!(diferencias.is_empty(), "{diferencias:#?}");
    // Lo único que la v2 agrega: la versión opaca y el estado de escritura.
    for plantilla in cuerpo["plantillas"].as_array().unwrap() {
        assert!(plantilla["version"].is_string(), "{plantilla}");
    }
    assert!(cuerpo["solo_lectura"].is_boolean(), "{cuerpo}");

    // ── preview con el libro real ─────────────────────────────────────
    encender_escritura(&pool).await;
    // R2: los dos roles cliente y monitorista no procesan el archivo.
    for usuario in [2_i64, LECTOR_BAJIO, EDITOR_BAJIO] {
        let respuesta = enviar_multipart(
            &api,
            Some(&api.token_de(usuario, true)),
            "/api/v2/importaciones/vistas-previas",
            b"no es un libro",
            &json!({}),
            &[],
        )
        .await;
        assert_eq!(
            respuesta.estado,
            StatusCode::FORBIDDEN,
            "preview usuario {usuario}: {}",
            respuesta.texto
        );
    }
    let sin_sesion = enviar_multipart(
        &api,
        None,
        "/api/v2/importaciones/vistas-previas",
        b"no es un libro",
        &json!({}),
        &[],
    )
    .await;
    assert_eq!(
        sin_sesion.estado,
        StatusCode::UNAUTHORIZED,
        "{}",
        sin_sesion.texto
    );

    let opciones = json!({
        "cliente_id": 2,
        "hoja": "Hoja1",
        "fila_encabezado": 1,
        "mapeo": mapeo_del_libro(),
        "columnas": null,
        "filtro_fecha": null,
        "plantilla_id": null,
        "version_plantilla": null,
    });
    let libro = libro_de_preview();
    let respuesta = enviar_multipart(
        &api,
        Some(&token_admin),
        "/api/v2/importaciones/vistas-previas",
        &libro,
        &opciones,
        &[("Idempotency-Key", "6f0dc550-2379-48db-8b8c-000000000016")],
    )
    .await;
    assert_eq!(
        respuesta.estado,
        StatusCode::OK,
        "preview admin (la ruta aún provisional responde error_interno): {}",
        respuesta.texto
    );
    let vista = respuesta.json();
    let filas = vista["filas"].as_array().unwrap();
    // Las seis filas físicas del libro, en su orden.
    let numeros: Vec<i64> = filas
        .iter()
        .map(|f| f["numero"].as_i64().unwrap())
        .collect();
    assert_eq!(numeros, [2, 3, 4, 5, 6, 7], "{vista}");
    // La fila vacía es la 4; las 6 y 7 ya están en Tracker o en papelera.
    assert_eq!(filas[2]["estado"], "con_errores", "fila 4");
    assert_eq!(filas[4]["estado"], "omitida", "fila 6: {}", filas[4]);
    assert_eq!(filas[5]["estado"], "omitida", "fila 7: {}", filas[5]);
    // R11/R12/R13, diferencia deliberada con el PHP: el PHP dio por válidas
    // las filas 2 y 3 (sin operador, sin horarios, sin folio) y solo marcó
    // la 5 como duplicada; la v2 exige operador, horarios y folio, y marca
    // las dos filas implicadas en un número de tramo repetido.
    for (indice, motivo) in [
        (0, "sin operador y sin horarios (R11/R12)"),
        (1, "sin folio y sin horarios (R11)"),
        (3, "número de tramo repetido con la fila 2 (R13)"),
    ] {
        assert_eq!(
            filas[indice]["estado"], "con_errores",
            "fila {}: {motivo}: {}",
            numeros[indice], filas[indice]
        );
    }
    // Los conteos son disjuntos y suman lo seleccionado.
    let totales = &vista["totales"];
    let suma = ["nuevas", "omitidas", "con_errores"]
        .iter()
        .map(|c| totales.get(*c).and_then(Value::as_i64).unwrap())
        .sum::<i64>();
    assert_eq!(suma, totales["seleccionadas"].as_i64().unwrap(), "{vista}");
    assert_eq!(totales["seleccionadas"], 6, "{vista}");
    // Ningún diagnóstico repite los valores de las celdas del archivo.
    for diagnostico in vista["diagnosticos"].as_array().unwrap() {
        let mensaje = diagnostico["mensaje"].as_str().unwrap();
        for valor in ["LB-299", "LB-IMP-01"] {
            assert!(!mensaje.contains(valor), "{mensaje}");
        }
    }

    // ── plantilla_guardar ─────────────────────────────────────────────
    let foto = foto_de_escritura("plantilla_guardar");
    let pedido = &foto["solicitud"]["cuerpo"];
    let cuerpo = json!({
        "cliente_id": pedido["cliente_id"],
        "nombre": pedido["nombre"],
        "encabezados": pedido["encabezados"],
        "mapeo": pedido["mapeo"],
    });
    let respuesta = enviar_json(
        &api,
        Some(&token_admin),
        Method::PUT,
        "/api/v2/importaciones/plantillas",
        &[("Idempotency-Key", "6f0dc550-2379-48db-8b8c-000000000017")],
        &cuerpo,
    )
    .await;
    assert_eq!(
        respuesta.estado,
        StatusCode::CREATED,
        "plantilla_guardar (la ruta aún provisional responde error_interno): {}",
        respuesta.texto
    );
    let guardada = respuesta.json();
    assert_eq!(guardada["nombre"], pedido["nombre"]);
    assert_eq!(guardada["mapeo"], pedido["mapeo"]);
    assert_eq!(guardada["encabezados"], pedido["encabezados"]);
    // La misma fila que el PHP dejó en import_plantillas_excel.
    let (nombre, mapeo, encabezados): (String, Value, Value) = sqlx::query_as(
        "SELECT nombre, mapeo_json, encabezados_json FROM import_plantillas_excel \
          WHERE cliente_id = 2 AND nombre = $1 AND activo",
    )
    .bind(pedido["nombre"].as_str().unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(nombre, "Plantilla puente");
    assert_eq!(mapeo, pedido["mapeo"]);
    assert_eq!(encabezados, pedido["encabezados"]);

    // ── commit ───────────────────────────────────────────────────────
    // El PHP aplicó esta misma foto: 2 viajes y 2 tramos, incluso con filas
    // sin operador, horarios ni folio. La v2 nunca crea un viaje así
    // (R11/R12), así que la confirmación del libro no tiene filas nuevas que
    // aplicar y responde 400 (diferencia deliberada, en docs/api-v2.md).
    let lote = vista["lote_id"].as_i64().unwrap();
    let version = vista["version"].as_str().unwrap().to_owned();
    let respuesta = enviar_multipart(
        &api,
        Some(&token_admin),
        &format!("/api/v2/importaciones/vistas-previas/{lote}/confirmaciones"),
        &libro,
        &opciones,
        &[
            ("Idempotency-Key", "6f0dc550-2379-48db-8b8c-000000000018"),
            ("If-Match", &format!("\"{version}\"")),
        ],
    )
    .await;
    assert_eq!(
        respuesta.estado,
        StatusCode::BAD_REQUEST,
        "commit: el PHP importó y la v2 no debe tener filas nuevas: {}",
        respuesta.texto
    );
}

// ── R41: el contrato publicado ─────────────────────────────────────────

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

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r41_contrato_coincide_con_lo_publicado(pool: PgPool) {
    escenario(&pool).await;
    let contrato: Value = serde_json::from_str(&contrato_cli()).unwrap();

    // La web versiona el mismo documento (se regenera con pnpm generar:api).
    let guardado = leer_json(&inventario::raiz().join("web/src/lib/api/openapi.json"));
    assert_eq!(contrato, guardado, "ejecuta pnpm generar:api en web/");

    // La ruta autenticada entrega el mismo documento que la CLI.
    let api = Api::nueva(pool).await;
    let respuesta = api.get("/api/v2/openapi.json", ADMIN).await;
    assert_eq!(respuesta.estado, StatusCode::OK, "{}", respuesta.texto);
    assert_eq!(respuesta.json(), contrato);

    // Las operaciones de importación con sus errores nuevos.
    let rutas = &contrato["paths"];
    for (ruta, metodo, exito) in [
        ("/api/v2/importaciones/plantillas", "get", "200"),
        ("/api/v2/importaciones/plantillas", "put", "201"),
        ("/api/v2/importaciones/hojas", "post", "200"),
        ("/api/v2/importaciones/vistas-previas", "post", "200"),
        (
            "/api/v2/importaciones/vistas-previas/{id}/confirmaciones",
            "post",
            "201",
        ),
        ("/api/v2/importaciones/lotes/{id}/errores.csv", "get", "200"),
    ] {
        let operacion = &rutas[ruta][metodo];
        assert!(operacion["operationId"].is_string(), "{ruta} {metodo}");
        assert!(
            operacion["responses"][exito].is_object(),
            "{ruta} {metodo} sin {exito}"
        );
        // El 429 de la variante Limite, con su respuesta.
        if metodo == "post" && ruta != "/api/v2/importaciones/vistas-previas/{id}/confirmaciones"
            || ruta == "/api/v2/importaciones/vistas-previas"
        {
            assert!(
                operacion["responses"]["429"].is_object(),
                "{ruta} {metodo} 429"
            );
        }
    }
    let codigos = contrato["components"]["schemas"]["CodigoDeError"]["enum"]
        .as_array()
        .unwrap();
    for codigo in [
        "limite_excedido",
        "archivo_invalido",
        "solo_lectura",
        "limite",
    ] {
        assert!(codigos.contains(&json!(codigo)), "{codigo}");
    }
}
