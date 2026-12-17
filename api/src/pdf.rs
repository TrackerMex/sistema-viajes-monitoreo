//! Salidas de informe en PDF y CSV (migracion-importar-informes, R26–R28).
//!
//! PDF con `krilla` sin `simple-text` y glifos dibujados con `skrifa` sobre
//! la Inter 4.1 estática versionada en `api/assets/` (con su licencia OFL al
//! lado), según `sonda-pdf.md`: solo texto y geometría de la biblioteca, sin
//! operadores concatenados, sin HTML, acciones, enlaces ni recursos
//! remotos; el texto del usuario se dibuja como texto, nunca como marcado.
//! CSV UTF-8 con coma y CRLF, cada campo entrecomillado y las fórmulas
//! neutralizadas con apóstrofo antes de entrecomillar (design §9).

use std::sync::Arc;

use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::metadata::{DateTime, Metadata};
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, FillRule, Stroke};
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph};
use skrifa::charmap::Charmap;
use skrifa::instance::{LocationRef, Size};
use skrifa::metrics::GlyphMetrics;
use skrifa::{FontRef, MetadataProvider};

/// La fecha y hora de generación ya en hora de Ciudad de México, como las
/// calculó el caso de uso (nunca la del solicitante ni la del proceso).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FechaHoraInforme {
    pub anio: i32,
    pub mes: u8,
    pub dia: u8,
    pub hora: u8,
    pub minuto: u8,
    pub segundo: u8,
}

/// El modelo autorizado de un informe para descargar: título, periodo,
/// filtros ya expresados en nombres, indicadores (etiqueta, valor) y la
/// tabla de detalle en el orden de la vista. Todo texto plano.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InformeArchivo {
    pub titulo: String,
    pub periodo: String,
    pub filtros: String,
    /// Hora de referencia de cálculo ya en texto CDMX (design §9).
    pub referencia: Option<String>,
    pub indicadores: Vec<(String, String)>,
    /// Desglose por tipo de incidencia (etiqueta, cantidad).
    pub desglose: Vec<(String, i64)>,
    pub encabezados: Vec<String>,
    pub filas: Vec<Vec<String>>,
}

// ---------------------------------------------------------------------------
// CSV
// ---------------------------------------------------------------------------

fn neutralizar_formula(valor: &str) -> String {
    let tras_espacios = valor.trim_start_matches(|c| c == ' ' || c == '\t' || (c as u32) < 0x20);
    let sin_bom = tras_espacios
        .strip_prefix('\u{feff}')
        .unwrap_or(tras_espacios);
    let primero = sin_bom.chars().next();
    let peligroso = matches!(
        primero,
        Some('=')
            | Some('+')
            | Some('-')
            | Some('@')
            | Some('\u{ff1d}')
            | Some('\u{ff0b}')
            | Some('\u{ff0d}')
            | Some('\u{ff20}')
    );
    let abre_con_control = valor.starts_with(['\t', '\r', '\n']);
    if peligroso || abre_con_control {
        format!("'{valor}")
    } else {
        valor.to_string()
    }
}

fn entrecomillar(valor: &str) -> String {
    format!("\"{}\"", valor.replace('"', "\"\""))
}

/// CSV de detalle (R27): columnas visibles en orden estable, UTF-8, coma y
/// CRLF, cada campo entrecomillado con las comillas internas duplicadas y
/// la fórmula neutralizada antes de entrecomillar.
pub fn generar_csv(informe: &InformeArchivo) -> String {
    generar_csv_campos(&informe.encabezados, &informe.filas)
}

/// CSV de campos sueltos (diagnósticos de importación, R27): el mismo
/// escape y la misma neutralización de fórmulas que el detalle de informes.
pub fn generar_csv_campos(encabezados: &[String], filas: &[Vec<String>]) -> String {
    let mut salida = String::new();
    let mut linea = |campos: &[String]| {
        for (i, campo) in campos.iter().enumerate() {
            if i > 0 {
                salida.push(',');
            }
            salida.push_str(&entrecomillar(&neutralizar_formula(campo)));
        }
        salida.push_str("\r\n");
    };
    linea(encabezados);
    for fila in filas {
        linea(fila);
    }
    salida
}

// ---------------------------------------------------------------------------
// PDF (krilla + skrifa, según sonda-pdf.md)
// ---------------------------------------------------------------------------

