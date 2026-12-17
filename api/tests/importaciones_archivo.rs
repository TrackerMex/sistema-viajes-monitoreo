//! El libro que llega de fuera (migracion-importar-informes, R8, R9 y R27):
//! qué se acepta, con qué límites y qué queda cuando se rechaza.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use axum::http::{StatusCode, header};
use comun::importar::{
    C, Libro, Peticion, TIPO_XLSX, coordenada, cuerpo_multipart, hoja, hoja_con, hoja_numerada,
    partes, serial, usar_el_lector,
};
use comun::programar::montar;
use serde_json::{Value, json};
use sqlx::PgPool;
use tracker_api::domain::importaciones::celdas::{Celda, Epoca};
use tracker_api::domain::importaciones::{Destino, MAXIMO_DE_BYTES};
use tracker_api::error::AppError;
use tracker_api::excel::proceso::{self, Limites};
use tracker_api::excel::{FilasLeidas, HojaLeida, Orden, Rechazo, Salida, Seleccion, Tope, hijo};

const RUTA: &str = "/api/v2/importaciones/hojas";

const ENCABEZADOS: [&str; 10] = [
    "Folio",
    "Unidad",
    "Operador",
    "Fecha inicio",
    "Origen",
    "Destino",
    "Salida de patio",
    "Cita de carga",
    "Salida de carga",
    "Descarga programada",
];

fn texto(celdas: &[&str]) -> Vec<C> {
    celdas.iter().map(|t| C::from(*t)).collect()
}

fn fila_buena() -> Vec<C> {
    texto(&[
        "007",
        "B-201",
        "Juan Pérez",
        "2026-12-17",
        "Patio León",
        "Querétaro",
        "06:00",
        "07:00",
        "08:00",
        "12:00",
    ])
}

fn bueno() -> Libro {
    Libro::nuevo(&[("Viajes", hoja(&[texto(&ENCABEZADOS), fila_buena()]))])
}

fn inspeccionar(libro: &[u8]) -> Result<Vec<HojaLeida>, Rechazo> {
    let orden = Orden::Hojas {
        hoja: None,
        fila_encabezado: None,
    };
    match hijo::leer(&orden, libro)? {
        Salida::Hojas(hojas) => Ok(hojas),
        otra => panic!("{otra:?}"),
    }
}

fn seleccion(hoja: &str) -> Seleccion {
    Seleccion {
        hoja: hoja.to_owned(),
        fila_encabezado: None,
        mapeo: Destino::todos()
            .filter(|d| d.obligatorio())
            .map(|d| (d, d.nombre().to_owned()))
            .collect(),
        columnas: BTreeMap::new(),
        dia: None,
    }
}

fn seleccionar(libro: &[u8], seleccion: Seleccion) -> Result<FilasLeidas, Rechazo> {
    match hijo::leer(&Orden::Filas(seleccion), libro)? {
        Salida::Filas(filas) => Ok(filas),
        otra => panic!("{otra:?}"),
    }
}

/// El mensaje de un libro que se puede recibir, pero no procesar.
fn invalido(libro: &[u8]) -> String {
    match inspeccionar(libro) {
        Err(Rechazo::Invalido(mensaje)) => mensaje,
        otro => panic!("{otro:?}"),
    }
}

fn tope(libro: &[u8]) -> Tope {
    match inspeccionar(libro) {
        Err(Rechazo::Limite(tope)) => tope,
        otro => panic!("{otro:?}"),
    }
}

// ── R8: qué libro se lee ────────────────────────────────────────────────

