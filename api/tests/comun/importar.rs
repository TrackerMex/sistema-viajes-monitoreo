//! Libros de Excel inventados y el envío multipart de las pruebas de
//! importación (migracion-importar-informes, R8–R16).

use std::io::{Cursor, Write};

use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, header};
use serde_json::{Map, Value, json};
use tower::ServiceExt;
use tracker_api::domain::horarios::segundos_de;
use tracker_api::domain::importaciones::Destino;
use zip::CompressionMethod;
use zip::write::SimpleFileOptions;

use super::lectura::{Api, Respuesta};

pub const TIPO_XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
const NS: &str = "xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" \
                  xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"";
const RELACIONES: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
pub const TIPO_DE_RELACION: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// El lector de libros es el programa de la API, no el de las pruebas.
pub fn usar_el_lector() {
    tracker_api::excel::proceso::usar_programa(env!("CARGO_BIN_EXE_tracker-api").into());
}

/// Una celda de prueba.
#[derive(Debug, Clone)]
pub enum C {
    Nada,
    T(String),
    N(f64),
    /// Un número con formato de fecha y hora.
    F(f64),
    /// El XML de la celda con `{ref}` en el lugar de su coordenada.
    Xml(String),
}

impl From<&str> for C {
    fn from(texto: &str) -> Self {
        if texto.is_empty() {
            Self::Nada
        } else {
            Self::T(texto.to_owned())
        }
    }
}

