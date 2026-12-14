//! Prueba estática de `casos.json` y de las fotografías del PHP legacy, y del
//! escenario importable (specs/migracion-inventario-legacy, R17–R19, R21,
//! R22 y R24).
//!
//! R24 necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::importador::{correr_bien, filas};
use comun::maria::{self, BaseMaria};
use sqlx::PgPool;
use tracker_api::importador::Modo;

// ── R24: el escenario con la fecha ancla se importa ─────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_el_escenario_con_la_fecha_ancla_se_importa_completo(pool: PgPool) {
    let base = BaseMaria::en_fecha_ancla(maria::CON_ESCENARIO).await;
    // Los DATETIME se guardan en la hora de la sesión que cargó (-06:00).
    let en_ancla = "SELECT CAST(MIN(created_at) = '2026-12-11 12:00:00' \
                    AND MAX(created_at) = '2026-12-11 12:00:00' AS SIGNED) FROM usuarios";
    assert_eq!(
        base.numero(en_ancla).await,
        1,
        "el escenario no se cargó con el reloj en la fecha ancla"
    );
    correr_bien(Modo::Completo, &pool, &base).await;
    // Llegó el escenario, no solo el seed.
    for (tabla, esperadas) in [
        ("usuarios", 7),
        ("viajes", 11),
        ("viaje_tramos", 21),
        ("solicitudes_edicion_tramo", 9),
        ("informes_guardados", 4),
    ] {
        assert_eq!(filas(&pool, tabla).await, esperadas, "filas de {tabla}");
    }
}

// ── Lectura de casos.json y de las fotografías ──────────────────────────

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use comun::inventario::{self, FilaIndice, Inventario};
use comun::legacy;
use serde_json::Value;

fn paridad() -> PathBuf {
    inventario::raiz().join("api/tests/fixtures/paridad")
}

fn casos() -> Value {
    let ruta = paridad().join("casos.json");
    let texto = std::fs::read_to_string(&ruta)
        .unwrap_or_else(|e| panic!("no se pudo leer {}: {e}", ruta.display()));
    serde_json::from_str(&texto).unwrap()
}

/// Los endpoints de casos.json por ID.
fn endpoints_de_casos(casos: &Value) -> BTreeMap<String, Value> {
    casos["endpoints"]
        .as_array()
        .expect("casos.json sin «endpoints»")
        .iter()
        .map(|e| (e["id"].as_str().unwrap().to_owned(), e.clone()))
        .collect()
}

/// Las filas del índice que se fotografían (lecturas con número de casos).
fn con_fotografias(inventario: &Inventario) -> Vec<&FilaIndice> {
    inventario
        .indice
        .iter()
        .filter(|f| f.tipo != "escritura" && f.fotografias.parse::<u32>().is_ok())
        .collect()
}

fn carpeta_de(id: &str) -> PathBuf {
    paridad().join(inventario::id(id).unwrap().carpeta())
}

/// Fotografías (`<caso>.json`) de un endpoint, por caso.
fn fotografias_de(id: &str) -> BTreeMap<String, Value> {
    let Ok(entradas) = std::fs::read_dir(carpeta_de(id)) else {
        return BTreeMap::new();
    };
    entradas
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .map(|p| {
            let caso = p.file_stem().unwrap().to_string_lossy().into_owned();
            let texto = std::fs::read_to_string(&p).unwrap();
            let valor = serde_json::from_str(&texto)
                .unwrap_or_else(|e| panic!("{} no es JSON: {e}", p.display()));
            (caso, valor)
        })
        .collect()
}

/// Todos los `.json` de la carpeta de paridad, relativos a ella.
fn json_de_paridad() -> Vec<PathBuf> {
    fn recorrer(dir: &Path, base: &Path, salida: &mut Vec<PathBuf>) {
        let Ok(entradas) = std::fs::read_dir(dir) else {
            return;
        };
        for entrada in entradas.flatten() {
            let ruta = entrada.path();
            if ruta.is_dir() {
                recorrer(&ruta, base, salida);
            } else if ruta.extension().is_some_and(|e| e == "json") {
                salida.push(ruta.strip_prefix(base).unwrap().to_owned());
            }
        }
    }
    let mut salida = Vec::new();
    recorrer(&paridad(), &paridad(), &mut salida);
    salida.sort();
    salida
}

