//! R22, R23 y E4 de migracion-lectura-viajes. La especificación de este
//! mapeo vive en docs/api-v2.md. Las expectativas vienen del PHP y del
//! escenario, nunca de consultar las tablas o el código de producción.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeSet;

use axum::http::Method;
use comun::inventario;
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, SIN_CLIENTES, escenario};
use serde_json::{Value, json};
use sqlx::PgPool;
use url::form_urlencoded::Serializer;

const VIAJES: &str = "GET bitacora:src/despachos/obtener_viajes.php";
const DESPACHOS: &str = "GET bitacora:src/despachos/obtener_despachos.php";
const SEGUIMIENTO: &str = "GET bitacora:src/seguimiento/obtener_seguimiento.php";
const ORIGEN_DESTINO: &str = "GET bitacora:src/origen_destino/obtener_origen_destino.php";
const LISTAR: &str = "GET planificador:src/api/viajes.php?action=listar";
const OBTENER: &str = "GET planificador:src/api/viajes.php?action=obtener";
const UNIDADES: &str = "GET planificador:src/api/viajes.php?action=unidades";

fn leer(archivo: &str) -> Value {
    let ruta = inventario::raiz()
        .join("api/tests/fixtures/paridad")
        .join(archivo);
    serde_json::from_slice(&std::fs::read(&ruta).unwrap_or_else(|e| panic!("{archivo}: {e}")))
        .unwrap()
}

fn foto(id: &str, caso: &str) -> Value {
    let carpeta = inventario::id(id).unwrap().carpeta();
    let f = leer(&format!("{carpeta}/{caso}.json"));
    assert_eq!(f["endpoint"], id);
    assert_eq!(f["caso"], caso);
    f
}

/// Cada parámetro grabado se traduce o tiene que justificar su ausencia.
fn ruta(id: &str, caso: &Value) -> String {
    let consulta = &caso["consulta"];
    let recurso = match id {
        VIAJES | LISTAR => "viajes",
        DESPACHOS => "despachos",
        SEGUIMIENTO => "seguimiento",
        ORIGEN_DESTINO => "origen-destino",
        OBTENER => &format!("viajes/{}", consulta["viaje_id"].as_str().unwrap()),
        UNIDADES => "unidades",
        _ => panic!("Falta el mapeo de {id}"),
    };
    let mut url = format!("/api/v2/{recurso}");
    let mut q = Serializer::new(String::new());
    if id == LISTAR {
        q.append_pair("con_tramos", "false");
    }
    for (nombre, valor) in consulta.as_object().into_iter().flatten() {
        let v = valor.as_str().unwrap();
        let (clave, dato) = match nombre.as_str() {
            "cliente_id" if id == UNIDADES => ("cliente", v),
            // El cero de Bitácora significaba «sin clientes». El rol ya lo determina.
            "cliente_ids" if v == "0" && caso["usuario"] == "lector-sin-clientes" => continue,
            "cliente_id" | "cliente_ids" => ("clientes", v),
            "unidad_id" => ("unidad", v),
            "despacho_ids" => ("despachos", v),
            "lector_email" => ("lector", v),
            "fecha_desde" => ("desde", v),
            "fecha_hasta" => ("hasta", v),
            "limit" => ("limite", v),
            "offset" => {
                let limite: usize = consulta["limit"].as_str().unwrap().parse().unwrap();
                let inicio: usize = v.parse().unwrap();
                assert_eq!(inicio % limite, 0);
                q.append_pair("pagina", &(inicio / limite + 1).to_string());
                continue;
            }
            "orden" | "q" | "estado" => (nombre.as_str(), v),
            "con_tramos" | "incluir_resumen" => (
                nombre.as_str(),
                match v {
                    "0" => "false",
                    "1" => "true",
                    _ => panic!("bandera inválida"),
                },
            ),
            "vista" if v == "kpis" => ("incluir_cancelados", "true"),
            "ahora" if v == "2026-12-11 12:00:00" => continue,
            "viaje_id" if id == OBTENER => continue,
            _ => panic!("{id}: falta traducir {nombre}"),
        };
        q.append_pair(clave, dato);
    }
    let parametros = q.finish();
    if !parametros.is_empty() {
        url.push('?');
        url.push_str(&parametros);
    }
    url
}

