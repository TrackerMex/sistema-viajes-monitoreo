//! Huecos de la revisión cruzada del lector de Excel (cruce-excel.md H1–H6, H8):
//! nombres definidos, cadenas compartidas sin referenciar, tablas y gráficos
//! huérfanos, conteo de entradas antes de abrir el ZIP, raíz XML sin cerrar y
//! autovigilancia del proceso hijo.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use comun::importar::{Libro, hoja_con};
use tracker_api::excel::{HojaLeida, Orden, Rechazo, Salida, Tope, hijo};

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

const DATOS: &str = "<row r=\"1\">\
<c r=\"A1\" t=\"inlineStr\"><is><t>Folio</t></is></c>\
<c r=\"B1\" t=\"inlineStr\"><is><t>Unidad</t></is></c></row>\
<row r=\"2\"><c r=\"A2\" t=\"inlineStr\"><is><t>TN-1</t></is></c><c r=\"B2\"><v>7</v></c></row>";

fn libro_simple() -> Libro {
    Libro::nuevo(&[("Viajes", hoja_con(DATOS, ""))])
}

fn bueno() -> Vec<u8> {
    libro_simple().bytes()
}

/// Pone `<definedNames>` en el workbook con los pares (nombre, texto) dados.
fn con_nombres(definidos: &[(&str, &str)], extra_atributos: &str) -> Vec<u8> {
    let mut nombres = String::from("<definedNames>");
    for (nombre, texto) in definidos {
        nombres +=
            &format!("<definedName name=\"{nombre}\"{extra_atributos}>{texto}</definedName>");
    }
    nombres += "</definedNames>";
    libro_simple()
        .cambiar(
            "xl/workbook.xml",
            "</workbook>",
            &format!("{nombres}</workbook>"),
        )
        .bytes()
}

fn en_hoja(nombre: &str, texto: &str) -> Vec<u8> {
    Libro::nuevo(&[(nombre, hoja_con(DATOS, ""))])
        .cambiar(
            "xl/workbook.xml",
            "</workbook>",
            &format!(
                "<definedNames><definedName name=\"N\">{texto}</definedName></definedNames></workbook>"
            ),
        )
        .bytes()
}

// ── H1: nombres definidos ─────────────────────────────────────────────────

#[test]
fn h1_nombre_definido_a_otro_libro_se_rechaza_como_vinculo_externo() {
    for (caso, texto) in [
        ("con ruta", r"'C:\ext\[otro.xlsx]Hoja'!$A$1"),
        ("sin comillas", r"[otro.xlsx]Hoja!$A$1"),
        ("por índice", r"[1]Hoja!$A$1"),
        ("con fórmula encima", r"'[otro.xlsx]Hoja'!$A$1+1"),
        (
            "con hoja con espacios",
            r"'C:\ext\[otro.xlsx]Hoja Uno'!$A$1",
        ),
        ("con URL", r"'https://ejemplo.com/[otro.xlsx]Hoja'!$A$1"),
    ] {
        let mensaje = invalido(&con_nombres(&[("Externo", texto)], ""));
        assert!(mensaje.contains("vínculos externos"), "{caso}: {mensaje}");
    }
}

#[test]
fn h1_formula_en_nombre_definido_se_rechaza_como_formula() {
    for (caso, texto) in [
        ("suma", "Viajes!$A$1+1"),
        ("función", "SUM(Viajes!$A$1:$A$3)"),
        ("referencia estructurada", "Tabla1[Columna]"),
        ("rango 3D", "Viajes:Viajes2!$A$1"),
    ] {
        let mensaje = invalido(&con_nombres(&[("Calculo", texto)], ""));
        assert!(
            mensaje.contains("fórmula en un nombre definido"),
            "{caso}: {mensaje}"
        );
    }
}