fn sin_problemas(requisito: &str, problemas: &[String]) {
    assert!(
        problemas.is_empty(),
        "{requisito}: {} problema(s):\n  - {}",
        problemas.len(),
        problemas.join("\n  - ")
    );
}

// ── R17: casos mínimos y una fotografía por caso ────────────────────────

/// ¿El endpoint pagina? Su Entrada nombra `offset`, `pagina` o `page`.
fn pagina(inventario: &Inventario, id: &str) -> bool {
    let entrada = inventario
        .detalle(id)
        .map(|d| d.campo("Entrada"))
        .unwrap_or("");
    ["`offset`", "`pagina`", "`page`"]
        .iter()
        .any(|p| entrada.contains(p))
}

fn problemas_r17(inventario: &Inventario, casos: &Value) -> Vec<String> {
    let mut problemas = Vec::new();
    let endpoints = endpoints_de_casos(casos);
    let usuarios = &casos["usuarios"];
    if usuarios["editor-un-cliente"]["login"] != "planificador" {
        problemas.push(
            "usuario editor-un-cliente: su token debe salir del login del Planificador".into(),
        );
    }
    let fotografiados: BTreeSet<&str> = con_fotografias(inventario)
        .iter()
        .map(|f| f.id.as_str())
        .collect();
    for id in endpoints.keys() {
        if !fotografiados.contains(id.as_str()) {
            problemas.push(format!(
                "{id}: está en casos.json y el índice no le da fotografías"
            ));
        }
    }
    for fila in inventario.indice.iter().filter(|f| f.tipo != "escritura") {
        if inventario::SIN_FOTOGRAFIAS.contains(&fila.fotografias.as_str()) {
            continue;
        }
        let Some(endpoint) = endpoints.get(&fila.id) else {
            problemas.push(format!("{}: lectura sin casos en casos.json", fila.id));
            continue;
        };
        if endpoint["tipo"] != fila.tipo.as_str() {
            problemas.push(format!(
                "{}: tipo {} en casos.json y {} en el índice",
                fila.id, endpoint["tipo"], fila.tipo
            ));
        }
        let lista = endpoint["casos"].as_array().cloned().unwrap_or_default();
        let por_nombre: BTreeMap<String, Value> = lista
            .iter()
            .map(|c| (c["caso"].as_str().unwrap_or("").to_owned(), c.clone()))
            .collect();
        let login = fila.sesion == "credenciales";
        let mut minimos: Vec<&str> = if login {
            vec![
                "admin",
                "lector-un-cliente",
                "editor-un-cliente",
                "clave-incorrecta",
                "usuario-inactivo",
            ]
        } else {
            vec![
                "sin-sesion",
                "admin",
                "lector-un-cliente",
                "editor-un-cliente",
            ]
        };
        if !login && (fila.filtro == "usuario_clientes" || fila.filtro == "parcial") {
            minimos.push("lector-sin-clientes");
        }
        for nombre in minimos {
            let Some(caso) = por_nombre.get(nombre) else {
                problemas.push(format!("{}: falta el caso {nombre}", fila.id));
                continue;
            };
            let esperado = if nombre == "sin-sesion" || login {
                Value::Null
            } else {
                Value::String(nombre.to_owned())
            };
            if caso["usuario"] != esperado {
                problemas.push(format!(
                    "{}: el caso {nombre} no usa al usuario {esperado}",
                    fila.id
                ));
            }
            if login && caso["credenciales"] != nombre {
                problemas.push(format!(
                    "{}: el caso {nombre} no manda sus credenciales",
                    fila.id
                ));
            }
        }
        if pagina(inventario, &fila.id) && !por_nombre.keys().any(|c| c.contains("pagina-2")) {
            problemas.push(format!(
                "{}: pagina y no tiene caso de segunda página",
                fila.id
            ));
        }
        if fila.fotografias != lista.len().to_string() {
            problemas.push(format!(
                "{}: Fotografías dice {} y casos.json tiene {} casos",
                fila.id,
                fila.fotografias,
                lista.len()
            ));
        }
        let fotos = fotografias_de(&fila.id);
        for nombre in por_nombre.keys() {
            if !fotos.contains_key(nombre) {
                problemas.push(format!(
                    "{}: falta la fotografía del caso {nombre}",
                    fila.id
                ));
            }
        }
        for nombre in fotos.keys() {
            if !por_nombre.contains_key(nombre) {
                problemas.push(format!(
                    "{}: la fotografía {nombre}.json no tiene caso",
                    fila.id
                ));
            }
        }
    }
    let carpetas: BTreeSet<PathBuf> = con_fotografias(inventario)
        .iter()
        .map(|f| PathBuf::from(inventario::id(&f.id).unwrap().carpeta()))
        .collect();
    for archivo in json_de_paridad() {
        let suelto = ["casos.json", "no-endpoints.json"]
            .iter()
            .any(|n| archivo == Path::new(n));
        let en_carpeta = archivo.parent().is_some_and(|p| carpetas.contains(p));
        if !suelto && !en_carpeta {
            problemas.push(format!("{}: fotografía sin endpoint", archivo.display()));
        }
    }
    problemas
}