fn quitar(objeto: &mut Value, clave: &str) -> Value {
    objeto
        .as_object_mut()
        .unwrap()
        .remove(clave)
        .unwrap_or_else(|| panic!("Falta {clave} en {objeto}"))
}

fn renombrar(objeto: &mut Value, pares: &[(&str, &str)]) {
    for &(antes, ahora) in pares {
        objeto[ahora] = quitar(objeto, antes);
    }
}

/// Solo se reordenan empates del ORDER BY legado, nunca la respuesta de Axum.
fn desempatar(filas: &mut [Value], claves: &[&str], id: &str, descendente: bool) {
    for empate in filas.chunk_by_mut(|a, b| claves.iter().all(|&k| a[k] == b[k])) {
        empate.sort_by_key(|fila| fila[id].as_i64().unwrap());
        if descendente {
            empate.reverse();
        }
    }
}

fn comun_bitacora(fila: &mut Value) {
    renombrar(
        fila,
        &[
            ("cliente", "cliente_nombre"),
            ("unidad", "economico"),
            ("telefono", "telefonos"),
            ("id_equipos", "equipos"),
        ],
    );
    if fila["telefonos"] == "" {
        fila["telefonos"] = Value::Null;
    }
}

fn fechas(fila: &mut Value, claves: &[&str]) {
    for &clave in claves {
        if let Some(valor) = fila[clave].as_str() {
            fila[clave] = json!(format!("{}-06:00", valor.replace(' ', "T")));
        }
    }
}

fn regreso(fila: &mut Value) {
    fila["requiere_regreso_origen"] = match fila["requiere_regreso_origen"].as_i64() {
        Some(1) => json!(true),
        Some(0) => json!(false),
        _ => panic!("Se esperaba 0 o 1"),
    };
    fechas(
        fila,
        &[
            "gps_timestamp",
            "cita_carga",
            "regreso_origen_programado",
            "regreso_origen_real",
        ],
    );
}

fn tramo(t: &mut Value, cliente: bool, bitacora: bool) {
    regreso(t);
    fechas(
        t,
        &[
            "salida_patio",
            "salida_patio_real",
            "cita_carga_real",
            "salida_carga",
            "salida_carga_real",
            "descarga_programada",
            "descarga_real",
            "vacio_real",
        ],
    );
    if bitacora {
        // El seed y escenario.sql insertan todos los tramos con el reloj anclado.
        t["created_at"] = json!("2026-12-11 12:00:00");
        t["updated_at"] = json!("2026-12-11 12:00:00");
        if t["instrucciones"] == "" {
            t["instrucciones"] = Value::Null;
        }
        if cliente {
            quitar(t, "operador_monitoreo");
        }
    }
    fechas(t, &["created_at", "updated_at"]);
    // R10, con el reloj de las fotografías. Los tramos 9 y 11 no
    // vuelven retrasado al viaje 4, porque el viaje está cancelado.
    t["con_retraso"] = json!(matches!(
        t["id"].as_i64().unwrap(),
        4 | 6 | 9 | 11 | 12 | 20
    ));
    let incidencias = t["incidencias"].as_array_mut().unwrap();
    desempatar(incidencias, &["fecha"], "id", false);
    for i in incidencias {
        if bitacora {
            for campo in [
                "tramo_numero",
                "tramo_origen",
                "tramo_destino",
                "ruta_tramo",
            ] {
                quitar(i, campo);
            }
        }
        // E4: retirar de la foto exclusivamente. Un campo de más en la
        // respuesta real, incluso con valor null, rompe la igualdad.
        if cliente {
            for campo in ["id", "tramo_id", "direccion", "notas", "created_at"] {
                quitar(i, campo);
            }
        }
        fechas(i, &["fecha", "created_at"]);
    }
}

