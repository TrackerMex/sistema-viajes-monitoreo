//! Lector de `docs/api-legacy.md` (specs/migracion-inventario-legacy/design.md,
//! «Formato del inventario»).
//!
//! Parte el Markdown por encabezados `##` y `###`, lee las tablas por filas que
//! empiezan con `|` y los campos de detalle por su etiqueta en negritas. No usa
//! un crate de Markdown: el formato es nuestro y la prueba lo exige.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// Ruta del inventario desde la raíz del repo.
pub const RUTA: &str = "docs/api-legacy.md";

/// Campos de la sección de detalle de un endpoint, en orden (R6). `Notas` es
/// opcional.
pub const CAMPOS: &[&str] = &[
    "Entrada",
    "Lee",
    "Escribe",
    "Respuesta",
    "Ejemplo",
    "Efectos laterales",
    "Lo llama",
];

#[derive(Debug, Clone)]
pub struct FilaArchivo {
    /// Relativo a `legacy/`, p. ej. `bitacora/src/api/viajes.php`.
    pub archivo: String,
    pub sha256: String,
    pub clase: String,
    pub motivo: String,
    pub linea: usize,
}

#[derive(Debug, Clone)]
pub struct FilaLiteral {
    pub cita: String,
    pub literal: String,
    pub motivo: String,
    pub linea: usize,
}

#[derive(Debug, Clone)]
pub struct FilaIndice {
    pub id: String,
    pub metodos: String,
    pub tipo: String,
    pub sesion: String,
    pub roles: String,
    pub filtro: String,
    pub marcas: String,
    pub feature: String,
    pub fotografias: String,
    pub linea: usize,
}

#[derive(Debug, Clone)]
pub struct Detalle {
    pub id: String,
    /// Etiqueta (sin `**` ni `:`) → texto del campo, tal cual (con comillas
    /// invertidas), sin espacios al inicio ni al final.
    pub campos: BTreeMap<String, String>,
    pub linea: usize,
}

impl Detalle {
    pub fn campo(&self, nombre: &str) -> &str {
        self.campos.get(nombre).map(String::as_str).unwrap_or("")
    }
}

#[derive(Debug, Clone)]
pub struct FilaIntegracion {
    pub servicio: String,
    pub host_o_variable: String,
    pub desde: String,
    pub para_que: String,
    pub datos: String,
    pub endpoints: String,
    pub linea: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Inventario {
    pub texto: String,
    /// Títulos `##` en el orden en que aparecen.
    pub secciones: Vec<String>,
    pub archivos: Vec<FilaArchivo>,
    pub literales: Vec<FilaLiteral>,
    pub indice: Vec<FilaIndice>,
    pub endpoints: Vec<Detalle>,
    pub integraciones: Vec<FilaIntegracion>,
}

impl Inventario {
    pub fn fila(&self, id: &str) -> Option<&FilaIndice> {
        self.indice.iter().find(|fila| fila.id == id)
    }