#[test]
fn h1_nombres_propios_y_de_excel_se_aceptan() {
    // Rangos simples del propio libro, con y sin hoja.
    for texto in [
        "Viajes!$A$1:$B$2",
        "Viajes!A1",
        "$A$1",
        "Viajes!$A:$B",
        "Viajes!$1:$2",
    ] {
        assert!(
            inspeccionar(&con_nombres(&[("Rango", texto)], "")).is_ok(),
            "{texto}"
        );
    }
    // Los tres que Excel crea solo, con su forma habitual.
    for (nombre, texto) in [
        ("_xlnm.Print_Area", "Viajes!$A$1:$B$2"),
        ("_xlnm.Print_Area", "Viajes!$A$1:$B$2,Viajes!$D$1:$E$2"),
        ("_xlnm.Print_Titles", "Viajes!$1:$1"),
        ("_xlnm._FilterDatabase", "Viajes!$A$1:$B$10"),
    ] {
        assert!(
            inspeccionar(&con_nombres(&[(nombre, texto)], " localSheetId=\"0\"")).is_ok(),
            "{nombre}: {texto}"
        );
    }
}

#[test]
fn h1_hojas_con_caracteres_especiales_se_aceptan_si_son_propias() {
    for (hoja, texto) in [
        ("Hoja Uno", "'Hoja Uno'!$A$1"),
        ("Hoja, Dos", "'Hoja, Dos'!$A$1:$B$2"),
        ("Hoja's", "'Hoja''s'!$A$1"),
        ("Hoja [1]", "'Hoja [1]'!$A$1"),
        ("[Hoja]", "'[Hoja]'!$A$1"),
    ] {
        assert!(
            inspeccionar(&en_hoja(hoja, texto)).is_ok(),
            "{hoja}: {texto}"
        );
    }
    // …y rechazadas si son de otro libro o llevan fórmula.
    let mensaje = invalido(&en_hoja("Hoja Uno", r"'C:\ext\[otro.xlsx]Hoja Uno'!$A$1"));
    assert!(mensaje.contains("vínculos externos"), "{mensaje}");
    let mensaje = invalido(&en_hoja("Hoja Uno", "'Hoja Uno'!$A$1*2"));
    assert!(
        mensaje.contains("fórmula en un nombre definido"),
        "{mensaje}"
    );
}

// ── 1e-A: nombres rotos y constantes ──────────────────────────────────────

#[test]
fn h1a_nombres_rotos_de_excel_se_aceptan() {
    for (caso, texto) in [
        ("error solo", "#REF!"),
        ("error con igual", "=#REF!"),
        ("error con hoja citada", "'Hoja vieja'!#REF!"),
        ("error con hoja", "Viajes!#REF!"),
        ("name?", "#NAME?"),
        ("value", "Viajes!#VALUE!"),
        ("n/a", "#N/A"),
        ("constante entera", "42"),
        ("constante decimal", "-2.5"),
        ("constante texto", "\"hola\""),
        ("constante lógica", "TRUE"),
    ] {
        assert!(
            inspeccionar(&con_nombres(&[("Roto", texto)], "")).is_ok(),
            "{caso}: {texto}"
        );
    }
    // El oculto de funciones futuras con #NAME? tampoco calcula nada aquí.
    assert!(
        inspeccionar(&con_nombres(&[("_xlfn.FUTURA", "#NAME?")], "")).is_ok(),
        "_xlfn con #NAME?"
    );
}

#[test]
fn h1a_lo_externo_y_la_formula_con_error_se_siguen_rechazando() {
    for (caso, texto) in [
        ("externo roto", r"[otro.xlsx]Hoja!#REF!"),
        ("externo roto con ruta", r"'C:\ext\[otro.xlsx]Hoja'!#REF!"),
    ] {
        let mensaje = invalido(&con_nombres(&[("Externo", texto)], ""));
        assert!(mensaje.contains("vínculos externos"), "{caso}: {mensaje}");
    }
    for (caso, texto) in [
        ("error con operador", "Viajes!#REF!+1"),
        ("error como operando", "#REF!+1"),
    ] {
        let mensaje = invalido(&con_nombres(&[("Calculo", texto)], ""));
        assert!(
            mensaje.contains("fórmula en un nombre definido"),
            "{caso}: {mensaje}"
        );
    }
}

// ── H2: cadenas compartidas sin referenciar ───────────────────────────────

fn con_compartidas(si: &str) -> Vec<u8> {
    let xml = format!(
        "<sst xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
         <si>{si}</si></sst>"
    );
    libro_simple().con("xl/sharedStrings.xml", xml).bytes()
}

