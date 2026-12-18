//! El reporte de una corrida (R12–R15, R17, R22): resumen por tabla,
//! avisos de esquema, correcciones y problemas.
//!
//! Nunca lleva valores de columnas del origen, salvo claves primarias (R15):
//! un texto que no cabe se reporta con su longitud y el máximo, y un
//! duplicado, con las claves primarias de las filas y la restricción.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use super::catalogo::Estrategia;
use super::conversion::{Problema as ProblemaDeValor, Regla};
use super::{Codigo, Modo};

/// Clave primaria de una fila: columna → valor (texto).
pub type Clave = BTreeMap<String, String>;

#[derive(Debug, Clone, Serialize)]
pub struct Reporte {
    pub modo: Modo,
    pub inicio: String,
    pub fin: String,
    pub codigo_salida: u8,
    /// Hora de MariaDB al abrir el snapshot (`-06:00`).
    pub marca_origen: Option<String>,
    /// Qué pasó, en una frase (sin secretos ni valores de columnas).
    pub mensaje: String,
    pub tablas: Vec<ResumenTabla>,
    pub esquema: Vec<AvisoEsquema>,
    pub correcciones: Vec<Correccion>,
    pub problemas: Vec<Problema>,
    /// Valores que se copian tal cual, pero conviene mirar (R12 de
    /// migracion-esquema-produccion). No cambian el código ni la huella.
    pub observaciones: Vec<Observacion>,
}

/// Una fecha u hora fuera de los límites plausibles, sin su valor (R15).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Observacion {
    pub tabla: String,
    pub columna: String,
    pub clave: Clave,
    /// Siempre `fecha_implausible`, por ahora.
    pub tipo: &'static str,
    /// `anterior_a_2000` o `posterior_a_<año>`.
    pub limite: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResumenTabla {
    pub tabla: String,
    pub estrategia: Estrategia,
    pub filas_origen: Option<i64>,
    pub filas_postgres: Option<i64>,
    pub insertadas: u64,
    pub actualizadas: u64,
    pub borradas: u64,
    /// Se recargó completa (modo completo, tabla de recarga o R21).
    pub recargada: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motivo_recarga: Option<String>,
    /// `None` si la corrida terminó antes de verificar.
    pub huella_cuadra: Option<bool>,
    /// Suma de la huella del origen y de PostgreSQL por separado
    /// (migracion-corte, R18): el acta del corte exige ambas sumas, no solo
    /// el booleano conjunto. `None` si no se verificó o no aplica.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suma_origen: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suma_destino: Option<String>,
    /// Si la comparación de JSON por clave cuadró; `None` si no se verificó
    /// o la tabla no lleva comparación de JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub json_cuadra: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoAviso {
    /// Tabla del origen que no está en el catálogo ni excluida (R5).
    TablaDesconocida,
    /// Columna del origen que no existe en la tabla de PostgreSQL (R5).
    ColumnaDesconocida,
    /// Tabla del catálogo que no existe en el origen: se trata como vacía (R6).
    TablaAusente,
    /// Columna de PostgreSQL que no está en el origen: va su DEFAULT (R6).
    ColumnaAusente,
    /// Columna `NOT NULL` sin `DEFAULT` que no está en el origen (R6).
    ColumnaAusenteObligatoria,
    /// Tabla del catálogo que no existe en PostgreSQL (faltan migraciones).
    TablaSinCrear,
    /// Tipo de PostgreSQL que el importador no sabe convertir.
    TipoNoSoportado,
    /// FK de una tabla de fuera del catálogo hacia una del catálogo (R7).
    ForaneaAjena,
    /// Tabla del origen de la lista de exclusiones: no se lee, y si está en
    /// el catálogo queda vacía (migracion-esquema-produccion, R9).
    TablaExcluida,
    /// Clave única de PostgreSQL sobre expresiones: el importador no sabe
    /// revisar sus choques (migracion-esquema-produccion, R11).
    UnicaDeExpresion,
}

