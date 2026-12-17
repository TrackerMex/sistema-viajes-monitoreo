//! Revisar el paquete entero antes de leer un solo valor (design §4).
//!
//! Se descomprime cada entrada con un contador real y se recorre cada XML. La
//! revisión no depende de cómo se llame la parte: todo `sheetData` pasa por los
//! mismos topes, lo lea después `calamine` o no.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, BufReader, Cursor, Read};

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use zip::ZipArchive;

use super::{Rechazo, Tope, celda};
use crate::domain::importaciones::{
    MAXIMO_DE_CARACTERES, MAXIMO_DE_CELDAS, MAXIMO_DE_COLUMNAS, MAXIMO_DE_FILAS_POR_HOJA,
    MAXIMO_DE_HOJAS,
};

const MAXIMO_DE_ENTRADAS: usize = 1_024;
const MAXIMO_DESCOMPRIMIDO: u64 = 100 * 1024 * 1024;
/// La última fila y columna que admite Excel.
const ULTIMA_FILA: u32 = 1_048_576;
const ULTIMA_COLUMNA: u32 = 16_384;

const FIRMA_ZIP: &[u8] = b"PK\x03\x04";
/// Libros con contraseña, formatos anteriores y objetos incrustados.
const FIRMA_OLE: &[u8] = b"\xd0\xcf\x11\xe0";

const LIBRO: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml";

/// Una hoja de cálculo del libro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hoja {
    pub nombre: String,
    pub oculta: bool,
}

fn protegido() -> Rechazo {
    Rechazo::invalido("El libro está protegido. Quítale la contraseña y la protección de hojas.")
}

fn con_macros() -> Rechazo {
    Rechazo::invalido("El libro tiene macros. Guárdalo como «Libro de Excel (.xlsx)».")
}

fn con_objetos() -> Rechazo {
    Rechazo::invalido(
        "El libro tiene objetos o archivos incrustados. Quítalos y guárdalo otra vez.",
    )
}

fn con_vinculos() -> Rechazo {
    Rechazo::invalido(
        "El libro tiene vínculos externos. Quita los hipervínculos y las referencias a otros \
         archivos.",
    )
}

/// Cuenta lo que de verdad sale al descomprimir, en todas las entradas juntas.
struct Medidor<'a, R> {
    entrada: R,
    total: &'a Cell<u64>,
}

impl<R: Read> Read for Medidor<'_, R> {
    fn read(&mut self, destino: &mut [u8]) -> io::Result<usize> {
        let leidos = self.entrada.read(destino)?;
        self.total.set(self.total.get() + leidos as u64);
        if self.total.get() > MAXIMO_DESCOMPRIMIDO {
            return Err(io::Error::other("tope"));
        }
        Ok(leidos)
    }
}

/// Lo que una parte XML aporta al libro.
#[derive(Default)]
struct Parte {
    raiz: String,
    /// `id`, tipo y destino de una parte `.rels`.
    relaciones: Vec<(String, String, String)>,
    /// Nombre, relación y estado de cada `<sheet>`.
    hojas: Vec<(String, String, bool)>,
    /// Primera celda con fórmula: fila y columna.
    formula: Option<(u32, u32)>,
    /// Celdas del rectángulo usado.
    rectangulo: u64,
}

/// Revisa el paquete y devuelve sus hojas de cálculo en el orden del libro.
pub fn revisar(libro: &[u8]) -> Result<Vec<Hoja>, Rechazo> {
    if libro.starts_with(FIRMA_OLE) {
        return Err(Rechazo::invalido(
            "El libro tiene contraseña o es de un formato anterior. Guárdalo sin contraseña como \
             «Libro de Excel (.xlsx)».",
        ));
    }
    if !libro.starts_with(FIRMA_ZIP) {
        return Err(Rechazo::danado());
    }
    // El número de entradas del cierre del directorio se lee antes de abrir
    // el paquete: si ya pasa del tope no se paga el parseo completo (H5). Si
    // ese número miente por lo bajo, el chequeo sobre el ZIP abierto manda.
    if entradas_declaradas(libro).is_some_and(|n| n > MAXIMO_DE_ENTRADAS as u64) {
        return Err(Rechazo::Limite(Tope::Entradas));
    }
    let mut zip = ZipArchive::new(Cursor::new(libro)).map_err(|_| Rechazo::danado())?;
    if zip.len() > MAXIMO_DE_ENTRADAS {
        return Err(Rechazo::Limite(Tope::Entradas));
    }
    if zip.has_duplicate_names() || zip.offset() != 0 {
        return Err(Rechazo::danado());
    }
    let total = Cell::new(0);
    let mut nombres = HashSet::new();
    let mut partes: HashMap<String, Parte> = HashMap::new();
    for indice in 0..zip.len() {
        let entrada = zip.by_index_raw(indice).map_err(|_| Rechazo::danado())?;
        if entrada.encrypted() {
            return Err(protegido());
        }
        if entrada.is_dir() {
            continue;
        }
        let nombre = entrada.name().map_err(|_| Rechazo::danado())?.into_owned();
        drop(entrada);
        revisar_nombre(&nombre)?;
        let clave = nombre.to_ascii_lowercase();
        if !nombres.insert(clave.clone()) {
            return Err(Rechazo::danado());
        }
        revisar_contenido(&clave)?;
        let entrada = zip.by_index(indice).map_err(|_| Rechazo::danado())?;
        let mut lector = BufReader::with_capacity(
            64 * 1024,
            Medidor {
                entrada,
                total: &total,
            },
        );
        let revisada = revisar_entrada(&clave, &mut lector);
        // Un tope de bytes llega como un error de lectura cualquiera.
        if total.get() > MAXIMO_DESCOMPRIMIDO {
            return Err(Rechazo::Limite(Tope::Descomprimido));
        }
        if let Some(parte) = revisada? {
            partes.insert(clave, parte);
        }
    }
    resolver(&partes)
}