const FUENTE_INTER: &[u8] = include_bytes!("../assets/Inter-Regular.ttf");
const MM: f32 = 2.834_645_7;
const MARGEN_X_MM: f32 = 10.0;
const ANCHO_PAGINA_MM: f32 = 297.0;
const ALTO_PAGINA_MM: f32 = 210.0;
const MARGEN_INFERIOR_MM: f32 = 14.0;
const TAMANIO_PT: f32 = 8.0;
const TAMANIO_ENCABEZADO_PT: f32 = 8.5;
const ALTO_LINEA_MM: f32 = 3.8;
const RELLENO_X_MM: f32 = 1.5;
const RELLENO_Y_MM: f32 = 1.5;

fn mm(valor: f32) -> f32 {
    valor * MM
}

struct AyudanteFuente<'a> {
    charmap: Charmap<'a>,
    metricas: GlyphMetrics<'a>,
    upem: f32,
}

impl<'a> AyudanteFuente<'a> {
    fn nueva(font_ref: &'a FontRef<'a>) -> Self {
        Self {
            charmap: font_ref.charmap(),
            metricas: font_ref.glyph_metrics(Size::unscaled(), LocationRef::default()),
            upem: f32::from(
                font_ref
                    .metrics(Size::unscaled(), LocationRef::default())
                    .units_per_em
                    .max(1),
            ),
        }
    }

    fn tiene(&self, ch: char) -> bool {
        self.charmap.map(ch).is_some()
    }

    fn ancho_mm(&self, texto: &str, size_pt: f32) -> f32 {
        texto
            .chars()
            .map(|ch| {
                let gid = self.charmap.map(ch).unwrap_or_default();
                let avance = self.metricas.advance_width(gid).unwrap_or(0.0);
                avance / self.upem * size_pt / MM
            })
            .sum()
    }
}

/// Pliega los acentos descompuestos (NFD) a precompuestos (NFC) antes de
/// mapear glifos, para que se dibujen y se copien como un solo carácter.
fn plegar_acentos(entrada: &str) -> String {
    let mut salida = String::with_capacity(entrada.len());
    let mut previa: Option<char> = None;
    for ch in entrada.chars() {
        let combinada = match (previa, ch) {
            (Some(p), marca) => match (p, marca) {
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
                _ => None,
            },
            _ => None,
        };
        if let Some(c) = combinada {
            previa = Some(c);
            continue;
        }
        if let Some(p) = previa.take() {
            salida.push(p);
        }
        previa = Some(ch);
    }
    if let Some(p) = previa {
        salida.push(p);
    }
    salida
}

/// Lo que la fuente no tiene se dibuja como «?» (sin perder el texto ni
/// romper la extracción); los acentos sueltos se juntan antes.
fn sanear(ayudante: &AyudanteFuente<'_>, texto: &str) -> String {
    plegar_acentos(texto)
        .chars()
        .map(|c| {
            if c == '\n' || ayudante.tiene(c) {
                c
            } else {
                '?'
            }
        })
        .collect()
}

/// Aviso de sustituciones al final (2j/6, enmienda del 2026-12-17): el «?»
/// se conserva, pero el archivo lo declara.
const AVISO_SUSTITUCIONES: &str = "Algunos caracteres no se pueden mostrar en este archivo y aparecen como “?”. En pantalla se ven completos.";

/// Si algún texto del modelo trae un carácter que la fuente no tiene y por
/// tanto se dibujó como «?» (tras plegar los acentos, como hace `sanear`).
fn hubo_sustituciones<'a>(
    ayudante: &AyudanteFuente<'_>,
    textos: impl Iterator<Item = &'a str>,
) -> bool {
    textos.into_iter().any(|texto| {
        plegar_acentos(texto)
            .chars()
            .any(|c| c != '\n' && !ayudante.tiene(c))
    })
}

