//! Paridad del portal con el PHP (specs/migracion-portal-cliente, R44–R46).
//! Las expectativas salen de las fotografías y del escenario, nunca de la
//! API: el mapeo y las diferencias intencionales están en docs/api-v2.md,
//! «Portal del cliente».
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};

use axum::http::Method;
use comun::inventario;
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, SIN_CLIENTES, escenario};
use comun::portal::{Envio, con_id, mandar, preparar, version};
use comun::programar::api_a_las;
use serde_json::{Map, Value, json};
use sqlx::{AssertSqlSafe, PgPool};
use url::form_urlencoded::Serializer;

const DIRECTORIO: &str = "GET bitacora:src/contactos/obtener_directorio_monitoreo.php";
const NUMEROS: &str = "GET bitacora:src/contactos/obtener_numeros_emergencia.php";
const LEER_DIRECTORIO: &str =
    "GET planificador:src/api/planificador.php?action=read&tipo=directorio_monitoreo";
const CONFLICTOS: &str = "GET planificador:src/api/viajes.php?action=verificar_conflictos";
const RUTAS: &str = "GET planificador:src/api/viajes.php?action=buscar_rutas";
const OPERADORES: &str = "GET planificador:src/api/viajes.php?action=listar_operadores";

/// El reloj de las fotografías.
const ANCLA: &str = "2026-12-11 12:00:00";

fn leer(ruta: &str) -> Value {
    let archivo = inventario::raiz().join("api/tests/fixtures").join(ruta);
    serde_json::from_slice(&std::fs::read(archivo).unwrap_or_else(|e| panic!("{ruta}: {e}")))
        .unwrap()
}

fn foto(grupo: &str, id: &str, caso: &str) -> Value {
    let carpeta = inventario::id(id).unwrap().carpeta();
    let f = leer(&format!("{grupo}/{carpeta}/{caso}.json"));
    assert_eq!(f["endpoint"], id);
    assert_eq!(f["caso"], caso);
    f
}

fn casos(grupo: &str, id: &str) -> Vec<Value> {
    leer("paridad/casos.json")[grupo]
        .as_array()
        .unwrap()
        .iter()
        .find(|endpoint| endpoint["id"] == id)
        .unwrap_or_else(|| panic!("faltan los casos de {id}"))["casos"]
        .as_array()
        .unwrap()
        .clone()
}

fn usuario(nombre: &Value) -> Option<i64> {
    match nombre.as_str() {
        None => None,
        Some("admin") => Some(ADMIN),
        Some("editor-un-cliente") => Some(EDITOR_BAJIO),
        Some("lector-un-cliente") => Some(LECTOR_BAJIO),
        Some("lector-sin-clientes") => Some(SIN_CLIENTES),
        Some(otro) => panic!("Falta preparar a {otro}"),
    }
}

fn quitar(objeto: &mut Value, clave: &str) -> Value {
    objeto
        .as_object_mut()
        .unwrap()
        .remove(clave)
        .unwrap_or_else(|| panic!("Falta {clave} en {objeto}"))
}

/// `2026-12-11 12:00:00` del PHP, en `-06:00`.
fn iso(fecha: &Value) -> Value {
    fecha.as_str().map_or(Value::Null, |fecha| {
        json!(format!("{}-06:00", fecha.replace(' ', "T")))
    })
}

/// El PHP da texto vacío donde la API nueva da nulo.
fn o_nulo(valor: &Value) -> Value {
    if *valor == "" {
        Value::Null
    } else {
        valor.clone()
    }
}

/// Retira de cada elemento la versión, que el PHP no tenía, y comprueba su
/// forma.
fn sin_version(lista: &mut Value) {
    for elemento in lista.as_array_mut().unwrap() {
        let version = quitar(elemento, "version");
        let version = version.as_str().unwrap();
        assert!(version.len() == 64 && version.bytes().all(|b| b.is_ascii_hexdigit()));
    }
}

/// Ordena por el JSON: para las listas de `orden_libre`.
fn sin_orden(lista: &mut Value) {
    lista
        .as_array_mut()
        .unwrap()
        .sort_by_key(std::string::ToString::to_string);
}

fn codigo(estado: u16, codigo: &str) -> (u16, Value) {
    (estado, json!(codigo))
}

// ── Lecturas (R44) ──────────────────────────────────────────────────────────

/// La ruta nueva y su consulta. Cada parámetro grabado se traduce o justifica
/// su ausencia.
fn ruta(id: &str, consulta: &Value) -> String {
    let recurso = match id {
        DIRECTORIO | LEER_DIRECTORIO => "contactos",
        NUMEROS => "numeros-emergencia",
        CONFLICTOS => "empalmes",
        RUTAS => "rutas-frecuentes",
        OPERADORES => "operadores",
        _ => panic!("Falta el mapeo de {id}"),
    };
    let mut q = Serializer::new(String::new());
    let texto = |nombre: &str| consulta[nombre].as_str();
    for (nombre, valor) in consulta.as_object().into_iter().flatten() {
        let valor = valor.as_str().unwrap();
        match nombre.as_str() {
            "cliente_id" => q.append_pair("cliente", valor),
            // La ruta nueva filtra por id. «Logística Bajío» es el 2.
            "cliente" if valor == "Logística Bajío" => q.append_pair("cliente", "2"),
            "unidad_id" => q.append_pair("unidad", valor),
            // Sin horas, el PHP comparaba días completos.
            "fecha_inicio" => {
                let inicio = texto("inicio_ocupacion")
                    .map_or_else(|| format!("{valor}T00:00"), str::to_owned);
                let fin = texto("fin_ocupacion").map_or_else(
                    || format!("{}T23:59:59", texto("fecha_fin").unwrap_or(valor)),
                    |fin| format!("{fin}:00"),
                );
                q.append_pair("inicio", &format!("{inicio}:00-06:00"));
                q.append_pair("fin", &format!("{fin}-06:00"))
            }
            "fecha_fin" | "inicio_ocupacion" | "fin_ocupacion" => continue,
            // Sin texto que buscar, `q` no se manda.
            "q" if valor.is_empty() => continue,
            "q" => q.append_pair("q", valor),
            "limit" => q.append_pair("limite", valor),
            _ => panic!("{id}: falta traducir {nombre}"),
        };
    }
    format!("/api/v2/{recurso}?{}", q.finish())
        .trim_end_matches('?')
        .to_owned()
}