fn viaje(v: &mut Value, cliente: bool, con_tramos: bool) {
    renombrar(v, &[("viaje_id", "id")]);
    comun_bitacora(v);
    if v["id"] == 10 {
        // Bitácora restó 6 h. La foto de listar conserva el valor almacenado.
        for campo in ["created_at", "updated_at"] {
            assert_eq!(v[campo], "2026-12-11 12:00:00");
            v[campo] = json!("2026-12-11 18:00:00");
        }
    }
    fechas(
        v,
        &[
            "created_at",
            "updated_at",
            "primera_salida",
            "ultima_descarga",
        ],
    );
    let id = v["id"].as_i64().unwrap();
    v["con_retraso"] = json!(matches!(id, 2 | 3 | 5 | 10));
    v["con_incidencias"] = json!(matches!(id, 2 | 3 | 5));
    if con_tramos {
        for t in v["tramos"].as_array_mut().unwrap() {
            tramo(t, cliente, true);
        }
    } else {
        assert_eq!(quitar(v, "tramos"), json!([]));
    }
}

fn listado(mut php: Value, cliente: bool, con_tramos: bool) -> Value {
    let mut filas = quitar(&mut php, "data");
    for v in filas.as_array_mut().unwrap() {
        viaje(v, cliente, con_tramos);
    }
    let mut resultado = json!({
        "viajes": filas,
        "total": php["total"],
        "orden": php["orden"],
        "limite": php["limit"],
        "pagina": php["offset"].as_u64().unwrap() / php["limit"].as_u64().unwrap() + 1
    });
    if let Some(resumen) = php.get("resumen") {
        resultado["resumen"] = resumen.clone();
        let unidades = php["facetas"]["unidades"].as_array_mut().unwrap();
        desempatar(unidades, &["unidad", "cliente"], "unidad_id", false);
        for unidad in unidades {
            renombrar(
                unidad,
                &[("unidad", "economico"), ("cliente", "cliente_nombre")],
            );
        }
        resultado["facetas"] = quitar(&mut php, "facetas");
    }
    resultado
}

/// Planificador trae menos campos. Se completan solo los ausentes con la
/// foto admin-kpis de Bitácora, que abarca los ocho viajes visibles.
fn completar(v: &mut Value, cliente: bool, detalle: bool, referencia: &[Value]) {
    quitar(v, "created_by_usuario_id");
    fechas(
        v,
        &[
            "created_at",
            "updated_at",
            "primera_salida",
            "ultima_descarga",
        ],
    );
    let fuente = referencia.iter().find(|b| b["id"] == v["id"]).unwrap();
    for campo in [
        "placas",
        "telefonos",
        "equipos",
        "es_multi_dia",
        "tramos_completados",
        "con_retraso",
        "con_incidencias",
    ] {
        v[campo] = fuente[campo].clone();
    }
    if detalle {
        for campo in ["total_tramos", "primera_salida", "ultima_descarga"] {
            v[campo] = fuente[campo].clone();
        }
        for t in v["tramos"].as_array_mut().unwrap() {
            tramo(t, cliente, false);
            let mismo = fuente["tramos"]
                .as_array()
                .unwrap()
                .iter()
                .find(|u| u["id"] == t["id"])
                .unwrap();
            for campo in [
                "despacho_id",
                "veces_usada",
                "es_favorito",
                "es_ruta_frecuente",
            ] {
                t[campo] = mismo[campo].clone();
            }
            if !cliente {
                t["operador_monitoreo"] = mismo["operador_monitoreo"].clone();
            }
        }
    } else if v["id"] == 6 {
        // Fuera el tramo 16 (papelera) y el 15 (cancelado, como en listar).
        assert_eq!(v["ultima_descarga"], "2026-12-12T19:00:00-06:00");
        v["total_tramos"] = json!(1);
        v["ultima_descarga"] = json!("2026-12-12T02:00:00-06:00");
    }
}

