//! Paridad de la importación desde Excel con el PHP (migracion-importar-informes,
//! R40) y el contrato publicado (R41). Las expectativas salen de las
//! fotografías del PHP y de las reglas de la spec; cada diferencia deliberada
//! está escrita aquí con su R-id y en `docs/api-v2.md` con su motivo.
//!
//! La comparación es campo por campo: los `valores` y diagnósticos de cada
//! fila de la vista previa contra las filas normalizadas y los errores de
//! la foto del PHP (`valor_v2` escribe cada transformación, con su R-id),
//! los totales contra su `summary`, y el cuerpo y la base de la
//! confirmación contra la foto de `commit`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::path::Path;
use std::process::Command;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use comun::importar::{C, Libro, hoja};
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
/// `source_row` no es un dato del viaje y queda fuera. `operador` y
/// `salida_carga` no vienen en el libro fotografiado: el PHP los aceptaba
/// vacíos, pero la v2 los exige mapeados (R10, destino obligatorio) y con
/// valor por fila (R11), así que el libro que esta prueba manda sí los trae
/// (ver `libro_para_preview`).
fn mapeo_del_libro() -> Value {
    let mut mapeo = serde_json::Map::new();
    for encabezado in filas_del_libro()["encabezados"].as_array().unwrap() {
        let nombre = encabezado.as_str().unwrap();
        if DESTINOS.contains(&nombre) {
            mapeo.insert(nombre.to_string(), json!(nombre));
        }
    }
    mapeo.insert("operador".to_string(), json!("operador"));
    mapeo.insert("salida_carga".to_string(), json!("salida_carga"));
    Value::Object(mapeo)
}