const FIRMA_EOCD: &[u8] = b"PK\x05\x06";
const FIRMA_EOCD64: &[u8] = b"PK\x06\x06";
const FIRMA_LOCATOR64: &[u8] = b"PK\x06\x07";

fn u16_en(bytes: &[u8], posicion: usize) -> Option<u16> {
    bytes
        .get(posicion..posicion + 2)
        .map(|v| u16::from_le_bytes([v[0], v[1]]))
}

fn u64_en(bytes: &[u8], posicion: usize) -> Option<u64> {
    bytes
        .get(posicion..posicion + 8)
        .map(|v| u64::from_le_bytes([v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]]))
}

/// Cuántas entradas declara el cierre del directorio central, sin abrir el ZIP.
/// Busca el registro de fin (EOCD) validando la longitud del comentario; si hay
/// locator ZIP64 justo antes, manda su contador de 64 bits. Un cierre cortado o
/// sin locator válido devuelve `None` y la apertura normal decide.
fn entradas_declaradas(libro: &[u8]) -> Option<u64> {
    if libro.len() < 22 {
        return None;
    }
    let inicio = libro.len().saturating_sub(22 + 65_535);
    let mut posicion = libro.len() - 22;
    let eocd = loop {
        if posicion < inicio {
            return None;
        }
        if libro[posicion..].starts_with(FIRMA_EOCD) {
            let comentario = u16_en(libro, posicion + 20)? as usize;
            if posicion + 22 + comentario == libro.len() {
                break posicion;
            }
        }
        if posicion == inicio {
            return None;
        }
        posicion -= 1;
    };
    // Declarado: el contador clásico, o el de 64 bits si hay locator ZIP64
    // inmediatamente antes del EOCD con su registro en el desplazamiento dado.
    let mut declarado: Option<u64> = None;
    let mut registro64: Option<usize> = None;
    if eocd >= 20
        && libro.get(eocd - 20..eocd - 16) == Some(FIRMA_LOCATOR64)
        && let Some(desplazamiento) = u64_en(libro, eocd - 20 + 8).map(|v| v as usize)
        && libro.get(desplazamiento..desplazamiento + 4) == Some(FIRMA_EOCD64)
    {
        registro64 = Some(desplazamiento);
        declarado = u64_en(libro, desplazamiento + 32);
    }
    let total_clasico = u16_en(libro, eocd + 10)?;
    if total_clasico != u16::MAX {
        declarado = Some(u64::from(total_clasico));
    }
    // Real: caminar los registros del directorio central (desplazamiento y
    // tamaño clásicos, o los de 64 bits si los clásicos son centinela). Si el
    // cierre miente por lo bajo, el recorrido manda; si miente por lo alto,
    // manda el número declarado. Vale el mayor de los dos.
    let (tamano, desplazamiento) = match registro64 {
        Some(registro)
            if u32_en(libro, eocd + 12) == Some(u32::MAX)
                || u32_en(libro, eocd + 16) == Some(u32::MAX) =>
        {
            (u64_en(libro, registro + 40), u64_en(libro, registro + 48))
        }
        _ => (
            u32_en(libro, eocd + 12).map(u64::from),
            u32_en(libro, eocd + 16).map(u64::from),
        ),
    };
    let real = match (tamano, desplazamiento) {
        (Some(tamano), Some(desplazamiento)) => {
            contar_registros(libro, desplazamiento as usize, tamano as usize)
        }
        _ => None,
    };
    match (declarado, real) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    }
}

fn u32_en(bytes: &[u8], posicion: usize) -> Option<u32> {
    bytes
        .get(posicion..posicion + 4)
        .map(|v| u32::from_le_bytes([v[0], v[1], v[2], v[3]]))
}

/// Cuenta los registros `PK\x01\x02` caminando el directorio central por sus
/// longitudes, sin fiarse del contador declarado. Solo vale si el recorrido
/// cubre el directorio exacto; si no, `None`.
fn contar_registros(libro: &[u8], desplazamiento: usize, tamano: usize) -> Option<u64> {
    let fin = desplazamiento.checked_add(tamano)?;
    if fin > libro.len() {
        return None;
    }
    let (mut posicion, mut cuenta) = (desplazamiento, 0_u64);
    while posicion < fin {
        if libro.get(posicion..posicion + 4) != Some(b"PK\x01\x02") {
            return None;
        }
        let nombre = u16_en(libro, posicion + 28)? as usize;
        let extra = u16_en(libro, posicion + 30)? as usize;
        let comentario = u16_en(libro, posicion + 32)? as usize;
        posicion = posicion.checked_add(46 + nombre + extra + comentario)?;
        cuenta += 1;
    }
    if posicion == fin { Some(cuenta) } else { None }
}