fn partir_lineas(
    ayudante: &AyudanteFuente<'_>,
    texto: &str,
    ancho_max_mm: f32,
    size_pt: f32,
) -> Vec<String> {
    let limpio = sanear(ayudante, texto);
    let mut lineas = Vec::new();
    for parrafo in limpio.split('\n') {
        let mut actual = String::new();
        let mut ancho_actual = 0.0_f32;
        let ancho_espacio = ayudante.ancho_mm(" ", size_pt);
        for palabra in parrafo.split_whitespace() {
            // Una sola ruta para toda palabra (H5): si no cabe donde va ni
            // sola en una línea nueva, se parte carácter a carácter llenando
            // primero lo que quede de la línea actual.
            let mut resto = palabra;
            let mut ancho_resto: f32 = resto
                .chars()
                .map(|c| ayudante.ancho_mm(&c.to_string(), size_pt))
                .sum();
            while !resto.is_empty() {
                let espacio_linea = if actual.is_empty() {
                    ancho_max_mm
                } else {
                    ancho_max_mm - ancho_actual - ancho_espacio
                };
                if ancho_resto <= espacio_linea {
                    if !actual.is_empty() {
                        actual.push(' ');
                        ancho_actual += ancho_espacio;
                    }
                    actual.push_str(resto);
                    ancho_actual += ancho_resto;
                    break;
                }
                if ancho_resto <= ancho_max_mm {
                    lineas.push(std::mem::take(&mut actual));
                    actual = resto.to_string();
                    ancho_actual = ancho_resto;
                    break;
                }
                // No cabe ni sola: se llena la línea actual (o una nueva) con
                // el prefijo que sí cabe, siempre avanzando al menos un
                // carácter para no ciclarse con columnas diminutas.
                let mut prefijo_ancho = 0.0_f32;
                let mut corte = 0usize;
                for (i, c) in resto.char_indices() {
                    let ac = ayudante.ancho_mm(&c.to_string(), size_pt);
                    if corte > 0 && prefijo_ancho + ac > espacio_linea.max(0.0) {
                        break;
                    }
                    prefijo_ancho += ac;
                    corte = i + c.len_utf8();
                    if prefijo_ancho >= espacio_linea.max(0.0) {
                        break;
                    }
                }
                let (cabe, sobra) = resto.split_at(corte.max(1));
                if !actual.is_empty() {
                    actual.push(' ');
                }
                actual.push_str(cabe);
                lineas.push(std::mem::take(&mut actual));
                ancho_actual = 0.0;
                resto = sobra;
                ancho_resto = resto
                    .chars()
                    .map(|c| ayudante.ancho_mm(&c.to_string(), size_pt))
                    .sum();
            }
        }
        if !actual.is_empty() || lineas.is_empty() {
            lineas.push(actual);
        }
    }
    lineas
}

fn relleno(r: u8, g: u8, b: u8) -> Option<Fill> {
    Some(Fill {
        paint: rgb::Color::new(r, g, b).into(),
        opacity: NormalizedF32::ONE,
        rule: FillRule::NonZero,
    })
}

#[allow(clippy::too_many_arguments, clippy::unwrap_used)]
fn dibujar_rect(
    superficie: &mut Surface<'_>,
    x_mm: f32,
    y_mm: f32,
    w_mm: f32,
    h_mm: f32,
    r: u8,
    g: u8,
    b: u8,
) {
    let rect = Rect::from_xywh(mm(x_mm), mm(y_mm), mm(w_mm), mm(h_mm)).unwrap();
    let mut pb = PathBuilder::new();
    pb.push_rect(rect);
    let path = pb.finish().unwrap();
    superficie.set_stroke(None);
    superficie.set_fill(relleno(r, g, b));
    superficie.draw_path(&path);
}

#[allow(clippy::too_many_arguments, clippy::unwrap_used)]
fn dibujar_linea(
    superficie: &mut Surface<'_>,
    x1_mm: f32,
    x2_mm: f32,
    y_mm: f32,
    r: u8,
    g: u8,
    b: u8,
    ancho_pt: f32,
) {
    let mut pb = PathBuilder::new();
    pb.move_to(mm(x1_mm), mm(y_mm));
    pb.line_to(mm(x2_mm), mm(y_mm));
    let path = pb.finish().unwrap();
    superficie.set_fill(None);
    superficie.set_stroke(Some(Stroke {
        paint: rgb::Color::new(r, g, b).into(),
        width: ancho_pt,
        ..Default::default()
    }));
    superficie.draw_path(&path);
}

#[allow(clippy::too_many_arguments)]
fn dibujar_texto(
    superficie: &mut Surface<'_>,
    fuente: &Font,
    ayudante: &AyudanteFuente<'_>,
    size_pt: f32,
    x_mm: f32,
    y_mm: f32,
    r: u8,
    g: u8,
    b: u8,
    texto: &str,
) {
    let limpio = sanear(ayudante, texto);
    let mut glifos = Vec::with_capacity(limpio.len());
    for (indice, ch) in limpio.char_indices() {
        let gid = ayudante.charmap.map(ch).unwrap_or_default();
        let avance = ayudante.metricas.advance_width(gid).unwrap_or(0.0) / ayudante.upem;
        glifos.push(KrillaGlyph::new(
            GlyphId::new(gid.to_u32()),
            avance,
            0.0,
            0.0,
            0.0,
            indice..indice + ch.len_utf8(),
            None,
        ));
    }
    superficie.set_stroke(None);
    superficie.set_fill(relleno(r, g, b));
    superficie.draw_glyphs(
        Point::from_xy(mm(x_mm), mm(y_mm)),
        &glifos,
        fuente.clone(),
        &limpio,
        size_pt,
        false,
    );
}

