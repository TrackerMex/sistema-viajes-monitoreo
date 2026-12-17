# ¿calamine distingue una fórmula de un valor? — sonda para la 16 (R8 y R9)

Método: proyecto mínimo en esta carpeta (`calamine = "=0.40.0"`, sin rasgos
extra: los de calamine por defecto son ninguno) con el Rust de
`api/rust-toolchain.toml` (1.100.1). Los libros de `libros/` los genera
`generar.py` (zip + XML OOXML a mano, datos inventados) y las respuestas
quedan fijadas en `tests/prueba.rs` (5/5 en verde) más los modos del binario
(`resumen`, `auto`, `xml`, `stream`, `ultima` en `src/main.rs`). Todo se
repitió con `cargo test --release` y con corridas directas del binario.

## Recomendación para R8 y R9 (al principio, como pide el encargo)

**Sí hay API pública para saber que una celda tiene fórmula aunque traiga
resultado almacenado, y cubre lo que R9/design §4 manda rechazar por nombre
(normal, compartida y matricial). No basta sola para R9 completo:** la
«tabla de datos» (`t="dataTable"`) y la columna calculada de una tabla de
Excel (ListObject) no aparecen como fórmula en la API de rangos. La
inspección mínima del XML (abajo) sí las ve todas y además da la primera
coordenada en orden de libro sin materializar rangos.

Para la feature 16, en concreto:

1. **Prevalidación del ZIP antes de calamine** (ya la prevé design §4):
   topes de entradas/tamaño, y cuanto menos: firma OLE/CFB (cifrado),
   entradas `vbaProject.bin` o tipo `macroEnabled` en
   `[Content_Types].xml` (macros), parte/relaciones `externalLink`
   (vínculos externos) y `sheetProtection`/`workbookProtection` si «protegido»
   de R8 ha de rechazarse también sin cifrado. Nada de eso lo señala la API
   de valores de calamine (comprobado abajo).
2. **Fórmulas: un barrido XML del ZIP en orden de libro** (hojas según
   `xl/workbook.xml` + sus rels; dentro de cada hoja, orden del documento),
   buscando todo elemento `<f>` —cualquier `t`: ausente/`normal`, `shared`
   (ancla y derivadas), `array`, `dataTable`— y reportando la primera
   coordenada (hoja, fila, columna 1-based, ref). Extensiones necesarias
   para ser completo: expandir el `ref` de las `array`/`dataTable` (la
   primera coordenada no cambia: el ancla va primero) y revisar
   `xl/tables/table*.xml`: un `calculatedColumnFormula` marca toda su
   columna (filas de datos del `ref` de la tabla).
3. **Valores con el lector en flujo, no con rangos densos:**
   `worksheet_cells_reader` + `next_cell_with_formula()` da
   `(pos, valor, formula)` celda a celda sin materializar el rectángulo,
   y calamine ya expandió compartidas y matriciales. Si se prefiere la API
   de rangos, `worksheet_formula()` sirve para el chequeo cruzado, pero
   construye un `Range<String>` denso entre la primera y la última fórmula
   y hay que filtrar los `""` de relleno (ver dataTable abajo).
4. Mantener los topes propios de design §4 (fila ≤ 10 000, columna ≤ 100,
   4 000 caracteres por celda, hijo con 512 MiB y 15 s): calamine 0.40 trae
   su propio tope interno de 100 M de celdas por rango, pero un rectángulo
   justo por debajo seguiría pidiendo gigabytes densos; los topes propios
   se comprueban sobre las coordenadas reales del XML antes de leer valores.

Código mínimo de la inspección (completo y en uso en `src/main.rs`, modo
`xml`; usa `zip` y `quick-xml`, las mismas versiones que ya trae calamine):

```rust
use std::io::Read as _;
use quick_xml::events::Event;
use quick_xml::Reader as XmlReader;

fn attr(e: &quick_xml::events::BytesStart<'_>, n: &str) -> Option<String> {
    e.try_get_attribute(n).ok().flatten()
        .map(|a| a.value.into_owned())
}
// parse_ref("XFD1048576") -> (columna 0-based, fila 0-based); se omite aquí.

fn primera_formula(ruta: &str) -> Option<(String, u32, u32, String, String)> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(ruta).unwrap()).unwrap();
    // 1) Orden de libro: <sheet name=.. r:id=..> de xl/workbook.xml y el mapa
    //    rId -> Target de xl/_rels/workbook.xml.rels (así se resuelve cada hoja).
    //    … (en src/main.rs: `sheets` y `rels`) …
    for (hoja, rid) in &sheets {
        let parte = /* "xl/" + Target de rid (sin "/xl/" inicial si es absoluto) */;
        let mut texto = String::new();
        zip.by_name(&parte).unwrap().read_to_string(&mut texto).unwrap();
        let mut r = XmlReader::from_str(&texto);
        loop {
            match r.read_event().unwrap() {
                Event::Start(e) | Event::Empty(e)
                    if e.local_name().as_ref() == "f" =>
                {
                    let tipo = attr(&e, "t").unwrap_or_else(|| "normal".into());
                    let referencia = /* atributo r de la celda actual */;
                    let (col, fila) = parse_ref(&referencia).unwrap();
                    return Some((hoja.clone(), fila + 1, col + 1, referencia, tipo));
                }
                Event::Eof => break,
                _ => {}
            }
        }
    }
    None
}
```

Salida real sobre `libros/formulas.xlsx` (modo `xml`): primera en
`Datos!A1` (`normal`), y en total 7 `<f>`: 3 `normal`, 2 `shared`
(A2 ancla y A3 derivada, cada una con su `<f>`), 1 `array` (A4,
`ref="A4:A5"`) y 1 `dataTable` (A6, `ref="A6:B7"`). La hoja `ConTabla`
(ListObject) da 0 `<f>`: su fórmula vive solo en `xl/tables/table1.xml`.