fn planificador(php: &Value, cliente: bool, referencia: &[Value]) -> Value {
    let inicio = php["offset"].as_u64().unwrap() as usize;
    let limite = php["limit"].as_u64().unwrap() as usize;
    let mut viajes = php["viajes"].as_array().unwrap().clone();
    if inicio != 0 {
        // La papelera mueve los límites de página. Comprobar primero la
        // página original y luego recalcularla a partir del listado completo.
        let completa = foto(LISTAR, "admin");
        let todos = &completa["respuesta"]["cuerpo"]["viajes"];
        assert!(!cliente);
        assert_eq!(php["total"], todos.as_array().unwrap().len());
        let filas = todos.as_array().unwrap();
        assert_eq!(viajes, &filas[inicio..filas.len().min(inicio + limite)]);
        viajes = filas.clone();
    }
    assert_eq!(php["total"], viajes.len());
    viajes.retain(|v| !matches!(v["id"].as_i64().unwrap(), 7 | 8 | 11));
    desempatar(&mut viajes, &["fecha_inicio", "created_at"], "id", true);
    let total = viajes.len();
    let mut pagina: Vec<_> = viajes.into_iter().skip(inicio).take(limite).collect();
    for v in &mut pagina {
        completar(v, cliente, false, referencia);
    }
    json!({
        "viajes": pagina,
        "total": total,
        "orden": "reciente",
        "limite": limite,
        "pagina": inicio / limite + 1
    })
}

fn despacho(d: &mut Value, correo: Option<&str>) {
    comun_bitacora(d);
    renombrar(
        d,
        &[
            ("despacho_id", "id"),
            ("fecha", "fecha_programada"),
            ("salida_prog", "salida_patio_programada"),
            ("carga_prog", "cita_carga"),
            ("salida_carga_prog", "salida_carga_programada"),
            ("descarga_prog", "descarga_programada"),
            ("instrucciones_especiales", "instrucciones"),
        ],
    );
    fechas(
        d,
        &[
            "salida_patio_programada",
            "cita_carga",
            "salida_carga_programada",
            "descarga_programada",
        ],
    );
    if d["instrucciones"] == "" {
        d["instrucciones"] = Value::Null;
    }
    let lectores = quitar(d, "lector_emails");
    d["lectores"] = json!(
        lectores
            .as_str()
            .unwrap()
            .split(", ")
            .filter(|s| !s.is_empty() && correo.is_none_or(|c| c == *s))
            .collect::<Vec<_>>()
    );
}

fn seguimiento(s: &mut Value, cliente: bool) {
    if cliente {
        quitar(s, "operador_monitoreo");
        quitar(s, "observaciones");
    }
    s["tramo_numero"] = match s["tramo_numero"].as_str().unwrap() {
        "0" => Value::Null,
        n => json!(n.parse::<i64>().unwrap()),
    };
    // Columnas ausentes de la consulta PHP, presentes en escenario.sql.
    let (real, cita) = match s["id"].as_i64().unwrap() {
        1 | 4 => (None, None),
        2 => (Some("2026-12-09 06:00:00"), Some("2026-12-09 06:00:00")),
        3 => (Some("2026-12-11 08:05:00"), Some("2026-12-11 08:00:00")),
        _ => panic!("Seguimiento sin horas de salida en el mapeo"),
    };
    s["real_salida_unidad"] = json!(real);
    s["cita_salida_unidad"] = json!(cita);
    regreso(s);
    fechas(
        s,
        &[
            "real_salida_unidad",
            "real_carga",
            "real_salida",
            "real_descarga",
            "real_vacio",
            "cita_salida_unidad",
            "cita_salida",
            "cita_descarga",
        ],
    );
    let mut incidencias = Vec::new();
    if let Some(texto) = s["incidencias"].as_str() {
        for item in texto.split(";;") {
            let [tipo, severidad, fecha, direccion]: [&str; 4] = item
                .splitn(4, " | ")
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let mut i = json!({"tipo": tipo, "severidad": severidad, "fecha": fecha});
            if !cliente {
                i["direccion"] = json!(direccion);
            }
            fechas(&mut i, &["fecha"]);
            incidencias.push(i);
        }
    }
    s["incidencias"] = json!(incidencias);
}