/// Como `split_contact_values` de `obtener_directorio_monitoreo.php`.
fn partes(texto: &Value) -> Value {
    json!(
        texto
            .as_str()
            .unwrap()
            .split([',', ';', '/', '|', '\n'])
            .map(str::trim)
            .filter(|parte| !parte.is_empty())
            .collect::<Vec<_>>()
    )
}

fn contactos_de_bitacora(php: &Value) -> Value {
    let filas = php["data"].as_array().unwrap().iter().map(|fila| {
        let mut fila = fila.clone();
        fila["area"] = quitar(&mut fila, "departamento");
        for campo in ["cargo", "area", "acciones", "observaciones"] {
            fila[campo] = o_nulo(&fila[campo]);
        }
        fila
    });
    json!(filas.collect::<Vec<_>>())
}

fn contactos_del_planificador(php: &Value) -> Value {
    let mut filas: Vec<Value> = php["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|fila| {
            assert_eq!(fila[9], "TRUE");
            let cliente = match fila[0].as_str().unwrap() {
                "Transportes del Norte" => 1,
                "Logística Bajío" => 2,
                otro => panic!("cliente sin id: {otro}"),
            };
            json!({
                "id": fila[10], "cliente_id": cliente, "cliente": fila[0], "nombre": fila[1],
                "cargo": o_nulo(&fila[2]), "area": o_nulo(&fila[3]), "prioridad": fila[4],
                "telefonos": partes(&fila[5]), "correos": partes(&fila[6]),
                "acciones": o_nulo(&fila[7]), "observaciones": o_nulo(&fila[8]),
            })
        })
        .collect();
    // El PHP ordena por cliente; R38, por nombre e id.
    filas.sort_by_key(|fila| {
        (
            fila["nombre"].as_str().unwrap().to_owned(),
            fila["id"].as_i64(),
        )
    });
    json!(filas)
}

/// `(instrucciones, es_favorito, veces_usada sin la papelera)` de cada ruta
/// del escenario: el PHP no los daba, o contaba los tramos 17 y 18.
fn de_la_ruta(ruta: &Value) -> (Value, bool, Option<i64>) {
    match ruta["ruta"].as_str().unwrap() {
        "QRO-MTY" | "LEO-QRO" => (Value::Null, true, None),
        "MTY-QRO" => (json!("Retorno con tarimas vacías."), false, None),
        "CEL-IRA" => (json!("Entregar en andén 4."), false, None),
        "QRO-CEL" => (Value::Null, false, Some(2)),
        "LEO-AGS" => (Value::Null, false, Some(3)),
        _ => (Value::Null, false, None),
    }
}

fn rutas_frecuentes(php: &Value) -> Value {
    let filas: Vec<Value> = php["rutas"]
        .as_array()
        .unwrap()
        .iter()
        // Solo está en el tramo 16, en la papelera (R46).
        .filter(|ruta| ruta["ruta"] != "ZAC-LEO")
        .map(|php| {
            let mut ruta = php.clone();
            let (instrucciones, favorita, veces) = de_la_ruta(php);
            if let Some(veces) = veces {
                assert_eq!(ruta["veces_usada"], veces + 1, "un tramo en la papelera");
                ruta["veces_usada"] = json!(veces);
            }
            if ruta["id"] == 0 {
                ruta["id"] = Value::Null;
            }
            ruta["ultima_vez_usada"] = iso(&ruta["ultima_vez_usada"]);
            ruta["instrucciones"] = instrucciones;
            ruta["es_favorito"] = json!(favorita);
            ruta["es_ruta_frecuente"] = json!(ruta["veces_usada"].as_i64().unwrap() >= 5);
            ruta
        })
        .collect();
    json!({"total": filas.len(), "rutas": filas})
}

fn empalmes(php: &Value) -> Value {
    // El operador de la unidad, que el PHP no daba.
    let (operador_id, operador) = match php["unidad_id"].as_i64().unwrap() {
        2 => (Value::Null, "Luis Hernández Soto"),
        3 => (json!(2), "Carlos Ramírez Vega"),
        otra => panic!("unidad sin operador: {otra}"),
    };
    let filas: Vec<Value> = php["conflictos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            json!({
                "viaje_id": c["viaje_id"], "folio": c["folio"], "estado": c["estado"],
                "unidad_id": php["unidad_id"], "economico": c["economico"],
                "operador_id": operador_id, "operador": operador,
                "ocupacion_inicio": iso(&c["ocupacion_inicio"]),
                "ocupacion_fin": iso(&c["ocupacion_fin"]),
                "motivo": "unidad", "estimada": false,
            })
        })
        .collect();
    assert_eq!(php["tiene_conflicto"], !filas.is_empty());
    json!({"empalmes": filas})
}