#[derive(Debug, Clone, Serialize)]
pub struct AvisoEsquema {
    pub tipo: TipoAviso,
    pub tabla: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columna: Option<String>,
    pub detalle: String,
    /// Si impide la corrida (código 2).
    pub bloquea: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Correccion {
    pub tabla: String,
    pub columna: String,
    pub clave: Clave,
    pub regla: Regla,
    /// La FK por la que se omitió la fila (R10 de migracion-esquema-produccion).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foranea: Option<String>,
}

/// Un caso que impide importar (R12, R13).
#[derive(Debug, Clone, Serialize)]
pub struct Problema {
    pub tabla: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columna: Option<String>,
    /// Clave primaria de la fila (R12 y huérfanas de R13).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clave: Option<Clave>,
    #[serde(flatten)]
    pub tipo: TipoProblema,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum TipoProblema {
    /// R12: el valor de una columna.
    Valor(ProblemaDeValor),
    /// R13: fila huérfana en una FK `RESTRICT` o `NO ACTION`; o que apunta
    /// así a una fila omitida (`depende_de_omitida`, R10 de
    /// migracion-esquema-produccion).
    Huerfana { tipo: &'static str, foranea: String },
    /// R13: filas que chocan en una clave primaria o única de PostgreSQL.
    Duplicada {
        tipo: &'static str,
        restriccion: String,
        claves: Vec<Clave>,
    },
}

impl Problema {
    pub fn nombre(&self) -> &'static str {
        match &self.tipo {
            TipoProblema::Valor(problema) => problema.nombre(),
            TipoProblema::Huerfana { tipo, .. } | TipoProblema::Duplicada { tipo, .. } => tipo,
        }
    }
}

impl Reporte {
    pub fn nuevo(modo: Modo) -> Self {
        Self {
            modo,
            inicio: ahora_rfc3339(),
            fin: String::new(),
            codigo_salida: Codigo::Error.numero(),
            marca_origen: None,
            mensaje: String::new(),
            tablas: Vec::new(),
            esquema: Vec::new(),
            correcciones: Vec::new(),
            problemas: Vec::new(),
            observaciones: Vec::new(),
        }
    }

    /// Fija el código, el mensaje y la hora de fin.
    pub fn terminar(&mut self, codigo: Codigo, mensaje: impl Into<String>) {
        self.codigo_salida = codigo.numero();
        self.mensaje = mensaje.into();
        self.fin = ahora_rfc3339();
    }

    pub fn codigo(&self) -> Codigo {
        Codigo::desde_numero(self.codigo_salida)
    }

    pub fn tabla_mut(&mut self, tabla: &str) -> Option<&mut ResumenTabla> {
        self.tablas.iter_mut().find(|t| t.tabla == tabla)
    }

    /// El resumen para `importador_corridas.resumen`: lo mismo, sin la lista
    /// fila por fila de correcciones y problemas (solo sus conteos).
    pub fn resumen(&self) -> serde_json::Value {
        serde_json::json!({
            "modo": self.modo,
            "inicio": self.inicio,
            "fin": self.fin,
            "codigo_salida": self.codigo_salida,
            "marca_origen": self.marca_origen,
            "mensaje": self.mensaje,
            "tablas": self.tablas,
            "esquema": self.esquema,
            "correcciones": conteo_correcciones(&self.correcciones)
                .into_iter()
                .map(|((tabla, columna, regla), n)| {
                    serde_json::json!({ "tabla": tabla, "columna": columna, "regla": regla, "filas": n })
                })
                .collect::<Vec<_>>(),
            "problemas": conteo_problemas(&self.problemas)
                .into_iter()
                .map(|((tabla, columna, tipo), n)| {
                    serde_json::json!({ "tabla": tabla, "columna": columna, "tipo": tipo, "filas": n })
                })
                .collect::<Vec<_>>(),
            "observaciones": conteo_observaciones(&self.observaciones)
                .into_iter()
                .map(|((tabla, columna, tipo, limite), n)| {
                    serde_json::json!({
                        "tabla": tabla, "columna": columna, "tipo": tipo, "limite": limite, "filas": n
                    })
                })
                .collect::<Vec<_>>(),
        })
    }

