//! Conversión de un valor de MariaDB a uno de PostgreSQL, sin base de datos
//! (specs/migracion-importador/design.md, «Conversión»).
//!
//! El origen se lee siempre como texto (`CAST(col AS CHAR)`, con la sesión en
//! `-06:00`) y el resultado es texto que PostgreSQL convierte con un cast al
//! tipo de la columna. Cada valor sale igual, corregido con una de las cuatro
//! reglas de R14, o como un problema de R12 que impide importar.

use serde::Serialize;

/// Desfase fijo con el que el PHP escribe las horas (`SET time_zone =
/// '-06:00'` en `legacy/bitacora/src/db/db.php:58`). R8.
pub const DESFASE_ORIGEN: &str = "-06:00";

/// Tipo de la columna de PostgreSQL, en lo que importa para convertir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TipoDestino {
    /// `smallint`, `integer`, `bigint`: el rango de la columna.
    Entero { minimo: i128, maximo: i128 },
    /// `numeric(p, s)`; sin precisión, `p` y `s` son `None`.
    Decimal {
        precision: Option<u32>,
        escala: Option<u32>,
    },
    /// `boolean` (`TINYINT(1)` en MariaDB).
    Booleano,
    /// `varchar(n)` o `text`. `ci_ai`: la columna usa la collation que
    /// ignora mayúsculas y acentos (y no los espacios finales, R14 a).
    Texto { maximo: Option<usize>, ci_ai: bool },
    /// Tipo enumerado de PostgreSQL con sus valores.
    Enum(Vec<String>),
    /// `jsonb`.
    Json,
    /// `date`.
    Fecha,
    /// `timestamp with time zone`.
    Instante,
}

impl TipoDestino {
    /// Lee el tipo de `format_type()` de PostgreSQL. `collation` es la de la
    /// columna (vacía si usa la de la base) y `valores`, los del enum si lo
    /// es. `None` si el importador no sabe convertir a ese tipo.
    pub fn desde_postgres(
        formato: &str,
        collation: &str,
        valores: Option<&[String]>,
    ) -> Option<Self> {
        if let Some(valores) = valores {
            return Some(Self::Enum(valores.to_vec()));
        }
        let ci_ai = collation == "ci_ai";
        let tipo = match formato {
            "smallint" => Self::Entero {
                minimo: i16::MIN.into(),
                maximo: i16::MAX.into(),
            },
            "integer" => Self::Entero {
                minimo: i32::MIN.into(),
                maximo: i32::MAX.into(),
            },
            "bigint" => Self::Entero {
                minimo: i64::MIN.into(),
                maximo: i64::MAX.into(),
            },
            "boolean" => Self::Booleano,
            "text" | "character varying" => Self::Texto {
                maximo: None,
                ci_ai,
            },
            "jsonb" => Self::Json,
            "date" => Self::Fecha,
            "timestamp with time zone" => Self::Instante,
            "numeric" => Self::Decimal {
                precision: None,
                escala: None,
            },
            _ => {
                if let Some(n) = entre(formato, "character varying(", ")") {
                    Self::Texto {
                        maximo: Some(n.parse().ok()?),
                        ci_ai,
                    }
                } else {
                    let ps = entre(formato, "numeric(", ")")?;
                    let (p, s) = ps.split_once(',')?;
                    Self::Decimal {
                        precision: Some(p.trim().parse().ok()?),
                        escala: Some(s.trim().parse().ok()?),
                    }
                }
            }
        };
        Some(tipo)
    }
}

fn entre<'a>(texto: &'a str, inicio: &str, fin: &str) -> Option<&'a str> {
    texto.strip_prefix(inicio)?.strip_suffix(fin)
}

/// Las correcciones que el importador hace solo y reporta: las cuatro de R14
/// y la omisión de migracion-esquema-produccion (R10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Regla {
    /// (a) Espacios finales en una columna `ci_ai`: se quitan.
    EspaciosFinales,
    /// (b) Un `TINYINT(1)` distinto de 0 y 1: `true`.
    #[serde(rename = "booleano_distinto_de_0_y_1")]
    BooleanoDistintoDe0Y1,
    /// (c) Fecha cero o inválida en una columna que admite NULL: NULL.
    FechaInvalidaANulo,
    /// (d) Fila huérfana en una FK `ON DELETE SET NULL`, o que apunta así a
    /// una fila omitida: NULL.
    HuerfanaANulo,
    /// (e) Fila huérfana en una FK `ON DELETE CASCADE`, o que depende así de
    /// una fila omitida: no se copia, como la habría borrado MariaDB.
    HuerfanaOmitida,
}