fn pagina(id: &str, php: &Value, correo: Option<&str>) -> Value {
    let mut filas = php["data"].as_array().unwrap().clone();
    let campo = match id {
        DESPACHOS => {
            filas.retain(|d| !matches!(d["despacho_id"].as_i64().unwrap(), 16..=18));
            desempatar(
                &mut filas,
                &["fecha", "cliente", "unidad", "tramo_numero"],
                "despacho_id",
                false,
            );
            for d in &mut filas {
                despacho(d, correo);
            }
            "despachos"
        }
        SEGUIMIENTO => {
            desempatar(&mut filas, &["fecha_programada", "unidad"], "id", true);
            for s in &mut filas {
                seguimiento(s, correo.is_some());
            }
            "seguimientos"
        }
        ORIGEN_DESTINO => {
            for o in &mut filas {
                // La foto no incluye el id. Se recupera por el orden del
                // INSERT de despacho_origen_destino en escenario.sql.
                o["id"] = json!(match o["folio"].as_str().unwrap() {
                    "TN-0102" => 1,
                    "LB-0201" => 2,
                    "ZZ-0001" => 3,
                    otro => panic!("Falta el id del origen-destino {otro}"),
                });
            }
            desempatar(&mut filas, &["fecha_programada", "unidad"], "id", false);
            "registros"
        }
        _ => unreachable!(),
    };
    json!({(campo): filas, "total": filas.len(), "limite": 50, "pagina": 1})
}

fn error(estado: u16, code: &str, message: &str) -> (u16, Value) {
    (estado, json!({"error": {"code": code, "message": message}}))
}

fn esperado(f: &Value, correo: Option<&str>, referencia: &[Value]) -> (u16, Value) {
    let id = f["endpoint"].as_str().unwrap();
    let respuesta = &f["respuesta"];
    let php = &respuesta["cuerpo"];
    match f["solicitud"]["usuario"].as_str() {
        None => {
            assert_eq!(respuesta["estado"], 401);
            return error(
                401,
                "sin_sesion",
                "Tu sesión no es válida o ya venció. Vuelve a iniciar sesión.",
            );
        }
        Some("lector-sin-clientes") => {
            assert!(matches!(respuesta["estado"].as_u64(), Some(200 | 403)));
            return error(
                403,
                "sin_acceso",
                "Tu cuenta no tiene acceso a Tracker. Pide a un administrador de monitoreo que la revise.",
            );
        }
        _ => {}
    }
    if respuesta["estado"] != 200 {
        return match (id, respuesta["estado"].as_u64().unwrap()) {
            (OBTENER, 403 | 404) => error(404, "no_encontrado", "No encontramos ese viaje."),
            (UNIDADES, 403) => (200, json!({"unidades": []})),
            (LISTAR, 403) => (
                200,
                json!({"viajes": [], "orden": "reciente", "total": 0, "limite": 50, "pagina": 1}),
            ),
            _ => panic!("Falta transformar {id}: {respuesta}"),
        };
    }
    let cliente = correo.is_some();
    let cuerpo = match id {
        VIAJES => listado(
            php.clone(),
            cliente,
            f["solicitud"]["consulta"]["con_tramos"] != "0",
        ),
        LISTAR => planificador(php, cliente, referencia),
        OBTENER => {
            let mut v = php["viaje"].clone();
            completar(&mut v, cliente, true, referencia);
            json!({"viaje": v})
        }
        UNIDADES => {
            let mut filas = php["unidades"].clone();
            desempatar(filas.as_array_mut().unwrap(), &["economico"], "id", false);
            json!({"unidades": filas})
        }
        _ => pagina(id, php, correo),
    };
    (200, cuerpo)
}

fn usuario(nombre: &Value) -> Option<i64> {
    match nombre.as_str() {
        None if nombre.is_null() => None,
        Some("admin") => Some(ADMIN),
        Some("editor-un-cliente") => Some(EDITOR_BAJIO),
        Some("lector-un-cliente") => Some(LECTOR_BAJIO),
        Some("lector-sin-clientes") => Some(SIN_CLIENTES),
        _ => panic!("Falta preparar a {nombre}"),
    }
}

