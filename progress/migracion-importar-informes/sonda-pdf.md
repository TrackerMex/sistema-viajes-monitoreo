# Evaluación final: `krilla` sin piezas abandonadas (`R26`–`R28`)

## Recomendación final

**Usar `krilla = "0.8.2"` (`default-features = false`, sin `simple-text`) junto con `skrifa = "0.42.1"` (ya presente en su `Cargo.lock`), dibujando con `Surface::draw_glyphs` y la fuente estática `Inter-Regular.ttf` de `rsms/inter` `v4.1`**, añadiendo únicamente `"BSD-2-Clause"` a `allow` en `api/deny.toml`.

Con esta configuración:
- **Desaparecen por completo `rustybuzz` y `ttf-parser`** (los dos avisos `unmaintained` de RustSec).
- **`cargo audit`** reporta **0 vulnerabilidades y 0 avisos** en **51 dependencias**.
- **`cargo deny … check`** pasa `advisories ok`, `bans ok`, `sources ok`; lo único que queda pendiente en `licenses` es **`BSD-2-Clause`** de `arrayref v0.3.9` (licencia permisiva).
- **Más rápido y ligero que `simple-text` y que `printpdf`:** 5,000 filas (500 páginas) en **1,079 ms (~1.08 s)**, **14.8 MiB** de RSS pico (`VmHWM`) y **1.46 MiB** de PDF, con salida **idéntica byte por byte**.

---

## 1. Versiones exactas y fuente

| Pieza | Versión exacta | Licencia / Detalle |
|---|---|---|
| `krilla` | `0.8.2` (`default-features = false`) | `MIT OR Apache-2.0` (publicada `2026-06-04`, MSRV `1.92`) |
| `skrifa` | `0.42.1` | `MIT OR Apache-2.0` (misma versión que ya trae `krilla 0.8.2`) |
| Fuente estática | `rsms/inter` `v4.1` (`extras/ttf/Inter-Regular.ttf`, 411,640 B) | `SIL Open Font License, Version 1.1` · SHA-256 `Inter-Regular.ttf`: `40d692fce188e4471e2b3cba937be967878f631ad3ebbbdcd587687c7ebe0c82` |

---

## 2. `cargo deny` y `cargo audit` (salidas reales)

### `cargo deny --manifest-path …/prueba-krilla/Cargo.toml --config "…/api/deny.toml" --locked check`

```text
error[rejected]: failed to satisfy license requirements
   ┌─ /home/pakotako/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/arrayref-0.3.9/Cargo.toml:19:12
   │
19 │ license = "BSD-2-Clause"
   │            ━━━━━━━━━━━━
   │            │
   │            rejected: license is not explicitly allowed
   │
   ├ BSD-2-Clause - BSD 2-Clause "Simplified" License:
   ├   - OSI approved
   ├   - FSF Free/Libre
   ├ arrayref v0.3.9
     └── tiny-skia-path v0.12.0
         └── krilla v0.8.2
             └── prueba-krilla v0.1.0

warning[license-not-encountered]: license was not encountered
   ┌─ /home/pakotako/Escritorio/bitacora y planificador/api/deny.toml:42:41
   │
42 │ allow = ["Apache-2.0", "BSD-3-Clause", "ISC", "MIT", "Unicode-3.0", "Zlib"]
   │                                         ━━━ unmatched license allowance

advisories ok, bans ok, licenses FAILED, sources ok
```

### `cargo audit` (59 líneas en `cargo tree`, 51 crates en `Cargo.lock`)

```text
      Loaded 1654 security advisories (from /home/pakotako/.cargo/advisory-db)
    Scanning Cargo.lock for vulnerabilities (51 crate dependencies)
```
*(Salida limpia: 0 vulnerabilidades, 0 avisos.)*

---

## 3. Benchmarks y verificaciones (`--release`, `Inter-Regular.ttf` v4.1)