struct FilaPagina {
    y_mm: f32,
    alto_mm: f32,
    celdas: Vec<Vec<String>>,
}

/// Tope de páginas de un PDF de informe (design §9).
pub const MAX_PAGINAS_PDF: usize = 500;

/// Tope de bytes de un archivo de salida (design §9).
pub const MAX_BYTES_ARCHIVO: usize = 25 * 1024 * 1024;

/// Tope de tiempo de generación de un archivo (design §9).
pub const MAX_TIEMPO_ARCHIVO: std::time::Duration = std::time::Duration::from_secs(30);

/// Los topes de un archivo de salida (design §9), juntos para poder probarlos
/// con valores chicos sin tocar los de producción.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitesDeArchivo {
    pub max_paginas: usize,
    pub max_bytes: usize,
    pub max_tiempo: std::time::Duration,
}

/// Los de producción: los que fija la spec.
pub const LIMITES_DE_ARCHIVO: LimitesDeArchivo = LimitesDeArchivo {
    max_paginas: MAX_PAGINAS_PDF,
    max_bytes: MAX_BYTES_ARCHIVO,
    max_tiempo: MAX_TIEMPO_ARCHIVO,
};

/// Lo que puede impedir terminar el archivo (design §9): demasiadas
/// páginas se cuentan en el generador, antes de terminar el documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorPdf {
    DemasiadasPaginas,
    DemasiadoGrande,
    TiempoAgotado,
}

/// Genera el PDF completo del informe con los topes de producción.
/// Determinista para el mismo modelo y la misma fecha de generación (la
/// sonda lo verificó byte a byte).
pub fn generar_pdf(
    informe: &InformeArchivo,
    generado: &FechaHoraInforme,
) -> Result<Vec<u8>, ErrorPdf> {
    generar_pdf_con_limites(informe, generado, &LIMITES_DE_ARCHIVO)
}