impl Regla {
    /// Nombre estable de la regla, el mismo del reporte JSON.
    pub fn nombre(self) -> &'static str {
        match self {
            Self::EspaciosFinales => "espacios_finales",
            Self::BooleanoDistintoDe0Y1 => "booleano_distinto_de_0_y_1",
            Self::FechaInvalidaANulo => "fecha_invalida_a_nulo",
            Self::HuerfanaANulo => "huerfana_a_nulo",
            Self::HuerfanaOmitida => "huerfana_omitida",
        }
    }

    /// La letra de R14. La omisión no es de R14: su texto en el reporte dice
    /// «omisión R10», y la `e` solo sigue el orden.
    pub fn letra(self) -> char {
        match self {
            Self::EspaciosFinales => 'a',
            Self::BooleanoDistintoDe0Y1 => 'b',
            Self::FechaInvalidaANulo => 'c',
            Self::HuerfanaANulo => 'd',
            Self::HuerfanaOmitida => 'e',
        }
    }
}

/// Valores que PostgreSQL no puede guardar sin perder información (R12).
/// Nunca llevan el valor: un texto largo se reporta con su longitud (R15).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Problema {
    /// Texto con más caracteres que la columna destino.
    TextoLargo { longitud: usize, maximo: usize },
    /// Texto (o texto dentro de un JSON) con el carácter NUL.
    CaracterNul,
    /// `ENUM` vacío (`''`) o fuera de la lista del tipo.
    EnumInvalido,
    /// JSON que no se puede interpretar.
    JsonInvalido,
    /// Entero fuera del rango de la columna destino.
    EnteroFueraDeRango,
    /// Decimal con más dígitos de los que caben en la columna destino.
    DecimalFueraDeRango,
    /// Fecha cero o inválida en una columna `NOT NULL`.
    FechaInvalida,
    /// NULL en una columna que en PostgreSQL es `NOT NULL`.
    NuloEnColumnaObligatoria,
}

impl Problema {
    /// Nombre estable del tipo, el mismo del reporte JSON.
    pub fn nombre(&self) -> &'static str {
        match self {
            Self::TextoLargo { .. } => "texto_largo",
            Self::CaracterNul => "caracter_nul",
            Self::EnumInvalido => "enum_invalido",
            Self::JsonInvalido => "json_invalido",
            Self::EnteroFueraDeRango => "entero_fuera_de_rango",
            Self::DecimalFueraDeRango => "decimal_fuera_de_rango",
            Self::FechaInvalida => "fecha_invalida",
            Self::NuloEnColumnaObligatoria => "nulo_en_columna_obligatoria",
        }
    }
}

/// Resultado de convertir un valor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Salida {
    /// El valor (texto para el cast de PostgreSQL), o NULL.
    Valor(Option<String>),
    /// El valor tras aplicar una corrección de R14.
    Corregido { valor: Option<String>, regla: Regla },
    /// No se puede importar sin una decisión (R12).
    Problema(Problema),
}