/// El libro que se manda a la v2: las mismas filas de `filas.json` (las de la
/// fotografía del PHP) con las dos columnas que la v2 exige mapeadas y el
/// PHP no traía. El operador es el de la unidad del escenario (LB-201) y la
/// salida de carga solo se completa en la fila 2, entre su cita y su
/// descarga; las demás filas quedan como en la foto.
fn libro_para_preview() -> Vec<u8> {
    let datos = filas_del_libro();
    let mut encabezados: Vec<String> = datos["encabezados"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e.as_str().unwrap().to_owned())
        .collect();
    encabezados.push("operador".to_owned());
    encabezados.push("salida_carga".to_owned());
    let celda = |valor: Option<&Value>| match valor {
        Some(Value::String(texto)) => C::from(texto.as_str()),
        Some(Value::Number(numero)) => C::N(numero.as_f64().unwrap()),
        _ => C::Nada,
    };
    let mut filas: Vec<Vec<C>> = vec![encabezados.iter().map(|e| C::from(e.as_str())).collect()];
    for fila in datos["filas"].as_array().unwrap() {
        let mut celdas: Vec<C> = datos["encabezados"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| celda(fila.get(e.as_str().unwrap())))
            .collect();
        let numero = fila["source_row"].as_i64().unwrap();
        celdas.push(if numero == 4 {
            C::Nada
        } else {
            C::from("Carlos Ramírez Vega")
        });
        celdas.push(if numero == 2 {
            C::from("2026-12-12 10:00")
        } else {
            C::Nada
        });
        filas.push(celdas);
    }
    Libro::nuevo(&[("Hoja1", hoja(&filas))]).bytes()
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

/// Lo que la fila normalizada del PHP (`valid_rows` de la foto) vale en
/// `valores` de la v2, campo por campo. `None` = la v2 no trae esa clave en
/// `valores`; `Some(json!(null))` = la trae en nulo. Cada transformación es
/// una diferencia documentada: R10/R11 (operador y salida de carga que el
/// libro fotografiado no traía, folio vacío contra el generado del PHP),
/// el formato de la vista (`AAAA-MM-DD HH:MM`, regreso `sí`), el vacío que
/// la v2 muestra nulo y el PHP mostraba `""` o `0`, y las columnas que el
/// libro no trae y la v2 no inventa (placas, equipos, teléfono e
/// instrucciones: en el PHP ya venían vacías desde el navegador).
fn valor_v2(campo: &str, php: &Value, numero: i64) -> Option<Value> {
    match campo {
        "source_row" | "cliente_id" | "_existing_tramo_id" | "_en_papelera" | "placas"
        | "id_equipos" | "telefono" | "instrucciones" => None,
        // Columna añadida por `libro_para_preview` (R10/R11): el PHP la
        // rellenaba con "" (`importar_viajes.php:416`).
        "operador" => Some(json!("Carlos Ramírez Vega")),
        // R11: el folio vacío es error; el PHP generaba IMP-LB299-….
        "folio" if numero == 3 => Some(Value::Null),
        // Solo la fila 2 la trae en el libro que se manda (R11).
        "salida_carga" if numero == 2 => Some(json!("2026-12-12 10:00")),
        // La v2 deriva `fecha_fin = fecha_inicio`, como el PHP
        // (`importar_viajes.php:383`), aunque el libro no la trae mapeada:
        // el PHP ya la trae derivada en la fila normalizada.
        "fecha_fin" => Some(php.clone()),
        // El PHP numeraba la fila 3 tras generarle el folio; la v2 no
        // numera una fila sin folio, porque no entra a ningún grupo (R11:
        // el número se asigna por orden dentro del grupo).
        "tramo_numero" if numero == 3 => Some(Value::Null),
        "tramo_numero" => Some(json!(php.as_i64().unwrap().to_string())),
        // «sí» solo donde el libro trae el regreso; el vacío del PHP (0) la
        // v2 lo muestra nulo, no «no».
        "requiere_regreso_origen" => Some(if php.as_i64().unwrap_or(0) == 1 {
            json!("sí")
        } else {
            Value::Null
        }),
        "salida_patio"
        | "cita_carga"
        | "salida_carga"
        | "descarga_programada"
        | "regreso_origen_programado" => Some(match php {
            Value::Null => Value::Null,
            // «2026-12-12 06:00:00» (PHP) → «2026-12-12 06:00» (vista, R14).
            _ => json!(
                php.as_str()
                    .unwrap()
                    .strip_suffix(":00")
                    .unwrap_or(php.as_str().unwrap())
            ),
        }),
        // Texto vacío: el PHP lo dejaba en "", la vista en nulo.
        _ if php.as_str() == Some("") => Some(Value::Null),
        _ => Some(php.clone()),
    }
}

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
    // Foto de la base antes de la vista previa, para comparar al final lo
    // que la confirmación dejó (o no dejó) escrito.
    let conteo = |consulta: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query_scalar::<_, i64>(consulta)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    let (viajes_antes, tramos_antes, unidades_antes, importados_antes, lotes_antes) = (
        conteo("SELECT count(*) FROM viajes").await,
        conteo("SELECT count(*) FROM viaje_tramos").await,
        conteo("SELECT count(*) FROM unidades").await,
        conteo("SELECT count(*) FROM import_lotes WHERE estado = 'importado'").await,
        conteo("SELECT count(*) FROM import_lotes").await,
    );
    let operador_lb201_antes: Option<String> =
        sqlx::query_scalar("SELECT operador FROM unidades WHERE id = 3")
            .fetch_one(&pool)
            .await
            .unwrap();
    let libro = libro_para_preview();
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
    // La fila 4 está vacía y se omite de la selección (R10): el PHP la
    // contaba como error con cuatro campos; la v2 no la selecciona.
    assert_eq!(numeros, [2, 3, 5, 6, 7], "{vista}");
    assert!(
        !numeros.contains(&4),
        "la fila vacía no se selecciona: {vista}"
    );
    // R11/R12/R13, diferencia deliberada con el PHP: el PHP dio por válidas
    // las filas 2 y 3 (sin operador, sin horarios, sin folio) y solo marcó
    // la 5 como duplicada; la v2 exige operador, horarios y folio, y marca
    // las dos filas implicadas en un número de tramo repetido. El libro que
    // se manda ya trae operador y salida de carga (R10/R11), pero el grupo
    // LB-IMP-01 sigue con error: sus filas 2 y 5 repiten el tramo 1 (R13).
    // Las 6 y 7 ya están en Tracker o en papelera (aviso), pero traen los
    // horarios vacíos y el error de campos no se tapa con el aviso
    // (R11/R12), así que quedan con_errores y no omitidas como en el PHP.
    for (indice, motivo) in [
        (0, "número de tramo repetido con la fila 5 (R13)"),
        (1, "sin folio y sin horarios (R11)"),
        (2, "número de tramo repetido con la fila 2 (R13)"),
        (3, "ya importada pero sin horarios en el archivo (R11/R12)"),
        (4, "en papelera y sin horarios en el archivo (R11/R12)"),
    ] {
        assert_eq!(
            filas[indice]["estado"], "con_errores",
            "fila {}: {motivo}: {}",
            numeros[indice], filas[indice]
        );
    }
    // ── Vista previa campo por campo contra la foto del PHP ──────────
    // La foto de `preview` (R40): qué traía el PHP por fila y qué esperaba
    // de cada campo, contra lo que la vista de la v2 trae en `valores`.
    let foto_preview = foto_de_lectura("preview", "admin")["respuesta"]["cuerpo"]["data"].clone();
    assert_eq!(vista["hoja"], "Hoja1", "{vista}");
    assert_eq!(vista["fila_encabezado"], 1, "{vista}");
    assert!(vista["lote_id"].as_i64().unwrap() > 0, "{vista}");
    assert_eq!(vista["version"].as_str().unwrap().len(), 64, "{vista}");
    // Las 16 claves de `valores`: los destinos mapeados del libro más
    // `fecha_fin`, que la v2 deriva de `fecha_inicio`. Sin placas, equipos,
    // teléfono ni instrucciones: el libro no trae esas columnas.
    let claves_esperadas = [
        "cita_carga",
        "descarga_programada",
        "destino",
        "fecha_fin",
        "fecha_inicio",
        "folio",
        "lugar_carga",
        "operador",
        "origen",
        "regreso_origen_programado",
        "requiere_regreso_origen",
        "ruta",
        "salida_carga",
        "salida_patio",
        "tramo_numero",
        "unidad",
    ];
    for fila in filas {
        let claves: Vec<&str> = fila["valores"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(claves, claves_esperadas, "fila {}", fila["numero"]);
    }
    // Campo por campo: cada campo de cada fila de `valid_rows` de la foto,
    // con las transformaciones de `valor_v2` escritas arriba.
    for fila_php in foto_preview["valid_rows"].as_array().unwrap() {
        let numero = fila_php["source_row"].as_i64().unwrap();
        let fila = filas
            .iter()
            .find(|f| f["numero"] == numero)
            .unwrap_or_else(|| panic!("la fila {numero} de la foto no está en la vista"));
        for (campo, php) in fila_php.as_object().unwrap() {
            match valor_v2(campo, php, numero) {
                None => assert!(
                    fila["valores"].get(campo).is_none(),
                    "fila {numero} campo {campo}: la v2 no debe traerlo y trae {}",
                    fila["valores"][campo]
                ),
                Some(esperado) => assert_eq!(
                    fila["valores"].get(campo),
                    Some(&esperado),
                    "fila {numero} campo {campo}: el PHP traía {php}"
                ),
            }
        }
    }
    // La fila 5 no está en `valid_rows` del PHP (la marcó duplicada): sus
    // `valores` son los del libro, campo por campo, con el operador añadido
    // y la ruta y el lugar de carga que el libro no trae en esa fila.
    let fila5 = filas.iter().find(|f| f["numero"] == 5).unwrap();
    assert_eq!(
        fila5["valores"],
        json!({
            "folio": "LB-IMP-01", "unidad": "LB-201",
            "operador": "Carlos Ramírez Vega",
            "fecha_inicio": "2026-12-12", "fecha_fin": "2026-12-12",
            "tramo_numero": "1", "ruta": null,
            "origen": "Patio León", "lugar_carga": null,
            "destino": "Patio Querétaro",
            "salida_patio": null, "cita_carga": null, "salida_carga": null,
            "descarga_programada": null,
            "requiere_regreso_origen": null, "regreso_origen_programado": null,
        }),
        "fila 5"
    );
    // Diagnósticos campo por campo: (fila, campo, gravedad, código) en el
    // orden de la vista. Contra la foto: los 4 errores de la fila vacía 4
    // del PHP no aparecen (R10: la fila se omite); el `duplicado` único de
    // la fila 5 del PHP son dos `tramo_repetido` (R13); los dos avisos del
    // PHP (`ya_importado` en la 6, en papelera en la 7) quedan, y a las
    // filas 3, 5, 6 y 7 la v2 además les exige los cuatro horarios (R11) y
    // a la 3 el folio (R11) y le avisa la unidad nueva (R12).
    let diagnosticos_reales: Vec<Value> = vista["diagnosticos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| json!([d["fila"], d["campo"], d["gravedad"], d["codigo"]]))
        .collect();
    let horarios = [
        "salida_patio",
        "cita_carga",
        "descarga_programada",
        "salida_carga",
    ];
    let mut esperados: Vec<Value> = vec![json!([2, "tramo_numero", "error", "tramo_repetido"])];
    esperados.push(json!([3, "folio", "error", "obligatorio"]));
    esperados.push(json!([3, "unidad", "aviso", "unidad_nueva"]));
    for campo in horarios {
        esperados.push(json!([3, campo, "error", "obligatorio"]));
    }
    esperados.push(json!([5, "tramo_numero", "error", "tramo_repetido"]));
    for campo in horarios {
        esperados.push(json!([5, campo, "error", "obligatorio"]));
    }
    esperados.push(json!([6, "tramo_numero", "aviso", "ya_importado"]));
    for campo in horarios {
        esperados.push(json!([6, campo, "error", "obligatorio"]));
    }
    esperados.push(json!([7, "tramo_numero", "aviso", "en_papelera"]));
    for campo in horarios {
        esperados.push(json!([7, campo, "error", "obligatorio"]));
    }
    // Los horarios van en el orden de su columna en el libro, no en este.
    esperados.sort_by_key(|d| {
        let columna = match (d[0].as_i64().unwrap(), d[1].as_str().unwrap()) {
            (_, "folio") => 2,
            (_, "unidad") => 3,
            (_, "tramo_numero") => 5,
            (_, "salida_patio") => 10,
            (_, "cita_carga") => 11,
            (_, "descarga_programada") => 12,
            _ => 16,
        };
        (d[0].as_i64().unwrap(), columna)
    });
    let diferencias = comparar(
        "preview.diagnosticos",
        &Value::Array(esperados),
        &Value::Array(diagnosticos_reales),
    );
    assert!(diferencias.is_empty(), "{diferencias:#?}");
    // Cada diagnóstico nombra su hoja y su columna (la del campo en el
    // libro que se manda), y trae mensaje y corrección sin repetir la
    // celda (R14); los de la vista son los mismos que los de cada fila.
    let mut encabezado_libro: Vec<String> = filas_del_libro()["encabezados"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e.as_str().unwrap().to_owned())
        .collect();
    encabezado_libro.push("operador".to_owned());
    encabezado_libro.push("salida_carga".to_owned());
    let columna_de = |campo: &str| {
        encabezado_libro
            .iter()
            .position(|e| e == campo)
            .unwrap_or_else(|| panic!("{campo} no es encabezado del libro")) as i64
            + 1
    };
    let mut de_las_filas: Vec<Value> = Vec::new();
    for diagnostico in vista["diagnosticos"].as_array().unwrap() {
        assert_eq!(diagnostico["hoja"], "Hoja1", "{diagnostico}");
        assert_eq!(
            diagnostico["columna"],
            json!(columna_de(diagnostico["campo"].as_str().unwrap())),
            "{diagnostico}"
        );
        assert!(
            !diagnostico["mensaje"].as_str().unwrap().is_empty(),
            "{diagnostico}"
        );
        assert!(
            !diagnostico["correccion"].as_str().unwrap().is_empty(),
            "{diagnostico}"
        );
        assert_ne!(
            diagnostico["fila"], 4,
            "la fila vacía no se diagnostica (R10)"
        );
    }
    for fila in filas {
        de_las_filas.extend(fila["diagnosticos"].as_array().unwrap().iter().cloned());
    }
    assert_eq!(de_las_filas, *vista["diagnosticos"].as_array().unwrap());

    // Los conteos son disjuntos y suman lo seleccionado.
    let totales = &vista["totales"];
    let suma = ["nuevas", "omitidas", "con_errores"]
        .iter()
        .map(|c| totales.get(*c).and_then(Value::as_i64).unwrap())
        .sum::<i64>();
    assert_eq!(suma, totales["seleccionadas"].as_i64().unwrap(), "{vista}");
    // Seis filas físicas menos la vacía omitida (R10).
    assert_eq!(totales["seleccionadas"], 5, "{vista}");
    // Totales exactos, contra el `summary` de la foto (R14): el PHP contó
    // total_rows 6, valid_rows 4, error_rows 2 (la vacía 4 y el duplicado
    // 5) y duplicate_rows 2 (las 6 y 7). La v2, disjunto: la vacía sale de
    // la selección (R10), las que el PHP dio por válidas quedan con errores
    // (R11/R13) y el aviso de la unidad nueva de la fila 3 suma el tercer
    // aviso. Ningún viaje se va a crear ni ampliar.
    let resumen_php = &foto_preview["summary"];
    assert_eq!(resumen_php["total_rows"], 6, "{resumen_php}");
    assert_eq!(resumen_php["valid_rows"], 4, "{resumen_php}");
    assert_eq!(resumen_php["error_rows"], 2, "{resumen_php}");
    assert_eq!(resumen_php["duplicate_rows"], 2, "{resumen_php}");
    assert_eq!(
        *totales,
        json!({
            "seleccionadas": 5, "nuevas": 0, "omitidas": 0, "con_errores": 5,
            "avisos": 3, "fuera_de_fecha": 0, "viajes": 0,
        }),
        "{vista}"
    );
    // Ningún diagnóstico repite los valores de las celdas del archivo.
    for diagnostico in vista["diagnosticos"].as_array().unwrap() {
        let mensaje = diagnostico["mensaje"].as_str().unwrap();
        for valor in ["LB-299", "LB-IMP-01"] {
            assert!(!mensaje.contains(valor), "{mensaje}");
        }
    }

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
    // El cuerpo del rechazo, campo por campo (R15): el error nombra a la
    // vista y dice por qué no se confirma; nada de resumen de aplicación.
    assert_eq!(
        respuesta.json(),
        json!({
            "error": {
                "code": "datos_invalidos",
                "message": "Revisa «vista_previa»: tiene errores o no tiene \
                            filas nuevas; valida el libro otra vez.",
            }
        }),
        "commit: {}",
        respuesta.texto
    );
    // Contra la foto del `commit` del PHP sobre este mismo libro: aplicó
    // 2 viajes y 2 tramos (summary.viajes_creados/tramos_creados/
    // viajes_afectados). La v2 (imp-commit, R15/R16) no crea ninguno; la
    // comparación con la base sigue abajo, campo por campo.
    let resumen_commit = &foto_de_escritura("commit")["respuesta"]["cuerpo"]["data"]["summary"];
    assert_eq!(resumen_commit["viajes_creados"], 2, "{resumen_commit}");
    assert_eq!(resumen_commit["tramos_creados"], 2, "{resumen_commit}");
    assert_eq!(resumen_commit["viajes_afectados"], 2, "{resumen_commit}");

    // Lo que quedó en la base: la vista previa guardada, sin consumir, y
    // ningún viaje, tramo, unidad ni lote importado nuevo.
    assert_eq!(
        conteo("SELECT count(*) FROM viajes").await,
        viajes_antes,
        "viajes"
    );
    assert_eq!(
        conteo("SELECT count(*) FROM viaje_tramos").await,
        tramos_antes,
        "tramos"
    );
    assert_eq!(
        conteo("SELECT count(*) FROM unidades").await,
        unidades_antes,
        "unidades"
    );
    assert_eq!(
        conteo("SELECT count(*) FROM import_lotes WHERE estado = 'importado'").await,
        importados_antes,
        "lotes importados"
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM viajes WHERE folio = 'LB-IMP-01'")
            .fetch_one(&pool)
            .await
            .unwrap(),
        0,
        "el PHP creó este viaje; la v2 no"
    );
    // Tampoco el viaje de la fila 3, cuyo folio el PHP generó
    // (IMP-LB299-20261212-…), ni la unidad LB-299 que el PHP dio de alta:
    // en la v2 la fila trae folio vacío y sin horarios (R11/R12).
    for (consulta, motivo) in [
        (
            "SELECT count(*) FROM viajes WHERE folio LIKE 'IMP-LB299-%'",
            "el PHP creó el viaje con el folio generado; la v2 no",
        ),
        (
            "SELECT count(*) FROM unidades WHERE economico = 'LB-299'",
            "el PHP creó la unidad LB-299; la v2 no",
        ),
    ] {
        assert_eq!(
            sqlx::query_scalar::<_, i64>(consulta)
                .fetch_one(&pool)
                .await
                .unwrap(),
            0,
            "{motivo}"
        );
    }
    // Solo existe el lote de la vista previa (el PHP dejaba además el lote
    // `importado` de su commit), y sigue en `preview`, sin consumirse.
    assert_eq!(
        conteo("SELECT count(*) FROM import_lotes").await,
        lotes_antes + 1,
        "lotes totales"
    );
    let estado_lote: String = sqlx::query_scalar("SELECT estado FROM import_lotes WHERE id = $1")
        .bind(lote)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(estado_lote, "preview", "la vista sigue sin consumirse");
    let operador_lb201_despues: Option<String> =
        sqlx::query_scalar("SELECT operador FROM unidades WHERE id = 3")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        operador_lb201_despues, operador_lb201_antes,
        "la ficha de LB-201 no se tocó"
    );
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