#[test]
fn r17_cada_lectura_tiene_sus_casos_minimos_y_una_fotografia_por_caso() {
    sin_problemas("R17", &problemas_r17(&inventario::leer(), &casos()));
}

// ── R18: formato completo y huellas al día ──────────────────────────────

const ESCENARIO: &[(&str, &str)] = &[
    ("01_schema.sql", "legacy/bitacora/docker/db/01_schema.sql"),
    ("02_seed.sql", "legacy/bitacora/docker/db/02_seed.sql"),
    (
        "planificador.sql",
        "api/tests/fixtures/importador/planificador.sql",
    ),
    ("escenario.sql", "api/tests/fixtures/paridad/escenario.sql"),
];

fn sha256_de(ruta: &Path) -> String {
    legacy::sha256_hex(&std::fs::read(ruta).unwrap())
}

fn problemas_r18(id: &str, caso: &str, foto: &Value) -> Vec<String> {
    let mut problemas = Vec::new();
    let nombre = format!("{}/{caso}.json", inventario::id(id).unwrap().carpeta());
    let campos = [
        "/endpoint",
        "/caso",
        "/solicitud/metodo",
        "/solicitud/ruta",
        "/solicitud/consulta",
        "/solicitud/cuerpo",
        "/solicitud/usuario",
        "/respuesta/estado",
        "/respuesta/tipo_contenido",
        "/respuesta/cors",
        "/respuesta/cuerpo",
        "/respuesta/cuerpo_texto",
        "/normalizado",
        "/orden_libre",
        "/efectos",
        "/huellas/escenario",
        "/huellas/php",
    ];
    for campo in campos {
        if foto.pointer(campo).is_none() {
            problemas.push(format!("{nombre}: falta {campo}"));
        }
    }
    if foto["endpoint"] != id || foto["caso"] != caso {
        problemas.push(format!("{nombre}: endpoint o caso distinto al de su ruta"));
    }
    if foto.to_string().contains("Authorization") {
        problemas.push(format!("{nombre}: guarda el encabezado con el token"));
    }
    for (clave, ruta) in ESCENARIO {
        let actual = sha256_de(&inventario::raiz().join(ruta));
        if foto["huellas"]["escenario"][clave] != actual.as_str() {
            problemas.push(format!("{nombre}: la huella de {clave} no es la de hoy"));
        }
    }
    let archivo = inventario::id(id).unwrap().archivo();
    let texto = legacy::texto(&archivo).unwrap_or_default();
    let mut php: Vec<String> = vec![archivo.clone()];
    php.extend(legacy::inclusiones_directas(&archivo, &texto));
    for ruta in php {
        let actual = sha256_de(&legacy::legacy().join(&ruta));
        if foto["huellas"]["php"][&ruta] != actual.as_str() {
            problemas.push(format!(
                "{nombre}: la huella de {ruta} falta o no es la de hoy"
            ));
        }
    }
    problemas
}