## 1. ¿La API pública distingue fórmula de valor? Por tipo de fórmula

Sí, con dos API en calamine 0.40.0 (sin rasgos): `Reader::worksheet_formula`
devuelve un `Range<String>` con el texto de la fórmula por celda, y
`Xlsx::worksheet_cells_reader(...).next_cell_with_formula()` devuelve en
flujo `(pos, valor, formula: Option<String>)` por celda. En ambos casos el
valor de `worksheet_range` es el resultado **cacheado** en el archivo,
exactamente el texto que el diseño quiere desconfiar. Resultado por tipo
(libro `formulas.xlsx`, verificados en `tests/prueba.rs`):

| Tipo | `worksheet_formula` | `next_cell_with_formula` | `worksheet_range` |
|---|---|---|---|
| Normal (`=SUM(B1:C1)`, caché 3) | `"SUM(B1:C1)"` | `Some("SUM(B1:C1)")` | `Float(3)` |
| Compartida ancla (`t="shared" ref si=0`) | `"B2*2"` | `Some("B2*2")` | caché |
| Compartida derivada (`<f t="shared" si="0"/>`) | `"B3*2"` (expandida) | `Some("B3*2")` | caché |
| Matricial ancla (`t="array" ref="A4:A5"`) | `"B4:B5*10"` | `Some("B4:B5*10")` | caché |
| Matricial resto del rango (A5, sin `<f>`) | `"B4:B5*10"` (la misma) | `Some("B4:B5*10")` | caché |
| Tabla de datos (`t="dataTable" ref="A6:B7"`) | **sin texto** (la celda existe en la caja del rango con `""`) | **`Some("")`** | caché/vacío |
| Columna calculada de tabla ListObject | **nada** (`start=end=None`) | `None` en todas | caché |
| Fórmula con error cacheado (`=1/0`) | `"1/0"` | `Some("1/0")` | `Error(Div0)` |
| Fórmula de texto (caché `"Hola"`) | `"CONCAT('Ho','la')"` | `Some(...)` | `String("Hola")` |
| Cadena literal `"=SUMA(B1:C1)"` (sin `<f>`) | sin fórmula | `None` | `String("=SUMA(B1:C1)")` |

Detalles que importan para R9:

- La compartida derivada llega **expandida** (calamine desplaza las
  referencias relativas; hay `calamine::expand_shared_formula` público por
  si se necesita). Si se prefiere no expandir, `next_cell_with_formula_metadata`
  distingue `Shared{si, range, formula}` de `SharedDerived{si}`.
- La matricial se atribuye a **todas** las celdas de su `ref`, aunque solo
  el ancla trae `<f>`: en el XML hay que expandir el `ref` para no perder
  A5 si se barre celda a celda.
- `dataTable`: en el rango solo se distingue mirando `Some("")` en flujo
  frente a `None` de una celda normal; es frágil (un `<f></f>` vacío daría
  lo mismo). En XML es inequívoco: `t="dataTable"`.
- ListObject: ninguna API de celdas lo ve; la fórmula está en la definición
  de la tabla (`calculatedColumnFormula`). Solo lo caza el XML.
- Ojo con `worksheet_formula`: devuelve un rango denso recortado a la caja
  de las celdas con fórmula, y `get_value` dentro de la caja devuelve `""`
  para las que no tienen: hay que comprobar `!f.is_empty()` (así lo hace la
  sonda). Y una celda con fórmula cuyo texto expandido quedara vacío
  (dataTable) se pierde en ese API.
- La primera coordenada «según orden de libro» (design §4) se obtiene
  barriendo hojas en el orden de `sheet_names()`/workbook.xml y dentro de
  cada hoja en orden de documento/fila-columna; con compartidas y
  matriciales la coordenada reportada es la propia celda (el ancla de la
  matricial es su esquina superior izquierda, así que coincide con el
  primer `<f>`).

## 3. Fechas, horas, porcentajes, texto numérico, combinadas, errores y 1904

Del libro `tipos.xlsx` (`Data` de calamine 0.40, sin rasgo `chrono`/`dates`):

- **Fecha sola** (serial entero, formato `yyyy-mm-dd`): `Data::DateTime`,
  `is_datetime()=true`, `as_f64()=45658.0`, y
  `to_ymd_hms_milli()=(2025,1,1,0,0,0,0)`. Sin el rasgo `dates` no hay
  `NaiveDateTime` ni ISO: hay `ExcelDateTime` con componentes.
- **Hora sola** (`0.75`, formato `hh:mm:ss`): también `Data::DateTime` con
  `is_datetime()=true` y `is_duration()=false`; los componentes dan la
  fecha ficticia de época (`1899-12-31 18:00:00` en 1900;
  `1904-01-01 18:00:00` en 1904). **No se distingue hora sola por el tipo:**
  hay que tomar `as_f64().fract() * 86400`. `is_duration()` solo sale con
  formato de duración tipo `[hh]:mm:ss`. `0.99999` → `23:59:59.136`
  (precisión de milisegundos; el redondeo a segundos es cosa de la 16).
- **Fecha con hora** (`45658.75`): `DateTime` completo (2025-01-01 18:00).
- **Porcentaje** (formato propio `0.00%` y el incorporado id 10): el valor
  es `Float` a secas (`0.1234`, `0.5`); **el tipo no dice que era %**. Para
  saberlo hace falta el formato numérico: `worksheet_style()` (StyleRange)
  o leer `xl/styles.xml` en la prevalidación. La 16 solo necesita fracciones
  crudas y su conversión propia, pero conviene saber que calamine no
  «entrega porcentajes»: entrega el número.
- **Texto que parece número**: `String("00123")` con los ceros intactos.
  El mismo valor como número (`123`, incluso con formato entero `0`) llega
  `Float(123.0)`: la ruta XLSX no produce `Data::Int` para números.