#[test]
fn r8_hojas_encabezados_y_tipos_de_un_libro() {
    let mut fila = fila_buena();
    fila[3] = C::F(serial("2026-12-17T00:00:00"));
    fila[6] = C::F(0.25);
    fila[7] = C::F(serial("2026-12-17T07:00:00"));
    fila.push(C::Xml("<c r=\"{ref}\" t=\"b\"><v>1</v></c>".into()));
    fila.push(C::Xml("<c r=\"{ref}\" t=\"e\"><v>#N/A</v></c>".into()));
    fila.push(C::from("=SUMA(A1) es un texto"));
    let titulo = texto(&["Programación de la semana"]);
    let mut encabezados = texto(&ENCABEZADOS);
    encabezados.extend(texto(&[
        "Regreso requerido",
        "Notas internas",
        "Instrucciones",
    ]));
    let vacia = Vec::new();
    let libro = Libro::con_estados(&[
        (
            "Viajes & más",
            "",
            hoja_numerada(
                &[(2, &titulo), (4, &encabezados), (5, &vacia), (6, &fila)],
                "",
            ),
        ),
        ("Vieja", "state=\"veryHidden\"", hoja(&[])),
    ]);
    let hojas = inspeccionar(&libro.bytes()).unwrap();
    assert_eq!(
        hojas
            .iter()
            .map(|h| (h.nombre.as_str(), h.oculta))
            .collect::<Vec<_>>(),
        [("Viajes & más", false), ("Vieja", true)]
    );
    let viajes = &hojas[0];
    assert_eq!((viajes.fila_encabezado, viajes.filas), (4, 1));
    assert_eq!(viajes.columnas[0].columna.encabezado, "Folio");
    assert_eq!(viajes.columnas[0].destino, Some(Destino::Folio));
    assert_eq!(
        viajes.columnas[11].destino, None,
        "«Notas internas» no es clara"
    );
    let ejemplos: Vec<&str> = viajes.columnas.iter().map(|c| c.ejemplo.as_str()).collect();
    assert_eq!(
        ejemplos,
        [
            "007",
            "B-201",
            "Juan Pérez",
            "2026-12-17",
            "Patio León",
            "Querétaro",
            "06:00",
            "2026-12-17 07:00",
            "08:00",
            "12:00",
            "sí",
            "#ERROR",
            "=SUMA(A1) es un texto"
        ]
    );
    // Una hoja vacía no tiene encabezados y ofrece el orden fijo.
    assert_eq!((hojas[1].fila_encabezado, hojas[1].filas), (0, 0));
    assert_eq!(hojas[1].columnas.len(), 13);

    let filas = seleccionar(&libro.bytes(), seleccion("Viajes & más")).unwrap();
    assert_eq!(filas.epoca, Epoca::Desde1900);
    assert_eq!(
        filas.filas[0].numero, 6,
        "el número de Excel, no su posición"
    );
    assert_eq!(
        filas.filas[0].celdas[&Destino::Folio],
        Celda::Texto("007".into())
    );
    assert_eq!(
        filas.filas[0].celdas[&Destino::SalidaPatio],
        Celda::Fecha(0.25)
    );

    let de_1904 = libro.cambiar(
        "xl/workbook.xml",
        "<workbookPr/>",
        "<workbookPr date1904=\"1\"/>",
    );
    let filas = seleccionar(&de_1904.bytes(), seleccion("Viajes & más")).unwrap();
    assert_eq!(filas.epoca, Epoca::Desde1904);
}

#[test]
fn r8_los_textos_compartidos_se_leen_igual() {
    let compartidos = "<sst xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
        <si><t>Folio</t></si><si><t>Unidad</t></si><si><r><t>Ope</t></r><r><t>rador</t></r></si></sst>";
    let celdas = (0..3)
        .map(|i| C::Xml(format!("<c r=\"{{ref}}\" t=\"s\"><v>{i}</v></c>")))
        .collect::<Vec<_>>();
    let libro = Libro::nuevo(&[("Viajes", hoja(&[celdas]))])
        .con("xl/sharedStrings.xml", compartidos)
        .bytes();
    let hojas = inspeccionar(&libro).unwrap();
    assert_eq!(hojas[0].columnas[2].columna.encabezado, "Operador");
}