    pub fn detalle(&self, id: &str) -> Option<&Detalle> {
        self.endpoints.iter().find(|detalle| detalle.id == id)
    }
}

pub fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Lee `docs/api-legacy.md` del repo.
pub fn leer() -> Inventario {
    let texto = std::fs::read_to_string(raiz().join(RUTA))
        .unwrap_or_else(|e| panic!("no se pudo leer {RUTA}: {e}"));
    desde_texto(&texto)
}

/// Quita las comillas invertidas y los espacios de una celda, y deshace `\|`.
pub fn limpiar(celda: &str) -> String {
    celda.replace("\\|", "|").replace('`', "").trim().to_owned()
}

/// Celdas de una fila de tabla (`| a | b |`), respetando `\|` dentro de una
/// celda. Devuelve `None` si la línea no es una fila.
pub fn celdas(linea: &str) -> Option<Vec<String>> {
    let linea = linea.trim();
    if !linea.starts_with('|') {
        return None;
    }
    let mut celdas = Vec::new();
    let mut actual = String::new();
    let mut anterior = ' ';
    for c in linea[1..].chars() {
        if c == '|' && anterior != '\\' {
            celdas.push(actual.clone());
            actual.clear();
        } else {
            actual.push(c);
        }
        anterior = c;
    }
    if !actual.trim().is_empty() {
        celdas.push(actual);
    }
    Some(celdas)
}

fn es_separador(celdas: &[String]) -> bool {
    celdas
        .iter()
        .all(|c| !c.trim().is_empty() && c.trim().chars().all(|x| matches!(x, '-' | ':')))
}

/// Filas de datos de las tablas de una sección: (número de línea, celdas
/// limpias). Salta el encabezado y el separador de cada tabla.
fn filas(lineas: &[(usize, &str)]) -> Vec<(usize, Vec<String>)> {
    let mut filas = Vec::new();
    let mut en_tabla = false;
    let mut encabezado_visto = false;
    for (numero, linea) in lineas {
        match celdas(linea) {
            Some(celdas) => {
                if !en_tabla {
                    en_tabla = true;
                    encabezado_visto = false;
                }
                if !encabezado_visto {
                    encabezado_visto = true;
                    continue;
                }
                if es_separador(&celdas) {
                    continue;
                }
                filas.push((*numero, celdas.iter().map(|c| limpiar(c)).collect()));
            }
            None => en_tabla = false,
        }
    }
    filas
}

fn celda(celdas: &[String], i: usize) -> String {
    celdas.get(i).cloned().unwrap_or_default()
}

/// Etiqueta de un campo de detalle: `- **Entrada:** …` → `Entrada`.
fn etiqueta(linea: &str) -> Option<(String, String)> {
    let resto = linea.strip_prefix("- **")?;
    let (etiqueta, valor) = resto.split_once(":**")?;
    Some((etiqueta.trim().to_owned(), valor.trim().to_owned()))
}

fn detalles(lineas: &[(usize, &str)]) -> Vec<Detalle> {
    let mut detalles: Vec<Detalle> = Vec::new();
    let mut campo_actual: Option<String> = None;
    for (numero, linea) in lineas {
        if let Some(titulo) = linea.strip_prefix("### ") {
            detalles.push(Detalle {
                id: limpiar(titulo),
                campos: BTreeMap::new(),
                linea: *numero,
            });
            campo_actual = None;
            continue;
        }
        let Some(detalle) = detalles.last_mut() else {
            continue;
        };
        if let Some((nombre, valor)) = etiqueta(linea) {
            detalle.campos.insert(nombre.clone(), valor);
            campo_actual = Some(nombre);
            continue;
        }
        // Un renglón que empieza en la columna 0 y no es parte de una lista
        // cierra el campo; uno sangrado o vacío lo continúa.
        if let Some(nombre) = &campo_actual {
            if linea.starts_with("- ") {
                campo_actual = None;
                continue;
            }
            let valor = detalle.campos.entry(nombre.clone()).or_default();
            if !valor.is_empty() || !linea.trim().is_empty() {
                valor.push('\n');
                valor.push_str(linea);
            }
        }
    }
    for detalle in &mut detalles {
        for valor in detalle.campos.values_mut() {
            *valor = valor.trim().to_owned();
        }
    }
    detalles
}

pub fn desde_texto(texto: &str) -> Inventario {
    let mut inventario = Inventario {
        texto: texto.to_owned(),
        ..Inventario::default()
    };
    // Secciones `##`, sin contar el frontmatter.
    let mut secciones: Vec<(String, Vec<(usize, &str)>)> = Vec::new();
    let mut en_frontmatter = false;
    let mut en_codigo = false;
    for (i, linea) in texto.lines().enumerate() {
        let numero = i + 1;
        if numero == 1 && linea == "---" {
            en_frontmatter = true;
            continue;
        }
        if en_frontmatter {
            if linea == "---" {
                en_frontmatter = false;
            }
            continue;
        }
        if linea.trim_start().starts_with("```") {
            en_codigo = !en_codigo;
        }
        if !en_codigo && let Some(titulo) = linea.strip_prefix("## ") {
            secciones.push((titulo.trim().to_owned(), Vec::new()));
            continue;
        }
        if let Some((_, lineas)) = secciones.last_mut() {
            lineas.push((numero, linea));
        }
    }
    inventario.secciones = secciones.iter().map(|(t, _)| t.clone()).collect();

    for (titulo, lineas) in &secciones {
        match titulo.as_str() {
            "Archivos" => {
                inventario.archivos = filas(lineas)
                    .into_iter()
                    .map(|(linea, c)| FilaArchivo {
                        archivo: celda(&c, 0),
                        sha256: celda(&c, 1),
                        clase: celda(&c, 2),
                        motivo: celda(&c, 3),
                        linea,
                    })
                    .collect();
            }
            "Literales que no son selectores" => {
                inventario.literales = filas(lineas)
                    .into_iter()
                    .map(|(linea, c)| FilaLiteral {
                        cita: celda(&c, 0),
                        literal: celda(&c, 1),
                        motivo: celda(&c, 2),
                        linea,
                    })
                    .collect();
            }
            "Índice" => {
                inventario.indice = filas(lineas)
                    .into_iter()
                    .map(|(linea, c)| FilaIndice {
                        id: celda(&c, 0),
                        metodos: celda(&c, 1),
                        tipo: celda(&c, 2),
                        sesion: celda(&c, 3),
                        roles: celda(&c, 4),
                        filtro: celda(&c, 5),
                        marcas: celda(&c, 6),
                        feature: celda(&c, 7),
                        fotografias: celda(&c, 8),
                        linea,
                    })
                    .collect();
            }
            "Endpoints" => inventario.endpoints = detalles(lineas),
            "Integraciones" => {
                inventario.integraciones = filas(lineas)
                    .into_iter()
                    .map(|(linea, c)| FilaIntegracion {
                        servicio: celda(&c, 0),
                        host_o_variable: celda(&c, 1),
                        desde: celda(&c, 2),
                        para_que: celda(&c, 3),
                        datos: celda(&c, 4),
                        endpoints: celda(&c, 5),
                        linea,
                    })
                    .collect();
            }
            _ => {}
        }
    }
    inventario
}

// ── Vocabulario del índice (design.md, «Vocabularios cerrados») ─────────

pub const TIPOS: &[&str] = &["lectura", "lectura-con-escritura", "escritura"];
pub const SESIONES: &[&str] = &["requerida", "opcional", "ninguna", "credenciales"];
pub const ROLES: &[&str] = &["admin", "editor", "lector"];
pub const FILTROS: &[&str] = &[
    "usuario_clientes",
    "por-usuario",
    "parcial",
    "ninguno",
    "no-aplica",
];
pub const MARCAS: &[&str] = &[
    "duplicada",
    "sin-filtro-cliente",
    "regla-de-oro",
    "sin-sesion",
    "cors-abierto",
    "diagnostico",
    "escala-privilegios",
];
pub const SIN_FOTOGRAFIAS: &[&str] = &["— servicio-externo", "— pagina-html"];

/// Roles de una celda (`admin, editor`), o `Err` con el valor fuera del
/// vocabulario.
pub fn roles(celda: &str) -> Result<Vec<String>, String> {
    let mut roles = Vec::new();
    for rol in celda.split(',').map(str::trim) {
        if !ROLES.contains(&rol) || roles.iter().any(|r| r == rol) {
            return Err(rol.to_owned());
        }
        roles.push(rol.to_owned());
    }
    Ok(roles)
}

/// Una marca del índice: el nombre y, en `duplicada`, el ID que nombra.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Marca {
    pub nombre: String,
    pub id: Option<String>,
}