/// Como [`generar_pdf`], con topes explícitos: falla con `DemasiadasPaginas`
/// antes de terminar el documento y con `DemasiadoGrande` si el archivo
/// termina por encima del tope de bytes (nunca se devuelve a medias).
#[allow(clippy::expect_used, clippy::unwrap_used)]
pub fn generar_pdf_con_limites(
    informe: &InformeArchivo,
    generado: &FechaHoraInforme,
    limites: &LimitesDeArchivo,
) -> Result<Vec<u8>, ErrorPdf> {
    let bytes_fuente: Arc<Vec<u8>> = Arc::new(FUENTE_INTER.to_vec());
    let font_ref =
        FontRef::from_index(&bytes_fuente, 0).expect("la Inter versionada debe ser legible");
    let ayudante = AyudanteFuente::nueva(&font_ref);
    let fuente =
        Font::new(bytes_fuente.clone().into(), 0).expect("krilla debe aceptar la Inter versionada");

    let total_columnas = informe.encabezados.len().max(1);
    let ancho_total_mm = ANCHO_PAGINA_MM - 2.0 * MARGEN_X_MM;
    // Anchos proporcionales al contenido más ancho de cada columna.
    let mut pesos: Vec<f32> = vec![8.0; total_columnas];
    for (i, encabezado) in informe.encabezados.iter().enumerate() {
        pesos[i] =
            pesos[i].max(ayudante.ancho_mm(&sanear(&ayudante, encabezado), TAMANIO_PT) + 6.0);
    }
    for fila in &informe.filas {
        for (i, celda) in fila.iter().enumerate().take(total_columnas) {
            let ancho = sanear(&ayudante, celda)
                .split('\n')
                .map(|trozo| ayudante.ancho_mm(trozo, TAMANIO_PT))
                .fold(0.0_f32, f32::max);
            pesos[i] = pesos[i].max(ancho + 6.0);
        }
    }
    let suma_pesos: f32 = pesos.iter().sum();
    let anchos_mm: Vec<f32> = pesos
        .iter()
        .map(|p| p / suma_pesos * ancho_total_mm)
        .collect();

    let encabezado_alto_mm = 7.0;
    // La tabla de la primera página empieza debajo de todas las líneas de
    // metadatos (periodo/filtros, referencia, indicadores y desglose):
    // sin este desplazamiento se encimaban (2j/3).
    let lineas_meta = 1
        + usize::from(informe.referencia.is_some())
        + informe.indicadores.len()
        + if informe.desglose.is_empty() {
            0
        } else {
            1 + informe.desglose.len()
        };
    let primera_inicio_mm = 18.5 + lineas_meta as f32 * 3.8 + 3.0;
    let mut paginas: Vec<(bool, f32, Vec<FilaPagina>)> = Vec::new();
    let mut filas_pagina: Vec<FilaPagina> = Vec::new();
    let mut es_primera = true;
    let mut y_mm = primera_inicio_mm;
    let mut inicio_tabla_mm = primera_inicio_mm;

    for fila in &informe.filas {
        let mut celdas: Vec<Vec<String>> = Vec::with_capacity(total_columnas);
        let mut max_lineas = 1_usize;
        for (i, ancho) in anchos_mm.iter().enumerate() {
            let texto = fila.get(i).map(String::as_str).unwrap_or("");
            let lineas = partir_lineas(&ayudante, texto, ancho - 2.0 * RELLENO_X_MM, TAMANIO_PT);
            max_lineas = max_lineas.max(lineas.len());
            celdas.push(lineas);
        }
        let alto_fila = max_lineas as f32 * ALTO_LINEA_MM + 2.0 * RELLENO_Y_MM;
        if y_mm + alto_fila > ALTO_PAGINA_MM - MARGEN_INFERIOR_MM {
            paginas.push((
                es_primera,
                inicio_tabla_mm,
                std::mem::take(&mut filas_pagina),
            ));
            es_primera = false;
            inicio_tabla_mm = 12.0;
            y_mm = inicio_tabla_mm + encabezado_alto_mm;
        }
        filas_pagina.push(FilaPagina {
            y_mm,
            alto_mm: alto_fila,
            celdas,
        });
        y_mm += alto_fila;
    }
    paginas.push((es_primera, inicio_tabla_mm, filas_pagina));

    let con_sustituciones = hubo_sustituciones(
        &ayudante,
        std::iter::once(informe.titulo.as_str())
            .chain(std::iter::once(informe.periodo.as_str()))
            .chain(std::iter::once(informe.filtros.as_str()))
            .chain(informe.referencia.iter().map(String::as_str))
            .chain(
                informe
                    .indicadores
                    .iter()
                    .flat_map(|(etiqueta, valor)| [etiqueta.as_str(), valor.as_str()]),
            )
            .chain(
                informe
                    .desglose
                    .iter()
                    .map(|(etiqueta, _)| etiqueta.as_str()),
            )
            .chain(informe.encabezados.iter().map(String::as_str))
            .chain(
                informe
                    .filas
                    .iter()
                    .flat_map(|fila| fila.iter().map(String::as_str)),
            ),
    );
    // El aviso puede necesitar una página extra: cuenta en el tope.
    let lineas_aviso = partir_lineas(&ayudante, AVISO_SUSTITUCIONES, ancho_total_mm, TAMANIO_PT);
    let aviso_cabe_en_ultima = y_mm + 6.0 + lineas_aviso.len() as f32 * ALTO_LINEA_MM
        <= ALTO_PAGINA_MM - MARGEN_INFERIOR_MM;
    let paginas_efectivas = paginas.len() + usize::from(con_sustituciones && !aviso_cabe_en_ultima);
    if paginas_efectivas > limites.max_paginas {
        return Err(ErrorPdf::DemasiadasPaginas);
    }
    let total_paginas = paginas.len();
    let ajustes_pagina = PageSettings::from_wh(mm(ANCHO_PAGINA_MM), mm(ALTO_PAGINA_MM)).unwrap();
    let mut documento = Document::new();
    let mut metadata = Metadata::new().title(informe.titulo.clone());
    let fecha = DateTime::new(u16::try_from(generado.anio).unwrap_or(2026))
        .month(generado.mes)
        .day(generado.dia)
        .hour(generado.hora)
        .minute(generado.minuto)
        .second(generado.segundo);
    metadata = metadata.creation_date(fecha);
    documento.set_metadata(metadata);

    let mut aviso_en_extra = false;
    let mut paginas_dibujadas = total_paginas;

    for (indice, (es_primera_pag, inicio_mm, filas_pag)) in paginas.into_iter().enumerate() {
        let mut pagina = documento.start_page_with(ajustes_pagina.clone());
        let mut superficie = pagina.surface();

        if es_primera_pag {
            dibujar_texto(
                &mut superficie,
                &fuente,
                &ayudante,
                14.0,
                MARGEN_X_MM,
                13.0,
                20,
                28,
                43,
                &informe.titulo,
            );
            let mut lineas_meta = vec![format!(
                "Período: {} | {}",
                informe.periodo, informe.filtros
            )];
            if let Some(referencia) = &informe.referencia {
                lineas_meta.push(format!("Referencia: {referencia}"));
            }
            for (etiqueta, valor) in &informe.indicadores {
                lineas_meta.push(format!("{etiqueta}: {valor}"));
            }
            if !informe.desglose.is_empty() {
                lineas_meta.push("Desglose de incidencias:".to_string());
                for (etiqueta, cantidad) in &informe.desglose {
                    lineas_meta.push(format!("{etiqueta}: {cantidad}"));
                }
            }
            for (i, linea_meta) in lineas_meta.iter().enumerate() {
                dibujar_texto(
                    &mut superficie,
                    &fuente,
                    &ayudante,
                    9.0,
                    MARGEN_X_MM,
                    18.5 + i as f32 * 3.8,
                    89,
                    102,
                    122,
                    linea_meta,
                );
            }
        }

        dibujar_rect(
            &mut superficie,
            MARGEN_X_MM,
            inicio_mm,
            ancho_total_mm,
            encabezado_alto_mm,
            31,
            41,
            61,
        );
        let mut x_mm = MARGEN_X_MM;
        for (i, encabezado) in informe.encabezados.iter().enumerate() {
            dibujar_texto(
                &mut superficie,
                &fuente,
                &ayudante,
                TAMANIO_ENCABEZADO_PT,
                x_mm + RELLENO_X_MM,
                inicio_mm + 4.8,
                255,
                255,
                255,
                encabezado,
            );
            x_mm += anchos_mm[i];
        }

        let mut numeracion_impar = indice % 2 == 1;
        let mut fin_tabla_mm = inicio_mm + encabezado_alto_mm;
        for fila in filas_pag {
            fin_tabla_mm = fila.y_mm + fila.alto_mm;
            if numeracion_impar {
                dibujar_rect(
                    &mut superficie,
                    MARGEN_X_MM,
                    fila.y_mm,
                    ancho_total_mm,
                    fila.alto_mm,
                    245,
                    247,
                    250,
                );
            }
            numeracion_impar = !numeracion_impar;
            let mut x_mm = MARGEN_X_MM;
            for (i, lineas) in fila.celdas.iter().enumerate() {
                let mut y_linea = fila.y_mm + RELLENO_Y_MM + 2.7;
                for linea in lineas {
                    dibujar_texto(
                        &mut superficie,
                        &fuente,
                        &ayudante,
                        TAMANIO_PT,
                        x_mm + RELLENO_X_MM,
                        y_linea,
                        26,
                        33,
                        46,
                        linea,
                    );
                    y_linea += ALTO_LINEA_MM;
                }
                x_mm += anchos_mm[i];
            }
            dibujar_linea(
                &mut superficie,
                MARGEN_X_MM,
                MARGEN_X_MM + ancho_total_mm,
                fila.y_mm + fila.alto_mm,
                219,
                224,
                232,
                0.4,
            );
        }

        // Aviso de sustituciones al final (2j/6): en la última página, bajo
        // la tabla; si no cabe, en una página extra al final.
        if con_sustituciones && indice + 1 == total_paginas {
            let lineas_aviso =
                partir_lineas(&ayudante, AVISO_SUSTITUCIONES, ancho_total_mm, TAMANIO_PT);
            let y_aviso = fin_tabla_mm + 6.0;
            if y_aviso + lineas_aviso.len() as f32 * ALTO_LINEA_MM
                <= ALTO_PAGINA_MM - MARGEN_INFERIOR_MM
            {
                for (i, linea) in lineas_aviso.iter().enumerate() {
                    dibujar_texto(
                        &mut superficie,
                        &fuente,
                        &ayudante,
                        TAMANIO_PT,
                        MARGEN_X_MM,
                        y_aviso + 2.7 + i as f32 * ALTO_LINEA_MM,
                        26,
                        33,
                        46,
                        linea,
                    );
                }
            } else {
                aviso_en_extra = true;
            }
        }

        dibujar_linea(
            &mut superficie,
            MARGEN_X_MM,
            ANCHO_PAGINA_MM - MARGEN_X_MM,
            ALTO_PAGINA_MM - 10.5,
            204,
            212,
            222,
            0.4,
        );
        dibujar_texto(
            &mut superficie,
            &fuente,
            &ayudante,
            8.0,
            MARGEN_X_MM,
            ALTO_PAGINA_MM - 6.5,
            102,
            115,
            133,
            "TRACKER MEXICO GPS – Bitácora y Planificador",
        );
        dibujar_texto(
            &mut superficie,
            &fuente,
            &ayudante,
            8.0,
            ANCHO_PAGINA_MM - MARGEN_X_MM - 25.0,
            ALTO_PAGINA_MM - 6.5,
            102,
            115,
            133,
            &format!("Página {} de {total_paginas}", indice + 1),
        );

        superficie.finish();
        pagina.finish();
    }

    if aviso_en_extra {
        paginas_dibujadas += 1;
        let mut pagina = documento.start_page_with(ajustes_pagina);
        let mut superficie = pagina.surface();
        let lineas_aviso = partir_lineas(
            &ayudante,
            AVISO_SUSTITUCIONES,
            ANCHO_PAGINA_MM - 2.0 * MARGEN_X_MM,
            TAMANIO_PT,
        );
        for (i, linea) in lineas_aviso.iter().enumerate() {
            dibujar_texto(
                &mut superficie,
                &fuente,
                &ayudante,
                TAMANIO_PT,
                MARGEN_X_MM,
                15.0 + 2.7 + i as f32 * ALTO_LINEA_MM,
                26,
                33,
                46,
                linea,
            );
        }
        dibujar_linea(
            &mut superficie,
            MARGEN_X_MM,
            ANCHO_PAGINA_MM - MARGEN_X_MM,
            ALTO_PAGINA_MM - 10.5,
            204,
            212,
            222,
            0.4,
        );
        dibujar_texto(
            &mut superficie,
            &fuente,
            &ayudante,
            8.0,
            MARGEN_X_MM,
            ALTO_PAGINA_MM - 6.5,
            102,
            115,
            133,
            "TRACKER MEXICO GPS – Bitácora y Planificador",
        );
        dibujar_texto(
            &mut superficie,
            &fuente,
            &ayudante,
            8.0,
            ANCHO_PAGINA_MM - MARGEN_X_MM - 25.0,
            ALTO_PAGINA_MM - 6.5,
            102,
            115,
            133,
            &format!("Página {paginas_dibujadas} de {paginas_dibujadas}"),
        );
        superficie.finish();
        pagina.finish();
    }

    let bytes = documento
        .finish()
        .expect("krilla debe terminar el documento");
    if bytes.len() > limites.max_bytes {
        return Err(ErrorPdf::DemasiadoGrande);
    }
    Ok(bytes)
}

