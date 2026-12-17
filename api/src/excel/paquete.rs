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
    MAXIMO_DE_CELDAS, MAXIMO_DE_COLUMNAS, MAXIMO_DE_FILAS_POR_HOJA, MAXIMO_DE_HOJAS,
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
                    // solo traigan el resultado.
                    ("calculatedColumnFormula", _) => {
                        if let Some(((fila, columna), encabezados)) = tabla {
                            parte.formula.get_or_insert((
                                fila.saturating_add(encabezados),
                                columna + columna_de_tabla - 1_u32.min(columna_de_tabla),
                            ));
                        }
                    }
                    _ => {}
                }
            }
            Event::End(elemento) => match (elemento.local_name().as_ref(), lugar) {
                ("sheetData", Lugar::Datos) => lugar = Lugar::Fuera,
                ("row", Lugar::Fila) => lugar = Lugar::Datos,
                ("c", Lugar::Celda) => lugar = Lugar::Fila,
                _ => {}
            },
            _ => {}
        }
    }
    if parte.raiz.is_empty() {
        return Err(Rechazo::danado());
    }
    parte.rectangulo = usado.celdas();
    Ok(parte)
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
    // Una fórmula en una parte que el libro no enlaza tampoco debería estar.
    if hojas.is_empty()
        || partes
            .values()
            .any(|p| p.raiz != "table" && p.formula.is_some())
    {
        return Err(Rechazo::danado());
    }
    Ok(hojas)
}