/// Marcas de una celda (`—` o `⚠️ <marca> …`), o `Err` con lo que sobra.
pub fn marcas(celda: &str) -> Result<Vec<Marca>, String> {
    let celda = celda.trim();
    if celda == "—" {
        return Ok(Vec::new());
    }
    let mut marcas = Vec::new();
    for parte in celda.split('⚠').skip(1) {
        let parte = parte.trim_start_matches('\u{FE0F}').trim();
        let marca = if let Some(resto) = parte.strip_prefix("duplicada(") {
            let Some(id) = resto.strip_suffix(')') else {
                return Err(parte.to_owned());
            };
            Marca {
                nombre: "duplicada".to_owned(),
                id: Some(id.trim().to_owned()),
            }
        } else if MARCAS.contains(&parte) && parte != "duplicada" {
            Marca {
                nombre: parte.to_owned(),
                id: None,
            }
        } else {
            return Err(parte.to_owned());
        };
        marcas.push(marca);
    }
    let antes = celda.split('⚠').next().unwrap_or("").trim();
    if marcas.is_empty() || !antes.is_empty() {
        return Err(celda.to_owned());
    }
    Ok(marcas)
}

pub fn tiene_marca(fila: &FilaIndice, nombre: &str) -> bool {
    marcas(&fila.marcas)
        .map(|m| m.iter().any(|m| m.nombre == nombre))
        .unwrap_or(false)
}