/// Genera el PDF fuera del ejecutor async: con miles de filas el dibujo por
/// glifos tarda decenas o cientos de ms y no debe bloquear las demás
/// peticiones. Quien llama desde una ruta usa esta envoltura (medido con
/// 2 000 filas de textos largos: ~123 ms en release, ver informe-2).
pub async fn generar_pdf_async(
    informe: InformeArchivo,
    generado: FechaHoraInforme,
) -> Result<Result<Vec<u8>, ErrorPdf>, tokio::task::JoinError> {
    generar_pdf_async_con_limites(informe, generado, &LIMITES_DE_ARCHIVO).await
}

/// Como [`generar_pdf_async`], con topes explícitos, también el de tiempo.
pub async fn generar_pdf_async_con_limites(
    informe: InformeArchivo,
    generado: FechaHoraInforme,
    limites: &LimitesDeArchivo,
) -> Result<Result<Vec<u8>, ErrorPdf>, tokio::task::JoinError> {
    let topes = *limites;
    let tarea =
        tokio::task::spawn_blocking(move || generar_pdf_con_limites(&informe, &generado, &topes));
    match tokio::time::timeout(topes.max_tiempo, tarea).await {
        Ok(resultado) => resultado,
        Err(_) => Ok(Err(ErrorPdf::TiempoAgotado)),
    }
}