/// Convierte `valor` (texto leído de MariaDB, o NULL) para una columna de
/// tipo `tipo`; `nula` dice si la columna admite NULL en PostgreSQL.
pub fn convertir(valor: Option<&str>, tipo: &TipoDestino, nula: bool) -> Salida {
    let Some(texto) = valor else {
        return if nula {
            Salida::Valor(None)
        } else {
            Salida::Problema(Problema::NuloEnColumnaObligatoria)
        };
    };
    match tipo {
        TipoDestino::Entero { minimo, maximo } => match texto.trim().parse::<i128>() {
            Ok(n) if (*minimo..=*maximo).contains(&n) => Salida::Valor(Some(n.to_string())),
            _ => Salida::Problema(Problema::EnteroFueraDeRango),
        },
        TipoDestino::Decimal { precision, escala } => {
            if decimal_cabe(texto.trim(), *precision, *escala) {
                Salida::Valor(Some(texto.trim().to_owned()))
            } else {
                Salida::Problema(Problema::DecimalFueraDeRango)
            }
        }
        TipoDestino::Booleano => match texto.trim().parse::<i128>() {
            Ok(0) => Salida::Valor(Some("false".to_owned())),
            Ok(1) => Salida::Valor(Some("true".to_owned())),
            Ok(_) => Salida::Corregido {
                valor: Some("true".to_owned()),
                regla: Regla::BooleanoDistintoDe0Y1,
            },
            Err(_) => Salida::Problema(Problema::EnteroFueraDeRango),
        },
        TipoDestino::Texto { maximo, ci_ai } => convertir_texto(texto, *maximo, *ci_ai),
        TipoDestino::Enum(valores) => {
            if valores.iter().any(|v| v == texto) {
                Salida::Valor(Some(texto.to_owned()))
            } else {
                Salida::Problema(Problema::EnumInvalido)
            }
        }
        TipoDestino::Json => match serde_json::from_str::<serde_json::Value>(texto) {
            Err(_) => Salida::Problema(Problema::JsonInvalido),
            // jsonb no admite \u0000 dentro de una cadena.
            Ok(json) if json_con_nul(&json) => Salida::Problema(Problema::CaracterNul),
            Ok(_) => Salida::Valor(Some(texto.to_owned())),
        },
        TipoDestino::Fecha => match fecha_valida(texto) {
            Some(fecha) => Salida::Valor(Some(fecha.to_owned())),
            None => fecha_invalida(nula),
        },
        TipoDestino::Instante => match instante_valido(texto) {
            Some((fecha, hora)) => Salida::Valor(Some(format!("{fecha} {hora}{DESFASE_ORIGEN}"))),
            None => fecha_invalida(nula),
        },
    }
}

fn convertir_texto(texto: &str, maximo: Option<usize>, ci_ai: bool) -> Salida {
    if texto.contains('\0') {
        return Salida::Problema(Problema::CaracterNul);
    }
    // R14 a: con ci_ai, 'F1 ' y 'F1' ya eran iguales en MariaDB (PAD SPACE).
    let limpio = if ci_ai {
        texto.trim_end_matches(' ')
    } else {
        texto
    };
    if let Some(maximo) = maximo {
        let longitud = limpio.chars().count();
        if longitud > maximo {
            return Salida::Problema(Problema::TextoLargo { longitud, maximo });
        }
    }
    if limpio.len() == texto.len() {
        Salida::Valor(Some(texto.to_owned()))
    } else {
        Salida::Corregido {
            valor: Some(limpio.to_owned()),
            regla: Regla::EspaciosFinales,
        }
    }
}

fn fecha_invalida(nula: bool) -> Salida {
    if nula {
        Salida::Corregido {
            valor: None,
            regla: Regla::FechaInvalidaANulo,
        }
    } else {
        Salida::Problema(Problema::FechaInvalida)
    }
}

fn json_con_nul(json: &serde_json::Value) -> bool {
    match json {
        serde_json::Value::String(texto) => texto.contains('\0'),
        serde_json::Value::Array(valores) => valores.iter().any(json_con_nul),
        serde_json::Value::Object(mapa) => mapa
            .iter()
            .any(|(clave, valor)| clave.contains('\0') || json_con_nul(valor)),
        _ => false,
    }
}

/// `true` si el decimal cabe en `numeric(precision, escala)` sin redondear.
fn decimal_cabe(texto: &str, precision: Option<u32>, escala: Option<u32>) -> bool {
    let sin_signo = texto.strip_prefix(['-', '+']).unwrap_or(texto);
    let (entera, fraccion) = sin_signo.split_once('.').unwrap_or((sin_signo, ""));
    let son_digitos = |parte: &str| parte.chars().all(|c| c.is_ascii_digit());
    if entera.is_empty() || !son_digitos(entera) || !son_digitos(fraccion) {
        return false;
    }
    let (Some(precision), Some(escala)) = (precision, escala) else {
        return true;
    };
    let digitos_enteros = entera.trim_start_matches('0').len();
    let decimales_utiles = fraccion.trim_end_matches('0').len();
    digitos_enteros <= (precision.saturating_sub(escala)) as usize
        && decimales_utiles <= escala as usize
}