/// Partes de un ID: método, app, ruta, consulta y cuerpo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Id {
    pub metodo: String,
    pub app: String,
    pub ruta: String,
    /// Pares (clave, valor) de la URL, en orden.
    pub consulta: Vec<(String, String)>,
    pub cuerpo: Option<(String, String)>,
}

impl Id {
    /// Archivo relativo a `legacy/`.
    pub fn archivo(&self) -> String {
        format!("{}/{}", self.app, self.ruta)
    }

    /// Valores de los selectores (de la URL y del cuerpo).
    pub fn selectores(&self) -> Vec<String> {
        self.consulta
            .iter()
            .chain(self.cuerpo.iter())
            .map(|(_, v)| v.clone())
            .collect()
    }

    /// Carpeta de sus fotografías, relativa a `api/tests/fixtures/paridad/`:
    /// `<app>/<ruta sin .php>/<MÉTODO>[_<clave>-<valor>…]`.
    pub fn carpeta(&self) -> String {
        let mut nombre = self.metodo.clone();
        for (clave, valor) in &self.consulta {
            nombre.push_str(&format!("_{clave}-{valor}"));
        }
        if let Some((clave, valor)) = &self.cuerpo {
            nombre.push_str(&format!("_cuerpo-{clave}-{valor}"));
        }
        let ruta = self.ruta.strip_suffix(".php").unwrap_or(&self.ruta);
        format!("{}/{ruta}/{nombre}", self.app)
    }
}

fn es_valor(v: &str) -> bool {
    !v.is_empty() && v.chars().all(|c| c.is_ascii_lowercase() || c == '_')
}

/// Interpreta un ID con el formato de design.md («ID de un endpoint»).
pub fn id(texto: &str) -> Result<Id, String> {
    let error = || format!("ID fuera del formato: {texto}");
    let (metodo, resto) = texto.split_once(' ').ok_or_else(error)?;
    if !["GET", "POST", "PUT", "DELETE"].contains(&metodo) {
        return Err(error());
    }
    let (app, resto) = resto.split_once(':').ok_or_else(error)?;
    if !["bitacora", "planificador"].contains(&app) {
        return Err(error());
    }
    let (resto, cuerpo) = match resto.split_once('#') {
        Some((antes, cuerpo)) => (antes, Some(cuerpo)),
        None => (resto, None),
    };
    let (ruta, consulta) = match resto.split_once('?') {
        Some((ruta, consulta)) => (ruta, Some(consulta)),
        None => (resto, None),
    };
    let ruta_valida = ruta.ends_with(".php")
        && !ruta.starts_with('/')
        && !ruta.contains("..")
        && ruta
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/'));
    if !ruta_valida {
        return Err(error());
    }
    let mut pares = Vec::new();
    if let Some(consulta) = consulta {
        for par in consulta.split('&') {
            let (clave, valor) = par.split_once('=').ok_or_else(error)?;
            if !es_valor(valor) {
                return Err(error());
            }
            pares.push((clave.to_owned(), valor.to_owned()));
        }
        let claves: Vec<&str> = pares.iter().map(|(c, _)| c.as_str()).collect();
        if !matches!(
            claves.as_slice(),
            ["action"] | ["tipo"] | ["action", "tipo"]
        ) {
            return Err(error());
        }
    }
    let cuerpo = match cuerpo {
        Some(cuerpo) => {
            let (clave, valor) = cuerpo.split_once('=').ok_or_else(error)?;
            if !["accion", "action", "tipo"].contains(&clave) || !es_valor(valor) {
                return Err(error());
            }
            Some((clave.to_owned(), valor.to_owned()))
        }
        None => None,
    };
    Ok(Id {
        metodo: metodo.to_owned(),
        app: app.to_owned(),
        ruta: ruta.to_owned(),
        consulta: pares,
        cuerpo,
    })
}

// ── Notación de Lee y Escribe (design.md, «Notación de los campos») ─────

/// Parte por comas que no están dentro de paréntesis ni corchetes.
pub fn partir(texto: &str) -> Vec<String> {
    let mut partes = Vec::new();
    let mut actual = String::new();
    let mut profundidad = 0i32;
    for c in texto.chars() {
        match c {
            '(' | '[' => profundidad += 1,
            ')' | ']' => profundidad -= 1,
            _ => {}
        }
        if c == ',' && profundidad == 0 {
            partes.push(actual.trim().to_owned());
            actual.clear();
        } else {
            actual.push(c);
        }
    }
    if !actual.trim().is_empty() {
        partes.push(actual.trim().to_owned());
    }
    partes
}