fn revisar_nombre(nombre: &str) -> Result<(), Rechazo> {
    let malo = nombre.starts_with('/')
        || nombre.contains(['\\', ':', '\0'])
        || nombre
            .split('/')
            .any(|tramo| matches!(tramo, "" | "." | ".."));
    if malo { Err(Rechazo::danado()) } else { Ok(()) }
}

/// Lo que no se admite por su lugar en el paquete.
fn revisar_contenido(clave: &str) -> Result<(), Rechazo> {
    if clave.contains("vbaproject") || clave.contains("/macrosheets/") {
        Err(con_macros())
    } else if clave.contains("/embeddings/") || clave.contains("/activex/") {
        Err(con_objetos())
    } else if clave.contains("/externallinks/") {
        Err(con_vinculos())
    } else {
        Ok(())
    }
}

fn revisar_entrada(clave: &str, lector: &mut impl BufRead) -> Result<Option<Parte>, Rechazo> {
    let inicio = lector.fill_buf().map_err(|_| Rechazo::danado())?;
    if inicio.starts_with(FIRMA_ZIP) || inicio.starts_with(FIRMA_OLE) {
        return Err(con_objetos());
    }
    if [".xml", ".rels", ".vml"]
        .iter()
        .any(|fin| clave.ends_with(fin))
    {
        // Con otra codificación la revisión y la lectura podrían ver cosas
        // distintas.
        if inicio.starts_with(b"\xff\xfe") || inicio.starts_with(b"\xfe\xff") || inicio.contains(&0)
        {
            return Err(Rechazo::danado());
        }
        return revisar_xml(clave, lector).map(Some);
    }
    io::copy(lector, &mut io::sink()).map_err(|_| Rechazo::danado())?;
    Ok(None)
}

fn atributo(elemento: &BytesStart<'_>, nombre: &str) -> Result<Option<String>, Rechazo> {
    for atributo in elemento.attributes() {
        let atributo = atributo.map_err(|_| Rechazo::danado())?;
        if atributo.key.local_name().as_ref() == nombre {
            let valor = atributo
                .normalized_value(XmlVersion::Implicit1_0)
                .map_err(|_| Rechazo::danado())?;
            return Ok(Some(valor.into_owned()));
        }
    }
    Ok(None)
}

fn activo(elemento: &BytesStart<'_>, nombre: &str) -> Result<bool, Rechazo> {
    Ok(atributo(elemento, nombre)?.is_some_and(|v| matches!(v.trim(), "1" | "true" | "on")))
}

/// Fila y columna de una referencia como `B12`.
fn referencia(texto: &str) -> Option<(u32, u32)> {
    let texto = texto.trim().replace('$', "");
    let corte = texto.find(|c: char| c.is_ascii_digit())?;
    let (letras, digitos) = texto.split_at(corte);
    if letras.is_empty() || letras.len() > 3 || !digitos.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut columna = 0;
    for letra in letras.bytes() {
        if !letra.is_ascii_alphabetic() {
            return None;
        }
        columna = columna * 26 + u32::from(letra.to_ascii_uppercase() - b'A') + 1;
    }
    let fila: u32 = digitos.parse().ok()?;
    ((1..=ULTIMA_FILA).contains(&fila) && columna <= ULTIMA_COLUMNA).then_some((fila, columna))
}

/// Las dos esquinas de un rango como `A1:F20` o de una sola celda.
fn rango(texto: &str) -> Option<((u32, u32), (u32, u32))> {
    let (desde, hasta) = texto.split_once(':').unwrap_or((texto, texto));
    let (a, b) = (referencia(desde)?, referencia(hasta)?);
    Some(((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1))))
}

/// Las coordenadas de una hoja, mientras se recorre.
#[derive(Default)]
struct Usado {
    desde: Option<(u32, u32)>,
    hasta: (u32, u32),
}

impl Usado {
    fn incluir(&mut self, (fila, columna): (u32, u32)) -> Result<(), Rechazo> {
        if fila > MAXIMO_DE_FILAS_POR_HOJA {
            return Err(Rechazo::Limite(Tope::Filas));
        }
        if columna > MAXIMO_DE_COLUMNAS {
            return Err(Rechazo::Limite(Tope::Columnas));
        }
        let desde = self.desde.get_or_insert((fila, columna));
        *desde = (desde.0.min(fila), desde.1.min(columna));
        self.hasta = (self.hasta.0.max(fila), self.hasta.1.max(columna));
        Ok(())
    }

    fn celdas(&self) -> u64 {
        self.desde.map_or(0, |(fila, columna)| {
            u64::from(self.hasta.0 - fila + 1) * u64::from(self.hasta.1 - columna + 1)
        })
    }
}

/// Dónde está el lector dentro de `sheetData`.
#[derive(Clone, Copy, PartialEq)]
enum Lugar {
    Fuera,
    Datos,
    Fila,
    Celda,
}