/// Sonda de la duda 5: la primera celda con fórmula, en el orden del libro,
/// aunque traiga el resultado guardado y sin importar su clase.
#[test]
fn r8_spike_calamine_fórmulas_y_tipos() {
    let con = |celda: &str| {
        let mut fila = fila_buena();
        fila[4] = C::Xml(celda.to_owned());
        Libro::nuevo(&[
            ("Limpia", hoja(&[texto(&ENCABEZADOS), fila_buena()])),
            ("Viajes", hoja(&[texto(&ENCABEZADOS), fila_buena(), fila])),
        ])
    };
    for (clase, celda) in [
        (
            "normal",
            "<c r=\"{ref}\" t=\"str\"><f>A1</f><v>Patio</v></c>",
        ),
        (
            "compartida",
            "<c r=\"{ref}\"><f t=\"shared\" ref=\"E3:E9\" si=\"0\">A1</f><v>1</v></c>",
        ),
        (
            "derivada",
            "<c r=\"{ref}\"><f t=\"shared\" si=\"0\"/><v>1</v></c>",
        ),
        (
            "matricial",
            "<c r=\"{ref}\"><f t=\"array\" ref=\"E3:E4\">A1:A2</f><v>1</v></c>",
        ),
        (
            "tabla de datos",
            "<c r=\"{ref}\"><f t=\"dataTable\" ref=\"E3:E4\" r1=\"A1\"/><v>1</v></c>",
        ),
        ("sin resultado", "<c r=\"{ref}\"><f>A1</f></c>"),
    ] {
        let mensaje = invalido(&con(celda).bytes());
        assert!(
            mensaje.contains("«Viajes», fila 3, columna 5 (celda E3)"),
            "{clase}: {mensaje}"
        );
    }
    // Una hoja oculta también cuenta, y manda la primera del libro.
    let formula = vec![C::Xml("<c r=\"{ref}\"><f>1+1</f><v>2</v></c>".into())];
    let oculta = Libro::con_estados(&[
        (
            "Oculta",
            "state=\"hidden\"",
            hoja(std::slice::from_ref(&formula)),
        ),
        ("Viajes", "", hoja(std::slice::from_ref(&formula))),
    ]);
    assert!(invalido(&oculta.bytes()).contains("«Oculta», fila 1, columna 1 (celda A1)"));
    // Una columna calculada de una tabla solo se ve en la tabla.
    let tabla = bueno()
        .relacionar(
            "xl/worksheets/_rels/sheet1.xml.rels",
            "table",
            "../tables/table1.xml",
            "",
        )
        .con(
            "xl/tables/table1.xml",
            "<table ref=\"A1:J2\"><tableColumns count=\"2\"><tableColumn id=\"1\" name=\"Folio\"/>\
             <tableColumn id=\"2\" name=\"Unidad\"><calculatedColumnFormula>1+1\
             </calculatedColumnFormula></tableColumn></tableColumns></table>",
        );
    assert!(invalido(&tabla.bytes()).contains("fila 2, columna 2 (celda B2)"));
    // Un formato condicional no es una fórmula de celda.
    let condicional = Libro::nuevo(&[(
        "Viajes",
        hoja_numerada(
            &[(1, &texto(&ENCABEZADOS)), (2, &fila_buena())],
            "<conditionalFormatting sqref=\"A1\"><cfRule type=\"expression\"><formula>A1=1\
             </formula></cfRule></conditionalFormatting><extLst><ext><f>Viajes!A1</f></ext></extLst>",
        ),
    )]);
    assert!(inspeccionar(&condicional.bytes()).is_ok());
}

#[test]
fn r8_un_libro_protegido_con_macros_vinculos_u_objetos_no_se_procesa() {
    let viajes = "xl/worksheets/sheet1.xml";
    let proteger = |candado: &str| {
        bueno().cambiar(
            viajes,
            "</sheetData>",
            &format!("</sheetData><sheetProtection {candado}/>"),
        )
    };
    let mut con_contraseña = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1".to_vec();
    con_contraseña.resize(4_096, 0);
    let rels = "xl/worksheets/_rels/sheet1.xml.rels";
    for (caso, libro, dice) in [
        ("contraseña o .xls", con_contraseña, "contraseña"),
        (
            "hoja protegida",
            proteger("sheet=\"1\" password=\"CC1A\"").bytes(),
            "protegido",
        ),
        (
            "estructura protegida",
            bueno()
                .cambiar(
                    "xl/workbook.xml",
                    "<sheets>",
                    "<workbookProtection lockStructure=\"1\"/><sheets>",
                )
                .bytes(),
            "protegido",
        ),
        (
            "macros por su tipo",
            bueno()
                .cambiar(
                    "[Content_Types].xml",
                    &format!("{TIPO_XLSX}.main+xml"),
                    "application/vnd.ms-excel.sheet.macroEnabled.main+xml",
                )
                .bytes(),
            "macros",
        ),
        (
            "macros por su parte",
            bueno().con("xl/vbaProject.bin", "x").bytes(),
            "macros",
        ),
        (
            "plantilla de Excel",
            bueno()
                .cambiar("[Content_Types].xml", "sheet.main+xml", "template.main+xml")
                .bytes(),
            "no es un libro",
        ),
        (
            "referencia a otro libro",
            bueno()
                .con("xl/externalLinks/externalLink1.xml", "<externalLink/>")
                .bytes(),
            "vínculos externos",
        ),
        (
            "hipervínculo",
            bueno()
                .relacionar(
                    rels,
                    "hyperlink",
                    "https://example.com/",
                    "TargetMode=\"External\"",
                )
                .bytes(),
            "vínculos externos",
        ),
        (
            "objeto incrustado",
            bueno().con("xl/embeddings/oleObject1.bin", "x").bytes(),
            "incrustados",
        ),
        (
            "archivo dentro de una imagen",
            bueno().con("xl/media/image1.png", bueno().bytes()).bytes(),
            "incrustados",
        ),
    ] {
        let mensaje = invalido(&libro);
        assert!(mensaje.contains(dice), "{caso}: {mensaje}");
    }
    // Un candado apagado no protege nada.
    assert!(inspeccionar(&proteger("sheet=\"0\" objects=\"1\"").bytes()).is_ok());
    // La configuración de la impresora sí viene en libros normales.
    let impresora = bueno().con("xl/printerSettings/printerSettings1.bin", [1, 2, 3]);
    assert!(inspeccionar(&impresora.bytes()).is_ok());
}