#[test]
fn h2_cadena_compartida_larga_se_rechaza_se_use_o_no() {
    // Sin referenciar (las celdas del libro son inlineStr).
    let larga = format!("<t>{}</t>", "x".repeat(4_001));
    assert_eq!(tope(&con_compartidas(&larga)), Tope::Caracteres);
    // Exactamente 4 000 sí cabe.
    let justa = format!("<t>{}</t>", "x".repeat(4_000));
    assert!(inspeccionar(&con_compartidas(&justa)).is_ok());
    // Los tramos enriquecidos de un mismo <si> suman.
    let dos_tramos = format!(
        "<r><t>{}</t></r><r><t>{}</t></r>",
        "a".repeat(2_001),
        "b".repeat(2_000)
    );
    assert_eq!(tope(&con_compartidas(&dos_tramos)), Tope::Caracteres);
    let dos_justos = format!(
        "<r><t>{}</t></r><r><t>{}</t></r>",
        "a".repeat(2_000),
        "b".repeat(2_000)
    );
    assert!(inspeccionar(&con_compartidas(&dos_justos)).is_ok());
    // Varias cadenas cortas no suman entre sí.
    let xml_varias = format!(
        "<sst xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
         <si><t>{}</t></si><si><t>{}</t></si></sst>",
        "a".repeat(3_000),
        "b".repeat(3_000)
    );
    assert!(
        inspeccionar(
            &libro_simple()
                .con("xl/sharedStrings.xml", xml_varias)
                .bytes()
        )
        .is_ok()
    );
}

// ── H3: fórmula calculada en cualquier tabla ──────────────────────────────

const TABLA: &str = "<table xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" \
id=\"1\" name=\"T1\" displayName=\"T1\" ref=\"A1:B2\"><tableColumns count=\"2\">\
<tableColumn id=\"1\" name=\"Folio\"/>\
<tableColumn id=\"2\" name=\"Unidad\"><calculatedColumnFormula>1+1</calculatedColumnFormula>\
</tableColumn></tableColumns></table>";

#[test]
fn h3_formula_calculada_en_tabla_huerfana_o_enlazada_se_rechaza() {
    // Huérfana: ninguna relación apunta a ella.
    let huerfana = libro_simple().con("xl/tables/table1.xml", TABLA).bytes();
    assert!(inspeccionar(&huerfana).is_err());
    // Enlazada desde la hoja: se señala la celda (comportamiento previo).
    let enlazada = libro_simple()
        .relacionar(
            "xl/worksheets/_rels/sheet1.xml.rels",
            "table",
            "../tables/table1.xml",
            "",
        )
        .con("xl/tables/table1.xml", TABLA)
        .bytes();
    assert!(invalido(&enlazada).contains("celda B2"));
    // Una tabla sin fórmula calculada no estorba.
    let limpia = TABLA.replace("<calculatedColumnFormula>1+1</calculatedColumnFormula>", "");
    assert!(inspeccionar(&libro_simple().con("xl/tables/table1.xml", limpia).bytes()).is_ok());
}

// ── H4: gráficos ──────────────────────────────────────────────────────────

fn con_grafico(f: &str) -> Vec<u8> {
    let xml = format!(
        "<?xml version=\"1.0\"?><c:chartSpace \
         xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\">\
         <c:ser><c:tx><c:strRef><c:f>{f}</c:f></c:strRef></c:tx></c:ser></c:chartSpace>"
    );
    libro_simple().con("xl/charts/chart1.xml", xml).bytes()
}

#[test]
fn h4_grafico_a_otro_libro_se_rechaza_y_el_propio_se_acepta() {
    for (caso, f) in [
        ("externo", r"'[otro.xlsx]Hoja'!$A$1"),
        ("externo con ruta", r"'C:\ext\[otro.xlsx]Hoja'!$A$1"),
        ("externo sin comillas", r"[otro.xlsx]Hoja!$A$1"),
    ] {
        let mensaje = invalido(&con_grafico(f));
        assert!(mensaje.contains("vínculos externos"), "{caso}: {mensaje}");
    }
    for f in ["Viajes!$A$1:$A$2", "'Hoja Uno'!$B$2", "Viajes!$A$1"] {
        assert!(inspeccionar(&con_grafico(f)).is_ok(), "{f}");
    }
}