/// El estado y el cuerpo que debe dar la ruta nueva; en un error, su código.
fn esperado(id: &str, f: &Value) -> (u16, Value) {
    let php = &f["respuesta"]["cuerpo"];
    let estado = f["respuesta"]["estado"].as_u64().unwrap();
    match (f["solicitud"]["usuario"].as_str(), id) {
        (None, _) => {
            assert_eq!(estado, 401);
            return codigo(401, "sin_sesion");
        }
        (Some("lector-sin-clientes"), _) => return codigo(403, "sin_acceso"),
        // Decisión 9: el portal no usa estos números.
        (Some("lector-un-cliente" | "editor-un-cliente"), NUMEROS) => {
            return codigo(403, "sin_permiso");
        }
        _ => {}
    }
    let cuerpo = match (id, estado) {
        (DIRECTORIO, 200) => json!({"contactos": contactos_de_bitacora(php)}),
        (LEER_DIRECTORIO, 200) => json!({"contactos": contactos_del_planificador(php)}),
        (NUMEROS, 200) => {
            let filas: Vec<Value> = php["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|fila| {
                    // `strtoupper` del PHP no pasa a mayúsculas los acentos.
                    let mayusculas = |campo: &str| fila[campo].as_str().unwrap().to_uppercase();
                    json!({
                        "estado": mayusculas("estado"), "municipio": mayusculas("municipio"),
                        "telefono": fila["tel"],
                    })
                })
                .collect();
            json!({"numeros": filas})
        }
        (RUTAS, 200) => rutas_frecuentes(php),
        (CONFLICTOS, 200) => empalmes(php),
        (OPERADORES, 200) => {
            let mut cuerpo = json!({"operadores": php["operadores"], "total": php["total"]});
            for operador in cuerpo["operadores"].as_array_mut().unwrap() {
                for campo in ["created_at", "updated_at"] {
                    operador[campo] = iso(&operador[campo]);
                }
            }
            cuerpo
        }
        // R3: un cliente ajeno da la lista vacía, y una unidad ajena, 404.
        (CONFLICTOS, 403) => return codigo(404, "no_encontrado"),
        (RUTAS, 403) => json!({"rutas": [], "total": 0}),
        (OPERADORES, 403) => json!({"operadores": [], "total": 0}),
        _ => panic!("Falta transformar {id} con {estado}"),
    };
    (200, cuerpo)
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r44_cada_fotografia_de_lectura_con_su_mapeo(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    let inventario = inventario::leer();
    let mut comparados = 0;
    for id in [
        DIRECTORIO,
        NUMEROS,
        LEER_DIRECTORIO,
        CONFLICTOS,
        RUTAS,
        OPERADORES,
    ] {
        let lista = casos("endpoints", id);
        assert_eq!(
            lista.len().to_string(),
            inventario.fila(id).unwrap().fotografias,
            "{id}"
        );
        for caso in lista {
            let nombre = caso["caso"].as_str().unwrap();
            let f = foto("paridad", id, nombre);
            let url = ruta(id, &caso["consulta"]);
            let contexto = format!("{id} / {nombre} → {url}");
            let token = usuario(&caso["usuario"]).map(|u| api.token_de(u, u == ADMIN));
            let respuesta = api.pedir(Method::GET, &url, token.as_deref()).await;
            let (estado, mut cuerpo) = esperado(id, &f);
            assert_eq!(respuesta.estado, estado, "{contexto}: {}", respuesta.texto);
            let mut real = respuesta.json();
            if estado == 200 {
                for campo in ["contactos", "operadores"] {
                    if real.get(campo).is_some() {
                        sin_version(&mut real[campo]);
                    }
                }
                for libre in f["orden_libre"].as_array().unwrap() {
                    let campo = match libre.as_str().unwrap() {
                        "$.rutas" => "rutas",
                        "$.conflictos" => "empalmes",
                        otro => panic!("{contexto}: orden libre sin mapeo: {otro}"),
                    };
                    sin_orden(&mut real[campo]);
                    sin_orden(&mut cuerpo[campo]);
                }
                assert_eq!(real, cuerpo, "{contexto}");
            } else {
                assert_eq!(real["error"]["code"], cuerpo, "{contexto}");
            }
            comparados += 1;
        }
    }
    assert_eq!(comparados, 36);
}

// ── Escrituras (R45) ────────────────────────────────────────────────────────

/// Las filas de `tabla` como las guarda la fotografía: booleanos como 0 y 1,
/// y las horas sin zona en `-06:00`.
async fn filas(pool: &PgPool, tabla: &str) -> Value {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL TIME ZONE 'America/Mexico_City'")
        .execute(&mut *tx)
        .await
        .unwrap();
    let textos: Vec<String> = sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT to_jsonb(t)::text FROM {tabla} t ORDER BY id"
    )))
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    let filas = textos.iter().map(|texto| {
        let mut fila: Map<String, Value> = serde_json::from_str(texto).unwrap();
        for valor in fila.values_mut() {
            if let Some(bandera) = valor.as_bool() {
                *valor = json!(i64::from(bandera));
            } else if let Some(texto) = valor.as_str()
                && texto.len() >= 25
                && texto.as_bytes()[10] == b'T'
                && let Some(hora) = texto.strip_suffix("-06:00")
            {
                *valor = json!(hora.replacen('T', " ", 1));
            }
        }
        Value::Object(fila)
    });
    json!(filas.collect::<Vec<_>>())
}

/// La base antes de la operación y la fotografía con que se compara.
struct Escritura {
    api: Api,
    pool: PgPool,
    foto: Value,
    antes: Map<String, Value>,
}

impl Escritura {
    /// Importa el escenario, enciende la escritura y comprueba que parte de las
    /// mismas filas que el PHP.
    async fn nueva(pool: PgPool, id: &str, caso: &str) -> Self {
        let foto = foto("escrituras", id, caso);
        let api = preparar(&pool).await;
        let mut antes = Map::new();
        for (tabla, grabadas) in foto["antes"].as_object().unwrap() {
            let reales = filas(&pool, tabla).await;
            assert_eq!(
                solo_columnas(&reales, grabadas),
                *grabadas,
                "antes: {tabla}"
            );
            antes.insert(tabla.clone(), reales);
        }
        Self {
            api,
            pool,
            foto,
            antes,
        }
    }

    fn cuerpo(&self) -> &Value {
        &self.foto["solicitud"]["cuerpo"]
    }

    async fn version(&self, lista: &str, id: i64) -> String {
        let ruta = format!("/api/v2/{lista}?cliente=2");
        version(&con_id(&self.api.ok(&ruta, EDITOR_BAJIO).await[lista], id))
    }

    /// Manda la operación equivalente y espera `estado`.
    async fn mandar(&self, envio: Envio<'_>, estado: u16) -> Value {
        let ruta = format!("{} {}", envio.metodo, envio.ruta);
        let respuesta = mandar(&self.api, envio).await;
        assert_eq!(respuesta.estado, estado, "{ruta}: {}", respuesta.texto);
        if respuesta.texto.is_empty() {
            Value::Null
        } else {
            respuesta.json()
        }
    }