fn revisar_xml(clave: &str, lector: &mut impl BufRead) -> Result<Parte, Rechazo> {
    let mut parte = Parte::default();
    let mut xml = Reader::from_reader(lector);
    // Igual que calamine: `<c/>` llega como `<c></c>`.
    xml.config_mut().expand_empty_elements = true;
    let mut lugar = Lugar::Fuera;
    let mut usado = Usado::default();
    let (mut con_datos, mut fila, mut columna) = (false, 0, 0);
    let mut tabla: Option<((u32, u32), u32)> = None;
    let mut columna_de_tabla = 0;
    // Profundidad de elementos: al llegar al fin tiene que quedar en cero —
    // una raíz sin cerrar es un archivo dañado aunque calamine lo tolere (H6).
    let mut profundidad: i64 = 0;
    // Cadena compartida en curso (<si>): solo se cuentan sus caracteres de
    // texto, sin guardarlo, para aplicar el tope de 4 000 se use o no (H2).
    let (mut en_si, mut en_t, mut caracteres_si) = (false, false, 0_usize);
    // Texto de un <definedName> (con su atributo name) y de un <f> de gráfico,
    // acotado: decidir si apunta fuera del libro sin cargar el paquete (H1, H4).
    let mut definido: Option<(String, String, bool)> = None;
    let mut grafico_f: Option<(String, bool)> = None;
    let mut bufer = Vec::new();
    loop {
        bufer.clear();
        let evento = xml
            .read_event_into(&mut bufer)
            .map_err(|_| Rechazo::danado())?;
        match evento {
            Event::Eof => break,
            Event::DocType(_) => {
                return Err(Rechazo::invalido(
                    "El archivo tiene definiciones que Excel no escribe. Copia los datos a un \
                     libro nuevo.",
                ));
            }
            Event::Decl(declaracion) => {
                if let Some(codificacion) = declaracion.encoding() {
                    let codificacion = codificacion.map_err(|_| Rechazo::danado())?;
                    if !["utf-8", "utf8", "us-ascii"]
                        .iter()
                        .any(|c| codificacion.trim().eq_ignore_ascii_case(c))
                    {
                        return Err(Rechazo::danado());
                    }
                }
            }
            Event::Start(elemento) => {
                profundidad += 1;
                let nombre = elemento.local_name();
                if parte.raiz.is_empty() {
                    parte.raiz = nombre.as_ref().to_owned();
                }
                match (nombre.as_ref(), lugar) {
                    ("sheetData", Lugar::Fuera) if !con_datos => {
                        con_datos = true;
                        lugar = Lugar::Datos;
                    }
                    ("sheetData", _) => return Err(Rechazo::danado()),
                    ("row", Lugar::Datos) => {
                        let siguiente = match atributo(&elemento, "r")? {
                            Some(numero) => numero
                                .trim()
                                .parse()
                                .ok()
                                .filter(|n| (1..=ULTIMA_FILA).contains(n))
                                .ok_or_else(Rechazo::danado)?,
                            None => fila + 1,
                        };
                        // Una fila repetida o desordenada se leería dos veces.
                        if siguiente <= fila {
                            return Err(Rechazo::danado());
                        }
                        (fila, columna, lugar) = (siguiente, 0, Lugar::Fila);
                    }
                    ("c", Lugar::Fila) => {
                        let siguiente = match atributo(&elemento, "r")? {
                            Some(texto) => {
                                let (suya, columna) =
                                    referencia(&texto).ok_or_else(Rechazo::danado)?;
                                if suya != fila {
                                    return Err(Rechazo::danado());
                                }
                                columna
                            }
                            None => columna + 1,
                        };
                        if siguiente <= columna {
                            return Err(Rechazo::danado());
                        }
                        usado.incluir((fila, siguiente))?;
                        (columna, lugar) = (siguiente, Lugar::Celda);
                    }
                    ("row", Lugar::Fila | Lugar::Celda) | ("c", Lugar::Datos | Lugar::Celda) => {
                        return Err(Rechazo::danado());
                    }
                    ("f", Lugar::Celda) => {
                        parte.formula.get_or_insert((fila, columna));
                    }
                    ("si", _) if parte.raiz == "sst" => {
                        (en_si, en_t, caracteres_si) = (true, false, 0);
                    }
                    ("t", _) if en_si => {
                        en_t = true;
                    }
                    ("definedName", _) => {
                        let nombre = atributo(&elemento, "name")?.unwrap_or_default();
                        definido = Some((String::new(), nombre, false));
                    }
                    ("f", _) if parte.raiz == "chartSpace" => {
                        grafico_f = Some((String::new(), false));
                    }
                    ("dimension", Lugar::Fuera) if !con_datos => {
                        if let Some(texto) = atributo(&elemento, "ref")? {
                            let (desde, hasta) = rango(&texto).ok_or_else(Rechazo::danado)?;
                            usado.incluir(desde)?;
                            usado.incluir(hasta)?;
                        }
                    }
                    ("sheetProtection", _) if activo(&elemento, "sheet")? => {
                        return Err(protegido());
                    }
                    ("workbookProtection", _) => {
                        for candado in ["lockStructure", "lockWindows", "lockRevision"] {
                            if activo(&elemento, candado)? {
                                return Err(protegido());
                            }
                        }
                    }
                    ("externalReferences", _) => return Err(con_vinculos()),
                    ("oleObjects", _) => return Err(con_objetos()),
                    ("sheet", _) if parte.raiz == "workbook" => {
                        let oculta =
                            atributo(&elemento, "state")?.is_some_and(|estado| estado != "visible");
                        parte.hojas.push((
                            atributo(&elemento, "name")?.ok_or_else(Rechazo::danado)?,
                            atributo(&elemento, "id")?.ok_or_else(Rechazo::danado)?,
                            oculta,
                        ));
                        if parte.hojas.len() > MAXIMO_DE_HOJAS {
                            return Err(Rechazo::Limite(Tope::Hojas));
                        }
                    }
                    ("Relationship", _) if clave.ends_with(".rels") => {
                        parte.relaciones.push(revisar_relacion(&elemento)?);
                    }
                    ("Default" | "Override", _) if clave == "[content_types].xml" => {
                        revisar_tipo(&atributo(&elemento, "ContentType")?.unwrap_or_default())?;
                    }
                    ("table", _) if parte.raiz == "table" => {
                        let texto = atributo(&elemento, "ref")?.ok_or_else(Rechazo::danado)?;
                        let (desde, _) = rango(&texto).ok_or_else(Rechazo::danado)?;
                        let encabezados = match atributo(&elemento, "headerRowCount")? {
                            Some(cuantas) => {
                                cuantas.trim().parse().map_err(|_| Rechazo::danado())?
                            }
                            None => 1,
                        };
                        tabla = Some((desde, encabezados));
                    }
                    ("tableColumn", _) => columna_de_tabla += 1,
                    // Una columna calculada es una fórmula aunque sus celdas
                    // solo traigan el resultado, esté la tabla enlazada o no (H3).
                    ("calculatedColumnFormula", _) => {
                        let (fila_f, columna_f) = match tabla {
                            Some(((fila, columna), encabezados)) => (
                                fila.saturating_add(encabezados),
                                columna + columna_de_tabla - 1_u32.min(columna_de_tabla),
                            ),
                            None => (1, 1),
                        };
                        parte.formula.get_or_insert((fila_f, columna_f));
                    }
                    _ => {}
                }
            }
            Event::End(elemento) => {
                profundidad -= 1;
                if profundidad < 0 {
                    return Err(Rechazo::danado());
                }
                let cierre = elemento.local_name();
                match (cierre.as_ref(), lugar) {
                    ("sheetData", Lugar::Datos) => lugar = Lugar::Fuera,
                    ("row", Lugar::Fila) => lugar = Lugar::Datos,
                    ("c", Lugar::Celda) => lugar = Lugar::Fila,
                    _ => {}
                }
                match cierre.as_ref() {
                    "t" if en_si => en_t = false,
                    "si" if en_si => (en_si, en_t, caracteres_si) = (false, false, 0),
                    "definedName" if definido.is_some() => {
                        if let Some((texto, _nombre, desbordado)) = definido.take() {
                            revisar_nombre_definido(&texto, desbordado)?;
                        }
                    }
                    "f" if grafico_f.is_some() => {
                        if let Some((texto, _desbordado)) = grafico_f.take() {
                            let texto = quick_xml::escape::unescape(&texto)
                                .map_err(|_| Rechazo::danado())?;
                            if referencia_externa(&texto) {
                                return Err(con_vinculos());
                            }
                        }
                    }
                    _ => {}
                }
            }
            Event::Text(texto) => {
                if en_si && en_t {
                    let contenido =
                        quick_xml::escape::unescape(&texto).map_err(|_| Rechazo::danado())?;
                    caracteres_si = caracteres_si.saturating_add(contenido.chars().count());
                    if caracteres_si > MAXIMO_DE_CARACTERES {
                        return Err(Rechazo::Limite(Tope::Caracteres));
                    }
                } else if let Some((bufer, _, desbordado)) = &mut definido {
                    acumular_cotado(bufer, desbordado, &texto);
                } else if let Some((bufer, desbordado)) = &mut grafico_f {
                    acumular_cotado(bufer, desbordado, &texto);
                }
            }
            Event::CData(contenido) => {
                if en_si && en_t {
                    caracteres_si = caracteres_si.saturating_add(contenido.chars().count());
                    if caracteres_si > MAXIMO_DE_CARACTERES {
                        return Err(Rechazo::Limite(Tope::Caracteres));
                    }
                } else if let Some((bufer, _, desbordado)) = &mut definido {
                    acumular_cotado(bufer, desbordado, &contenido);
                } else if let Some((bufer, desbordado)) = &mut grafico_f {
                    acumular_cotado(bufer, desbordado, &contenido);
                }
            }
            _ => {}
        }
    }
    if parte.raiz.is_empty() || profundidad != 0 || definido.is_some() || grafico_f.is_some() {
        return Err(Rechazo::danado());
    }
    parte.rectangulo = usado.celdas();
    Ok(parte)
}