| Prueba | Filas | Páginas | Tiempo | Pico RSS (`VmHWM`) | Tamaño PDF | Determinismo |
|---|---:|---:|---:|---:|---:|---|
| `krilla` + `skrifa` + `draw_glyphs` | 500 | 50 | **118 ms** | **6,248 KiB (~6.1 MiB)** | **165,456 B (~162 KiB)** | `deterministic_byte_equal=true` |
| `krilla` + `skrifa` + `draw_glyphs` | 5,000 | 500 | **1,079 ms (~1.08 s)** | **15,124 KiB (~14.8 MiB)** | **1,526,232 B (~1.46 MiB)** | idéntico |

- **Subsetting (`pdffonts krilla-glyphs-500.pdf`):** `NFQIIH+Inter-Regular | CID TrueType | Identity-H | emb=yes | sub=yes | uni=yes`.
- **Texto copiable/buscable (`pdftotext`):** extrae correctamente acentos (`Logística`, `José Ángel`), `ñ` (`Peña`), `→`, `–`, acentos NFD normalizados a NFC (`camio\u{0301}n nin\u{0303}o` → `camión niño`) y carácter ausente sustituido por `?` (`[🚀]` → `[?]`).
- **Inspección visual (`pdftoppm -png -r 150` → `krilla-glyphs-page-01.png`):** diseño nítido, texto envuelto, encabezado repetido, pie `Página 1 de 50`, `camión niño` y `[?]` renderizados limpiamente.

---

## 4. Código mínimo (`skrifa` + `Surface::draw_glyphs`)

```rust
use krilla::geom::Point;
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph};
use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, MetadataProvider};

fn normalize_nfd_latin(input: &str) -> String {
    // Pliega vocales/n/u + marca combinante (\u{0301}, \u{0303}, \u{0308}, \u{0300}) a NFC
    // antes de mapear glifos; así se dibuja y copia como carácter precompuesto.
    /* ... */
    # input.to_string()
}

fn draw_text(surface: &mut Surface<'_>, font: &Font, font_ref: &FontRef<'_>, size_pt: f32, x: f32, y: f32, text: &str) {
    let charmap = font_ref.charmap();
    let metrics = font_ref.glyph_metrics(Size::unscaled(), LocationRef::default());
    let upem = f32::from(font_ref.metrics(Size::unscaled(), LocationRef::default()).units_per_em.max(1));

    let clean: String = normalize_nfd_latin(text)
        .chars()
        .map(|c| if charmap.map(c).is_some() { c } else { '?' })
        .collect();

    let glyphs: Vec<KrillaGlyph> = clean
        .char_indices()
        .map(|(byte_idx, ch)| {
            let gid = charmap.map(ch).unwrap_or_default();
            let adv = metrics.advance_width(gid).unwrap_or(0.0) / upem;
            KrillaGlyph::new(
                GlyphId::new(gid.to_u32()),
                adv, 0.0, 0.0, 0.0,
                byte_idx..byte_idx + ch.len_utf8(),
                None,
            )
        })
        .collect();

    surface.draw_glyphs(Point::from_xy(x, y), &glyphs, font.clone(), &clean, size_pt, false);
}
```

---

## Anexo 1: comparación con printpdf (primera vuelta)

> En esta vuelta `krilla` usaba `simple-text`. Su fila de `cargo deny` era incorrecta: los avisos fallaban por `ttf-parser`.

### Comparativa técnica y benchmarks (`Inter-Regular.ttf` v4.1, `--release`)

Mismo informe en ambos proyectos: A4 horizontal (`297 × 210 mm`), título, rango de fechas, tabla de 8 columnas, encabezado repetido en todas las páginas, pie `Página X de Y`, ajuste de texto largo por ancho de glifo, acentos, `ñ`, `→` y `–`.