#[cfg(test)]
mod pruebas {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn informe_sintetico() -> InformeArchivo {
        InformeArchivo {
            titulo: "Informe de prueba — Logística".to_string(),
            periodo: "2026-12-01 a 2026-12-15".to_string(),
            filtros: "Cliente: Transportes del Norte".to_string(),
            referencia: None,
            indicadores: vec![("Total".to_string(), "2".to_string())],
            desglose: vec![("Robo / Asalto".to_string(), 1)],
            encabezados: vec!["Folio".to_string(), "Observaciones".to_string()],
            filas: vec![
                vec![
                    "TN-1".to_string(),
                    "Camión niño, ruta con → y «comillas», 🚀".to_string(),
                ],
                vec!["TN-2".to_string(), "Segunda fila".to_string()],
            ],
        }
    }

    fn fecha() -> FechaHoraInforme {
        FechaHoraInforme {
            anio: 2026,
            mes: 12,
            dia: 16,
            hora: 12,
            minuto: 0,
            segundo: 0,
        }
    }

    #[test]
    fn r26_pdf_determinista_y_completo() {
        let informe = informe_sintetico();
        let primero = generar_pdf(&informe, &fecha()).unwrap();
        let segundo = generar_pdf(&informe, &fecha()).unwrap();
        assert!(primero.starts_with(b"%PDF"));
        assert!(primero.ends_with(b"%%EOF\n") || primero.ends_with(b"%%EOF"));
        assert_eq!(primero, segundo, "misma entrada, mismos bytes");
    }