// ── R9: límites ─────────────────────────────────────────────────────────

#[test]
fn r9_el_paquete_no_puede_engañar_a_quien_lo_lee() {
    let viajes = "xl/worksheets/sheet1.xml";
    let otra = hoja(&[texto(&["otra"])]);
    let datos = "<sheetData>";
    for (caso, libro) in [
        ("no es un ZIP", b"folio,unidad\n1,2\n".to_vec()),
        ("cortado", {
            let bytes = bueno().bytes();
            bytes[..bytes.len() / 2].to_vec()
        }),
        (
            "algo antes del ZIP",
            [b"PK\x03\x04".to_vec(), bueno().bytes()].concat(),
        ),
        (
            "parte repetida",
            bueno().con(viajes, otra.clone()).bytes_crudos(),
        ),
        (
            "parte repetida con otras mayúsculas",
            bueno()
                .con("xl/worksheets/Sheet1.xml", otra.clone())
                .bytes(),
        ),
        (
            "sube de carpeta",
            bueno().con("../fuera.xml", otra.clone()).bytes_crudos(),
        ),
        (
            "ruta absoluta",
            bueno().con("/etc/x.xml", otra.clone()).bytes_crudos(),
        ),
        (
            "ruta de Windows",
            bueno().con("xl\\otra.xml", otra.clone()).bytes_crudos(),
        ),
        (
            "DTD",
            bueno()
                .cambiar(
                    viajes,
                    "<worksheet",
                    "<!DOCTYPE x [<!ENTITY a \"b\">]><worksheet",
                )
                .bytes(),
        ),
        (
            "otra codificación",
            bueno().cambiar(viajes, "UTF-8", "UTF-16").bytes(),
        ),
        ("sin hojas", Libro::nuevo(&[]).bytes()),
        (
            "XML mal cerrado",
            bueno()
                .cambiar(viajes, "</worksheet>", "")
                .cambiar(viajes, "</row>", "")
                .bytes(),
        ),
        (
            "fila repetida",
            bueno()
                .cambiar(viajes, "<row r=\"2\">", "<row r=\"1\">")
                .bytes(),
        ),
        (
            "celda de otra fila",
            bueno()
                .cambiar(viajes, "<c r=\"A2\"", "<c r=\"A7\"")
                .bytes(),
        ),
        (
            "celda repetida",
            bueno()
                .cambiar(viajes, "<c r=\"B2\"", "<c r=\"A2\"")
                .bytes(),
        ),
        (
            "dos bloques de datos",
            bueno()
                .cambiar(viajes, datos, "<sheetData></sheetData><sheetData>")
                .bytes(),
        ),
    ] {
        match inspeccionar(&libro) {
            Err(Rechazo::Invalido(_)) => {}
            otro => panic!("{caso}: {otro:?}"),
        }
    }
    // Sin coordenadas, las celdas van en orden: es válido.
    let sin_coordenadas = hoja_con(
        "<row><c t=\"inlineStr\"><is><t>a</t></is></c><c><v>2</v></c></row><row><c><v>3</v></c></row>",
        "",
    );
    let hojas = inspeccionar(&Libro::nuevo(&[("H", sin_coordenadas)]).bytes()).unwrap();
    assert_eq!(hojas[0].filas, 2);
}