/// R12 de migracion-esquema-produccion: el límite que rebasa una fecha u
/// hora ya convertida (`YYYY-MM-DD`, o `YYYY-MM-DD HH:MM:SS[.ffffff]` con
/// [`DESFASE_ORIGEN`]), o `None` si es plausible. Los límites, en `-06:00`:
/// - antes del `2000-01-01 00:00:00`: `anterior_a_2000`;
/// - después del 31 de diciembre a las `23:59:59` del año siguiente al de la
///   marca del origen: `posterior_a_<ese año>`.
///
/// Con el año de 4 cifras de [`fecha_valida`], comparar el texto es comparar
/// el instante.
pub fn fecha_implausible(valor: &str, anio_marca: i32) -> Option<String> {
    let local = valor.strip_suffix(DESFASE_ORIGEN).unwrap_or(valor);
    let anio_limite = anio_marca + 1;
    let (minimo, maximo) = if local.len() == 10 {
        ("2000-01-01".to_owned(), format!("{anio_limite:04}-12-31"))
    } else {
        (
            "2000-01-01 00:00:00".to_owned(),
            format!("{anio_limite:04}-12-31 23:59:59"),
        )
    };
    if local < minimo.as_str() {
        Some("anterior_a_2000".to_owned())
    } else if local > maximo.as_str() {
        Some(format!("posterior_a_{anio_limite}"))
    } else {
        None
    }
}

/// El «nunca» del PHP en `tramos_catalogo.ultima_vez_usada`
/// (`GREATEST(…, '1970-01-01')`), ya convertido: no se observa (R12).
pub const CENTINELA_NUNCA: (&str, &str, &str) = (
    "tramos_catalogo",
    "ultima_vez_usada",
    "1970-01-01 00:00:00-06:00",
);

/// `YYYY-MM-DD` válido en el calendario (año 1 o posterior), o `None` para
/// las fechas cero (`0000-00-00`) o inválidas (`2026-00-15`, `2026-02-30`).
pub fn fecha_valida(texto: &str) -> Option<&str> {
    let fecha = texto.get(..10)?;
    let mut partes = fecha.split('-');
    let (anio, mes, dia) = (partes.next()?, partes.next()?, partes.next()?);
    if anio.len() != 4 || mes.len() != 2 || dia.len() != 2 {
        return None;
    }
    let anio: u32 = anio.parse().ok()?;
    let mes: u32 = mes.parse().ok()?;
    let dia: u32 = dia.parse().ok()?;
    let valida = anio >= 1 && (1..=12).contains(&mes) && dia >= 1 && dia <= dias_del_mes(anio, mes);
    valida.then_some(fecha)
}

/// `YYYY-MM-DD HH:MM:SS[.ffffff]` válido, separado en fecha y hora. Una
/// fecha sola cuenta como medianoche.
pub fn instante_valido(texto: &str) -> Option<(&str, &str)> {
    let fecha = fecha_valida(texto)?;
    let hora = match texto.get(10..) {
        None | Some("") => "00:00:00",
        Some(resto) => resto.strip_prefix(' ')?,
    };
    let (hms, fraccion) = hora.split_once('.').unwrap_or((hora, ""));
    let mut partes = hms.split(':');
    let (h, m, s) = (partes.next()?, partes.next()?, partes.next()?);
    if partes.next().is_some() || [h, m, s].iter().any(|p| p.len() != 2) {
        return None;
    }
    let (h, m, s): (u32, u32, u32) = (h.parse().ok()?, m.parse().ok()?, s.parse().ok()?);
    let valida = h < 24 && m < 60 && s < 60 && fraccion.chars().all(|c| c.is_ascii_digit());
    valida.then_some((fecha, hora))
}

fn dias_del_mes(anio: u32, mes: u32) -> u32 {
    match mes {
        2 if anio.is_multiple_of(4) && (!anio.is_multiple_of(100) || anio.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