pub fn escapar(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn coordenada(fila: usize, columna: usize) -> String {
    let (mut letras, mut resto) = (String::new(), columna);
    while resto > 0 {
        resto -= 1;
        letras.insert(0, char::from(b'A' + (resto % 26) as u8));
        resto /= 26;
    }
    format!("{letras}{fila}")
}

/// Serial de Excel, sistema de 1900, de `AAAA-MM-DDTHH:MM:SS` en hora de México.
pub fn serial(momento: &str) -> f64 {
    let instante = segundos_de(&format!("{momento}-06:00")).expect("momento de prueba");
    // 46 023 es el 2026-01-01.
    let referencia = segundos_de("2026-01-01T00:00:00-06:00").unwrap();
    46_023.0 + (instante - referencia) as f64 / 86_400.0
}

fn celda(fila: usize, columna: usize, celda: &C) -> String {
    let r = coordenada(fila, columna);
    match celda {
        C::Nada => String::new(),
        C::T(texto) => format!(
            "<c r=\"{r}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
            escapar(texto)
        ),
        C::N(numero) => format!("<c r=\"{r}\"><v>{numero}</v></c>"),
        C::F(numero) => format!("<c r=\"{r}\" s=\"1\"><v>{numero}</v></c>"),
        C::Xml(xml) => xml.replace("{ref}", &r),
    }
}

/// El XML de una hoja con estas filas, desde la 1.
pub fn hoja(filas: &[Vec<C>]) -> String {
    let numeradas: Vec<(usize, &Vec<C>)> = (1..).zip(filas).collect();
    hoja_numerada(&numeradas, "")
}

/// Filas con su número, y lo que sigue a `sheetData`.
pub fn hoja_numerada(filas: &[(usize, &Vec<C>)], despues: &str) -> String {
    let mut datos = String::new();
    for (fila, celdas) in filas {
        datos += &format!("<row r=\"{fila}\">");
        for (columna, valor) in (1..).zip(celdas.iter()) {
            datos += &celda(*fila, columna, valor);
        }
        datos += "</row>";
    }
    hoja_con(&datos, despues)
}

/// Una hoja con las filas ya escritas en XML.
pub fn hoja_con(datos: &str, despues: &str) -> String {
    format!("<worksheet {NS}><sheetData>{datos}</sheetData>{despues}</worksheet>")
}

/// Las partes de un libro, que cada prueba cambia a su gusto.
#[derive(Clone)]
pub struct Libro(pub Vec<(String, Vec<u8>)>);

impl Libro {
    pub fn nuevo(hojas: &[(&str, String)]) -> Self {
        Self::con_estados(
            &hojas
                .iter()
                .map(|(nombre, xml)| (*nombre, "", xml.clone()))
                .collect::<Vec<_>>(),
        )
    }

    /// Nombre, atributos de `<sheet>` (p. ej. `state="hidden"`) y XML.
    pub fn con_estados(hojas: &[(&str, &str, String)]) -> Self {
        let (mut del_libro, mut relaciones, mut tipos) =
            (String::new(), String::new(), String::new());
        for (i, (nombre, estado, _)) in (1..).zip(hojas) {
            del_libro += &format!(
                "<sheet name=\"{}\" sheetId=\"{i}\" {estado} r:id=\"rId{i}\"/>",
                escapar(nombre)
            );
            relaciones += &format!(
                "<Relationship Id=\"rId{i}\" Type=\"{TIPO_DE_RELACION}/worksheet\" \
                 Target=\"worksheets/sheet{i}.xml\"/>"
            );
            tipos += &format!(
                "<Override PartName=\"/xl/worksheets/sheet{i}.xml\" ContentType=\"application/\
                 vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>"
            );
        }
        let texto = |nombre: &str, xml: String| {
            (
                nombre.to_owned(),
                format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>{xml}").into_bytes(),
            )
        };
        let mut partes = vec![
            texto(
                "[Content_Types].xml",
                format!(
                    "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
                     <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
                     <Override PartName=\"/xl/workbook.xml\" ContentType=\"{TIPO_XLSX}.main+xml\"/>\
                     {tipos}</Types>"
                ),
            ),
            texto(
                "_rels/.rels",
                format!(
                    "<Relationships xmlns=\"{RELACIONES}\"><Relationship Id=\"rId1\" \
                     Type=\"{TIPO_DE_RELACION}/officeDocument\" Target=\"xl/workbook.xml\"/>\
                     </Relationships>"
                ),
            ),
            texto(
                "xl/workbook.xml",
                format!("<workbook {NS}><workbookPr/><sheets>{del_libro}</sheets></workbook>"),
            ),
            texto(
                "xl/_rels/workbook.xml.rels",
                format!("<Relationships xmlns=\"{RELACIONES}\">{relaciones}</Relationships>"),
            ),
            // El estilo 1 es fecha y hora (formato 22).
            texto(
                "xl/styles.xml",
                format!(
                    "<styleSheet {NS}><cellXfs count=\"2\"><xf numFmtId=\"0\"/>\
                     <xf numFmtId=\"22\"/></cellXfs></styleSheet>"
                ),
            ),
        ];
        for (i, (_, _, xml)) in (1..).zip(hojas) {
            partes.push(texto(&format!("xl/worksheets/sheet{i}.xml"), xml.clone()));
        }
        Self(partes)
    }

    pub fn con(mut self, nombre: &str, contenido: impl Into<Vec<u8>>) -> Self {
        self.0.push((nombre.to_owned(), contenido.into()));
        self
    }

    /// Cambia un texto de una parte; falla si no está.
    pub fn cambiar(mut self, nombre: &str, de: &str, a: &str) -> Self {
        let parte = self.0.iter_mut().find(|p| p.0 == nombre).expect(nombre);
        let texto = String::from_utf8(parte.1.clone()).unwrap();
        assert!(texto.contains(de), "{nombre} no tiene {de}");
        parte.1 = texto.replacen(de, a, 1).into_bytes();
        self
    }

    /// Las relaciones de una parte, con `(id, tipo, destino, más atributos)`.
    pub fn relacionar(self, rels: &str, tipo: &str, destino: &str, mas: &str) -> Self {
        self.con(
            rels,
            format!(
                "<Relationships xmlns=\"{RELACIONES}\"><Relationship Id=\"rId1\" \
                 Type=\"{TIPO_DE_RELACION}/{tipo}\" Target=\"{destino}\" {mas}/></Relationships>"
            ),
        )
    }

    pub fn bytes(&self) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opciones = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for (nombre, contenido) in &self.0 {
            zip.start_file(nombre.as_str(), opciones).unwrap();
            zip.write_all(contenido).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    /// Sin comprimir y sin revisar los nombres: `zip` no escribe repetidos.
    pub fn bytes_crudos(&self) -> Vec<u8> {
        let (mut datos, mut directorio) = (Vec::new(), Vec::new());
        for (nombre, contenido) in &self.0 {
            let desde = datos.len() as u32;
            let mut comun = Vec::new();
            comun.extend(20_u16.to_le_bytes());
            comun.extend([0; 2 + 2 + 2 + 2]);
            comun.extend(crc32(contenido).to_le_bytes());
            comun.extend((contenido.len() as u32).to_le_bytes());
            comun.extend((contenido.len() as u32).to_le_bytes());
            comun.extend((nombre.len() as u16).to_le_bytes());
            comun.extend(0_u16.to_le_bytes());
            datos.extend(b"PK\x03\x04");
            datos.extend(&comun);
            datos.extend(nombre.as_bytes());
            datos.extend(contenido);
            directorio.extend(b"PK\x01\x02");
            directorio.extend(20_u16.to_le_bytes());
            directorio.extend(&comun);
            directorio.extend([0; 2 + 2 + 2 + 4]);
            directorio.extend(desde.to_le_bytes());
            directorio.extend(nombre.as_bytes());
        }
        let (inicio, cuantas) = (datos.len() as u32, self.0.len() as u16);
        datos.extend(&directorio);
        datos.extend(b"PK\x05\x06");
        datos.extend([0; 4]);
        datos.extend(cuantas.to_le_bytes());
        datos.extend(cuantas.to_le_bytes());
        datos.extend((directorio.len() as u32).to_le_bytes());
        datos.extend(inicio.to_le_bytes());
        datos.extend([0; 2]);
        datos
    }
}

fn crc32(datos: &[u8]) -> u32 {
    !datos.iter().fold(!0_u32, |mut crc, byte| {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
        crc
    })
}

/// Una parte del multipart: nombre, archivo, tipo y contenido.
pub type Parte<'a> = (&'a str, Option<&'a str>, Option<&'a str>, &'a [u8]);

const LIMITE: &str = "limite-de-prueba";

pub fn cuerpo_multipart(partes: &[Parte<'_>]) -> Vec<u8> {
    let mut cuerpo = Vec::new();
    for (nombre, archivo, tipo, contenido) in partes {
        cuerpo.extend(
            format!("--{LIMITE}\r\nContent-Disposition: form-data; name=\"{nombre}\"").bytes(),
        );
        if let Some(archivo) = archivo {
            cuerpo.extend(format!("; filename=\"{archivo}\"").bytes());
        }
        if let Some(tipo) = tipo {
            cuerpo.extend(format!("\r\nContent-Type: {tipo}").bytes());
        }
        cuerpo.extend(b"\r\n\r\n");
        cuerpo.extend(*contenido);
        cuerpo.extend(b"\r\n");
    }
    cuerpo.extend(format!("--{LIMITE}--\r\n").bytes());
    cuerpo
}

/// El libro y sus opciones, como los manda la web.
pub fn partes<'a>(libro: &'a [u8], opciones: &'a [u8]) -> [Parte<'a>; 2] {
    [
        ("archivo", Some("viajes.xlsx"), Some(TIPO_XLSX), libro),
        ("opciones", None, Some("application/json"), opciones),
    ]
}

pub struct Peticion<'a> {
    pub ruta: &'a str,
    pub token: Option<String>,
    pub clave: Option<&'a str>,
    pub version: Option<&'a str>,
    pub cuerpo: Vec<u8>,
}

impl Api {
    pub async fn multipart(&self, peticion: Peticion<'_>) -> Respuesta {
        let mut armada = Request::builder()
            .method(Method::POST)
            .uri(peticion.ruta)
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={LIMITE}"),
            );
        if let Some(token) = peticion.token {
            armada = armada.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        if let Some(clave) = peticion.clave {
            armada = armada.header("Idempotency-Key", clave);
        }
        if let Some(version) = peticion.version {
            armada = armada.header(header::IF_MATCH, format!("\"{version}\""));
        }
        let respuesta = self
            .app
            .clone()
            .oneshot(armada.body(Body::from(peticion.cuerpo)).unwrap())
            .await
            .unwrap();
        let estado = respuesta.status();
        let cabeceras: HeaderMap = respuesta.headers().clone();
        let cuerpo = to_bytes(respuesta.into_body(), 64 * 1024 * 1024)
            .await
            .unwrap();
        Respuesta {
            estado,
            cabeceras,
            texto: String::from_utf8(cuerpo.to_vec()).unwrap(),
        }
    }

    /// `POST /importaciones/hojas` como `usuario`, con segundo factor.
    pub async fn inspeccionar(&self, usuario: i64, libro: &[u8], opciones: &Value) -> Respuesta {
        self.multipart(Peticion {
            ruta: "/api/v2/importaciones/hojas",
            token: Some(self.token_de(usuario, true)),
            clave: None,
            version: None,
            cuerpo: cuerpo_multipart(&partes(libro, opciones.to_string().as_bytes())),
        })
        .await
    }
}

// ── Un libro de viajes y sus opciones ───────────────────────────────────

/// Una fila de los 20 datos, en el orden de [`Destino::todos`]: la de un viaje
/// que se puede importar, con estos cambios.
pub fn fila(cambios: &[(&str, &str)]) -> Vec<C> {
    let cambios: Vec<(&str, C)> = cambios.iter().map(|(c, v)| (*c, C::from(*v))).collect();
    fila_con(&cambios)
}

pub fn fila_con(cambios: &[(&str, C)]) -> Vec<C> {
    let base = [
        ("folio", "IMP-1"),
        ("unidad", "B-201"),
        ("operador", "Juan Pérez"),
        ("fecha_inicio", "2026-12-17"),
        ("origen", "Patio León"),
        ("destino", "Querétaro"),
        ("salida_patio", "06:00"),
        ("cita_carga", "07:00"),
        ("salida_carga", "08:00"),
        ("descarga_programada", "12:00"),
    ];
    for (clave, _) in cambios {
        assert!(Destino::desde_clave(clave).is_some(), "{clave}");
    }
    Destino::todos()
        .map(|destino| {
            let clave = destino.clave();
            let cambio = cambios.iter().rev().find(|(c, _)| *c == clave);
            let propio = base.iter().find(|(c, _)| *c == clave);
            match (cambio, propio) {
                (Some((_, celda)), _) => celda.clone(),
                (None, Some((_, texto))) => C::from(*texto),
                (None, None) => C::Nada,
            }
        })
        .collect()
}

/// Otro viaje que no choca con los demás: su folio, B-202 y Ana Ruiz.
pub fn de_ana(folio: &str) -> [(&str, &str); 3] {
    [
        ("folio", folio),
        ("unidad", "B-202"),
        ("operador", "Ana Ruiz"),
    ]
}

pub fn encabezados() -> Vec<C> {
    Destino::todos().map(|d| C::from(d.nombre())).collect()
}

/// La hoja «Viajes» con los encabezados y estas filas desde la 2; una vacía no
/// se escribe, pero conserva su número.
pub fn libro(filas: &[Vec<C>]) -> Vec<u8> {
    let encabezados = encabezados();
    let mut numeradas = vec![(1, &encabezados)];
    numeradas.extend((2..).zip(filas).filter(|(_, fila)| !fila.is_empty()));
    Libro::nuevo(&[("Viajes", hoja_numerada(&numeradas, ""))]).bytes()
}

pub fn opciones(cambios: Value) -> Value {
    let mapeo: Map<String, Value> = Destino::todos()
        .map(|d| (d.clave().to_owned(), d.nombre().into()))
        .collect();
    super::programar::con(
        json!({ "cliente_id": 2, "hoja": "Viajes", "mapeo": mapeo }),
        cambios,
    )
}

pub fn clave(numero: u32) -> String {
    format!("6f0dc550-2379-48db-8b8c-{numero:012}")
}

pub async fn previsualizar(api: &Api, clave: &str, libro: &[u8], opciones: &Value) -> Respuesta {
    previsualizar_como(api, 1, clave, libro, opciones).await
}

pub async fn previsualizar_como(
    api: &Api,
    usuario: i64,
    clave: &str,
    libro: &[u8],
    opciones: &Value,
) -> Respuesta {
    api.multipart(Peticion {
        ruta: "/api/v2/importaciones/vistas-previas",
        token: Some(api.token_de(usuario, true)),
        clave: Some(clave),
        version: None,
        cuerpo: cuerpo_multipart(&partes(libro, opciones.to_string().as_bytes())),
    })
    .await
}

/// Confirma la vista previa que respondió la API.
pub async fn confirmar(
    api: &Api,
    vista: &Value,
    clave: &str,
    libro: &[u8],
    opciones: &Value,
) -> Respuesta {
    confirmar_como(api, 1, vista, clave, libro, opciones).await
}

pub async fn confirmar_como(
    api: &Api,
    usuario: i64,
    vista: &Value,
    clave: &str,
    libro: &[u8],
    opciones: &Value,
) -> Respuesta {
    let lote = &vista["lote_id"];
    api.multipart(Peticion {
        ruta: &format!("/api/v2/importaciones/vistas-previas/{lote}/confirmaciones"),
        token: Some(api.token_de(usuario, true)),
        clave: Some(clave),
        version: vista["version"].as_str(),
        cuerpo: cuerpo_multipart(&partes(libro, opciones.to_string().as_bytes())),
    })
    .await
}