#[test]
fn r9_límites_de_expansión() {
    let en = |fila: usize, columna: usize| {
        let celda = format!("<c r=\"{}\"><v>1</v></c>", coordenada(fila, columna));
        Libro::nuevo(&[(
            "H",
            hoja_con(&format!("<row r=\"{fila}\">{celda}</row>"), ""),
        )])
        .bytes()
    };
    assert!(inspeccionar(&en(10_000, 100)).is_ok());
    assert_eq!(tope(&en(10_001, 1)), Tope::Filas);
    assert_eq!(tope(&en(1, 101)), Tope::Columnas);
    assert_eq!(tope(&en(1_048_576, 16_384)), Tope::Filas);
    // La dimensión declarada cuenta aunque las celdas sean pocas.
    let declarada = bueno().cambiar(
        "xl/worksheets/sheet1.xml",
        "<sheetData>",
        "<dimension ref=\"A1:XFD1048576\"/><sheetData>",
    );
    assert_eq!(tope(&declarada.bytes()), Tope::Filas);

    // Dos celdas en las esquinas piden el rectángulo completo.
    let esquinas = hoja_con(
        "<row r=\"1\"><c r=\"A1\"><v>1</v></c></row><row r=\"10000\"><c r=\"CV10000\"><v>1</v></c></row>",
        "",
    );
    let una = [("1", esquinas.clone())];
    assert!(inspeccionar(&Libro::nuevo(&una).bytes()).is_ok());
    let dos = [("1", esquinas.clone()), ("2", esquinas)];
    assert_eq!(tope(&Libro::nuevo(&dos).bytes()), Tope::Celdas);

    let nombres: Vec<String> = (1..=21).map(|n| format!("H{n}")).collect();
    let hojas: Vec<(&str, String)> = nombres.iter().map(|n| (n.as_str(), hoja(&[]))).collect();
    assert!(inspeccionar(&Libro::nuevo(&hojas[..20]).bytes()).is_ok());
    assert_eq!(tope(&Libro::nuevo(&hojas).bytes()), Tope::Hojas);

    let con_partes = |cuantas: usize| {
        let mut libro = bueno();
        while libro.0.len() < cuantas {
            let nombre = format!("xl/media/{}.png", libro.0.len());
            libro = libro.con(&nombre, "x");
        }
        libro.bytes()
    };
    assert!(inspeccionar(&con_partes(1_024)).is_ok());
    assert_eq!(tope(&con_partes(1_025)), Tope::Entradas);

    let con_texto =
        |largo: usize| Libro::nuevo(&[("H", hoja(&[vec![C::T("ñ".repeat(largo))]]))]).bytes();
    assert!(inspeccionar(&con_texto(4_000)).is_ok());
    assert_eq!(tope(&con_texto(4_001)), Tope::Caracteres);

    // Una bomba: 101 MB de ceros en un archivo de 100 KB. El tope cuenta lo que
    // sale, no lo que el ZIP declara.
    let bomba = bueno()
        .con("xl/media/image1.png", vec![0; 101 * 1024 * 1024])
        .bytes();
    assert!(bomba.len() < 1024 * 1024);
    assert_eq!(tope(&bomba), Tope::Descomprimido);
    // Tamaño declarado falso, parcheado en las cabeceras de la entrada (no al
    // azar sobre los datos): el ZIP abierto no deja pasar la entrada con un
    // tamaño que no cuadra. El rechazo exacto es el de archivo dañado, no
    // cualquier error (H9).
    let mentirosa = {
        let mut bytes = bomba;
        let nombre: &[u8] = b"xl/media/image1.png";
        let campo = |bytes: &mut [u8],
                     firma: &[u8],
                     desde: usize,
                     largo_en: usize,
                     nombre_en: usize,
                     tamano_en: usize| {
            let mut i = desde;
            while let Some(rel) = bytes[i..].windows(4).position(|v| v == firma) {
                let pos = i + rel;
                let nlen = u16::from_le_bytes(
                    bytes[pos + largo_en..pos + largo_en + 2]
                        .try_into()
                        .unwrap(),
                ) as usize;
                if &bytes[pos + nombre_en..pos + nombre_en + nlen] == nombre {
                    bytes[pos + tamano_en..pos + tamano_en + 4]
                        .copy_from_slice(&10_u32.to_le_bytes());
                }
                i = pos + 4;
            }
        };
        campo(&mut bytes, b"PK\x03\x04", 0, 26, 30, 22);
        campo(&mut bytes, b"PK\x01\x02", 0, 28, 46, 24);
        bytes
    };
    assert_eq!(
        invalido(&mentirosa),
        "El archivo está dañado o no es un libro de Excel. Guárdalo otra vez."
    );
    assert_eq!(tope(&vec![0; MAXIMO_DE_BYTES + 1]), Tope::Bytes);
}