- **Texto que parece fecha**: `String`, sin conversión (correcto para R11:
  se parsea después o se marca ilegible).
- **Booleano**: `Data::Bool`. **Celdas con error**: `Data::Error(Div0)` /
  `Error(NA)` (enum `CellErrorType`), tanto si el error está cacheado de una
  fórmula como literal.
- **Serial 60** (el falso 1900-02-29): `to_ymd_hms_milli()` devuelve
  `(1900,2,29,…)` tal cual, sin corregir ni fallar. La 16 debe rechazarlo
  ella (design §5 ya lo manda).
- **Combinadas**: `worksheet_range` no las marca. Hay que pedir
  `merge_cells_by_sheet_name(hoja)` (0.40; el antiguo
  `load_merged_regions()` está deprecado) → `Dimensions{start,end}` 0-based
  inclusivos. El valor vive en la esquina superior izquierda; en archivos
  reales de Excel las seguidoras vienen vacías y el rango las devuelve
  `Empty` (en mi fixture las seguidoras traían `<v>` explícito y calamine
  las leyó tal cual: no suprime valores en seguidoras). Para los topes de
  design §4, un combinado cuenta por su rectángulo completo.
- **Sistema 1904**: `wb.has_1904_epoch()=true` cuando workbook.xml trae
  `<workbookPr date1904="1"/>`, y `to_ymd_hms_milli()` ya aplica la época:
  el mismo serial `45658` que en 1900 es 2025-01-01, en 1904 es
  **2029-01-02** (los 1462 días de diferencia). El `as_f64()` crudo no es
  comparable entre libros sin mirar la época.

## 4. Protegido, macros, vínculos externos, dañado y la última celda

- **Protegido sin cifrar** (`protegido.xlsx`: `sheetProtection` +
  `<workbookProtection lockStructure="1"/>`): calamine lo abre y lee los
  valores con normalidad (`String("Secreto visible")`). La protección de
  hoja/libro no es cifrado y calamine no la señala: si R8 exige rechazar
  «protegido», hay que detectarlo en la prevalidación del XML.
- **Cifrado con contraseña**: *no se pudo generar un `.xlsx` cifrado real en
  este entorno* (LibreOffice 26.8 exporta OOXML sin cifrar aunque se le pida
  `Password`/`EncryptionPassword` por FilterData —verificado: sale un ZIP
  plano— y no hay Excel). La conclusión sale de la ruta de apertura de
  calamine 0.40: `Xlsx` lee con `ZipArchive`, y un libro cifrado de Office
  es un compuesto OLE/CFB, no un ZIP, así que la apertura falla en el primer
  paso (`Err(Zip(..))`), igual que el ZIP truncado de abajo. Recomendación:
  detectar la firma OLE (`D0 CF 11 E0`) en la prevalidación y responder 422
  sin entregar nada a calamine; no hace falta intentarlo.
- **Con macros** (`macros.xlsm` con `vbaProject.bin` ficticio): calamine lo
  abre y lee valores igual que un `.xlsx` (ni la extensión ni el contenido
  `macroEnabled` lo detienen). `vba_project()` sí intenta parsear el
  proyecto VBA: con mi binario falso devuelve
  `Err(Vba(Cfb(Malformed("Invalid CFB file (23 bytes is too small"))))`
  (con VBA real devolvería el proyecto). La detección para R8 debe hacerse
  en la prevalidación (presencia de `vbaProject.bin` / tipo macroEnabled),
  como ya prevé design §4.
- **Vínculos externos** (`externos.xlsx`): abre y lee el valor cacheado
  (`Float(7)`) sin decir nada del vínculo; la fórmula externa sí aparece en
  `worksheet_formula` (`'[Inventado.xlsx]Hoja'!$A$1`), con lo que el
  barrido de fórmulas la rechaza por R9 de paso. Pero un libro podría traer
  la parte `externalLink1.xml` sin fórmulas a la vista: hay que rechazar la
  presencia de relaciones/partes externas en la prevalidación (design §4
  ya lo manda), no fiarse de la API de valores.
- **Dañado**: (a) ZIP truncado → la apertura falla con
  `Err(Zip(InvalidArchive("Could not find EOCD")))`, en `open_workbook` y
  en `open_workbook_auto`. (b) ZIP válido con XML de hoja roto → la
  apertura **tiene éxito** y el error sale al leer la hoja:
  `worksheet_range`/`worksheet_formula`/flujo devuelven `Err(XmlEof("c"))`.
  Ojo: el ayudante `worksheets()` de calamine descarta en silencio las
  hojas que fallan; la feature debe propagar el error por hoja.
- **Una sola celda en la última fila y columna** (`XFD1048576`, libro
  `ultima.xlsx`), medido con `medir.py` bajo `RLIMIT_AS` de 512 MiB y
  `RLIMIT_CPU` de 20 s (release): **0,004–0,005 s, RSS máx. ≈ 8,1–8,3 MiB**,
  tanto con `worksheet_range` como en flujo. El rango sale recortado a
  1×1 en `(1048575, 16383)` (calamine 0.40 construye el rango desde las
  celdas usadas, no desde A1). La variante con **dos** celdas en esquinas
  opuestas (`ultima2.xlsx`: A1 + XFD1048576) con `worksheet_range` devuelve
  en ~3–8 ms `Err(CellLimitExceeded{requested: 17179869184, max: 100000000})`
  sin crecer memoria, mientras que el flujo lee las 2 celdas igual de rápido.
  Conclusión: con los topes de design §4 comprobados antes (fila ≤ 10 000,
  columna ≤ 100, coordenadas reales del XML) y el proceso hijo acotado,
  este vector no amenaza al equipo; aun así, leer en flujo elimina de raíz
  el materializado denso (un rectángulo de, p. ej., 90 M de celdas pasaría
  el tope interno de calamine y pediría varios GiB como `Vec<Data>`).