/// Cuánto texto de un nombre definido o de un `<f>` de gráfico se guarda para
/// clasificarlo. Las referencias reales son cortas; pasado este tamaño se
/// decide por lo ya leído y el resto se descarta.
const TOPE_TEXTO_CLASIFICADO: usize = 8_192;

fn acumular_cotado(bufer: &mut String, desbordado: &mut bool, fragmento: &str) {
    if *desbordado {
        return;
    }
    if bufer.len() + fragmento.len() <= TOPE_TEXTO_CLASIFICADO {
        bufer.push_str(fragmento);
        return;
    }
    let mut corte = TOPE_TEXTO_CLASIFICADO.saturating_sub(bufer.len());
    while corte > 0 && !fragmento.is_char_boundary(corte) {
        corte -= 1;
    }
    bufer.push_str(&fragmento[..corte]);
    *desbordado = true;
}

/// Un `<definedName>` solo se admite si es un rango simple del propio libro
/// (los de Excel —área de impresión, títulos, filtro— lo son). Lo que apunta a
/// otro libro es un vínculo externo; cualquier otra cosa —fórmulas, constantes,
/// referencias estructuradas— es una fórmula guardada (H1).
fn revisar_nombre_definido(crudo: &str, desbordado: bool) -> Result<(), Rechazo> {
    let texto = quick_xml::escape::unescape(crudo).map_err(|_| Rechazo::danado())?;
    if referencia_externa(&texto) {
        return Err(con_vinculos());
    }
    // Nombres rotos que Excel deja en libros con años de uso (`#REF!` a secas o
    // con su hoja, `#NAME?` en los ocultos `_xlfn.*`) y constantes (un número,
    // un texto entre comillas, `TRUE`/`FALSE`) no calculan nada ni apuntan a
    // otro libro: se aceptan tal cual (1e-A).
    if es_valor_de_error(&texto) || es_constante(&texto) {
        return Ok(());
    }
    if desbordado || !es_rango_simple(&texto) {
        return Err(Rechazo::invalido(
            "Hay una fórmula en un nombre definido. Cópialo como valores o quita el nombre.",
        ));
    }
    Ok(())
}