#[test]
fn r18_cada_fotografia_esta_completa_y_al_dia() {
    let inventario = inventario::leer();
    let mut problemas = Vec::new();
    let mut vistas = 0;
    for fila in con_fotografias(&inventario) {
        for (caso, foto) in fotografias_de(&fila.id) {
            vistas += 1;
            problemas.extend(problemas_r18(&fila.id, &caso, &foto));
        }
    }
    assert!(vistas > 0, "no hay fotografías en {}", paridad().display());
    sin_problemas("R18", &problemas);
}

#[test]
fn r18_una_fotografia_vieja_o_incompleta_se_nombra() {
    let id = "GET bitacora:health.php";
    let foto = serde_json::json!({
        "endpoint": id,
        "caso": "admin",
        "solicitud": { "metodo": "GET", "ruta": "/health.php", "consulta": {}, "cuerpo": null,
                       "usuario": "admin" },
        "respuesta": { "estado": 200, "tipo_contenido": null, "cors": null, "cuerpo": null },
        "normalizado": [], "orden_libre": [], "efectos": [],
        "huellas": { "escenario": { "01_schema.sql": "0" }, "php": {} }
    });
    let problemas = problemas_r18(id, "admin", &foto);
    for esperado in [
        "bitacora/health/GET/admin.json: falta /respuesta/cuerpo_texto",
        "bitacora/health/GET/admin.json: la huella de 01_schema.sql no es la de hoy",
        "bitacora/health/GET/admin.json: la huella de escenario.sql no es la de hoy",
        "bitacora/health/GET/admin.json: la huella de bitacora/health.php falta",
    ] {
        assert!(
            problemas.iter().any(|p| p.starts_with(esperado)),
            "falta «{esperado}» en {problemas:#?}"
        );
    }
}

// ── R19: los reemplazos quedan anotados ─────────────────────────────────

/// Rutas JSON (`$.a[0].b`) de los valores de texto iguales a `marca`.
fn rutas_con(valor: &Value, ruta: &str, marca: &str, salida: &mut Vec<String>) {
    match valor {
        Value::String(texto) if texto.contains(marca) => salida.push(ruta.to_owned()),
        Value::Array(lista) => {
            for (i, v) in lista.iter().enumerate() {
                rutas_con(v, &format!("{ruta}[{i}]"), marca, salida);
            }
        }
        Value::Object(mapa) => {
            for (clave, v) in mapa {
                rutas_con(v, &format!("{ruta}.{clave}"), marca, salida);
            }
        }
        _ => {}
    }
}