    #[test]
    fn r26_h5_una_palabra_ancha_tras_otra_se_parte_sin_pasar_del_ancho() {
        let font_ref = FontRef::from_index(FUENTE_INTER, 0).unwrap();
        let ayudante = AyudanteFuente::nueva(&font_ref);
        // La palabra larga va después de otra: nunca debe quedar una línea
        // más ancha que la columna.
        let texto = format!("Ruta {}", "L".repeat(80));
        let lineas = partir_lineas(&ayudante, &texto, 30.0, TAMANIO_PT);
        assert!(lineas.len() > 1, "{lineas:?}");
        for linea in &lineas {
            let ancho = ayudante.ancho_mm(linea, TAMANIO_PT);
            assert!(ancho <= 30.0, "línea de {ancho} mm: {linea}");
        }
        // Y el texto se conserva completo, sin perder caracteres.
        let unido: String = lineas.concat();
        assert_eq!(unido.replace(' ', ""), format!("Ruta{}", "L".repeat(80)));
    }

    #[test]
    fn r26_r6_los_caracteres_fuera_de_la_fuente_salen_como_interrogacion() {
        let font_ref = FontRef::from_index(FUENTE_INTER, 0).unwrap();
        let ayudante = AyudanteFuente::nueva(&font_ref);
        assert_eq!(sanear(&ayudante, "Camión 🚀 niño 中文"), "Camión ? niño ??");
        assert_eq!(sanear(&ayudante, "José Ángel"), "José Ángel");
    }

    #[tokio::test]
    async fn r26_la_envoltura_genera_el_mismo_pdf() {
        let informe = informe_sintetico();
        let directo = generar_pdf(&informe, &fecha()).unwrap();
        let envoltorio = generar_pdf_async(informe, fecha()).await.unwrap().unwrap();
        assert_eq!(directo, envoltorio);
    }

    #[test]
    fn r26_cero_filas_pdf_y_csv_validos() {
        let informe = InformeArchivo {
            titulo: "Informe vacío".to_string(),
            periodo: "2026-12-01 a 2026-12-15".to_string(),
            filtros: "Sin filtros".to_string(),
            referencia: None,
            indicadores: vec![],
            desglose: Vec::new(),
            encabezados: vec!["Folio".to_string(), "Cliente".to_string()],
            filas: vec![],
        };
        let pdf = generar_pdf(&informe, &fecha()).unwrap();
        assert!(pdf.starts_with(b"%PDF"));
        assert!(pdf.ends_with(b"%%EOF\n") || pdf.ends_with(b"%%EOF"));
        assert_eq!(generar_csv(&informe), "\"Folio\",\"Cliente\"\r\n");
    }

    #[test]
    fn r27_csv_entrecomilla_crlf_y_neutraliza_formulas() {
        let informe = InformeArchivo {
            titulo: "t".to_string(),
            periodo: "p".to_string(),
            filtros: "f".to_string(),
            referencia: None,
            indicadores: vec![],
            desglose: Vec::new(),
            encabezados: vec!["A".to_string(), "B".to_string()],
            filas: vec![
                vec!["con, coma".to_string(), "con \"comillas\"".to_string()],
                vec!["=2+5".to_string(), "  -formula".to_string()],
                vec!["\tsalta".to_string(), "＠ancho".to_string()],
                vec!["camión niño".to_string(), "salto\ninterno".to_string()],
            ],
        };
        let csv = generar_csv(&informe);
        let esperado = concat!(
            "\"A\",\"B\"\r\n",
            "\"con, coma\",\"con \"\"comillas\"\"\"\r\n",
            "\"'=2+5\",\"'  -formula\"\r\n",
            "\"'\tsalta\",\"'＠ancho\"\r\n",
            "\"camión niño\",\"salto\ninterno\"\r\n",
        );
        assert_eq!(csv, esperado);
    }
}