/// E4 se comprueba en la respuesta original, antes incluso de transformar
/// la fotografía. También se rechazan campos con valor null.
fn comprobar_campos_de_cliente(valor: &Value, contexto: &str) {
    match valor {
        Value::Object(objeto) => {
            for privado in ["operador_monitoreo", "observaciones", "eventos", "version"] {
                assert!(
                    !objeto.contains_key(privado),
                    "{contexto}: incluye {privado}"
                );
            }
            if let Some(incidencias) = objeto.get("incidencias") {
                for i in incidencias.as_array().unwrap() {
                    let campos: BTreeSet<_> =
                        i.as_object().unwrap().keys().map(String::as_str).collect();
                    assert_eq!(
                        campos,
                        BTreeSet::from(["fecha", "severidad", "tipo", "estado"]),
                        "{contexto}"
                    );
                }
            }
            for hijo in objeto.values() {
                comprobar_campos_de_cliente(hijo, contexto);
            }
        }
        Value::Array(filas) => {
            for fila in filas {
                comprobar_campos_de_cliente(fila, contexto);
            }
        }
        _ => {}
    }
}

/// R17 añade al dato importado la procedencia, versión y estado. Comprobar
/// cada valor añadido antes de comparar el contenido original con PHP.
fn validar_extensiones_de_incidencia(valor: &mut Value, monitoreo: bool) {
    match valor {
        Value::Object(campos) => {
            let seguimiento =
                campos.contains_key("fecha_programada") && campos.contains_key("unidad");
            if let Some(Value::Array(incidencias)) = campos.get_mut("incidencias") {
                for i in incidencias {
                    assert_eq!(quitar(i, "estado"), "abierta");
                    if monitoreo {
                        assert_eq!(quitar(i, "importada"), true);
                        let version = quitar(i, "version");
                        let s = version.as_str().unwrap();
                        assert!(s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()));
                        if seguimiento {
                            assert!(quitar(i, "id").as_i64().is_some_and(|id| id > 0));
                        }
                    }
                }
            }
            for hijo in campos.values_mut() {
                validar_extensiones_de_incidencia(hijo, monitoreo);
            }
        }
        Value::Array(filas) => {
            for fila in filas {
                validar_extensiones_de_incidencia(fila, monitoreo);
            }
        }
        _ => {}
    }
}