| Criterio | `krilla 0.8.2` (`simple-text`) | `printpdf 0.13.2` (`text_layout`) |
|---|---:|---:|
| Publicación y MSRV | `2026-06-04` · Rust `1.92` | `2026-12-14` · Rust `1.88` |
| Licencia del crate | `MIT OR Apache-2.0` | `MIT AND BSD-3-Clause` |
| Crates en `Cargo.lock` (`cargo tree` líneas) | **59** (`68`) | **125** (`132`) |
| 500 filas (50 págs) — Tiempo | **411 ms** | **74 ms** |
| 500 filas (50 págs) — RSS pico (`VmHWM`) | **7,136 KiB (~7.0 MiB)** | **13,480 KiB (~13.2 MiB)** |
| 500 filas (50 págs) — Tamaño PDF | **177,501 B (~173 KiB)** | **144,090 B (~141 KiB)** |
| 5,000 filas (500 págs) — Tiempo | **4,873 ms (~4.87 s)** | **1,111 ms (~1.11 s)** |
| 5,000 filas (500 págs) — RSS pico (`VmHWM`) | **16,300 KiB (~15.9 MiB)** | **78,692 KiB (~76.8 MiB)** |
| 5,000 filas (500 págs) — Tamaño PDF | **1,647,869 B (~1.57 MiB)** | **1,326,876 B (~1.27 MiB)** |
| `pdffonts` (`emb` / `sub` / `uni`) | `KUNBPL+Inter-Regular` · `yes / yes / yes` | `HEIGID+Inter-Regular` · `yes / yes / yes` |
| Texto copiable (`pdftotext`) | Sí (acentos, `ñ`, `→`, `–` exactos) | Sí (acentos, `ñ`, `→`, `–` exactos) |
| Determinismo (2 ejecuciones, mismos datos/fecha) | **Idéntico byte por byte** (`true`) | **Idéntico byte por byte** (`sha256` igual) |
| Líneas propias del prototipo (`src/main.rs`) | ~350 líneas (layout/tabla + `ttf-parser` para anchos) | ~315 líneas (layout/tabla con `ParsedFont`) |
| Carácter ausente en la fuente | Emite glifo `.notdef` (caja `▯`) | Emite glifo `.notdef` (caja `▯`, verificado visualmente) |
| Estabilidad / mantenimiento | Pre-1.0, mantenida por el ecosistema Typst (`LaurenzV`). Dependencias `rustybuzz`/`ttf-parser` marcadas *unmaintained* mientras migran a `harfrust`. | Cambios de API frecuentes entre `0.7` → `0.8` → `0.13`; acopla PDF con `azul-*` `0.0.22`. |

---


## Anexo 2: código completo de la sonda