#[test]
fn r9_la_selección_cabe_en_2000_filas_y_16_mib() {
    let libro = |filas: usize, instrucciones: &str| {
        let mut encabezados = texto(&ENCABEZADOS);
        encabezados.push(C::from("Instrucciones"));
        let mut todas = vec![encabezados];
        let mut una = fila_buena();
        una.push(C::from(instrucciones));
        todas.extend(std::iter::repeat_n(una, filas));
        Libro::nuevo(&[("Viajes", hoja(&todas))]).bytes()
    };
    let con_instrucciones = || {
        let mut seleccion = seleccion("Viajes");
        seleccion
            .mapeo
            .insert(Destino::Instrucciones, "Instrucciones".into());
        seleccion
    };
    assert_eq!(
        seleccionar(&libro(2_000, ""), seleccion("Viajes"))
            .unwrap()
            .filas
            .len(),
        2_000
    );
    assert_eq!(
        seleccionar(&libro(2_001, ""), seleccion("Viajes")),
        Err(Rechazo::Limite(Tope::Seleccion))
    );
    // 2 000 filas de 4 000 caracteres de cuatro bytes pasan de 16 MiB.
    let largo = "🚚".repeat(4_000);
    assert_eq!(
        seleccionar(&libro(1_500, &largo), con_instrucciones()),
        Err(Rechazo::Limite(Tope::Valores))
    );
}

/// Las pruebas comparten proceso: las que inician lectores no van a la vez,
/// para que `lectores_vivos` cuente solo los propios.
static UN_LECTOR: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Los procesos hijos de esta prueba que siguen vivos leyendo un libro.
fn lectores_vivos() -> usize {
    let mio = std::process::id().to_string();
    std::fs::read_dir("/proc")
        .unwrap()
        .flatten()
        .filter(|entrada| {
            let ruta = entrada.path();
            let leer =
                |archivo: &str| std::fs::read_to_string(ruta.join(archivo)).unwrap_or_default();
            leer("status")
                .lines()
                .any(|l| l.strip_prefix("PPid:").is_some_and(|p| p.trim() == mio))
                && (leer("cmdline").contains(hijo::MODO) || leer("stat").contains(") Z"))
        })
        .count()
}