    /// Lo que imprime la corrida en la salida estándar (R17): una línea por
    /// tabla y, al final, los conteos de correcciones y problemas.
    pub fn texto(&self) -> String {
        let mut salida = String::new();
        for t in &self.tablas {
            let numero = |n: Option<i64>| n.map_or_else(|| "-".to_owned(), |n| n.to_string());
            let huella = match t.huella_cuadra {
                Some(true) => "huella cuadra",
                Some(false) => "huella NO CUADRA",
                None => "huella sin verificar",
            };
            let carga = if t.recargada {
                "recarga completa"
            } else {
                "por updated_at"
            };
            let _ = writeln!(
                salida,
                "{:<26} origen {:>8}  postgres {:>8}  insertadas {:>8}  actualizadas {:>8}  \
                 borradas {:>8}  {carga}  {huella}",
                t.tabla,
                numero(t.filas_origen),
                numero(t.filas_postgres),
                t.insertadas,
                t.actualizadas,
                t.borradas,
            );
        }
        for aviso in &self.esquema {
            let columna = aviso
                .columna
                .as_deref()
                .map(|c| format!(".{c}"))
                .unwrap_or_default();
            let marca = if aviso.bloquea { "bloquea" } else { "aviso" };
            let _ = writeln!(
                salida,
                "esquema ({marca}): {}{columna}: {}",
                aviso.tabla, aviso.detalle
            );
        }
        for ((tabla, columna, regla), n) in conteo_correcciones(&self.correcciones) {
            let requisito = match regla {
                Regla::HuerfanaOmitida => "omisión R10".to_owned(),
                _ => format!("corrección R14 {}", regla.letra()),
            };
            let _ = writeln!(
                salida,
                "{requisito}: {tabla}.{columna} {}: {n} filas",
                regla.nombre()
            );
        }
        for ((tabla, columna, tipo), n) in conteo_problemas(&self.problemas) {
            let columna = columna.map(|c| format!(".{c}")).unwrap_or_default();
            let _ = writeln!(salida, "problema: {tabla}{columna} {tipo}: {n} casos");
        }
        for ((tabla, columna, tipo, limite), n) in conteo_observaciones(&self.observaciones) {
            let _ = writeln!(
                salida,
                "observación: {tabla}.{columna} {tipo} {limite}: {n} filas"
            );
        }
        let _ = writeln!(
            salida,
            "resultado: código {} — {}",
            self.codigo_salida, self.mensaje
        );
        salida
    }
}

fn conteo_correcciones(lista: &[Correccion]) -> BTreeMap<(String, String, Regla), usize> {
    let mut conteo = BTreeMap::new();
    for c in lista {
        *conteo
            .entry((c.tabla.clone(), c.columna.clone(), c.regla))
            .or_insert(0) += 1;
    }
    conteo
}

type GrupoObservacion = (String, String, &'static str, String);

fn conteo_observaciones(lista: &[Observacion]) -> BTreeMap<GrupoObservacion, usize> {
    let mut conteo = BTreeMap::new();
    for o in lista {
        *conteo
            .entry((o.tabla.clone(), o.columna.clone(), o.tipo, o.limite.clone()))
            .or_insert(0) += 1;
    }
    conteo
}

fn conteo_problemas(lista: &[Problema]) -> BTreeMap<(String, Option<String>, &'static str), usize> {
    let mut conteo = BTreeMap::new();
    for p in lista {
        *conteo
            .entry((p.tabla.clone(), p.columna.clone(), p.nombre()))
            .or_insert(0) += 1;
    }
    conteo
}

/// La hora actual en UTC, `AAAA-MM-DDTHH:MM:SSZ`.
pub fn ahora_rfc3339() -> String {
    let segundos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    rfc3339_utc(segundos)
}

/// Segundos desde 1970 → `AAAA-MM-DDTHH:MM:SSZ` (algoritmo de días civiles
/// de Howard Hinnant).
pub fn rfc3339_utc(segundos: u64) -> String {
    let dias = (segundos / 86_400) as i64;
    let resto = segundos % 86_400;
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    let anio = yoe + era * 400 + i64::from(mes <= 2);
    format!(
        "{anio:04}-{mes:02}-{dia:02}T{:02}:{:02}:{:02}Z",
        resto / 3_600,
        resto % 3_600 / 60,
        resto % 60
    )
}