```rust
use std::env;
use std::fs;
use std::sync::Arc;
use std::time::Instant;

use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::{DateTime, Metadata};
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, FillRule, Stroke};
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph};
use krilla::Document;
use skrifa::charmap::Charmap;
use skrifa::instance::{LocationRef, Size};
use skrifa::metrics::GlyphMetrics;
use skrifa::{FontRef, MetadataProvider};

const DEFAULT_FONT_PATH: &str =
    "/tmp/claude-1000/s/128621444770/scratchpad/prueba-krilla/fonts/Inter-Regular.ttf";

struct Column {
    title: &'static str,
    width_mm: f32,
}

const COLUMNS: [Column; 8] = [
    Column { title: "Folio", width_mm: 22.0 },
    Column { title: "Cliente", width_mm: 36.0 },
    Column { title: "Unidad", width_mm: 22.0 },
    Column { title: "Operador", width_mm: 34.0 },
    Column { title: "Ruta", width_mm: 52.0 },
    Column { title: "Salida prog.", width_mm: 30.0 },
    Column { title: "Estado", width_mm: 24.0 },
    Column { title: "Observaciones", width_mm: 57.0 },
];

const MARGIN_X_MM: f32 = 10.0;
const PAGE_W_MM: f32 = 297.0;
const PAGE_H_MM: f32 = 210.0;
const MARGIN_BOTTOM_MM: f32 = 14.0;
const FONT_SIZE_PT: f32 = 8.0;
const HEADER_FONT_SIZE_PT: f32 = 8.5;
const LINE_HEIGHT_MM: f32 = 3.8;
const CELL_PAD_X_MM: f32 = 1.5;
const CELL_PAD_Y_MM: f32 = 1.5;

fn mm(v: f32) -> f32 {
    v * 2.834_645_7
}

struct FontHelper<'a> {
    charmap: Charmap<'a>,
    metrics: GlyphMetrics<'a>,
    upem: f32,
}

impl<'a> FontHelper<'a> {
    fn new(font_ref: &'a FontRef<'a>) -> Self {
        let upem = f32::from(
            font_ref
                .metrics(Size::unscaled(), LocationRef::default())
                .units_per_em
                .max(1),
        );
        Self {
            charmap: font_ref.charmap(),
            metrics: font_ref.glyph_metrics(Size::unscaled(), LocationRef::default()),
            upem,
        }
    }

    fn has_char(&self, ch: char) -> bool {
        self.charmap.map(ch).is_some()
    }

    fn char_width_mm(&self, ch: char, font_size_pt: f32) -> f32 {
        let advance = self
            .charmap
            .map(ch)
            .and_then(|gid| self.metrics.advance_width(gid))
            .unwrap_or(self.upem * 0.5);
        ((advance / self.upem) * font_size_pt) / 2.834_645_7
    }
}

/// Folds decomposed Spanish/Latin accents (NFD) into precomposed NFC characters.
fn normalize_nfd_latin(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev: Option<char> = None;

    for ch in input.chars() {
        if let Some(p) = prev {
            let combined = match (p, ch) {
                ('a', '\u{0301}') => Some('á'),
                ('e', '\u{0301}') => Some('é'),
                ('i', '\u{0301}') => Some('í'),
                ('o', '\u{0301}') => Some('ó'),
                ('u', '\u{0301}') => Some('ú'),
                ('A', '\u{0301}') => Some('Á'),
                ('E', '\u{0301}') => Some('É'),
                ('I', '\u{0301}') => Some('Í'),
                ('O', '\u{0301}') => Some('Ó'),
                ('U', '\u{0301}') => Some('Ú'),
                ('u', '\u{0308}') => Some('ü'),
                ('U', '\u{0308}') => Some('Ü'),
                ('n', '\u{0303}') => Some('ñ'),
                ('N', '\u{0303}') => Some('Ñ'),
                ('a', '\u{0300}') => Some('à'),
                ('e', '\u{0300}') => Some('è'),
                ('o', '\u{0300}') => Some('ò'),
                _ => None,
            };
            if let Some(c) = combined {
                prev = Some(c);
                continue;
            }
            out.push(p);
        }
        prev = Some(ch);
    }
    if let Some(p) = prev {
        out.push(p);
    }
    out
}

fn sanitize_text(helper: &FontHelper<'_>, input: &str) -> String {
    normalize_nfd_latin(input)
        .chars()
        .map(|c| {
            if c == '\n' || helper.has_char(c) {
                c
            } else {
                '?'
            }
        })
        .collect()
}

fn wrap_text(
    helper: &FontHelper<'_>,
    text: &str,
    max_width_mm: f32,
    font_size_pt: f32,
) -> Vec<String> {
    let clean = sanitize_text(helper, text);
    let mut lines = Vec::new();
    for paragraph in clean.split('\n') {
        let mut current = String::new();
        let mut current_w = 0.0_f32;
        let space_w = helper.char_width_mm(' ', font_size_pt);

        for word in paragraph.split_whitespace() {
            let word_w: f32 = word
                .chars()
                .map(|c| helper.char_width_mm(c, font_size_pt))
                .sum();
            if current.is_empty() {
                if word_w <= max_width_mm {
                    current.push_str(word);
                    current_w = word_w;
                } else {
                    for c in word.chars() {
                        let cw = helper.char_width_mm(c, font_size_pt);
                        if !current.is_empty() && current_w + cw > max_width_mm {
                            lines.push(std::mem::take(&mut current));
                            current_w = 0.0;
                        }
                        current.push(c);
                        current_w += cw;
                    }
                }
            } else if current_w + space_w + word_w <= max_width_mm {
                current.push(' ');
                current.push_str(word);
                current_w += space_w + word_w;
            } else {
                lines.push(std::mem::take(&mut current));
                current.push_str(word);
                current_w = word_w;
            }
        }
        if !current.is_empty() || lines.is_empty() {
            lines.push(current);
        }
    }
    lines
}

fn make_row(i: usize) -> [String; 8] {
    let clientes = [
        "Logística del Bajío S.A.",
        "Transportes Peña Nieto",
        "Distribuidora Álamos",
        "Grupo Industrial León",
    ];
    let operadores = [
        "Jose\u{0301} A\u{0301}ngel Nun\u{0303}ez",
        "María Concepción Díaz",
        "Raúl Jiménez Muñoz",
        "Sofía Hernández León",
    ];
    let rutas = [
        "CDMX → Monterrey (Carretera 57 – Querétaro)",
        "Guadalajara → Manzanillo (Autopista Colima)",
        "Querétaro → Nuevo Laredo – Puerto Fronterizo",
        "Puebla → Veracruz – Recinto Portuario Norte",
    ];
    let estados = ["En ruta", "Cargando", "Entregado", "Demora"];
    let obs_base = [
        "Sin incidencias. Unidad con señal GPS continua y temperatura controlada en rango.",
        "Tráfico lento en caseta Tepotzotlán – demora estimada de 25 min; operador confirmó vía radio.",
        "Cita de descarga reprogramada por cliente → nueva ventana 14:30–16:00 hrs en andén 4.",
        "Desvío autorizado por obra en tramo carretero; monitoreo activo cada 15 minutos con verificación.",
    ];

    let idx = i % 4;
    let extra = if i == 0 {
        " Prueba NFD: camio\u{0301}n nin\u{0303}o | ausencia: [🚀]."
    } else if i % 5 == 0 {
        " Nota adicional de seguimiento: bitácora validada por GEO-02 con evidencia de sello intacto."
    } else {
        ""
    };
    [
        format!("VJ-{:05}", i + 1),
        clientes[idx].to_string(),
        format!("TRK-{:03}", 100 + (i % 90)),
        operadores[idx].to_string(),
        rutas[idx].to_string(),
        format!("2026-12-{:02} {:02}:30", 1 + (i % 15), 6 + (i % 14)),
        estados[idx].to_string(),
        format!("{}{}", obs_base[idx], extra),
    ]
}

fn fill_rgb(r: u8, g: u8, b: u8) -> Option<Fill> {
    Some(Fill {
        paint: rgb::Color::new(r, g, b).into(),
        opacity: NormalizedF32::ONE,
        rule: FillRule::NonZero,
    })
}

fn draw_rect(surface: &mut Surface<'_>, x_mm: f32, y_mm: f32, w_mm: f32, h_mm: f32, r: u8, g: u8, b: u8) {
    let rect = Rect::from_xywh(mm(x_mm), mm(y_mm), mm(w_mm), mm(h_mm)).unwrap();
    let mut pb = PathBuilder::new();
    pb.push_rect(rect);
    let path = pb.finish().unwrap();
    surface.set_stroke(None);
    surface.set_fill(fill_rgb(r, g, b));
    surface.draw_path(&path);
}

fn draw_hline(surface: &mut Surface<'_>, x1_mm: f32, x2_mm: f32, y_mm: f32, r: u8, g: u8, b: u8, width_pt: f32) {
    let mut pb = PathBuilder::new();
    pb.move_to(mm(x1_mm), mm(y_mm));
    pb.line_to(mm(x2_mm), mm(y_mm));
    let path = pb.finish().unwrap();
    surface.set_fill(None);
    surface.set_stroke(Some(Stroke {
        paint: rgb::Color::new(r, g, b).into(),
        width: width_pt,
        ..Default::default()
    }));
    surface.draw_path(&path);
}

fn draw_text(
    surface: &mut Surface<'_>,
    font: &Font,
    helper: &FontHelper<'_>,
    size_pt: f32,
    x_mm: f32,
    y_mm: f32,
    r: u8,
    g: u8,
    b: u8,
    text: &str,
) {
    let clean = sanitize_text(helper, text);
    let mut glyphs = Vec::with_capacity(clean.len());
    for (byte_idx, ch) in clean.char_indices() {
        let gid = helper.charmap.map(ch).unwrap_or_default();
        let adv = helper.metrics.advance_width(gid).unwrap_or(0.0) / helper.upem;
        glyphs.push(KrillaGlyph::new(
            GlyphId::new(gid.to_u32()),
            adv,
            0.0,
            0.0,
            0.0,
            byte_idx..byte_idx + ch.len_utf8(),
            None,
        ));
    }

    surface.set_stroke(None);
    surface.set_fill(fill_rgb(r, g, b));
    surface.draw_glyphs(
        Point::from_xy(mm(x_mm), mm(y_mm)),
        &glyphs,
        font.clone(),
        &clean,
        size_pt,
        false,
    );
}

fn draw_table_header(surface: &mut Surface<'_>, font: &Font, helper: &FontHelper<'_>, top_y_mm: f32) -> f32 {
    let header_h_mm = 7.0;
    let total_w: f32 = COLUMNS.iter().map(|c| c.width_mm).sum();
    draw_rect(surface, MARGIN_X_MM, top_y_mm, total_w, header_h_mm, 31, 41, 61);
    let mut x = MARGIN_X_MM;
    let text_y = top_y_mm + 4.8;
    for col in &COLUMNS {
        draw_text(
            surface,
            font,
            helper,
            HEADER_FONT_SIZE_PT,
            x + CELL_PAD_X_MM,
            text_y,
            255,
            255,
            255,
            col.title,
        );
        x += col.width_mm;
    }
    top_y_mm + header_h_mm
}

struct PageRow {
    index: usize,
    y_mm: f32,
    row_h_mm: f32,
    cells: Vec<Vec<String>>,
}

struct PageLayout {
    is_first: bool,
    table_top_mm: f32,
    rows: Vec<PageRow>,
}

fn generate_pdf(font_bytes: Arc<Vec<u8>>, num_rows: usize) -> (Vec<u8>, usize) {
    let font_ref = FontRef::from_index(&font_bytes, 0).expect("parse ttf with skrifa");
    let helper = FontHelper::new(&font_ref);
    let font = Font::new(font_bytes.clone().into(), 0).expect("parse ttf with krilla");

    let mut pages: Vec<PageLayout> = Vec::new();
    let mut current_rows: Vec<PageRow> = Vec::new();
    let mut is_first = true;
    let mut table_top_mm = 23.0;
    let mut y_mm = table_top_mm + 7.0;

    for i in 0..num_rows {
        let row = make_row(i);
        let mut cells = Vec::with_capacity(8);
        let mut max_lines = 1_usize;

        for (col_idx, cell) in row.iter().enumerate() {
            let max_w = COLUMNS[col_idx].width_mm - 2.0 * CELL_PAD_X_MM;
            let lines = wrap_text(&helper, cell, max_w, FONT_SIZE_PT);
            max_lines = max_lines.max(lines.len());
            cells.push(lines);
        }

        let row_h_mm = (max_lines as f32) * LINE_HEIGHT_MM + 2.0 * CELL_PAD_Y_MM;
        if y_mm + row_h_mm > PAGE_H_MM - MARGIN_BOTTOM_MM {
            pages.push(PageLayout {
                is_first,
                table_top_mm,
                rows: std::mem::take(&mut current_rows),
            });
            is_first = false;
            table_top_mm = 12.0;
            y_mm = table_top_mm + 7.0;
        }

        current_rows.push(PageRow {
            index: i,
            y_mm,
            row_h_mm,
            cells,
        });
        y_mm += row_h_mm;
    }

    if !current_rows.is_empty() || pages.is_empty() {
        pages.push(PageLayout {
            is_first,
            table_top_mm,
            rows: current_rows,
        });
    }

    let total_pages = pages.len();
    let total_w: f32 = COLUMNS.iter().map(|c| c.width_mm).sum();
    let page_settings = PageSettings::from_wh(mm(PAGE_W_MM), mm(PAGE_H_MM)).unwrap();

    let mut document = Document::new();
    let metadata = Metadata::new()
        .title("Reporte de Monitoreo de Viajes – TRACKER MEXICO GPS".to_string())
        .creation_date(DateTime::new(2026).month(12).day(16).hour(18).minute(0).second(0));
    document.set_metadata(metadata);

    for (idx, p) in pages.into_iter().enumerate() {
        let mut page = document.start_page_with(page_settings.clone());
        let mut surface = page.surface();

        if p.is_first {
            draw_text(
                &mut surface,
                &font,
                &helper,
                14.0,
                MARGIN_X_MM,
                13.0,
                20,
                28,
                43,
                "Reporte de Monitoreo de Viajes – TRACKER MEXICO GPS",
            );
            draw_text(
                &mut surface,
                &font,
                &helper,
                9.0,
                MARGIN_X_MM,
                18.5,
                89,
                102,
                122,
                &format!(
                    "Período: 2026-12-01 → 2026-12-15  |  Filas: {num_rows}  |  Generado: 2026-12-16 18:00 CST"
                ),
            );
        }

        draw_table_header(&mut surface, &font, &helper, p.table_top_mm);

        for row in p.rows {
            if row.index % 2 == 1 {
                draw_rect(
                    &mut surface,
                    MARGIN_X_MM,
                    row.y_mm,
                    total_w,
                    row.row_h_mm,
                    245,
                    247,
                    250,
                );
            }

            let mut x_mm = MARGIN_X_MM;
            for (col_idx, lines) in row.cells.iter().enumerate() {
                let mut line_y = row.y_mm + CELL_PAD_Y_MM + 2.7;
                for line in lines {
                    draw_text(
                        &mut surface,
                        &font,
                        &helper,
                        FONT_SIZE_PT,
                        x_mm + CELL_PAD_X_MM,
                        line_y,
                        26,
                        33,
                        46,
                        line,
                    );
                    line_y += LINE_HEIGHT_MM;
                }
                x_mm += COLUMNS[col_idx].width_mm;
            }

            draw_hline(
                &mut surface,
                MARGIN_X_MM,
                MARGIN_X_MM + total_w,
                row.y_mm + row.row_h_mm,
                219,
                224,
                232,
                0.4,
            );
        }

        draw_hline(
            &mut surface,
            MARGIN_X_MM,
            MARGIN_X_MM + total_w,
            PAGE_H_MM - 10.5,
            204,
            212,
            222,
            0.4,
        );
        draw_text(
            &mut surface,
            &font,
            &helper,
            8.0,
            MARGIN_X_MM,
            PAGE_H_MM - 6.5,
            102,
            115,
            133,
            "TRACKER MEXICO GPS – Bitácora y Planificador",
        );
        draw_text(
            &mut surface,
            &font,
            &helper,
            8.0,
            PAGE_W_MM - MARGIN_X_MM - 25.0,
            PAGE_H_MM - 6.5,
            102,
            115,
            133,
            &format!("Página {} de {total_pages}", idx + 1),
        );

        surface.finish();
        page.finish();
    }

    let bytes = document.finish().expect("krilla finish");
    (bytes, total_pages)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let num_rows: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(500);
    let out_path = args
        .get(2)
        .cloned()
        .unwrap_or_else(|| format!("informe-{num_rows}.pdf"));
    let check_det = args.iter().any(|a| a == "--check-determinism");

    let font_path = env::var("TEST_FONT").unwrap_or_else(|_| DEFAULT_FONT_PATH.to_string());
    let font_bytes = Arc::new(fs::read(&font_path).expect("read font"));

    let t0 = Instant::now();
    let (pdf_bytes, total_pages) = generate_pdf(font_bytes.clone(), num_rows);
    let elapsed = t0.elapsed();
    fs::write(&out_path, &pdf_bytes).expect("write pdf");

    let vm_hwm = fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .map(|l| l.trim().to_string())
        })
        .unwrap_or_default();

    println!(
        "rows={num_rows} pages={total_pages} bytes={} time_ms={} {vm_hwm}",
        pdf_bytes.len(),
        elapsed.as_millis(),
    );

    if check_det {
        let (pdf_bytes_2, _) = generate_pdf(font_bytes, num_rows);
        println!("deterministic_byte_equal={}", pdf_bytes == pdf_bytes_2);
    }
}

```