fn es_nombre(texto: &str) -> bool {
    !texto.is_empty()
        && texto
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn columnas_entre_parentesis(texto: &str) -> Result<Vec<String>, String> {
    let columnas: Vec<String> = texto.split(',').map(|c| c.trim().to_owned()).collect();
    if columnas.iter().all(|c| es_nombre(c)) {
        Ok(columnas)
    } else {
        Err(texto.to_owned())
    }
}

/// Una tabla de Lee con sus columnas (vacío = sin columnas nombradas).
pub type Lectura = (String, Vec<String>);

/// Interpreta Lee: `ninguna` o `tabla, tabla(col, col)`.
pub fn lee(texto: &str) -> Result<Vec<Lectura>, String> {
    let texto = limpiar(texto);
    if texto == "ninguna" {
        return Ok(Vec::new());
    }
    let mut lecturas = Vec::new();
    for parte in partir(&texto) {
        match parte.split_once('(') {
            Some((tabla, resto)) => {
                let columnas = resto.strip_suffix(')').ok_or_else(|| parte.clone())?;
                if !es_nombre(tabla.trim()) {
                    return Err(parte.clone());
                }
                lecturas.push((
                    tabla.trim().to_owned(),
                    columnas_entre_parentesis(columnas)?,
                ));
            }
            None if es_nombre(&parte) => lecturas.push((parte, Vec::new())),
            None => return Err(parte),
        }
    }
    Ok(lecturas)
}

/// Qué hace un elemento de Escribe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operacion {
    /// `tabla.columna`
    Actualiza(String),
    /// `+tabla(col, …)`
    Inserta(Vec<String>),
    /// `-tabla`
    Borra,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Escritura {
    pub tabla: String,
    pub operacion: Operacion,
    /// Roles a los que el código restringe esta escritura (`[admin]`); vacío
    /// = los Roles del endpoint.
    pub solo: Vec<String>,
}

/// Interpreta Escribe: `ninguna`, o elementos `tabla.columna`,
/// `+tabla(col, …)` y `-tabla`, cada uno con `[rol, …]` opcional.
pub fn escribe(texto: &str) -> Result<Vec<Escritura>, String> {
    let texto = limpiar(texto);
    if texto == "ninguna" {
        return Ok(Vec::new());
    }
    let mut escrituras = Vec::new();
    for parte in partir(&texto) {
        let (cuerpo, solo) = match parte.strip_suffix(']').and_then(|p| p.rsplit_once('[')) {
            Some((cuerpo, roles_texto)) => (
                cuerpo.trim().to_owned(),
                roles(roles_texto).map_err(|_| parte.clone())?,
            ),
            None => (parte.clone(), Vec::new()),
        };
        let escritura = if let Some(resto) = cuerpo.strip_prefix('+') {
            let (tabla, columnas) = resto.split_once('(').ok_or_else(|| parte.clone())?;
            let columnas = columnas.strip_suffix(')').ok_or_else(|| parte.clone())?;
            if !es_nombre(tabla.trim()) {
                return Err(parte.clone());
            }
            Escritura {
                tabla: tabla.trim().to_owned(),
                operacion: Operacion::Inserta(
                    columnas_entre_parentesis(columnas).map_err(|_| parte.clone())?,
                ),
                solo,
            }
        } else if let Some(tabla) = cuerpo.strip_prefix('-') {
            if !es_nombre(tabla) {
                return Err(parte.clone());
            }
            Escritura {
                tabla: tabla.to_owned(),
                operacion: Operacion::Borra,
                solo,
            }
        } else {
            let (tabla, columna) = cuerpo.split_once('.').ok_or_else(|| parte.clone())?;
            if !es_nombre(tabla) || !es_nombre(columna) {
                return Err(parte.clone());
            }
            Escritura {
                tabla: tabla.to_owned(),
                operacion: Operacion::Actualiza(columna.to_owned()),
                solo,
            }
        };
        escrituras.push(escritura);
    }
    Ok(escrituras)
}

/// Columnas que nombra una escritura (las de `+tabla(…)` o la de `tabla.col`).
pub fn columnas_de(escritura: &Escritura) -> Vec<String> {
    match &escritura.operacion {
        Operacion::Actualiza(columna) => vec![columna.clone()],
        Operacion::Inserta(columnas) => columnas.clone(),
        Operacion::Borra => Vec::new(),
    }
}