#[tokio::test]
async fn r9_tiempo_y_memoria_agotados_cierran_el_proceso() {
    let _turno = UN_LECTOR.lock().await;
    usar_el_lector();
    let orden = Orden::Hojas {
        hoja: None,
        fila_encabezado: None,
    };
    let filas: Vec<Vec<C>> = (0..10_000).map(|_| fila_buena()).collect();
    let grande = Libro::nuevo(&[("Viajes", hoja(&filas))]).bytes();
    let comunes = Limites::COMUNES;
    assert_eq!(
        (comunes.tiempo, comunes.memoria),
        (Duration::from_secs(15), 384 * 1024 * 1024)
    );

    let leido = proceso::leer(&orden, &bueno().bytes(), comunes).await;
    assert!(matches!(leido, Ok(Salida::Hojas(_))), "{leido:?}");
    // El tiempo se prueba con 1 ms sobre el libro chico: ni arrancar el hijo
    // cabe en ese plazo, así que el resultado no depende de la carga de la
    // máquina (una máquina lenta solo tarda más en agotar el plazo).
    let lento = Limites {
        tiempo: Duration::from_millis(1),
        ..comunes
    };
    let error = proceso::leer(&orden, &bueno().bytes(), lento)
        .await
        .unwrap_err();
    assert_eq!(error.estado(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(error.mensaje().contains("tardó demasiado"), "{error:?}");
    let chico = Limites {
        memoria: 8 * 1024 * 1024,
        ..comunes
    };
    let error = proceso::leer(&orden, &grande, chico).await.unwrap_err();
    assert_eq!(error, AppError::LimiteExcedido(Tope::Memoria.mensaje()));
    assert_eq!(lectores_vivos(), 0);

    // Quien espera se va: el proceso se cierra con él. Para distinguir
    // «lo mataron» de «terminó solo» se mide primero cuánto tarda el mismo
    // libro leído hasta el final (con un plazo holgado de prueba, no el de
    // producción): si al cancelar el hijo muere antes de la mitad de ese
    // tiempo, no pudo terminar solo.
    // Libro mediano: tarda lo bastante para distinguir la muerte por
    // cancelación de una lectura completa, pero no tanto como para que el
    // plazo del propio hijo (15 s + margen) corte la medición.
    let mediano = Libro::nuevo(&[(
        "Viajes",
        hoja(&(0..3_000).map(|_| fila_buena()).collect::<Vec<_>>()),
    )])
    .bytes();
    let holgado = Limites {
        tiempo: Duration::from_secs(120),
        memoria: comunes.memoria,
    };
    let inicio = Instant::now();
    let leido = proceso::leer(&orden, &mediano, holgado).await;
    assert!(matches!(leido, Ok(Salida::Hojas(_))), "{leido:?}");
    let solo = inicio.elapsed();
    let espera = tokio::time::timeout(
        Duration::from_millis(50),
        proceso::leer(&orden, &mediano, holgado),
    );
    assert!(espera.await.is_err());
    let inicio = Instant::now();
    loop {
        if lectores_vivos() == 0 {
            break;
        }
        assert!(
            inicio.elapsed() <= solo / 2,
            "el hijo sobrevivió {} ({} leyéndolo solo); no lo mataron al cancelar",
            inicio.elapsed().as_millis(),
            solo.as_millis()
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

// ── Por HTTP ────────────────────────────────────────────────────────────

#[sqlx::test(migrations = "../db/migrations")]
async fn r8_la_inspección_por_http(pool: PgPool) {
    let _turno = UN_LECTOR.lock().await;
    let api = montar(&pool).await;
    let opciones = json!({"cliente_id": 2});
    let respuesta = api.inspeccionar(1, &bueno().bytes(), &opciones).await;
    assert_eq!(respuesta.estado, StatusCode::OK, "{}", respuesta.texto);
    assert_eq!(respuesta.cabecera(header::CACHE_CONTROL), "no-store");
    let cuerpo = respuesta.json();
    assert_eq!(cuerpo["solo_lectura"], false);
    let viajes = &cuerpo["hojas"][0];
    assert_eq!(viajes["nombre"], "Viajes");
    assert_eq!(viajes["fila_encabezado"], 1);
    assert_eq!(viajes["encabezados"], json!(ENCABEZADOS));
    assert_eq!(viajes["ejemplo"][0], "007");
    assert_eq!(
        viajes["columnas"][1],
        json!({"columna": 2, "encabezado": "Unidad", "destino": "unidad"})
    );

    // Corregir la fila de encabezados, o decir que no hay.
    let pedir = async |opciones: Value| api.inspeccionar(1, &bueno().bytes(), &opciones).await;
    let sin = pedir(json!({"cliente_id": 2, "hoja": "Viajes", "fila_encabezado": 0})).await;
    let hoja = &sin.json()["hojas"][0];
    assert_eq!(
        (&hoja["filas"], &hoja["encabezados"][0]),
        (&json!(2), &json!("Fecha"))
    );
    for (opciones, campo) in [
        (json!({"cliente_id": 2, "hoja": "Otra"}), "hoja"),
        (json!({"cliente_id": 2, "fila_encabezado": 1}), "hoja"),
        (
            json!({"cliente_id": 2, "hoja": "Viajes", "fila_encabezado": 9}),
            "fila_encabezado",
        ),
        (
            json!({"cliente_id": 2, "hoja": "Viajes", "fila_encabezado": 10_001}),
            "fila_encabezado",
        ),
        (json!({"hoja": "Viajes"}), "cliente_id"),
        (
            json!({"cliente_id": 2, "url": "https://example.com/l.xlsx"}),
            "url",
        ),
    ] {
        let error = pedir(opciones).await;
        assert_eq!(
            error.estado,
            StatusCode::BAD_REQUEST,
            "{campo}: {}",
            error.texto
        );
        assert!(
            error.error().1.contains(&format!("«{campo}»")),
            "{}",
            error.texto
        );
    }
    for inactivo_o_ajeno in [99, 0] {
        let error = pedir(json!({"cliente_id": inactivo_o_ajeno})).await;
        assert!(
            matches!(error.estado.as_u16(), 400 | 404),
            "{}",
            error.texto
        );
    }
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r6_r8_el_envío_se_revisa_mientras_llega(pool: PgPool) {
    let _turno = UN_LECTOR.lock().await;
    let api = montar(&pool).await;
    let libro = bueno().bytes();
    let opciones = br#"{"cliente_id": 2}"#;
    let buenas = partes(&libro, opciones);
    let [archivo, de_opciones] = buenas;
    let de_mas = vec![b'x'; MAXIMO_DE_BYTES + 1];
    let opciones_de_mas = vec![b' '; 64 * 1024 + 1];
    for (caso, cuerpo, estado, codigo) in [
        (
            "orden inverso",
            cuerpo_multipart(&[de_opciones, archivo]),
            200,
            "",
        ),
        (
            "tipo genérico",
            cuerpo_multipart(&[
                (
                    "archivo",
                    Some("V.XLSX"),
                    Some("application/octet-stream"),
                    &libro,
                ),
                de_opciones,
            ]),
            200,
            "",
        ),
        (
            "extensión",
            cuerpo_multipart(&[
                ("archivo", Some("viajes.xls"), Some(TIPO_XLSX), &libro),
                de_opciones,
            ]),
            415,
            "tipo_no_admitido",
        ),
        (
            "tipo",
            cuerpo_multipart(&[
                ("archivo", Some("viajes.xlsx"), Some("text/html"), &libro),
                de_opciones,
            ]),
            415,
            "tipo_no_admitido",
        ),
        (
            "sin nombre",
            cuerpo_multipart(&[("archivo", None, None, &libro), de_opciones]),
            415,
            "tipo_no_admitido",
        ),
        (
            "sin archivo",
            cuerpo_multipart(&[de_opciones]),
            400,
            "datos_invalidos",
        ),
        (
            "sin opciones",
            cuerpo_multipart(&[archivo]),
            400,
            "datos_invalidos",
        ),
        (
            "repetida",
            cuerpo_multipart(&[de_opciones, de_opciones, archivo]),
            400,
            "datos_invalidos",
        ),
        (
            "desconocida",
            cuerpo_multipart(&[de_opciones, archivo, ("url", None, None, b"x")]),
            400,
            "datos_invalidos",
        ),
        (
            "opciones con un campo repetido",
            cuerpo_multipart(&partes(&libro, br#"{"cliente_id":2,"cliente_id":1}"#)),
            400,
            "datos_invalidos",
        ),
        (
            "opciones que no son UTF-8",
            cuerpo_multipart(&partes(&libro, b"{\"cliente_id\":2,\"hoja\":\"\xff\"}")),
            400,
            "datos_invalidos",
        ),
        (
            "cortado",
            cuerpo_multipart(&buenas)[..300].to_vec(),
            400,
            "datos_invalidos",
        ),
        (
            "archivo de más de 25 MB",
            cuerpo_multipart(&partes(&de_mas, opciones)),
            413,
            "limite_excedido",
        ),
        (
            "opciones de más de 64 KiB",
            cuerpo_multipart(&partes(&libro, &opciones_de_mas)),
            413,
            "cuerpo_demasiado_grande",
        ),
        (
            "no es un libro",
            cuerpo_multipart(&partes(b"folio,unidad", opciones)),
            422,
            "archivo_invalido",
        ),
    ] {
        let respuesta = api
            .multipart(Peticion {
                ruta: RUTA,
                token: Some(api.token_de(1, true)),
                clave: None,
                version: None,
                cuerpo,
            })
            .await;
        assert_eq!(
            respuesta.estado.as_u16(),
            estado,
            "{caso}: {}",
            respuesta.texto
        );
        if estado != 200 {
            assert_eq!(respuesta.error().0, codigo, "{caso}");
        }
    }
    let error = api
        .inspeccionar(1, b"x", &json!({"cliente_id": 2}))
        .await
        .error();
    assert_eq!(error.0, "archivo_invalido");
    let guardado: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM import_lotes) + (SELECT count(*) FROM recibos_escritura)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(guardado, 0);
}