    /// Las filas finales de cada tabla son las del PHP con `correcciones`.
    async fn comparar(&self, correcciones: impl FnOnce(&mut Value)) {
        let mut esperadas = self.foto["despues"].clone();
        correcciones(&mut esperadas);
        for (tabla, esperadas) in esperadas.as_object().unwrap() {
            let mut reales = filas(&self.pool, tabla).await;
            let antes = &self.antes[tabla];
            for fila in reales.as_array_mut().unwrap() {
                // El reloj de PostgreSQL no está anclado: lo que se escribió en
                // esta prueba lleva la hora de las fotografías.
                let previa = antes
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|previa| previa["id"] == fila["id"]);
                for campo in ["created_at", "updated_at"] {
                    if fila.get(campo).is_some()
                        && previa.is_none_or(|previa| previa[campo] != fila[campo])
                    {
                        fila[campo] = json!(ANCLA);
                    }
                }
            }
            let distintas = diferencias(&solo_columnas(&reales, esperadas), esperadas);
            assert!(
                distintas.is_empty(),
                "filas finales de {tabla}:\n{}",
                distintas.join("\n")
            );
        }
    }

    /// La operación se rechaza y no cambia ninguna fila.
    async fn comparar_sin_cambios(&self) {
        let antes = self.foto["antes"].clone();
        self.comparar(|despues| *despues = antes).await;
    }
}

/// Las columnas de la fotografía: si falta una, falla. Las que PostgreSQL
/// agrega no se comparan. Donde la fotografía dice `<hora-php>`, la hora real
/// tiene que existir.
fn solo_columnas(reales: &Value, grabadas: &Value) -> Value {
    let Some(modelo) = grabadas.get(0).and_then(Value::as_object) else {
        return reales.clone();
    };
    let filas = reales.as_array().unwrap().iter().map(|fila| {
        let grabada = grabadas
            .as_array()
            .unwrap()
            .iter()
            .find(|grabada| grabada["id"] == fila["id"]);
        modelo
            .keys()
            .map(|columna| {
                let valor = fila
                    .get(columna)
                    .unwrap_or_else(|| panic!("falta la columna {columna}"));
                let hora_php = grabada.is_some_and(|grabada| grabada[columna] == "<hora-php>");
                let valor = if hora_php && valor.is_string() {
                    json!("<hora-php>")
                } else {
                    valor.clone()
                };
                (columna.clone(), valor)
            })
            .collect::<Map<_, _>>()
    });
    json!(filas.collect::<Vec<_>>())
}

/// Cada columna que no coincide, como `id.columna: real ≠ esperada`.
fn diferencias(reales: &Value, esperadas: &Value) -> Vec<String> {
    let por_id = |filas: &Value| -> BTreeMap<i64, Value> {
        let filas = filas.as_array().unwrap().iter();
        filas
            .map(|fila| (fila["id"].as_i64().unwrap(), fila.clone()))
            .collect()
    };
    let (reales, esperadas) = (por_id(reales), por_id(esperadas));
    let ids: BTreeSet<_> = reales.keys().chain(esperadas.keys()).collect();
    let mut distintas = Vec::new();
    for id in ids {
        match (reales.get(id), esperadas.get(id)) {
            (Some(real), Some(esperada)) => {
                for (columna, valor) in esperada.as_object().unwrap() {
                    if real[columna] != *valor {
                        distintas.push(format!("{id}.{columna}: {} ≠ {valor}", real[columna]));
                    }
                }
            }
            (Some(real), None) => distintas.push(format!("{id}: sobra {real}")),
            (_, esperada) => distintas.push(format!("{id}: falta {esperada:?}")),
        }
    }
    distintas
}

/// La fila con ese id, para corregirla.
fn fila(tabla: &mut Value, id: i64) -> &mut Value {
    tabla
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|fila| fila["id"] == id)
        .unwrap_or_else(|| panic!("falta la fila {id}"))
}

/// Cada campo del PHP está igual en la respuesta nueva.
fn contiene(real: &Value, php: &Value) {
    for (campo, valor) in php.as_object().unwrap() {
        assert_eq!(real[campo], *valor, "{campo}");
    }
}

const CREAR_OPERADOR: &str = "POST planificador:src/api/viajes.php?action=crear_operador";
const ACTUALIZAR_OPERADOR: &str = "PUT planificador:src/api/viajes.php?action=actualizar_operador";
const ELIMINAR_OPERADOR: &str = "DELETE planificador:src/api/viajes.php?action=eliminar_operador";
const ACTUALIZAR_UNIDAD: &str = "PUT planificador:src/api/viajes.php?action=actualizar_unidad";
const OCULTAR_RUTA: &str = "DELETE planificador:src/api/viajes.php?action=ocultar_ruta_historial";
const GUARDAR_CONTACTOS: &str =
    "POST planificador:src/api/planificador.php?action=write#tipo=directorio_monitoreo";