/// ¿Apunta el texto, antes del primer `!`, a un libro externo? En la parte de
/// hoja citada entre comillas, el segmento `[libro]` es externo si está al
/// principio o tras la ruta (`\`, `/`, `:`) y queda nombre de hoja detrás; un
/// `[` dentro del nombre («Hoja [1]») no lo es. Sin comillas vale la misma idea
/// con el primer `[...]`.
fn referencia_externa(texto: &str) -> bool {
    let Some(posicion) = texto.find('!') else {
        return false;
    };
    let prefijo = &texto[..posicion];
    let bytes = prefijo.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\'' {
            // Segmento citado: '' es una comilla literal dentro del nombre.
            let mut contenido: Vec<u8> = Vec::new();
            let mut j = i + 1;
            let mut cerrado = false;
            while j < bytes.len() {
                if bytes[j] == b'\'' {
                    if bytes.get(j + 1) == Some(&b'\'') {
                        contenido.push(b'\'');
                        j += 2;
                    } else {
                        cerrado = true;
                        break;
                    }
                } else {
                    contenido.push(bytes[j]);
                    j += 1;
                }
            }
            if !cerrado {
                return false;
            }
            let contenido = String::from_utf8_lossy(&contenido);
            return contenido_externo(&contenido);
        }
        i += 1;
    }
    if let Some(apertura) = prefijo.find('[')
        && let Some(cierre) = prefijo[apertura..].find(']')
    {
        return apertura + cierre + 1 < prefijo.len();
    }
    false
}

fn contenido_externo(contenido: &str) -> bool {
    let Some(apertura) = contenido.find('[') else {
        return false;
    };
    let Some(relativo) = contenido[apertura..].find(']') else {
        return false;
    };
    let cierre = apertura + relativo;
    if cierre + 1 >= contenido.len() {
        return false; // el corchete cierra el nombre: corchetes de la hoja
    }
    apertura == 0 || matches!(contenido[..apertura].chars().last(), Some('\\' | '/' | ':'))
}

/// Un rango simple: celdas, columnas o filas completas, con hoja propia opcional
/// (`Hoja!$A$1`, `'Hoja Uno'!$A:$B`, `$1:$2`). Varias áreas separadas por comas
/// fuera de comillas también cuentan (área de impresión múltiple).
fn es_rango_simple(texto: &str) -> bool {
    let texto = texto.trim();
    if texto.is_empty() {
        return false;
    }
    dividir_por_comas(texto)
        .iter()
        .all(|item| es_item_simple(item.trim()))
}