/// Da la primera diferencia con ruta de JSON, sin volcar toda la página.
fn diferencia(contexto: &str, real: &Value, esperado: &Value) -> Option<String> {
    if real == esperado {
        return None;
    }
    match (real, esperado) {
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                return Some(format!(
                    "{contexto}: {} elementos, se esperaban {}",
                    a.len(),
                    b.len()
                ));
            }
            a.iter()
                .zip(b)
                .enumerate()
                .find_map(|(i, (x, y))| diferencia(&format!("{contexto}[{i}]"), x, y))
        }
        (Value::Object(a), Value::Object(b)) => {
            let reales = a.keys().collect::<BTreeSet<_>>();
            let esperadas = b.keys().collect::<BTreeSet<_>>();
            if reales != esperadas {
                return Some(format!(
                    "{contexto}: sobran {:?}, faltan {:?}",
                    &reales - &esperadas,
                    &esperadas - &reales
                ));
            }
            b.iter()
                .find_map(|(k, v)| diferencia(&format!("{contexto}.{k}"), &a[k], v))
        }
        _ => Some(format!("{contexto}: {real}, se esperaba {esperado}")),
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_r23_e4_cada_fotografia_con_su_usuario_y_las_correcciones_de_v2(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    let casos = leer("casos.json");
    let inventario = inventario::leer();
    let endpoints: Vec<_> = inventario
        .indice
        .iter()
        .filter(|fila| fila.feature == "migracion-lectura-viajes")
        .collect();
    assert_eq!(endpoints.len(), 7);
    let referencia = listado(
        foto(VIAJES, "admin-kpis")["respuesta"]["cuerpo"].clone(),
        false,
        true,
    );
    let mut fallas = Vec::new();
    for fila in endpoints {
        let id = fila.id.as_str();
        let mut coincidencias = casos["endpoints"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["id"] == id);
        let endpoint = coincidencias.next().unwrap();
        assert!(coincidencias.next().is_none(), "Endpoint repetido: {id}");
        let mut comparados = BTreeSet::new();
        for caso in endpoint["casos"].as_array().unwrap() {
            let nombre = caso["caso"].as_str().unwrap();
            let f = foto(id, nombre);
            assert_eq!(f["solicitud"]["usuario"], caso["usuario"]);
            let mut consulta = caso.get("consulta").cloned().unwrap_or_else(|| json!({}));
            for (k, v) in inventario::id(id).unwrap().consulta {
                consulta[k] = json!(v);
            }
            assert_eq!(f["solicitud"]["consulta"], consulta, "{id} / {nombre}");
            let actor = usuario(&caso["usuario"]);
            let correo = match actor {
                Some(EDITOR_BAJIO | LECTOR_BAJIO) => Some(
                    casos["usuarios"][caso["usuario"].as_str().unwrap()]["correo"]
                        .as_str()
                        .unwrap(),
                ),
                _ => None,
            };
            let url = ruta(id, caso);
            let token = actor.map(|u| api.token_de(u, u == ADMIN));
            let respuesta = api.pedir(Method::GET, &url, token.as_deref()).await;
            let contexto = format!("{id} / {nombre} → {url}");
            let mut real = respuesta.json();
            // R25. Comprobar aparte la elegibilidad y versión del editor.
            if id == DESPACHOS && actor == Some(EDITOR_BAJIO) && respuesta.estado.as_u16() == 200 {
                for d in real["despachos"].as_array_mut().unwrap() {
                    assert_eq!(quitar(d, "version").as_str().unwrap().len(), 64);
                    let puede = quitar(d, "puede_solicitar_edicion").as_bool().unwrap();
                    assert_eq!(quitar(d, "motivo_no_disponible").is_null(), puede);
                    assert_ne!(
                        quitar(d, "campos_solicitables")
                            .as_array()
                            .unwrap()
                            .is_empty(),
                        puede
                    );
                }
            }
            // R36 de migracion-portal-cliente: la versión y el operador.
            if id == UNIDADES && respuesta.estado.as_u16() == 200 {
                for u in real["unidades"].as_array_mut().unwrap() {
                    assert_eq!(quitar(u, "version").as_str().unwrap().len(), 64);
                    let operador = match u["economico"].as_str().unwrap() {
                        "TN-101" => json!(1),
                        "TN-102" => Value::Null,
                        "LB-201" => json!(2),
                        "LB-202" => json!(3),
                        otro => panic!("{contexto}: falta el operador de {otro}"),
                    };
                    assert_eq!(quitar(u, "operador_id"), operador, "{contexto}");
                }
            }
            // R43 de migracion-portal-cliente: el día de captura de cada tramo,
            // y la versión también para el editor, que la manda al corregir.
            if id == OBTENER && respuesta.estado.as_u16() == 200 {
                for t in real["viaje"]["tramos"].as_array_mut().unwrap() {
                    let dia = quitar(t, "dia_captura");
                    assert_eq!(dia.is_null(), t["despacho_id"].is_null(), "{contexto}");
                }
                if actor == Some(EDITOR_BAJIO) {
                    let version = quitar(&mut real["viaje"], "version");
                    assert_eq!(version.as_str().unwrap().len(), 64, "{contexto}");
                }
            }
            if correo.is_some() {
                comprobar_campos_de_cliente(&real, &contexto);
            }
            let (estado, cuerpo) = esperado(&f, correo, referencia["viajes"].as_array().unwrap());
            assert_eq!(
                respuesta.estado.as_u16(),
                estado,
                "{contexto}: {}",
                respuesta.texto
            );
            // La 13 añade control de concurrencia y bitácora de monitoreo
            // sobre el detalle del Planificador. Comprobar exactamente esas
            // dos extensiones antes de comparar el resto con la fotografía.
            if id == OBTENER && actor == Some(ADMIN) && estado == 200 {
                let version = quitar(&mut real["viaje"], "version");
                let hex = version.as_str().unwrap();
                assert_eq!(hex.len(), 64, "{contexto}");
                assert!(hex.bytes().all(|b| b.is_ascii_hexdigit()), "{contexto}");
                assert_eq!(
                    quitar(&mut real["viaje"], "eventos"),
                    json!({"pagina": 1, "limite": 50, "total": 0, "eventos": []}),
                    "{contexto}"
                );
            }
            validar_extensiones_de_incidencia(&mut real, actor == Some(ADMIN));
            if let Some(falla) = diferencia(&contexto, &real, &cuerpo) {
                fallas.push(falla);
            }
            assert!(comparados.insert(nombre), "Caso repetido: {contexto}");
        }
        assert_eq!(
            comparados.len(),
            fila.fotografias.parse::<usize>().unwrap(),
            "{id}"
        );
    }
    assert!(fallas.is_empty(), "{}", fallas.join("\n"));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r15_r22_r23_kpis_del_dia_desde_las_fotografias_sin_filtrar_por_cliente(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    // Equivalente de vista=kpis sin cliente_ids. El PHP respondía vacío.
    let mut amplio = api
        .ok(
            "/api/v2/viajes?incluir_cancelados=true&desde=2026-12-04&hasta=2026-12-18&limite=500",
            ADMIN,
        )
        .await;
    validar_extensiones_de_incidencia(&mut amplio, true);
    let foto_kpis = foto(VIAJES, "admin-kpis");
    assert_eq!(
        amplio,
        listado(foto_kpis["respuesta"]["cuerpo"].clone(), false, true)
    );
    for nombre in ["admin", "lector-un-cliente"] {
        let f = foto(VIAJES, nombre);
        let php = &f["respuesta"]["cuerpo"];
        let mut incidencias = json!({"total": 0, "alta": 0, "media": 0, "baja": 0});
        let mut en_curso = 0;
        for viaje in php["data"].as_array().unwrap() {
            for t in viaje["tramos"].as_array().unwrap() {
                if t["estado"] == "en_curso" {
                    en_curso += 1;
                }
                for i in t["incidencias"].as_array().unwrap() {
                    for clave in ["total", i["severidad"].as_str().unwrap()] {
                        incidencias[clave] = json!(incidencias[clave].as_u64().unwrap() + 1);
                    }
                }
            }
        }
        let actor = usuario(&f["solicitud"]["usuario"]).unwrap();
        let real = api.ok("/api/v2/kpis/hoy", actor).await;
        assert_eq!(
            real,
            json!({
                "fecha": "2026-12-11",
                "viajes": php["resumen"],
                "tramos_en_curso": en_curso,
                "incidencias": incidencias
            }),
            "{nombre}"
        );
    }
}

/// Las fotos de obtener son de viajes visibles. Cubrir aquí el cambio de
/// visibilidad para el que solo listar y obtener_viajes tienen fotografías.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_r23_papelera_tambien_fuera_del_detalle_y_parametros_antes_tolerados(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    for id in [7, 8, 11] {
        let respuesta = api.get(&format!("/api/v2/viajes/{id}"), ADMIN).await;
        assert_eq!(respuesta.estado, 404);
        assert_eq!(
            respuesta.json(),
            json!({"error": {"code": "no_encontrado", "message": "No encontramos ese viaje."}})
        );
    }
    let detalle = api.ok("/api/v2/viajes/6", ADMIN).await;
    let tramos = detalle["viaje"]["tramos"].as_array().unwrap();
    let ids: Vec<_> = tramos.iter().map(|t| t["id"].as_i64().unwrap()).collect();
    assert_eq!(ids, [14, 15]);
    for consulta in [
        "limite=501",
        "limite=0",
        "estado=otro",
        "desde=11/12/2026",
        "clientes=",
        "ahora=2026-12-11T12:00:00",
    ] {
        let respuesta = api.get(&format!("/api/v2/viajes?{consulta}"), ADMIN).await;
        assert_eq!(respuesta.estado, 400, "{consulta}");
        assert_eq!(respuesta.error().0, "datos_invalidos", "{consulta}");
    }
}
