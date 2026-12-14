//! Lo que las pruebas del inventario leen del código de `legacy/`
//! (specs/migracion-inventario-legacy/design.md, «Cómo detecta la prueba lo
//! que hay en legacy»): archivos PHP y sus huellas, selectores, inclusiones,
//! escrituras SQL e integraciones.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use regex_automata::meta::Regex;
use sha2::{Digest, Sha256};

pub const APPS: &[&str] = &["bitacora", "planificador"];

/// Los `index.html` de legacy que llaman a los endpoints (R9 y «Lo llama»).
pub const INDEX_HTML: &[&str] = &[
    "bitacora/src/index.html",
    "planificador/src/index.html",
    "planificador/index.html",
];

pub fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

pub fn legacy() -> PathBuf {
    raiz().join("legacy")
}

#[derive(Debug, Clone)]
pub struct ArchivoPhp {
    /// Relativo a `legacy/`, p. ej. `bitacora/src/api/viajes.php`.
    pub ruta: String,
    pub app: String,
    pub sha256: String,
    pub texto: String,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn recorrer(dir: &Path, salida: &mut Vec<PathBuf>) {
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return;
    };
    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        let nombre = entrada.file_name();
        if ruta.is_dir() {
            if nombre != "vendor" && nombre != ".git" {
                recorrer(&ruta, salida);
            }
        } else if ruta.extension().is_some_and(|e| e == "php") {
            salida.push(ruta);
        }
    }
}

/// Todos los `*.php` de los dos repos, fuera de `vendor/` y `.git/`,
/// ordenados por ruta.
pub fn archivos_php() -> Vec<ArchivoPhp> {
    let base = legacy();
    let mut rutas = Vec::new();
    for app in APPS {
        recorrer(&base.join(app), &mut rutas);
    }
    let mut archivos: Vec<ArchivoPhp> = rutas
        .into_iter()
        .map(|ruta| {
            let bytes = std::fs::read(&ruta).unwrap();
            let relativa = ruta
                .strip_prefix(&base)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            let app = relativa.split('/').next().unwrap().to_owned();
            ArchivoPhp {
                ruta: relativa,
                app,
                sha256: sha256_hex(&bytes),
                texto: String::from_utf8_lossy(&bytes).into_owned(),
            }
        })
        .collect();
    archivos.sort_by(|a, b| a.ruta.cmp(&b.ruta));
    assert!(
        !archivos.is_empty(),
        "legacy/ está vacío: ¿faltan los submódulos? (git submodule update --init)"
    );
    archivos
}

/// Texto de un archivo de legacy (relativo a `legacy/`), si existe.
pub fn texto(ruta: &str) -> Option<String> {
    let bytes = std::fs::read(legacy().join(ruta)).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn re(patron: &str) -> Regex {
    Regex::new(patron).unwrap_or_else(|e| panic!("expresión inválida {patron}: {e}"))
}

/// Número de línea (desde 1) de una posición del texto.
pub fn linea_de(texto: &str, posicion: usize) -> usize {
    texto[..posicion].matches('\n').count() + 1
}

/// Grupos de cada coincidencia: (posición del inicio, textos de los grupos;
/// `None` si el grupo no participó).
pub fn capturas(re: &Regex, texto: &str) -> Vec<(usize, Vec<Option<String>>)> {
    re.captures_iter(texto)
        .map(|caps| {
            let inicio = caps.get_match().map(|m| m.start()).unwrap_or(0);
            let grupos = (0..caps.group_len())
                .map(|i| caps.get_group(i).map(|s| texto[s.start..s.end].to_owned()))
                .collect();
            (inicio, grupos)
        })
        .collect()
}

// ── Selectores (R4) ─────────────────────────────────────────────────────

/// Un literal de texto que el código compara con `$action`, `$accion` o
/// `$tipo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Literal {
    pub linea: usize,
    pub literal: String,
}