// ── H5: entradas declaradas antes de abrir ────────────────────────────────

fn con_entradas(cuantas: usize) -> Vec<u8> {
    let mut libro = libro_simple();
    while libro.0.len() < cuantas {
        let nombre = format!("xl/media/{}.png", libro.0.len());
        libro = libro.con(&nombre, "x");
    }
    libro.bytes()
}

fn buscar(firmas: &[u8], firma: &[u8]) -> Option<usize> {
    firmas.windows(firma.len()).rposition(|v| v == firma)
}

fn parchear_eocd(bytes: &mut [u8], entradas_disk: u16, total: u16) {
    let eocd = buscar(bytes, b"PK\x05\x06").expect("sin EOCD");
    bytes[eocd + 8..eocd + 10].copy_from_slice(&entradas_disk.to_le_bytes());
    bytes[eocd + 10..eocd + 12].copy_from_slice(&total.to_le_bytes());
}

/// Inserta un registro ZIP64 (EOCD + locator) válido antes del EOCD y pone su
/// contador en `total` (U64); el EOCD clásico queda como centinela 0xFFFF.
fn insertar_zip64(bytes: &[u8], total: u64) -> Vec<u8> {
    let eocd = buscar(bytes, b"PK\x05\x06").expect("sin EOCD");
    let (cd_size, cd_offset) = (
        u32::from_le_bytes(bytes[eocd + 12..eocd + 16].try_into().unwrap()) as u64,
        u32::from_le_bytes(bytes[eocd + 16..eocd + 20].try_into().unwrap()) as u64,
    );
    let mut registro = Vec::new();
    registro.extend(b"PK\x06\x06");
    registro.extend(44_u64.to_le_bytes()); // tamaño del registro tras este campo
    registro.extend(45_u16.to_le_bytes());
    registro.extend(45_u16.to_le_bytes());
    registro.extend(0_u32.to_le_bytes());
    registro.extend(0_u32.to_le_bytes());
    registro.extend(total.to_le_bytes());
    registro.extend(total.to_le_bytes());
    registro.extend(cd_size.to_le_bytes());
    registro.extend(cd_offset.to_le_bytes());
    let en = eocd as u64;
    let mut locator = Vec::new();
    locator.extend(b"PK\x06\x07");
    locator.extend(0_u32.to_le_bytes());
    locator.extend(en.to_le_bytes());
    locator.extend(1_u32.to_le_bytes());
    let mut salida = Vec::new();
    salida.extend(&bytes[..eocd]);
    salida.extend(&registro);
    salida.extend(&locator);
    salida.extend(&bytes[eocd..]);
    parchear_eocd(&mut salida, u16::MAX, u16::MAX);
    salida
}

#[test]
fn h5_tope_de_entradas_desde_el_cierre_del_directorio() {
    assert!(inspeccionar(&con_entradas(1_024)).is_ok());
    assert_eq!(tope(&con_entradas(1_025)), Tope::Entradas);

    // El cierre miente por lo bajo: el tope al abrir sigue mandando.
    let mut miente_bajo = con_entradas(2_000);
    parchear_eocd(&mut miente_bajo, 1, 1);
    assert_eq!(tope(&miente_bajo), Tope::Entradas);

    // El cierre miente por lo alto en un libro chico: manda el cierre.
    let mut miente_alto = bueno();
    parchear_eocd(&mut miente_alto, 5_000, 5_000);
    assert_eq!(tope(&miente_alto), Tope::Entradas);

    // ZIP64: contador pequeño válido se acepta; contador grande se rechaza sin abrir.
    let reales = libro_simple().0.len() as u64;
    assert!(inspeccionar(&insertar_zip64(&bueno(), reales)).is_ok());
    assert_eq!(tope(&insertar_zip64(&bueno(), 5_000)), Tope::Entradas);
    // ZIP64 que miente por lo bajo en un paquete grande: manda el tope al abrir.
    assert_eq!(
        tope(&insertar_zip64(&con_entradas(2_000), 3)),
        Tope::Entradas
    );
}

// ── H6: raíz sin cerrar ───────────────────────────────────────────────────