fn dividir_por_comas(texto: &str) -> Vec<&str> {
    let bytes = texto.as_bytes();
    let (mut partes, mut inicio, mut en_comillas, mut i) = (Vec::new(), 0, false, 0);
    while i < bytes.len() {
        match bytes[i] {
            b'\'' if en_comillas && bytes.get(i + 1) == Some(&b'\'') => i += 1,
            b'\'' => en_comillas = !en_comillas,
            b',' if !en_comillas => {
                partes.push(&texto[inicio..i]);
                inicio = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    partes.push(&texto[inicio..]);
    partes
}

fn es_item_simple(item: &str) -> bool {
    if item.is_empty() {
        return false;
    }
    let rango = if let Some(mut resto) = item.strip_prefix('\'') {
        // Hoja citada: se salta hasta la comilla de cierre ('' = literal).
        loop {
            match resto.find('\'') {
                Some(0) if resto[1..].starts_with('\'') => resto = &resto[2..],
                Some(0) => break resto[1..].strip_prefix('!'),
                Some(n) => {
                    resto = &resto[n..];
                    continue;
                }
                None => return false,
            }
        }
    } else if let Some((hoja, resto)) = item.split_once('!') {
        if hoja.is_empty()
            || hoja.chars().any(|c| {
                matches!(
                    c,
                    ' ' | '\t'
                        | '\''
                        | ','
                        | '['
                        | ']'
                        | ':'
                        | '('
                        | ')'
                        | '+'
                        | '-'
                        | '*'
                        | '/'
                        | '^'
                        | '&'
                        | '='
                        | '<'
                        | '>'
                        | '"'
                        | ';'
                )
            })
        {
            return false;
        }
        Some(resto)
    } else {
        Some(item)
    };
    let Some(rango) = rango else { return false };
    // Un número pelado sin hoja ni `$` ni `:` es una constante, no una fila.
    if !item.contains('!')
        && !rango.contains(':')
        && !rango.starts_with('$')
        && !rango.is_empty()
        && rango.bytes().all(|b| b.is_ascii_digit())
    {
        return false;
    }
    let mut tokens = rango.split(':');
    let primero = tokens.next().unwrap_or_default();
    if !es_token_de_rango(primero) {
        return false;
    }
    match tokens.next() {
        None => true,
        Some(segundo) => tokens.next().is_none() && es_token_de_rango(segundo),
    }
}

/// Celda (`A1`, `$B$12`), columna completa (`A`, `$B`) o fila completa (`1`, `$2`).
fn es_token_de_rango(token: &str) -> bool {
    let mut chars = token.chars().peekable();
    if chars.peek() == Some(&'$') {
        chars.next();
    }
    let mut letras = 0;
    while matches!(chars.peek(), Some(c) if c.is_ascii_alphabetic()) {
        chars.next();
        letras += 1;
    }
    let segundo_dolar = chars.peek() == Some(&'$');
    if segundo_dolar {
        chars.next();
    }
    let mut digitos = 0;
    while matches!(chars.peek(), Some(c) if c.is_ascii_digit()) {
        chars.next();
        digitos += 1;
    }
    if chars.next().is_some() || (letras == 0 && digitos == 0) {
        return false;
    }
    (1..=3).contains(&letras) && digitos > 0
        || (1..=3).contains(&letras) && digitos == 0 && !segundo_dolar
        || letras == 0 && digitos > 0 && !segundo_dolar
}

/// Los valores de error de Excel, solos o tras su hoja (`#REF!`,
/// `'Hoja vieja'!#REF!`). Con cualquier operador detrás ya no es el valor solo.
fn es_valor_de_error(texto: &str) -> bool {
    const ERRORES: [&str; 14] = [
        "#REF!",
        "#NAME?",
        "#VALUE!",
        "#DIV/0!",
        "#N/A",
        "#NULL!",
        "#NUM!",
        "#SPILL!",
        "#CALC!",
        "#FIELD!",
        "#BLOCKED!",
        "#CONNECT!",
        "#UNKNOWN!",
        "#GETTING_DATA",
    ];
    let texto = texto.trim().strip_prefix('=').unwrap_or(texto.trim());
    if ERRORES.iter().any(|e| texto.eq_ignore_ascii_case(e)) {
        return true;
    }
    let Some(resto) = quitar_hoja(texto) else {
        return false;
    };
    ERRORES.iter().any(|e| resto.eq_ignore_ascii_case(e))
}

/// Quita el prefijo de hoja (`Hoja!` o `'Hoja Uno'!`) y deja el resto; `None` si
/// no hay prefijo válido. El nombre de la hoja en sí no se comprueba aquí.
fn quitar_hoja(texto: &str) -> Option<&str> {
    if let Some(resto) = texto.strip_prefix('\'') {
        let mut resto = resto;
        loop {
            match resto.find('\'') {
                Some(0) if resto[1..].starts_with('\'') => resto = &resto[2..],
                Some(0) => return resto[1..].strip_prefix('!'),
                Some(n) => resto = &resto[n..],
                None => return None,
            }
        }
    }
    let (hoja, resto) = texto.split_once('!')?;
    if hoja.is_empty() || hoja.contains([' ', '\t', '\'', '[', ']', ':']) {
        return None;
    }
    Some(resto)
}

/// Una constante de Excel: número, texto entre comillas o `TRUE`/`FALSE`.
/// Solo se acepta si cubre todo el texto (con el `=` inicial opcional, como lo
/// muestra la barra de fórmulas); nada de esto calcula nada.
fn es_constante(texto: &str) -> bool {
    let texto = texto.trim();
    let texto = texto.strip_prefix('=').unwrap_or(texto).trim();
    if texto.is_empty() {
        return false;
    }
    if texto.eq_ignore_ascii_case("TRUE") || texto.eq_ignore_ascii_case("FALSE") {
        return true;
    }
    if let Some(resto) = texto.strip_prefix('"') {
        // Cadena literal: "" dentro es una comilla literal; debe cerrar al final.
        let mut chars = resto.chars().peekable();
        loop {
            match chars.next() {
                Some('"') if chars.peek() == Some(&'"') => {
                    chars.next();
                }
                Some('"') => return chars.next().is_none(),
                Some(_) => {}
                None => return false,
            }
        }
    }
    // Número: signo opcional, dígitos con punto y exponente opcionales.
    texto
        .bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E'))
        && texto.parse::<f64>().is_ok()
        && texto.bytes().any(|b| b.is_ascii_digit())
}

fn revisar_tipo(tipo: &str) -> Result<(), Rechazo> {
    let tipo = tipo.to_ascii_lowercase();
    if ["macroenabled", "vbaproject", "macrosheet", "dialogsheet"]
        .iter()
        .any(|t| tipo.contains(t))
    {
        Err(con_macros())
    } else if tipo.contains("activex") || tipo.contains("oleobject") {
        Err(con_objetos())
    } else if tipo.contains("externallink") {
        Err(con_vinculos())
    } else if tipo.ends_with(".main+xml") && tipo != LIBRO {
        Err(Rechazo::invalido(
            "El archivo no es un libro de Excel. Guárdalo como «Libro de Excel (.xlsx)».",
        ))
    } else {
        Ok(())
    }
}

/// `id`, tipo y destino. Una relación que sale del paquete no se admite, ni
/// siquiera un hipervínculo.
fn revisar_relacion(elemento: &BytesStart<'_>) -> Result<(String, String, String), Rechazo> {
    if atributo(elemento, "TargetMode")?.is_some_and(|modo| modo.eq_ignore_ascii_case("external")) {
        return Err(con_vinculos());
    }
    let tipo = atributo(elemento, "Type")?.unwrap_or_default();
    let corto = tipo.rsplit('/').next().unwrap_or_default().to_owned();
    match corto.to_ascii_lowercase().as_str() {
        "vbaproject" | "xlmacrosheet" | "xlintlmacrosheet" | "dialogsheet" => {
            return Err(con_macros());
        }
        "oleobject" | "package" | "activexcontrolbinary" => return Err(con_objetos()),
        "externallink" | "externallinkpath" => return Err(con_vinculos()),
        _ => {}
    }
    Ok((
        atributo(elemento, "Id")?.unwrap_or_default(),
        corto,
        atributo(elemento, "Target")?.unwrap_or_default(),
    ))
}

/// La parte a la que apunta una relación, en minúsculas.
fn destino(carpeta: &str, destino: &str) -> String {
    let mut tramos: Vec<&str> = if destino.starts_with('/') {
        Vec::new()
    } else {
        carpeta.split('/').filter(|t| !t.is_empty()).collect()
    };
    for tramo in destino.split('/') {
        match tramo {
            "" | "." => {}
            ".." => {
                tramos.pop();
            }
            otro => tramos.push(otro),
        }
    }
    tramos.join("/").to_ascii_lowercase()
}

/// Las relaciones de una parte y la carpeta desde la que se resuelven.
fn relaciones<'a>(
    partes: &'a HashMap<String, Parte>,
    parte: &str,
) -> (String, &'a [(String, String, String)]) {
    let (carpeta, archivo) = parte.rsplit_once('/').unwrap_or(("", parte));
    let separador = if carpeta.is_empty() { "" } else { "/" };
    let rels = partes
        .get(&format!("{carpeta}{separador}_rels/{archivo}.rels"))
        .map_or(&[][..], |p| p.relaciones.as_slice());
    (carpeta.to_owned(), rels)
}

/// Une el libro con sus hojas y aplica lo que depende de todas juntas.
fn resolver(partes: &HashMap<String, Parte>) -> Result<Vec<Hoja>, Rechazo> {
    let (carpeta, del_paquete) = relaciones(partes, "");
    let ruta = del_paquete
        .iter()
        .find(|(_, tipo, _)| tipo == "officeDocument")
        .map(|(_, _, a)| destino(&carpeta, a))
        .ok_or_else(Rechazo::danado)?;
    let libro = partes
        .get(&ruta)
        .filter(|p| p.raiz == "workbook")
        .ok_or_else(Rechazo::danado)?;
    if partes.values().map(|p| p.rectangulo).sum::<u64>() > MAXIMO_DE_CELDAS {
        return Err(Rechazo::Limite(Tope::Celdas));
    }
    let (carpeta, del_libro) = relaciones(partes, &ruta);
    let mut hojas: Vec<Hoja> = Vec::new();
    for (nombre, id, oculta) in &libro.hojas {
        let (_, tipo, a) = del_libro
            .iter()
            .find(|(suyo, _, _)| suyo == id)
            .ok_or_else(Rechazo::danado)?;
        // Una hoja de gráfico no tiene filas.
        if tipo == "chartsheet" {
            continue;
        }
        let ruta = destino(&carpeta, a);
        let hoja = partes
            .get(&ruta)
            .filter(|p| tipo == "worksheet" && p.raiz == "worksheet")
            .ok_or_else(Rechazo::danado)?;
        let (carpeta, suyas) = relaciones(partes, &ruta);
        let de_tablas = suyas
            .iter()
            .filter(|(_, tipo, _)| tipo == "table")
            .filter_map(|(_, _, a)| partes.get(&destino(&carpeta, a))?.formula);
        if let Some((fila, columna)) = hoja.formula.into_iter().chain(de_tablas).min() {
            return Err(Rechazo::invalido(format!(
                "Hay una fórmula en la hoja «{nombre}», fila {fila}, columna {columna} (celda {}). \
                 Copia la hoja y pégala como valores.",
                celda(fila, columna)
            )));
        }
        if hojas.iter().any(|h| h.nombre == *nombre) {
            return Err(Rechazo::danado());
        }
        hojas.push(Hoja {
            nombre: nombre.clone(),
            oculta: *oculta,
        });
    }
    // Una fórmula en una parte que el libro no enlaza —incluidas las tablas
    // huérfanas— tampoco debería estar (H3).
    if hojas.is_empty() || partes.values().any(|p| p.formula.is_some()) {
        return Err(Rechazo::danado());
    }
    Ok(hojas)
}