const ELIMINAR_CONTACTO: &str = "POST planificador:src/api/planificador.php?action=delete_contact";

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_crear_un_operador(pool: PgPool) {
    let e = Escritura::nueva(pool, CREAR_OPERADOR, "editor").await;
    let r = e
        .mandar(Envio::alta("operadores", e.cuerpo().clone()), 201)
        .await;
    contiene(&r["operador"], &e.foto["respuesta"]["cuerpo"]["operador"]);
    e.comparar(|_| {}).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_crear_un_operador_repetido(pool: PgPool) {
    let e = Escritura::nueva(pool, CREAR_OPERADOR, "editor-repetido").await;
    assert_eq!(e.foto["respuesta"]["estado"], 409);
    let r = e
        .mandar(Envio::alta("operadores", e.cuerpo().clone()), 409)
        .await;
    assert_eq!(r["error"]["code"], "operador_repetido");
    e.comparar(|_| {}).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_cambiar_un_operador_renombra_sus_unidades(pool: PgPool) {
    let e = Escritura::nueva(pool, ACTUALIZAR_OPERADOR, "editor").await;
    let mut cuerpo = e.cuerpo().clone();
    assert_eq!(quitar(&mut cuerpo, "operador_id"), 2);
    let leida = e.version("operadores", 2).await;
    let r = e
        .mandar(Envio::cambio("operadores/2", &leida, cuerpo), 200)
        .await;
    contiene(&r["operador"], &e.foto["respuesta"]["cuerpo"]["operador"]);
    e.comparar(|despues| {
        // R33: el PHP dejaba el nombre anterior en LB-201.
        let unidad = fila(&mut despues["unidades"], 3);
        assert_eq!(unidad["operador"], "Carlos Ramírez Vega");
        unidad["operador"] = json!("Carlos Ramírez Vélez");
    })
    .await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_dar_de_baja_un_operador_asignado_responde_409(pool: PgPool) {
    let e = Escritura::nueva(pool, ELIMINAR_OPERADOR, "editor").await;
    assert_eq!(e.cuerpo()["operador_id"], 3);
    let leida = e.version("operadores", 3).await;
    let r = e.mandar(Envio::baja("operadores/3", &leida), 409).await;
    assert_eq!(r["error"]["code"], "operador_asignado");
    e.comparar_sin_cambios().await;

    // Sin unidad, la baja deja la misma fila que el PHP.
    sqlx::query("UPDATE unidades SET operador_id = NULL WHERE id = 4")
        .execute(&e.pool)
        .await
        .unwrap();
    e.mandar(Envio::baja("operadores/3", &leida), 204).await;
    e.comparar(|despues| {
        fila(&mut despues["unidades"], 4)["operador_id"] = Value::Null;
    })
    .await;
}

/// `economico_nuevo` pasa a `economico`, y la unidad va en la ruta.
fn cambio_de_unidad(e: &Escritura) -> (i64, Value) {
    let mut cuerpo = e.cuerpo().clone();
    let id = quitar(&mut cuerpo, "unidad_id").as_i64().unwrap();
    if cuerpo.get("economico_nuevo").is_some() {
        cuerpo["economico"] = quitar(&mut cuerpo, "economico_nuevo");
    }
    (id, cuerpo)
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_cambiar_una_unidad(pool: PgPool) {
    let e = Escritura::nueva(pool, ACTUALIZAR_UNIDAD, "editor").await;
    let (id, cuerpo) = cambio_de_unidad(&e);
    let leida = e.version("unidades", id).await;
    let ruta = format!("unidades/{id}");
    let r = e.mandar(Envio::cambio(&ruta, &leida, cuerpo), 200).await;
    let mut php = e.foto["respuesta"]["cuerpo"]["unidad"].clone();
    assert_eq!(quitar(&mut php, "cliente_id"), 2);
    contiene(&r["unidad"], &php);
    e.comparar(|_| {}).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_asignar_un_operador_con_un_viaje_a_la_misma_hora(pool: PgPool) {
    let e = Escritura::nueva(pool, ACTUALIZAR_UNIDAD, "editor-operador").await;
    let (id, cuerpo) = cambio_de_unidad(&e);
    assert_eq!((id, &cuerpo), (4, &json!({"operador_id": 2})));
    // El viaje 5 de LB-201 y el 6 de LB-202 comparten la noche.
    let leida = e.version("unidades", id).await;
    let envio = Envio::cambio("unidades/4", &leida, cuerpo.clone());
    let r = e.mandar(envio, 409).await;
    assert_eq!(r["error"]["code"], "empalme");
    e.comparar_sin_cambios().await;

    // Sin ese empalme deja la misma fila que el PHP.
    sqlx::query("UPDATE viajes SET estado = 'completado' WHERE id = 5")
        .execute(&e.pool)
        .await
        .unwrap();
    let r = e
        .mandar(Envio::cambio("unidades/4", &leida, cuerpo), 200)
        .await;
    let mut php = e.foto["respuesta"]["cuerpo"]["unidad"].clone();
    quitar(&mut php, "cliente_id");
    contiene(&r["unidad"], &php);
    e.comparar(|_| {}).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_el_economico_de_una_unidad_dada_de_baja_es_409_y_no_500(pool: PgPool) {
    let e = Escritura::nueva(pool, ACTUALIZAR_UNIDAD, "editor-economico-de-una-baja").await;
    assert_eq!(e.foto["respuesta"]["estado"], 500);
    let (id, cuerpo) = cambio_de_unidad(&e);
    let leida = e.version("unidades", id).await;
    let ruta = format!("unidades/{id}");
    let r = e.mandar(Envio::cambio(&ruta, &leida, cuerpo), 409).await;
    assert_eq!(r["error"]["code"], "unidad_repetida");
    // R6: nada del error de la base.
    let texto = r.to_string();
    for dato in ["Duplicate", "uq_unidades", "LB-209"] {
        assert!(!texto.contains(dato), "{texto}");
    }
    e.comparar(|_| {}).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_una_unidad_dada_de_baja_no_se_cambia(pool: PgPool) {
    let e = Escritura::nueva(pool, ACTUALIZAR_UNIDAD, "editor-unidad-dada-de-baja").await;
    let (id, cuerpo) = cambio_de_unidad(&e);
    let ruta = format!("unidades/{id}");
    let r = e
        .mandar(Envio::cambio(&ruta, "cualquiera", cuerpo), 404)
        .await;
    assert_eq!(r["error"]["code"], "no_encontrado");
    e.comparar_sin_cambios().await;
}

/// Los cuatro campos de la ruta del escenario con ese id del catálogo.
fn lugares(e: &Escritura) -> Value {
    let cuerpo = e.cuerpo();
    let ruta = match cuerpo["id"].as_i64() {
        Some(id) => con_id(&e.foto["antes"]["tramos_catalogo"], id),
        None => cuerpo.clone(),
    };
    json!({
        "cliente_id": 2, "origen": ruta["origen"], "lugar_carga": ruta["lugar_carga"],
        "destino": ruta["destino"],
    })
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_ocultar_una_ruta_del_catalogo(pool: PgPool) {
    let e = Escritura::nueva(pool, OCULTAR_RUTA, "editor").await;
    e.mandar(Envio::alta("rutas-frecuentes/ocultar", lugares(&e)), 204)
        .await;
    e.comparar(|_| {}).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_ocultar_una_ruta_ya_oculta(pool: PgPool) {
    let e = Escritura::nueva(pool, OCULTAR_RUTA, "editor-ya-oculta").await;
    e.mandar(Envio::alta("rutas-frecuentes/ocultar", lugares(&e)), 204)
        .await;
    e.comparar(|_| {}).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_ocultar_una_ruta_del_historial_la_guarda_con_su_firma(pool: PgPool) {
    let e = Escritura::nueva(pool, OCULTAR_RUTA, "editor-del-historial").await;
    let envio = Envio::alta("rutas-frecuentes/ocultar", lugares(&e));
    e.mandar(envio, 204).await;
    e.comparar(|despues| {
        let ruta = fila(&mut despues["tramos_catalogo"], 5);
        assert_eq!(ruta["firma_ruta"], Value::Null);
        ruta["firma_ruta"] = json!("patio león|planta silao|almacén aguascalientes");
        ruta["etiqueta"] = json!("Patio León → Almacén Aguascalientes");
        ruta["origen_tipo"] = json!("historial");
        // Se oculta la firma, no el nombre corto de la ruta.
        ruta["ruta"] = Value::Null;
    })
    .await;
    // Y sí deja de salir: el PHP la volvía a mostrar.
    let rutas = e
        .api
        .ok("/api/v2/rutas-frecuentes?cliente=2", EDITOR_BAJIO)
        .await;
    assert!(
        rutas["rutas"]
            .as_array()
            .unwrap()
            .iter()
            .all(|ruta| ruta["ruta"] != "LEO-AGS")
    );
}

/// La fila de `write` como cuerpo de la ruta nueva: los vacíos no se mandan.
fn contacto(fila: &Value) -> Value {
    let mut cuerpo = json!({"telefonos": partes(&fila[5]), "correos": partes(&fila[6])});
    for (i, campo) in [
        (1, "nombre"),
        (2, "cargo"),
        (3, "area"),
        (4, "prioridad"),
        (7, "acciones"),
        (8, "observaciones"),
    ] {
        if fila[i] != "" {
            cuerpo[campo] = fila[i].clone();
        }
    }
    cuerpo
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_crear_un_contacto(pool: PgPool) {
    let e = Escritura::nueva(pool, GUARDAR_CONTACTOS, "editor-alta").await;
    let mut cuerpo = contacto(&e.cuerpo()["rows"][0]);
    cuerpo["cliente_id"] = json!(2);
    let r = e.mandar(Envio::alta("contactos", cuerpo), 201).await;
    assert_eq!(r["contacto"]["correos"], json!(["sofia.luna@example.com"]));
    e.comparar(|despues| {
        let nuevo = fila(&mut despues["directorio_monitoreo"], 5);
        // Uno por línea, y sin la llave con que el PHP duplicaba.
        nuevo["telefonos"] = json!("4775550001\n4775550002");
        nuevo["legacy_key"] = Value::Null;
    })
    .await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_cambiar_un_contacto_no_lo_duplica(pool: PgPool) {
    let e = Escritura::nueva(pool, GUARDAR_CONTACTOS, "editor-cambio").await;
    // Roberto García es el 2: el PHP no lo encontraba y creaba el 5.
    let leida = e.version("contactos", 2).await;
    let envio = Envio::cambio("contactos/2", &leida, contacto(&e.cuerpo()["rows"][0]));
    let r = e.mandar(envio, 200).await;
    assert_eq!(r["contacto"]["cargo"], "Gerente de almacén");
    e.comparar(|despues| {
        let contactos = &mut despues["directorio_monitoreo"];
        contactos
            .as_array_mut()
            .unwrap()
            .retain(|contacto| contacto["id"] != 5);
        fila(contactos, 2)["cargo"] = json!("Gerente de almacén");
    })
    .await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_un_lector_no_escribe_contactos(pool: PgPool) {
    let e = Escritura::nueva(pool, GUARDAR_CONTACTOS, "lector").await;
    assert_eq!(e.foto["respuesta"]["estado"], 200);
    let mut cuerpo = contacto(&e.cuerpo()["rows"][0]);
    cuerpo["cliente_id"] = json!(2);
    let r = e
        .mandar(Envio::alta("contactos", cuerpo).como(LECTOR_BAJIO), 403)
        .await;
    assert_eq!(r["error"]["code"], "sin_permiso");
    e.comparar_sin_cambios().await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_dar_de_baja_un_contacto(pool: PgPool) {
    let e = Escritura::nueva(pool, ELIMINAR_CONTACTO, "editor").await;
    let id = e.cuerpo()["id"].as_i64().unwrap();
    let leida = e.version("contactos", id).await;
    e.mandar(Envio::baja(&format!("contactos/{id}"), &leida), 204)
        .await;
    e.comparar(|_| {}).await;
}

// ── Viajes (R45) ────────────────────────────────────────────────────────────

const CREAR: &str = "POST planificador:src/api/viajes.php?action=crear";
const AGREGAR_TRAMO: &str = "POST planificador:src/api/viajes.php?action=agregar_tramo";
const CORREGIR: &str = "PUT planificador:src/api/viajes.php?action=actualizar_despacho";

const HORARIOS: [&str; 5] = [
    "salida_patio",
    "cita_carga",
    "salida_carga",
    "descarga_programada",
    "regreso_origen_programado",
];

/// Un tramo enviado al PHP, como lo pide la ruta nueva: los mismos campos, con
/// los horarios en `-06:00` y el regreso como booleano.
fn tramo_nuevo(php: &Value) -> Value {
    let mut tramo = php.clone();
    for campo in HORARIOS {
        if php.get(campo).is_some() {
            tramo[campo] = iso(&php[campo]);
        }
    }
    if php.get("requiere_regreso_origen").is_some() {
        tramo["requiere_regreso_origen"] = json!(php["requiere_regreso_origen"] == 1);
    }
    tramo
}

/// El cuerpo de `crear` sin los datos de la unidad: la fecha sale de los
/// tramos (R22) y la unidad va por su `id`.
fn viaje_nuevo(php: &Value, unidad: i64) -> Value {
    let tramos = php["tramos"].as_array().unwrap();
    json!({
        "cliente_id": php["cliente_id"], "folio": php["folio"], "unidad_id": unidad,
        "operador_id": php["operador_id"],
        "tramos": tramos.iter().map(tramo_nuevo).collect::<Vec<_>>(),
    })
}

/// El PHP daba de alta o reactivaba la unidad dentro de `crear`.
fn unidad_nueva(php: &Value) -> Value {
    let campos = [
        "cliente_id",
        "economico",
        "placas",
        "operador_id",
        "telefonos",
        "equipos",
    ];
    let presentes = campos
        .iter()
        .filter_map(|campo| Some(((*campo).to_owned(), php.get(campo)?.clone())));
    Value::Object(presentes.collect())
}

/// Cada campo del tramo del PHP está en el de la ruta nueva.
fn contiene_tramo(real: &Value, php: &Value) {
    for (campo, valor) in php.as_object().unwrap() {
        let valor = match campo.as_str() {
            // El reloj de PostgreSQL no está anclado.
            "created_at" | "updated_at" => continue,
            "requiere_regreso_origen" => json!(*valor == 1),
            campo if HORARIOS.contains(&campo) || campo.ends_with("_real") => iso(valor),
            _ => valor.clone(),
        };
        assert_eq!(real[campo], valor, "tramo: {campo}");
    }
}

fn contiene_viaje(real: &Value, php: &Value) {
    for (campo, valor) in php.as_object().unwrap() {
        match campo.as_str() {
            "created_at" | "updated_at" => {}
            // El cliente no lo recibe. La fila final sí se compara.
            "created_by_usuario_id" => assert!(real.get(campo).is_none()),
            "tramos" => {
                let (reales, php) = (
                    real["tramos"].as_array().unwrap(),
                    valor.as_array().unwrap(),
                );
                assert_eq!(reales.len(), php.len());
                for (real, php) in reales.iter().zip(php) {
                    contiene_tramo(real, php);
                }
            }
            _ => assert_eq!(real[campo], *valor, "viaje: {campo}"),
        }
    }
}

/// Lo que cambia a propósito en los despachos nuevos: sin `legacy_key`, con la
/// que el PHP pisaba despachos ajenos (R20).
fn sin_llave(despues: &mut Value, ids: &[i64]) {
    for id in ids {
        let despacho = fila(&mut despues["despachos"], *id);
        assert!(quitar(despacho, "legacy_key").is_string());
        despacho["legacy_key"] = Value::Null;
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_crear_un_viaje(pool: PgPool) {
    let e = Escritura::nueva(pool, CREAR, "editor").await;
    let r = e
        .mandar(Envio::alta("viajes", viaje_nuevo(e.cuerpo(), 3)), 201)
        .await;
    contiene_viaje(&r["viaje"], &e.foto["respuesta"]["cuerpo"]["viaje"]);
    e.comparar(|despues| {
        sin_llave(despues, &[22, 23]);
        // MariaDB gastaba un id del catálogo al actualizar la ruta del tramo 1.
        fila(&mut despues["tramos_catalogo"], 6)["id"] = json!(5);
    })
    .await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_crear_con_el_operador_de_otra_unidad(pool: PgPool) {
    let e = Escritura::nueva(pool, CREAR, "editor-operador-de-otra-unidad").await;
    let cuerpo = viaje_nuevo(e.cuerpo(), 4);
    // LB-202 ya tiene un viaje esta noche, a la hora del de Carlos en LB-201:
    // el PHP le cambiaba el operador sin revisarlo.
    let r = e.mandar(Envio::alta("viajes", cuerpo.clone()), 409).await;
    assert_eq!(r["error"]["code"], "empalme");
    e.comparar_sin_cambios().await;

    sqlx::query("UPDATE viajes SET estado = 'completado' WHERE id = 5")
        .execute(&e.pool)
        .await
        .unwrap();
    let r = e.mandar(Envio::alta("viajes", cuerpo), 201).await;
    contiene_viaje(&r["viaje"], &e.foto["respuesta"]["cuerpo"]["viaje"]);
    e.comparar(|despues| {
        sin_llave(despues, &[22]);
        let completado = fila(&mut despues["viajes"], 5);
        completado["estado"] = json!("completado");
        completado["updated_at"] = json!(ANCLA);
    })
    .await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_crear_con_una_unidad_nueva(pool: PgPool) {
    let e = Escritura::nueva(pool, CREAR, "editor-unidad-nueva").await;
    crear_con_su_unidad(&e, 6).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_crear_con_una_unidad_dada_de_baja(pool: PgPool) {
    let e = Escritura::nueva(pool, CREAR, "editor-unidad-dada-de-baja").await;
    crear_con_su_unidad(&e, 5).await;
}

/// Alta de la unidad y después la del viaje: lo que el PHP hacía en una.
async fn crear_con_su_unidad(e: &Escritura, id: i64) {
    let r = e
        .mandar(Envio::alta("unidades", unidad_nueva(e.cuerpo())), 201)
        .await;
    assert_eq!(r["unidad"]["id"], id);
    let r = e
        .mandar(Envio::alta("viajes", viaje_nuevo(e.cuerpo(), id)), 201)
        .await;
    contiene_viaje(&r["viaje"], &e.foto["respuesta"]["cuerpo"]["viaje"]);
    e.comparar(|despues| sin_llave(despues, &[22])).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_crear_con_un_folio_repetido_responde_409(pool: PgPool) {
    let e = Escritura::nueva(pool, CREAR, "editor-folio-repetido").await;
    assert_eq!(e.foto["respuesta"]["estado"], 201);
    let r = e
        .mandar(Envio::alta("viajes", viaje_nuevo(e.cuerpo(), 3)), 409)
        .await;
    assert_eq!(r["error"]["code"], "folio_repetido");
    e.comparar_sin_cambios().await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_un_lector_no_crea_viajes(pool: PgPool) {
    let e = Escritura::nueva(pool, CREAR, "lector").await;
    let envio = Envio::alta("viajes", viaje_nuevo(e.cuerpo(), 3)).como(LECTOR_BAJIO);
    let r = e.mandar(envio, 403).await;
    assert_eq!(r["error"]["code"], "sin_permiso");
    e.comparar(|_| {}).await;
}

async fn version_del_viaje(api: &Api, id: i64) -> String {
    version(&api.ok(&format!("/api/v2/viajes/{id}"), EDITOR_BAJIO).await["viaje"])
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_agregar_un_tramo_no_reactiva_su_ruta(pool: PgPool) {
    let e = Escritura::nueva(pool, AGREGAR_TRAMO, "editor").await;
    assert_eq!(e.cuerpo()["viaje_id"], 6);
    let leida = version_del_viaje(&e.api, 6).await;
    let envio = Envio {
        version: Some(&leida),
        ..Envio::alta("viajes/6/tramos", tramo_nuevo(&e.cuerpo()["tramo"]))
    };
    let r = e.mandar(envio, 201).await;
    contiene_tramo(
        &con_id(&r["viaje"]["tramos"], 22),
        &e.foto["respuesta"]["cuerpo"]["tramo"],
    );
    e.comparar(|despues| {
        sin_llave(despues, &[22]);
        // R20: la fecha del despacho es la de su salida, no la del viaje.
        let despacho = fila(&mut despues["despachos"], 22);
        assert_eq!(despacho["fecha_programada"], "2026-12-11");
        despacho["fecha_programada"] = json!("2030-03-05");
        // R21: la ruta AGS-LEO que el cliente ocultó sigue oculta.
        let ruta = fila(&mut despues["tramos_catalogo"], 3);
        assert_eq!(ruta["activo"], 1);
        ruta["activo"] = json!(0);
        ruta["instrucciones"] = Value::Null;
    })
    .await;
}

/// El cuerpo de `actualizar_despacho`: el despacho 14 es el del tramo 14.
fn correccion(php: &Value) -> Value {
    let mut tramo = php.clone();
    let id = quitar(&mut tramo, "despacho_id");
    assert_eq!(id, 14);
    if tramo.get("folio").is_some() {
        return json!({"folio": tramo["folio"]});
    }
    let mut tramo = tramo_nuevo(&tramo);
    tramo["id"] = id;
    json!({"tramos": [tramo]})
}

/// `despacho` del PHP, en el tramo de la ruta nueva.
fn contiene_despacho(viaje: &Value, php: &Value) {
    assert_eq!(viaje["folio"], php["folio"]);
    let tramo = con_id(&viaje["tramos"], 14);
    assert_eq!(tramo["despacho_id"], php["id"]);
    for (campo, nuevo) in [
        ("tramo_numero", "tramo_numero"),
        ("ruta", "ruta"),
        ("origen", "origen"),
        ("lugar_carga", "lugar_carga"),
        ("destino", "destino"),
        ("instrucciones", "instrucciones"),
    ] {
        assert_eq!(tramo[nuevo], php[campo], "{campo}");
    }
    for (campo, nuevo) in [
        ("salida_patio_programada", "salida_patio"),
        ("cita_carga", "cita_carga"),
        ("salida_carga_programada", "salida_carga"),
        ("descarga_programada", "descarga_programada"),
    ] {
        assert_eq!(tramo[nuevo], iso(&php[campo]), "{campo}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_corregir_un_tramo_el_dia_de_captura(pool: PgPool) {
    let e = Escritura::nueva(pool, CORREGIR, "editor").await;
    let leida = version_del_viaje(&e.api, 6).await;
    let r = e
        .mandar(
            Envio::cambio("viajes/6", &leida, correccion(e.cuerpo())),
            200,
        )
        .await;
    contiene_despacho(&r["viaje"], &e.foto["respuesta"]["cuerpo"]["despacho"]);
    e.comparar(|despues| {
        // R25: la ruta corregida también queda en el catálogo, como al crear.
        // El PHP solo la guardaba en `crear` y `agregar_tramo`.
        let catalogo = despues["tramos_catalogo"].as_array_mut().unwrap();
        let mut ruta = catalogo[0].clone();
        for (campo, valor) in [
            ("id", json!(5)),
            ("cliente_id", json!(2)),
            ("etiqueta", json!("Patio León → Bodega Calvillo")),
            ("ruta", json!("LEO-AGS")),
            ("origen", json!("Patio León")),
            ("lugar_carga", json!("Planta Silao")),
            ("destino", json!("Bodega Calvillo")),
            (
                "firma_ruta",
                json!("patio león|planta silao|bodega calvillo"),
            ),
            ("instrucciones", json!("Llamar antes de llegar.")),
            ("duracion_estimada_horas", Value::Null),
            ("veces_usada", json!(0)),
            ("es_favorito", json!(0)),
            ("activo", json!(1)),
            ("created_at", json!(ANCLA)),
            ("updated_at", json!(ANCLA)),
            ("origen_tipo", json!("historial")),
            ("ultima_vez_usada", Value::Null),
        ] {
            assert!(ruta.get(campo).is_some(), "{campo}");
            ruta[campo] = valor;
        }
        catalogo.push(ruta);
    })
    .await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_corregir_el_folio_el_dia_de_captura(pool: PgPool) {
    let e = Escritura::nueva(pool, CORREGIR, "editor-folio").await;
    let leida = version_del_viaje(&e.api, 6).await;
    let r = e
        .mandar(
            Envio::cambio("viajes/6", &leida, correccion(e.cuerpo())),
            200,
        )
        .await;
    contiene_despacho(&r["viaje"], &e.foto["respuesta"]["cuerpo"]["despacho"]);
    e.comparar(|despues| {
        // El folio del despacho 15 también cambió: queda dicho quién y cuándo.
        // El PHP solo marcaba el despacho del cuerpo.
        let otro = fila(&mut despues["despachos"], 15);
        assert_eq!(otro["folio"], "LB-0299");
        otro["planificador_campos_editados"] = json!("[\"folio\"]");
        otro["planificador_editado_at"] = json!(ANCLA);
        otro["planificador_editado_por_usuario_id"] = json!(EDITOR_BAJIO);
    })
    .await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r45_r46_corregir_otro_dia_responde_409(pool: PgPool) {
    let e = Escritura::nueva(pool, CORREGIR, "editor-otro-dia").await;
    assert_eq!(e.foto["respuesta"]["estado"], 403);
    let leida = version_del_viaje(&e.api, 6).await;
    let manana = api_a_las(&e.pool, "2026-12-12T00:00:00-06:00").await;
    let respuesta = mandar(
        &manana,
        Envio::cambio("viajes/6", &leida, correccion(e.cuerpo())),
    )
    .await;
    assert_eq!(respuesta.estado, 409, "{}", respuesta.texto);
    assert_eq!(respuesta.error().0, "fuera_de_ventana");
    e.comparar(|_| {}).await;
}

/// Un caso nuevo en `casos.json` obliga a escribir aquí su prueba.
#[test]
fn r45_cada_escritura_grabada_del_portal_tiene_su_prueba() {
    let grabados = [
        (CREAR, 6),
        (AGREGAR_TRAMO, 1),
        (CORREGIR, 3),
        (CREAR_OPERADOR, 2),
        (ACTUALIZAR_OPERADOR, 1),
        (ELIMINAR_OPERADOR, 1),
        (ACTUALIZAR_UNIDAD, 4),
        (OCULTAR_RUTA, 3),
        (GUARDAR_CONTACTOS, 3),
        (ELIMINAR_CONTACTO, 1),
    ];
    for (id, cuantos) in grabados {
        assert_eq!(casos("escrituras", id).len(), cuantos, "{id}");
    }
}