/// Literales comparados con `$action`, `$accion` o `$tipo`: con `===`,
/// `!==`, `==` o `!=`; dentro de `in_array($x, [ … ])` (también en varias
/// líneas); y los `case '<literal>':` de un archivo con `switch ($x)`.
pub fn literales_selector(texto: &str) -> Vec<Literal> {
    let mut literales = Vec::new();
    let comparacion =
        re(r#"\$(action|accion|tipo)\s*(===|!==|==|!=)\s*(?:'([a-z_]+)'|"([a-z_]+)")"#);
    for (inicio, grupos) in capturas(&comparacion, texto) {
        let literal = grupos[3].clone().or_else(|| grupos[4].clone()).unwrap();
        literales.push(Literal {
            linea: linea_de(texto, inicio),
            literal,
        });
    }
    let en_arreglo =
        re(r"in_array\s*\(\s*\$(?:action|accion|tipo)\s*,\s*(?:\[|array\s*\()([^\])]*)");
    let cadena = re(r#"'([a-z_]+)'|"([a-z_]+)""#);
    for caps in en_arreglo.captures_iter(texto) {
        let Some(span) = caps.get_group(1) else {
            continue;
        };
        let contenido = &texto[span.start..span.end];
        for (posicion, grupos) in capturas(&cadena, contenido) {
            let literal = grupos[1].clone().or_else(|| grupos[2].clone()).unwrap();
            literales.push(Literal {
                linea: linea_de(texto, span.start + posicion),
                literal,
            });
        }
    }
    if re(r"switch\s*\(\s*\$(?:action|accion|tipo)\s*\)").is_match(texto) {
        let caso = re(r#"case\s+(?:'([a-z_]+)'|"([a-z_]+)")\s*:"#);
        for (inicio, grupos) in capturas(&caso, texto) {
            let literal = grupos[1].clone().or_else(|| grupos[2].clone()).unwrap();
            literales.push(Literal {
                linea: linea_de(texto, inicio),
                literal,
            });
        }
    }
    literales.sort_by(|a, b| (a.linea, &a.literal).cmp(&(b.linea, &b.literal)));
    literales.dedup();
    literales
}

// ── Inclusiones (R3, R13) ───────────────────────────────────────────────

/// ¿`texto` tiene un `require` o `include` del archivo `nombre` (su nombre
/// de archivo, como componente de una ruta)?
pub fn incluye(texto: &str, nombre: &str) -> bool {
    let inclusion = re(r#"\b(?:require|include)(?:_once)?\b\s*\(?([^;\n]*)"#);
    capturas(&inclusion, texto).iter().any(|(_, grupos)| {
        let argumento = grupos[1].as_deref().unwrap_or("");
        argumento.contains(&format!("/{nombre}'"))
            || argumento.contains(&format!("/{nombre}\""))
            || argumento.contains(&format!("'{nombre}'"))
            || argumento.contains(&format!("\"{nombre}\""))
    })
}

/// Archivos (relativos a `legacy/`) que `ruta` incluye directamente con
/// `require`/`include` (y `_once`) de `__DIR__ . '<ruta>'`.
pub fn inclusiones_directas(ruta: &str, texto: &str) -> Vec<String> {
    let inclusion =
        re(r#"\b(?:require|include)(?:_once)?\b\s*\(?\s*__DIR__\s*\.\s*(?:'([^']+)'|"([^"]+)")"#);
    let carpeta = Path::new(ruta).parent().unwrap_or(Path::new(""));
    let mut incluidos = Vec::new();
    for (_, grupos) in capturas(&inclusion, texto) {
        let relativa = grupos[1].clone().or_else(|| grupos[2].clone()).unwrap();
        let mut partes: Vec<String> = carpeta
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect();
        for pieza in relativa.split('/') {
            match pieza {
                "" | "." => {}
                ".." => {
                    partes.pop();
                }
                otra => partes.push(otra.to_owned()),
            }
        }
        incluidos.push(partes.join("/"));
    }
    incluidos
}

/// ¿El texto envía `Access-Control-Allow-Origin: *`?
pub fn cors_abierto(texto: &str) -> bool {
    re(r"Access-Control-Allow-Origin:\s*\*").is_match(texto)
}

// ── Escrituras SQL (R7) ─────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentenciaSql {
    pub linea: usize,
    /// `INSERT`, `REPLACE`, `UPDATE`, `DELETE`, `ALTER` o `CREATE`.
    pub verbo: String,
    pub tabla: String,
}

/// Sentencias que escriben o alteran una tabla, sin el `UPDATE` de
/// `ON DUPLICATE KEY UPDATE`.
pub fn sentencias_sql(texto: &str) -> Vec<SentenciaSql> {
    let sentencia = re(concat!(
        r"\b(INSERT(?:\s+IGNORE)?\s+INTO|REPLACE\s+INTO|UPDATE|DELETE\s+FROM|",
        r"ALTER\s+TABLE|CREATE\s+TABLE(?:\s+IF\s+NOT\s+EXISTS)?)\s+`?(\w+)"
    ));
    let duplicado = re(r"KEY\s+$");
    let antes = |inicio: usize| {
        let mut desde = inicio.saturating_sub(12);
        while !texto.is_char_boundary(desde) {
            desde -= 1;
        }
        &texto[desde..inicio]
    };
    capturas(&sentencia, texto)
        .into_iter()
        .filter(|(inicio, _)| !duplicado.is_match(antes(*inicio)))
        .map(|(inicio, grupos)| {
            let verbo = grupos[1]
                .as_deref()
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .to_owned();
            SentenciaSql {
                linea: linea_de(texto, inicio),
                verbo,
                tabla: grupos[2].clone().unwrap(),
            }
        })
        .collect()
}

// ── Integraciones (R9) ──────────────────────────────────────────────────

/// Hosts de URLs literales (`https?://host`), sin `localhost` ni
/// `127.0.0.1`. Un host sin punto no es una URL literal (p. ej. el
/// `https://docs\.google` de una expresión regular de PHP).
pub fn hosts(texto: &str) -> Vec<(usize, String)> {
    let url = re(r"https?://([a-zA-Z0-9.-]+)");
    capturas(&url, texto)
        .into_iter()
        .filter_map(|(inicio, grupos)| {
            let host = grupos[1].clone()?.to_lowercase();
            let host = host.trim_end_matches('.').to_owned();
            let valido = host.contains('.')
                && host != "127.0.0.1"
                && host != "localhost"
                && host.rsplit('.').next().is_some_and(|tld| {
                    tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())
                });
            valido.then(|| (linea_de(texto, inicio), host))
        })
        .collect()
}

/// Variables de entorno de un servicio externo leídas con `getenv` o
/// `getEnvVar` (su nombre contiene URL, DSN, SHEET, SPREADSHEET, SCRIPT,
/// WEBHOOK o MAKE).
pub fn variables_de_servicio(texto: &str) -> Vec<(usize, String)> {
    let lectura = re(r#"\b(?:getenv|getEnvVar)\s*\(\s*['"]([A-Z0-9_]+)['"]"#);
    capturas(&lectura, texto)
        .into_iter()
        .filter_map(|(inicio, grupos)| {
            let nombre = grupos[1].clone()?;
            let de_servicio = [
                "URL",
                "DSN",
                "SHEET",
                "SPREADSHEET",
                "SCRIPT",
                "WEBHOOK",
                "MAKE",
            ]
            .iter()
            .any(|pieza| nombre.contains(pieza));
            de_servicio.then(|| (linea_de(texto, inicio), nombre))
        })
        .collect()
}

/// Hosts de Make (`*.make.com`) y de Google Apps Script en un `index.html`.
pub fn hosts_de_webhooks(texto: &str) -> Vec<(usize, String)> {
    hosts(texto)
        .into_iter()
        .filter(|(_, host)| {
            host == "make.com" || host.ends_with(".make.com") || host == "script.google.com"
        })
        .collect()
}

// ── Citas `archivo:línea` (R6) ──────────────────────────────────────────

/// Citas `<app>/<ruta>:<línea>` (o `:<desde>-<hasta>`) de un texto:
/// (archivo relativo a `legacy/`, línea más alta citada).
pub fn citas(texto: &str) -> Vec<(String, usize)> {
    let cita = re(r"(?:^|[\s`(\[,;])((?:bitacora|planificador)/[A-Za-z0-9_./-]+):(\d+)(?:-(\d+))?");
    capturas(&cita, texto)
        .into_iter()
        .map(|(_, grupos)| {
            let archivo = grupos[1].clone().unwrap();
            let desde: usize = grupos[2].as_deref().unwrap().parse().unwrap();
            let hasta: usize = grupos[3]
                .as_deref()
                .map(|h| h.parse().unwrap())
                .unwrap_or(desde);
            (archivo, desde.max(hasta))
        })
        .collect()
}

/// ¿Existe `archivo` en legacy/ con al menos `linea` líneas?
pub fn cita_valida(archivo: &str, linea: usize) -> bool {
    match texto(archivo) {
        Some(texto) => linea >= 1 && texto.lines().count() >= linea,
        None => false,
    }
}

/// Archivos del esquema legacy, en el orden en que se cargan (R6).
pub const ESQUEMA: &[&str] = &[
    "legacy/bitacora/docker/db/01_schema.sql",
    "api/tests/fixtures/importador/planificador.sql",
];

/// Tablas del esquema legacy y sus columnas, leídas de los `CREATE TABLE` y
/// de los `ALTER TABLE … ADD COLUMN` de [`ESQUEMA`]. Las columnas van en
/// minúsculas; las llaves e índices (en mayúsculas) no cuentan.
pub fn esquema() -> BTreeMap<String, BTreeSet<String>> {
    let crea = re(r"^\s*CREATE\s+TABLE(?:\s+IF\s+NOT\s+EXISTS)?\s+`?(\w+)");
    let altera = re(r"^\s*ALTER\s+TABLE\s+`?(\w+)");
    let agrega = re(r"ADD\s+COLUMN\s+(?:IF\s+NOT\s+EXISTS\s+)?`?(\w+)");
    let columna = re(r"^\s*`?([a-z_][a-z0-9_]*)`?\s+[A-Za-z]");
    let mut tablas: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for archivo in ESQUEMA {
        let texto = std::fs::read_to_string(raiz().join(archivo))
            .unwrap_or_else(|e| panic!("no se pudo leer {archivo}: {e}"));
        let mut creando: Option<String> = None;
        let mut alterando: Option<String> = None;
        for linea in texto.lines() {
            if linea.trim_start().starts_with("--") {
                continue;
            }
            if let Some((_, g)) = capturas(&crea, linea).into_iter().next() {
                let tabla = g[1].clone().unwrap();
                tablas.entry(tabla.clone()).or_default();
                creando = Some(tabla);
                continue;
            }
            if let Some(tabla) = &creando {
                if linea.trim_start().starts_with(')') {
                    creando = None;
                } else if let Some((_, g)) = capturas(&columna, linea).into_iter().next() {
                    tablas.get_mut(tabla).unwrap().insert(g[1].clone().unwrap());
                }
                continue;
            }
            if let Some((_, g)) = capturas(&altera, linea).into_iter().next() {
                alterando = Some(g[1].clone().unwrap());
            }
            if let Some(tabla) = &alterando {
                for (_, g) in capturas(&agrega, linea) {
                    tablas
                        .entry(tabla.clone())
                        .or_default()
                        .insert(g[1].clone().unwrap());
                }
                if linea.contains(';') {
                    alterando = None;
                }
            }
        }
    }
    tablas
}