## 5. Dependencias, licencias y `cargo audit`

Manifiesto de la sonda (`Cargo.toml`): `calamine = "=0.40.0"` **sin rasgos**
(en calamine 0.40 `default = []`; `chrono`/`dates` y `picture` son
opcionales y no se activan), más para la inspección XML `zip 9.1`
(`default-features = false`, solo `deflate` —la misma configuración que pide
calamine) y `quick-xml 0.42` (rasgo `encoding`, el mismo que pide calamine).

- **Tamaño:** el `Cargo.lock` final tiene **61 paquetes** (incluido el
  nuestro). El subárbol de calamine son 42 paquetes incluido calamine
  (41 dependencias transitivas). Directas de calamine: `atoi_simd`,
  `byteorder`, `cfb`, `codepage`, `encoding_rs`, `fast-float2`, `log`,
  `quick-xml`, `serde`, `zip` (`chrono` solo si se activa el rasgo).
- **Licencias** (extraídas de los `Cargo.toml` del lock): dominio
  permisivo — 34 paquetes `MIT OR Apache-2.0`, 8 `Apache-2.0 OR MIT`, 8
  `MIT`, 1 `Apache-2.0`, 1 `MIT/Apache-2.0`. Excepciones, todas permisivas:
  `encoding_rs` añade `BSD-3-Clause`; `unicode-ident` añade `Unicode-3.0`;
  `byteorder` y `memchr` son `Unlicense OR MIT`; `constant_time_eq` es
  `CC0-1.0 OR MIT-0 OR Apache-2.0`; `zlib-rs` es `Zlib`; `r-efi` (vía
  `getrandom`, no usado en Linux) declara `MIT OR Apache-2.0 OR
  LGPL-2.1-or-later` como opciones (se puede cumplir bajo MIT/Apache).
  Sin copyleft obligatorio.
- **`cargo audit` (0.23.0): sin vulnerabilidades** sobre el lock final
  (61 paquetes escaneados). Advertencia útil: en un primer intento fijé
  `zip = "=2.4.2"` a mano y audit encontró **6 avisos RUSTSEC en `zip`**
  (2026-0367, 2026-0368, 2026-0369, 2026-0429, 2026-0545, 2026-0548);
  calamine 0.40.0 ya pide `zip 9.1` sin rasgos por defecto, así que basta
  no fijar un `zip` viejo por encima.

## Cómo repetirlo aquí

```bash
python3 generar.py                                   # regenera libros/*.xlsx
cargo test --release                                 # 5 pruebas en verde
./target/release/prueba-calamine resumen libros/formulas.xlsx
./target/release/prueba-calamine xml     libros/formulas.xlsx
./target/release/prueba-calamine stream  libros/ultima.xlsx
python3 medir.py 512 20 -- ./target/release/prueba-calamine ultima libros/ultima2.xlsx
cargo audit
```

Archivos: `Cargo.toml`/`Cargo.lock`, `rust-toolchain.toml` (copiado de
`api/`), `generar.py`, `medir.py`, `src/main.rs` (modos `resumen`, `auto`,
`xml`, `stream`, `ultima`), `tests/prueba.rs` y `libros/*.xlsx|*.xlsm`.
Pendiente honesto: el libro **cifrado** con contraseña real (apartado 4) y,
en consecuencia, la detección por firma OLE queda como recomendación de
prevalidación sin fixture genuino.


---

## Anexo: código completo de la sonda

### `src/main.rs`