fn problemas_r19(nombre: &str, foto: &Value) -> Vec<String> {
    let mut problemas = Vec::new();
    let anotadas: BTreeSet<(String, String)> = foto["normalizado"]
        .as_array()
        .map(|lista| {
            lista
                .iter()
                .map(|n| {
                    (
                        n["ruta"].as_str().unwrap_or("").to_owned(),
                        n["regla"].as_str().unwrap_or("").to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    for (marca, regla) in [
        ("<token>", "token"),
        ("<hora-php>", "hora-php"),
        ("<normalizado>", "declarada"),
    ] {
        let mut rutas = Vec::new();
        rutas_con(&foto["respuesta"]["cuerpo"], "$", marca, &mut rutas);
        if foto["respuesta"]["cuerpo_texto"]
            .as_str()
            .is_some_and(|t| t.contains(marca))
        {
            rutas.push("$".to_owned());
        }
        for ruta in rutas {
            if !anotadas.contains(&(ruta.clone(), regla.to_owned())) {
                problemas.push(format!("{nombre}: {ruta} tiene {marca} sin anotar"));
            }
        }
    }
    for (ruta, regla) in &anotadas {
        if !["token", "hora-php", "bom", "declarada"].contains(&regla.as_str()) {
            problemas.push(format!(
                "{nombre}: regla «{regla}» en {ruta} fuera de las de R19"
            ));
        }
    }
    problemas
}

#[test]
fn r19_las_fotografias_anotan_cada_reemplazo_y_los_logins_no_guardan_tokens() {
    let inventario = inventario::leer();
    let mut problemas = Vec::new();
    let mut vistas = 0;
    for fila in con_fotografias(&inventario) {
        for (caso, foto) in fotografias_de(&fila.id) {
            vistas += 1;
            let nombre = format!(
                "{}/{caso}.json",
                inventario::id(&fila.id).unwrap().carpeta()
            );
            problemas.extend(problemas_r19(&nombre, &foto));
            let estado = foto["respuesta"]["estado"].as_u64().unwrap_or(0);
            if fila.sesion == "credenciales"
                && estado == 200
                && !foto.to_string().contains("<token>")
            {
                problemas.push(format!("{nombre}: un login con 200 sin \"<token>\""));
            }
        }
    }
    assert!(vistas > 0, "no hay fotografías en {}", paridad().display());
    sin_problemas("R19", &problemas);
}

// ── R21: sesión, roles y CORS del inventario contra lo que respondió ────

fn rechazado(foto: &Value) -> bool {
    matches!(foto["respuesta"]["estado"].as_u64(), Some(401 | 403))
}

fn problemas_r21(fila: &FilaIndice, fotos: &BTreeMap<String, Value>) -> Vec<String> {
    let mut problemas = Vec::new();
    let id = &fila.id;
    if let Some(foto) = fotos.get("sin-sesion") {
        let marcado = inventario::tiene_marca(fila, "sin-sesion");
        if marcado == rechazado(foto) {
            let estado = &foto["respuesta"]["estado"];
            problemas.push(format!(
                "{id}: sin-sesion respondió {estado} y la marca sin-sesion {}",
                if marcado { "está" } else { "no está" }
            ));
        }
    }
    let roles = inventario::roles(&fila.roles).unwrap_or_default();
    for (caso, rol) in [
        ("admin", "admin"),
        ("lector-un-cliente", "lector"),
        ("editor-un-cliente", "editor"),
    ] {
        let Some(foto) = fotos.get(caso) else {
            continue;
        };
        let tiene = roles.iter().any(|r| r == rol);
        if tiene == rechazado(foto) {
            let estado = &foto["respuesta"]["estado"];
            problemas.push(format!(
                "{id}: el caso {caso} respondió {estado} y Roles {} a {rol}",
                if tiene { "incluye" } else { "no incluye" }
            ));
        }
    }
    let marcado = inventario::tiene_marca(fila, "cors-abierto");
    for (caso, foto) in fotos {
        if (foto["respuesta"]["cors"] == "*") != marcado {
            problemas.push(format!(
                "{id}: el caso {caso} trae Access-Control-Allow-Origin {} y la marca \
                 cors-abierto {}",
                foto["respuesta"]["cors"],
                if marcado { "está" } else { "no está" }
            ));
        }
    }
    problemas
}

#[test]
fn r21_sesion_roles_y_cors_coinciden_con_lo_que_respondio_el_php() {
    let inventario = inventario::leer();
    let mut problemas = Vec::new();
    let mut vistas = 0;
    for fila in con_fotografias(&inventario) {
        let fotos = fotografias_de(&fila.id);
        vistas += fotos.len();
        problemas.extend(problemas_r21(fila, &fotos));
    }
    assert!(vistas > 0, "no hay fotografías en {}", paridad().display());
    sin_problemas("R21", &problemas);
}

fn foto(estado: u64, cors: Value) -> Value {
    let respuesta = serde_json::json!({ "estado": estado, "cors": cors });
    serde_json::json!({ "respuesta": respuesta })
}

#[test]
fn r21_un_inventario_que_no_coincide_se_nombra() {
    let texto = "\
## Índice

| ID | Métodos | Tipo | Sesión | Roles | Filtro por cliente | Marcas | Feature | Fotos |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `GET bitacora:x.php` | GET | lectura | requerida | admin, lector | no-aplica | \
⚠️ cors-abierto | x | 3 |
";
    let inventario = inventario::desde_texto(texto);
    let fotos = BTreeMap::from([
        ("sin-sesion".to_owned(), foto(200, "*".into())),
        ("lector-un-cliente".to_owned(), foto(403, "*".into())),
        ("editor-un-cliente".to_owned(), foto(200, Value::Null)),
    ]);
    let problemas = problemas_r21(&inventario.indice[0], &fotos);
    assert_eq!(problemas.len(), 4, "{problemas:#?}");
    assert!(problemas[0].contains("sin-sesion respondió 200"));
    assert!(
        problemas[1].contains("el caso lector-un-cliente respondió 403 y Roles incluye a lector")
    );
    assert!(
        problemas[2]
            .contains("el caso editor-un-cliente respondió 200 y Roles no incluye a editor")
    );
    assert!(
        problemas[3].contains("el caso editor-un-cliente trae Access-Control-Allow-Origin null")
    );
}

// ── R22: el escenario tiene datos para cada lectura ─────────────────────

/// (hay listas, alguna no está vacía) en un valor JSON.
fn listas(valor: &Value) -> (bool, bool) {
    match valor {
        Value::Array(lista) => {
            let llena = !lista.is_empty();
            lista
                .iter()
                .map(listas)
                .fold((true, llena), |(a, b), (c, d)| (a || c, b || d))
        }
        Value::Object(mapa) => mapa
            .values()
            .map(listas)
            .fold((false, false), |(a, b), (c, d)| (a || c, b || d)),
        _ => (false, false),
    }
}

fn problemas_r22(inventario: &Inventario) -> Vec<String> {
    let mut problemas = Vec::new();
    for fila in con_fotografias(inventario) {
        // Lo que no lee tablas no depende del escenario (p. ej. sheets.php).
        let lee = inventario
            .detalle(&fila.id)
            .map(|d| d.campo("Lee"))
            .unwrap_or("");
        if inventario::limpiar(lee) == "ninguna" {
            continue;
        }
        let fotos = fotografias_de(&fila.id);
        let exitosas: Vec<&Value> = fotos
            .values()
            .filter(|f| {
                f["respuesta"]["estado"]
                    .as_u64()
                    .is_some_and(|e| (200..300).contains(&e))
            })
            .collect();
        if exitosas.is_empty() {
            problemas.push(format!("{}: ninguna fotografía con estado 2xx", fila.id));
        }
        let (hay, llena) = fotos
            .values()
            .map(|f| listas(&f["respuesta"]["cuerpo"]))
            .fold((false, false), |(a, b), (c, d)| (a || c, b || d));
        if hay && !llena {
            problemas.push(format!("{}: todas sus listas salieron vacías", fila.id));
        }
    }
    let escenario = std::fs::read_to_string(paridad().join("escenario.sql")).unwrap();
    let correo = legacy::re(r"[A-Za-z0-9._%+-]+@([A-Za-z0-9.-]+\.[A-Za-z]+)");
    for (numero, linea) in escenario.lines().enumerate() {
        for (_, grupos) in legacy::capturas(&correo, linea) {
            let dominio = grupos[1].clone().unwrap_or_default().to_lowercase();
            if !(dominio.ends_with(".local")
                || dominio == "example.com"
                || dominio.ends_with(".example.com"))
            {
                problemas.push(format!(
                    "escenario.sql:{}: correo de un dominio no reservado",
                    numero + 1
                ));
            }
        }
    }
    problemas
}

#[test]
fn r22_el_escenario_tiene_datos_para_cada_lectura_y_correos_reservados() {
    sin_problemas("R22", &problemas_r22(&inventario::leer()));
}

#[test]
fn r22_las_listas_vacias_se_distinguen_de_las_llenas() {
    assert_eq!(listas(&serde_json::json!({ "a": 1 })), (false, false));
    assert_eq!(listas(&serde_json::json!({ "data": [] })), (true, false));
    assert_eq!(
        listas(&serde_json::json!({ "data": [], "b": { "c": [1] } })),
        (true, true)
    );
}