#[test]
fn h6_raiz_sin_cerrar_es_archivo_danado() {
    let sin_cerrar =
        Libro::nuevo(&[("Viajes", hoja_con(DATOS, "").replace("</worksheet>", ""))]).bytes();
    assert_eq!(
        invalido(&sin_cerrar),
        "El archivo está dañado o no es un libro de Excel. Guárdalo otra vez."
    );
    // También en el workbook y en una parte sin relación con las hojas.
    let wb = libro_simple()
        .cambiar("xl/workbook.xml", "</workbook>", "")
        .bytes();
    assert!(inspeccionar(&wb).is_err());
    let estilos = libro_simple()
        .cambiar("xl/styles.xml", "</styleSheet>", "")
        .bytes();
    assert!(inspeccionar(&estilos).is_err());
    // Cerrado correctamente: acepta (control).
    assert!(inspeccionar(&bueno()).is_ok());
}

// ── H8: el hijo se termina solo aunque el padre haya muerto ───────────────

const ORDEN: &str = "{\"Hojas\":{\"hoja\":null,\"fila_encabezado\":null}}\n";

fn esperar_salida(
    niño: &mut std::process::Child,
    limite: Duration,
) -> Option<std::process::ExitStatus> {
    let inicio = Instant::now();
    loop {
        if let Ok(Some(estado)) = niño.try_wait() {
            return Some(estado);
        }
        if inicio.elapsed() > limite {
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn h8_el_hijo_se_termina_solo_si_no_termina_de_leer() {
    // Padre presente pero sin cerrar la entrada: el hijo queda bloqueado leyendo
    // y su propio vigilante lo termina a los 15 s + margen (código 137).
    let bin = env!("CARGO_BIN_EXE_tracker-api");
    let mut hijo = Command::new(bin)
        .arg("leer-libro")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut entrada = hijo.stdin.take().unwrap();
    entrada.write_all(ORDEN.as_bytes()).unwrap();
    entrada.write_all(&bueno()[..64]).unwrap(); // libro cortado y entrada abierta
    entrada.flush().unwrap();
    let inicio = Instant::now();
    let estado = esperar_salida(&mut hijo, Duration::from_secs(45));
    assert!(estado.is_some(), "el hijo no se terminó solo en 45 s");
    let estado = estado.unwrap();
    assert_eq!(
        estado.code(),
        Some(137),
        "salió por su vigilante, no por error: {estado}"
    );
    assert!(
        inicio.elapsed() >= Duration::from_secs(14),
        "no salió antes de tiempo"
    );
    drop(entrada);
}

#[test]
fn h8_el_hijo_sin_padre_tambien_se_termina() {
    // Nace de una shell que muere enseguida: queda huérfano y bloqueado leyendo
    // de un FIFO (la shell manda el stdin de fondo a /dev/null, así que el
    // libro le llega por el FIFO, con el extremo de escritura abierto aquí).
    let bin = env!("CARGO_BIN_EXE_tracker-api");
    let fifo = std::env::temp_dir().join(format!("lector-huerfano-{}", std::process::id()));
    let _ = std::fs::remove_file(&fifo);
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let mut entrada = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&fifo)
        .unwrap();
    let mut shell = Command::new("sh")
        .args([
            "-c",
            &format!("'{bin}' leer-libro < '{}' & echo $!", fifo.display()),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut lector = BufReader::new(shell.stdout.take().unwrap());
    let mut linea = String::new();
    lector.read_line(&mut linea).unwrap();
    let pid: u32 = linea.trim().parse().unwrap();
    assert!(
        shell.wait().unwrap().success(),
        "la shell padre debió morir ya"
    );
    entrada.write_all(ORDEN.as_bytes()).unwrap();
    entrada.write_all(&bueno()[..64]).unwrap();
    entrada.flush().unwrap();
    let inicio = Instant::now();
    let limite = Duration::from_secs(45);
    let vivo = format!("/proc/{pid}");
    while std::path::Path::new(&vivo).exists() {
        assert!(inicio.elapsed() <= limite, "el huérfano {pid} sigue vivo");
        std::thread::sleep(Duration::from_millis(200));
    }
    assert!(
        inicio.elapsed() >= Duration::from_secs(14),
        "no murió antes de tiempo"
    );
    drop(entrada);
    let _ = std::fs::remove_file(&fifo);
}