```rust
//! Sondas de calamine 0.40.0: valores, fórmulas (API pública y por celdas),
//! inspección mínima del XML y apertura genérica. Uso:
//!   prueba-calamine resumen <libro.xlsx>
//!   prueba-calamine auto    <libro>
//!   prueba-calamine xml     <libro.xlsx>
//!   prueba-calamine ultima  <libro.xlsx>   (solo worksheet_range)

use std::io::Read as _;
use std::path::Path;

use calamine::{Data, DataType as _, Reader as _};
use quick_xml::events::Event;
use quick_xml::Reader as XmlReader;

fn col_name(col: u32) -> String {
    // col 0-based -> letras de Excel
    let mut n = col + 1;
    let mut s = Vec::new();
    while n > 0 {
        n -= 1;
        s.push((b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    s.iter().rev().collect()
}

fn a1(row: u32, col: u32) -> String {
    format!("{}{}", col_name(col), row + 1)
}

fn describe(d: &Data) -> String {
    match d {
        Data::Empty => "Empty".to_string(),
        Data::Int(i) => format!("Int({i})"),
        Data::Float(f) => format!("Float({f})"),
        Data::String(s) => format!("String({s:?})"),
        Data::Bool(b) => format!("Bool({b})"),
        Data::Error(e) => format!("Error({e:?})"),
        Data::DateTimeIso(s) => format!("DateTimeIso({s:?})"),
        Data::DurationIso(s) => format!("DurationIso({s:?})"),
        Data::DateTime(dt) => {
            let (y, mo, da, h, mi, se, ms) = dt.to_ymd_hms_milli();
            format!(
                "DateTime(serial={}, es_fecha={}, es_duracion={}, {}-{:02}-{:02} {:02}:{:02}:{:02}.{:03})",
                dt.as_f64(),
                dt.is_datetime(),
                dt.is_duration(),
                y, mo, da, h, mi, se, ms
            )
        }
    }
}

fn resumen(path: &str) {
    let mut wb: calamine::Xlsx<std::io::BufReader<std::fs::File>> = match calamine::open_workbook(path) {
        Ok(wb) => wb,
        Err(e) => {
            println!("APERTURA Xlsx: Err({e:?})");
            return;
        }
    };
    println!("APERTURA Xlsx: Ok  has_1904_epoch={}", wb.has_1904_epoch());
    match wb.vba_project() {
        Ok(Some(_vba)) => println!("VBA: Some(proyecto legible)"),
        Ok(None) => println!("VBA: None"),
        Err(e) => println!("VBA: Err({e:?})"),
    }
    if wb.load_merged_regions().is_ok() {
        println!("MERGED: {:?}", wb.merged_regions());
    }
    let names = wb.sheet_names().to_vec();
    println!("HOJAS: {names:?}");
    for name in &names {
        println!("-- hoja {name:?}");
        match wb.worksheet_range(name) {
            Ok(rge) => {
                println!(
                    "  rango valores: inicio={:?} fin={:?} ancho={} alto={}",
                    rge.start(),
                    rge.end(),
                    rge.width(),
                    rge.height()
                );
                if let (Some((r0, c0)), Some((r1, c1))) = (rge.start(), rge.end()) {
                    for r in r0..=r1 {
                        for c in c0..=c1 {
                            if let Some(d) = rge.get_value((r, c)) {
                                if *d != Data::Empty {
                                    println!("    {} = {}", a1(r, c), describe(d));
                                }
                            }
                        }
                    }
                }
            }
            Err(e) => println!("  rango valores: Err({e:?})"),
        }
        match wb.worksheet_formula(name) {
            Ok(rge) => {
                println!(
                    "  rango formulas: inicio={:?} fin={:?}",
                    rge.start(),
                    rge.end()
                );
                if let (Some((r0, c0)), Some((r1, c1))) = (rge.start(), rge.end()) {
                    for r in r0..=r1 {
                        for c in c0..=c1 {
                            if let Some(f) = rge.get_value((r, c)) {
                                if !f.is_empty() {
                                    println!("    FORMULA {} = {f:?}", a1(r, c));
                                }
                            }
                        }
                    }
                }
            }
            Err(e) => println!("  rango formulas: Err({e:?})"),
        }
        match wb.worksheet_cells_reader(name) {
            Ok(mut reader) => {
                let mut n = 0;
                loop {
                    match reader.next_cell_with_formula() {
                        Ok(Some(cell)) => {
                            if cell.formula.is_some() {
                                n += 1;
                                println!(
                                    "    STREAM {} valor={:?} formula={:?}",
                                    a1(cell.pos.0, cell.pos.1),
                                    cell.value,
                                    cell.formula
                                );
                            }
                        }
                        Ok(None) => break,
                        Err(e) => {
                            println!("    STREAM Err({e:?})");
                            break;
                        }
                    }
                }
                println!("    STREAM total con formula: {n}");
            }
            Err(e) => println!("  STREAM: Err({e:?})"),
        }
    }
}

fn auto(path: &str) {
    match calamine::open_workbook_auto(path) {
        Ok(mut wb) => {
            println!("AUTO: Ok hojas={:?}", wb.sheet_names());
            for name in wb.sheet_names().to_vec() {
                match wb.worksheet_range(&name) {
                    Ok(r) => println!(
                        "  {name:?}: inicio={:?} fin={:?} celdas_no_vacias={}",
                        r.start(),
                        r.end(),
                        r.cells().filter(|(_, _, v)| **v != Data::Empty).count()
                    ),
                    Err(e) => println!("  {name:?}: Err({e:?})"),
                }
            }
        }
        Err(e) => println!("AUTO: Err({e:?})"),
    }
}

fn stream(path: &str) {
    let mut wb: calamine::Xlsx<std::io::BufReader<std::fs::File>> =
        match calamine::open_workbook(path) {
            Ok(wb) => wb,
            Err(e) => {
                println!("STREAM apertura: Err({e:?})");
                return;
            }
        };
    let name = wb.sheet_names()[0].clone();
    let mut reader = match wb.worksheet_cells_reader(&name) {
        Ok(r) => r,
        Err(e) => {
            println!("STREAM reader: Err({e:?})");
            return;
        }
    };
    let mut n = 0u64;
    loop {
        match reader.next_cell_with_formula() {
            Ok(Some(cell)) => {
                n += 1;
                if !cell.value.is_empty() || cell.formula.is_some() {
                    println!(
                        "STREAM {} valor={:?} formula={:?}",
                        a1(cell.pos.0, cell.pos.1),
                        cell.value,
                        cell.formula
                    );
                }
            }
            Ok(None) => break,
            Err(e) => {
                println!("STREAM Err({e:?}) tras {n} celdas");
                return;
            }
        }
    }
    println!("STREAM total celdas XML: {n}");
}

fn ultima(path: &str) {
    let mut wb: calamine::Xlsx<std::io::BufReader<std::fs::File>> = match calamine::open_workbook(path) {
        Ok(wb) => wb,
        Err(e) => {
            println!("ULTIMA apertura: Err({e:?})");
            return;
        }
    };
    let name = wb.sheet_names()[0].clone();
    match wb.worksheet_range(&name) {
        Ok(r) => {
            println!(
                "ULTIMA rango: inicio={:?} fin={:?} ancho={} alto={}",
                r.start(),
                r.end(),
                r.width(),
                r.height()
            );
            println!(
                "ULTIMA XFD1048576 = {:?}",
                r.get_value((1_048_575, 16_383))
            );
        }
        Err(e) => println!("ULTIMA rango: Err({e:?})"),
    }
}

/// Inspección mínima del XML: primer `<f>` en orden de libro (hojas según
/// workbook.xml, documentos en orden) y conteos por tipo de fórmula.
fn xml(path: &str) {
    let file = std::fs::File::open(path).expect("abrir");
    let mut zip = match zip::ZipArchive::new(file) {
        Ok(z) => z,
        Err(e) => {
            println!("XML no es ZIP legible: {e:?}");
            return;
        }
    };
    let mut wbxml = String::new();
    zip.by_name("xl/workbook.xml")
        .expect("sin workbook.xml")
        .read_to_string(&mut wbxml)
        .expect("leer workbook.xml");
    let mut sheets: Vec<(String, String)> = Vec::new();
    {
        let mut r = XmlReader::from_str(&wbxml);
        loop {
            match r.read_event().expect("xml libro") {
                Event::Start(e) | Event::Empty(e) if e.local_name().as_ref() == "sheet" => {
                    let name = attr(&e, "name").expect("name");
                    let rid = attr(&e, "r:id").expect("r:id");
                    sheets.push((name, rid));
                }
                Event::Eof => break,
                _ => {}
            }
        }
    }
    let mut relxml = String::new();
    zip.by_name("xl/_rels/workbook.xml.rels")
        .expect("sin rels")
        .read_to_string(&mut relxml)
        .expect("leer rels");
    let mut rels: Vec<(String, String)> = Vec::new();
    {
        let mut r = XmlReader::from_str(&relxml);
        loop {
            match r.read_event().expect("xml rels") {
                Event::Start(e) | Event::Empty(e) if e.local_name().as_ref() == "Relationship" => {
                    let id = attr(&e, "Id").expect("Id");
                    let target = attr(&e, "Target").expect("Target");
                    rels.push((id, target));
                }
                Event::Eof => break,
                _ => {}
            }
        }
    }
    for (sheet, rid) in &sheets {
        let target = rels
            .iter()
            .find(|(id, _)| id == rid)
            .map(|(_, t)| t.clone())
            .expect("rel de hoja");
        let part = if target.starts_with('/') {
            target.trim_start_matches('/').to_string()
        } else if let Some(rest) = target.strip_prefix("xl/") {
            format!("xl/{rest}")
        } else {
            format!("xl/{target}")
        };
        let mut text = String::new();
        match zip.by_name(&part) {
            Ok(mut f) => {
                if f.read_to_string(&mut text).is_err() {
                    println!("{sheet}: no se pudo leer {part}");
                    continue;
                }
            }
            Err(e) => {
                println!("{sheet}: sin parte {part} ({e:?})");
                continue;
            }
        }
        let mut r = XmlReader::from_str(&text);
        let mut current_row: u64 = 0;
        let mut current_ref = String::new();
        let mut total_f = 0u64;
        let mut tipos: Vec<(String, u64)> = Vec::new();
        loop {
            match r.read_event() {
                Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                    let local = e.local_name();
                    match local.as_ref() {
                        "row" => {
                            if let Some(v) = attr(&e, "r") {
                                current_row = v.parse().unwrap_or(current_row);
                            }
                        }
                        "c" => {
                            current_ref = e
                                .try_get_attribute("r")
                                .ok()
                                .flatten()
                                .map(|a| a.value.into_owned())
                                .unwrap_or_default();
                        }
                        "f" => {
                            let t = e
                                .try_get_attribute("t")
                                .ok()
                                .flatten()
                                .map(|a| a.value.into_owned())
                                .unwrap_or_else(|| "normal".to_string());
                            total_f += 1;
                            if let Some(p) = tipos.iter_mut().find(|(k, _)| *k == t) {
                                p.1 += 1;
                            } else {
                                tipos.push((t.clone(), 1));
                            }
                            let (col, row) = parse_ref(&current_ref)
                                .unwrap_or((0, current_row as u32));
                            println!(
                                "XML FORMULA hoja={sheet:?} ref={current_ref} fila={} columna={} tipo={t}",
                                row + 1,
                                col + 1
                            );
                        }
                        _ => {}
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => {
                    println!("{sheet}: error XML {e:?}");
                    break;
                }
                _ => {}
            }
        }
        println!("XML RESUMEN hoja={sheet:?} total_f={total_f} tipos={tipos:?}");
    }
}

fn attr(e: &quick_xml::events::BytesStart<'_>, name: &str) -> Option<String> {
    e.try_get_attribute(name)
        .ok()
        .flatten()
        .map(|a| a.value.into_owned())
}

fn parse_ref(s: &str) -> Option<(u32, u32)> {
    // "XFD1048576" -> (col 0-based, row 0-based)
    let mut col: u32 = 0;
    let mut seen_digit = false;
    let mut row: u32 = 0;
    for ch in s.chars() {
        if ch.is_ascii_alphabetic() && !seen_digit {
            col = col * 26 + (ch.to_ascii_uppercase() as u32 - 'A' as u32 + 1);
        } else if ch.is_ascii_digit() {
            seen_digit = true;
            row = row * 10 + ch.to_digit(10).unwrap();
        } else {
            return None;
        }
    }
    if col == 0 || row == 0 {
        return None;
    }
    Some((col - 1, row - 1))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("resumen");
    let path = args.get(2).map(|s| s.as_str()).unwrap_or("libros/formulas.xlsx");
    match mode {
        "resumen" => resumen(path),
        "auto" => auto(path),
        "xml" => xml(path),
        "ultima" => ultima(path),
        "stream" => stream(path),
        otro => {
            eprintln!("modo desconocido: {otro}");
            std::process::exit(2);
        }
    }
    let _ = Path::new(path);
}

```

### `generar.py`

```python
"""Genera los libros de prueba .xlsx a mano (zip + XML), sin dependencias."""
import pathlib, zipfile

OUT = pathlib.Path(__file__).parent / "libros"
OUT.mkdir(exist_ok=True)

CT = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
<Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>
<Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/>
{extra}</Types>"""

RELS_ROOT = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"""

STYLES = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<numFmts count="4">
<numFmt numFmtId="164" formatCode="yyyy-mm-dd"/>
<numFmt numFmtId="165" formatCode="hh:mm:ss"/>
<numFmt numFmtId="166" formatCode="yyyy-mm-dd hh:mm:ss"/>
<numFmt numFmtId="167" formatCode="0.00%"/>
</numFmts>
<fonts count="1"><font><sz val="11"/><name val="Calibri"/></font></fonts>
<fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills>
<borders count="1"><border/></borders>
<cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>
<cellXfs count="8">
<xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/>
<xf numFmtId="164" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>
<xf numFmtId="165" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>
<xf numFmtId="166" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>
<xf numFmtId="167" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>
<xf numFmtId="9" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>
<xf numFmtId="10" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>
<xf numFmtId="1" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>
</cellXfs></styleSheet>"""

def workbook_xml(sheets, extra=""):
    sh = "".join(
        f'<sheet name="{n}" sheetId="{i+1}" r:id="rId{i+1}"/>' for i, n in enumerate(sheets))
    return f"""<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
{extra}<sheets>{sh}</sheets></workbook>"""

def workbook_rels(n_sheets, extra=""):
    parts = "".join(
        f'<Relationship Id="rId{i+1}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet{i+1}.xml"/>'
        for i in range(n_sheets))
    parts += f'<Relationship Id="rIdS" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>'
    parts += f'<Relationship Id="rIdSS" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/>'
    parts += extra
    return ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
            '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
            + parts + '</Relationships>')

def sheet_xml(rows, extra_attrs="", tail=""):
    body = "".join(f'<row r="{r}">{c}</row>' for r, c in rows)
    return f"""<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<sheetData>{body}</sheetData>{tail}</worksheet>"""

def save(name, files):
    path = OUT / name
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        for part, content in files.items():
            z.writestr(part, content)
    print("OK", path, path.stat().st_size)

def base_files(sheet_names, sheets, strings, workbook_extra="", rels_extra="", ct_extra="", extra_files=None, sheet_extras=None):
    ss = "".join(f"<si><t>{s}</t></si>" for s in strings)
    files = {
        "[Content_Types].xml": CT.format(extra=ct_extra),
        "_rels/.rels": RELS_ROOT,
        "xl/workbook.xml": workbook_xml(sheet_names, workbook_extra),
        "xl/_rels/workbook.xml.rels": workbook_rels(len(sheet_names), rels_extra),
        "xl/styles.xml": STYLES,
        "xl/sharedStrings.xml": f'<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<PredefinedStrings xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="{len(strings)}" uniqueCount="{len(strings)}">{ss}</PredefinedStrings>'.replace("PredefinedStrings", "sst"),
    }
    for i, sx in enumerate(sheets):
        files[f"xl/worksheets/sheet{i+1}.xml"] = sx
    if sheet_extras:
        for path, content in sheet_extras.items():
            files[path] = content
    if extra_files:
        files.update(extra_files)
    return files

def c(ref, inner, t=None, s=None):
    attrs = f' r="{ref}"'
    if t: attrs += f' t="{t}"'
    if s is not None: attrs += f' s="{s}"'
    return f"<c{attrs}>{inner}</c>"

def v(x): return f"<v>{x}</v>"

# ---------- formulas.xlsx: normal, compartida, matricial, de tabla (datos y ListObject) ----------
hoja1 = sheet_xml([
    (1, c("A1", "<f>SUM(B1:C1)</f>" + v(3)) + c("B1", v(1)) + c("C1", v(2))),
    (2, c("A2", '<f t="shared" ref="A2:A3" si="0">B2*2</f>' + v(2)) + c("B2", v(1))),
    (3, c("A3", '<f t="shared" si="0"/>' + v(4)) + c("B3", v(2))),
    (4, c("A4", '<f t="array" ref="A4:A5">B4:B5*10</f>' + v(10)) + c("B4", v(1))),
    (5, c("A5", v(20)) + c("B5", v(2))),
    (6, c("A6", '<f t="dataTable" ref="A6:B7" dtBorder="1" dt2D="1" dtr="0"><dt2D/></f>') + c("B6", v(10))),
    (7, c("A7", v(20)) + c("B7", v(30))),
    (8, c("A8", "<f>CONCAT('Ho','la')</f>" + v("Hola"), t="str")),
    (9, c("A9", "<f>1/0</f>" + v("#DIV/0!"), t="e")),
    (10, c("A10", v(0), t="s")),  # cadena "=SUMA(B1:C1)" literal, índice 0
], tail='<tableParts count="0"/>')

# Hoja con tabla (ListObject): columna calculada solo en la definición de la tabla.
tabla_xml = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<table xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" id="1" name="TablaCalc" displayName="TablaCalc" ref="A1:C3" totalsRowShown="0">
<tableColumns count="3">
<tableColumn id="1" name="Precio"/>
<tableColumn id="2" name="Cantidad"/>
<tableColumn id="3" name="Total"><calculatedColumnFormula>Precio*Cantidad</calculatedColumnFormula></tableColumn>
</tableColumns></table>"""
hoja_tabla = sheet_xml([
    (1, c("A1", v(1), t="s") + c("B1", v(2), t="s") + c("C1", v(3), t="s")),
    (2, c("A2", v(2)) + c("B2", v(3)) + c("C2", v(6))),
    (3, c("A3", v(4)) + c("B3", v(5)) + c("C3", v(20))),
])
hoja_tabla = hoja_tabla.replace("</worksheet>", '<tableParts count="1"><tablePart r:id="rIdT"/></tableParts></worksheet>')

save("formulas.xlsx", base_files(
    ["Datos", "ConTabla"], [hoja1, hoja_tabla],
    ["=SUMA(B1:C1)", "Precio", "Cantidad", "Total"],
    ct_extra='<Override PartName="/xl/tables/table1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.table+xml"/>',
    sheet_extras={
        "xl/tables/table1.xml": tabla_xml,
        "xl/worksheets/_rels/sheet2.xml.rels": '<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rIdT" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/table" Target="../tables/table1.xml"/></Relationships>',
    }))

# ---------- tipos.xlsx ----------
tipos = sheet_xml([
    (1, c("A1", v("45658"), s=1)),                    # fecha 2025-01-01 (formato personalizado)
    (2, c("A2", v("0.75"), s=2)),                     # hora 18:00:00
    (3, c("A3", v("45658.75"), s=3)),                 # fecha y hora
    (4, c("A4", v("0.1234"), s=4)),                   # porcentaje personalizado
    (5, c("A5", v("0.5"), s=6)),                      # porcentaje incorporado (id 10? aquí xf 14)
    (6, c("A6", v("00123"), t="str")),                # texto que parece número
    (7, c("A7", v("123"), s=7)),                           # entero
    (8, c("A8", v("3.5"))),                           # decimal
    (9, c("A9", v("1"), t="b")),                      # booleano
    (10, c("A10", v("#DIV/0!"), t="e")),              # error
    (11, c("A11", v("#N/A"), t="e")),                 # error
    (12, c("A12", v("2025-01-01"), t="str")),         # texto que parece fecha
    (13, c("A13", v(0), t="s") + c("B13", v(1), t="s")),  # fila 13: combinada A13:B13
    (14, c("A14", v("60"), s=1)),                     # serial 60 = falso 1900-02-29
    (15, c("A15", v("0.99999"), s=2)),
    (16, c("A16", v("0.5"), s=5)),                # hora casi medianoche
], tail='<mergeCells count="1"><mergeCell ref="A13:B13"/></mergeCells>')
save("tipos.xlsx", base_files(["Tipos"], [tipos], ["Combinada izquierda", "Combinada derecha"]))

# ---------- fecha1904.xlsx ----------
f1904 = sheet_xml([
    (1, c("A1", v("45658"), s=1) + c("B1", v("45658.75"), s=3)),
    (2, c("A2", v("0.75"), s=2)),
])
save("fecha1904.xlsx", base_files(["F1904"], [f1904], [], workbook_extra='<workbookPr date1904="1"/>'))

# ---------- protegido.xlsx (protección de hoja/libro, SIN cifrado) ----------
prot = sheet_xml([(1, c("A1", v("Secreto visible"), t="str"))])
prot = prot.replace("<sheetData>", '<sheetProtection sheet="1" password="AB12" objects="1" scenarios="1"/><sheetData>')
save("protegido.xlsx", base_files(["Protegida"], [prot], [],
     workbook_extra='<workbookProtection lockStructure="1"/>'))

# ---------- macros.xlsm (vbaProject ficticio) ----------
macro_files = base_files(["Macros"], [sheet_xml([(1, c("A1", v("Con macros"), t="str"))])], [])
macro_files["[Content_Types].xml"] = macro_files["[Content_Types].xml"].replace(
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml",
    "application/vnd.ms-excel.sheet.macroEnabled.main+xml").replace(
    "</Types>", '<Override PartName="/xl/vbaProject.bin" ContentType="application/vnd.ms-office.vbaProject"/></Types>')
macro_files["xl/vbaProject.bin"] = b"VBA\x00\x01\x02PROYECTO-FICTICIO"
macro_files["xl/_rels/workbook.xml.rels"] = macro_files["xl/_rels/workbook.xml.rels"].replace(
    "</Relationships>", '<Relationship Id="rIdVBA" Type="http://schemas.microsoft.com/office/2006/relationships/vbaProject" Target="vbaProject.bin"/></Relationships>')
save("macros.xlsm", macro_files)

# ---------- externos.xlsx (vínculo externo + fórmula que lo usa) ----------
ext = sheet_xml([(1, c("A1", "<f>'[Inventado.xlsx]Hoja'!$A$1</f>" + v(7)) + c("B1", v(7)))])
ext_link = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<externalLink xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<externalBook r:id="rId1"><sheetNames><sheetName val="Hoja"/></sheetNames>
<sheetDataSet><sheetData sheetId="0"><row r="1"><cell r="A1" t="n"><v>99</v></cell></row></sheetData></sheetDataSet>
</externalBook></externalLink>"""
save("externos.xlsx", base_files(["Ext"], [ext], [],
     rels_extra='<Relationship Id="rIdE" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLink" Target="externalLinks/externalLink1.xml"/>',
     ct_extra='<Override PartName="/xl/externalLinks/externalLink1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.externalLink+xml"/>',
     extra_files={"xl/externalLinks/externalLink1.xml": ext_link}))

# ---------- danado.xlsx (zip truncado) y danado_xml.xlsx (XML roto) ----------
full = (OUT / "tipos.xlsx").read_bytes()
(OUT / "danado.xlsx").write_bytes(full[: len(full) * 3 // 5])
save("danado_xml.xlsx", base_files(["Roto"], ['<worksheet><sheetData><row r="1"><c r="A1"><v>1</v></row></sheetData>'], []))

# ---------- ultima.xlsx (una sola celda en XFD1048576) ----------
ult = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<dimension ref="A1:XFD1048576"/>
<sheetData><row r="1048576"><c r="XFD1048576"><v>42</v></c></row></sheetData></worksheet>"""
save("ultima.xlsx", base_files(["Lejos"], [ult], []))

# ---------- ultima2.xlsx (A1 y XFD1048576 a la vez: rectángulo completo) ----------
hoja2 = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<dimension ref="A1:XFD1048576"/>
<sheetData><row r="1"><c r="A1"><v>1</v></c></row><row r="1048576"><c r="XFD1048576"><v>42</v></c></row></sheetData></worksheet>"""
with zipfile.ZipFile(OUT / "ultima.xlsx") as zin, zipfile.ZipFile(OUT / "ultima2.xlsx", "w", zipfile.ZIP_DEFLATED) as zout:
    for item in zin.infolist():
        data = hoja2 if item.filename == "xl/worksheets/sheet1.xml" else zin.read(item.filename)
        zout.writestr(item.filename, data)
print("OK", OUT / "ultima2.xlsx")

# ---------- plano.xlsx (origen para cifrar con LibreOffice si se puede) ----------
save("plano.xlsx", base_files(["Plano"], [sheet_xml([(1, c("A1", v("Visible"), t="str"))])], []))
print("listo")

```
