//! Lo que responden la vista previa y la confirmación (R14–R16).

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::analisis::Analisis;
use crate::db::importaciones_alta::DiagnosticoDeLote;
use crate::domain::importaciones::Gravedad;
use crate::domain::importaciones::revision::{EN_PAPELERA, Revision, YA_IMPORTADO};
use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum GravedadDeDiagnostico {
    /// Impide importar el archivo.
    Error,
    /// Informa; la fila se importa o se omite.
    Aviso,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DiagnosticoDeFila {
    pub hoja: String,
    /// Número de fila de Excel.
    pub fila: i64,
    /// Número de columna desde 1; nulo si no es de una sola celda.
    pub columna: Option<i64>,
    /// `DestinoDeImportacion`; nulo si es de toda la fila.
    pub campo: Option<String>,
    pub gravedad: GravedadDeDiagnostico,
    /// Código estable, p. ej. `orden_horarios`.
    pub codigo: String,
    /// Qué pasa, sin repetir el valor de la celda.
    pub mensaje: String,
    /// Qué hacer.
    pub correccion: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EstadoDeFila {
    /// Se va a importar.
    Nueva,
    /// Ya está en Tracker o en la papelera: no se toca.
    Omitida,
    /// Tiene al menos un error.
    ConErrores,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct FilaDeVistaPrevia {
    /// Número de fila de Excel.
    pub numero: i64,
    pub estado: EstadoDeFila,
    /// `DestinoDeImportacion` → valor ya leído: fechas `AAAA-MM-DD`, horarios
    /// `AAAA-MM-DD HH:MM`, regreso `sí` o `no`. Lo ilegible va tal cual.
    pub valores: BTreeMap<String, Option<String>>,
    pub diagnosticos: Vec<DiagnosticoDeFila>,
}

/// `seleccionadas = nuevas + omitidas + con_errores`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TotalesDeVistaPrevia {
    pub seleccionadas: i64,
    pub nuevas: i64,
    pub omitidas: i64,
    pub con_errores: i64,
    /// Diagnósticos de gravedad `aviso`, no filas.
    pub avisos: i64,
    /// Filas con datos que el filtro de fecha dejó fuera.
    pub fuera_de_fecha: i64,
    /// Viajes que se van a crear o ampliar.
    pub viajes: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct VistaPreviaDeImportacion {
    pub lote_id: i64,
    /// Versión opaca para el `If-Match` de la confirmación.
    pub version: String,
    pub hoja: String,
    pub fila_encabezado: i64,
    /// En el orden del archivo.
    pub filas: Vec<FilaDeVistaPrevia>,
    /// Los de todas las filas, por hoja, fila, columna y código.
    pub diagnosticos: Vec<DiagnosticoDeFila>,
    pub totales: TotalesDeVistaPrevia,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ImportacionConfirmada {
    /// El lote importado; no es el de la vista previa.
    pub lote_id: i64,
    pub viajes_creados: i64,
    /// Creados y ampliados.
    pub viajes_afectados: i64,
    pub tramos_creados: i64,
    /// Primera y última fecha de los viajes afectados.
    #[schema(format = Date)]
    pub desde: String,
    #[schema(format = Date)]
    pub hasta: String,
}

impl TryFrom<DiagnosticoDeLote> for DiagnosticoDeFila {
    type Error = AppError;
    fn try_from(guardado: DiagnosticoDeLote) -> Result<Self, AppError> {
        Ok(Self {
            hoja: guardado.hoja,
            fila: guardado.fila,
            columna: guardado.columna,
            campo: guardado.campo,
            gravedad: match guardado.gravedad.as_str() {
                "error" => GravedadDeDiagnostico::Error,
                "aviso" => GravedadDeDiagnostico::Aviso,
                _ => return Err(AppError::Interno),
            },
            codigo: guardado.codigo,
            mensaje: guardado.mensaje,
            correccion: guardado.correccion.unwrap_or_default(),
        })
    }
}

/// Los hallazgos de todas las filas, por fila, columna y código.
pub(super) fn diagnosticos_de(analisis: &Analisis, revision: &Revision) -> Vec<DiagnosticoDeFila> {
    let mut lista: Vec<DiagnosticoDeFila> = revision
        .filas
        .iter()
        .flat_map(|revisada| {
            revisada
                .fila
                .hallazgos
                .iter()
                .map(|hallazgo| DiagnosticoDeFila {
                    hoja: analisis.hoja.clone(),
                    fila: revisada.fila.numero,
                    columna: hallazgo
                        .campo
                        .and_then(|campo| analisis.columnas.get(&campo))
                        .map(|columna| (*columna).into()),
                    campo: hallazgo.campo.map(|campo| campo.clave().to_owned()),
                    gravedad: match hallazgo.gravedad {
                        Gravedad::Error => GravedadDeDiagnostico::Error,
                        Gravedad::Aviso => GravedadDeDiagnostico::Aviso,
                    },
                    codigo: hallazgo.codigo.to_owned(),
                    mensaje: hallazgo.mensaje.clone().into_owned(),
                    correccion: hallazgo.correccion.to_owned(),
                })
        })
        .collect();
    lista.sort_by(|a, b| (a.fila, a.columna, &a.codigo).cmp(&(b.fila, b.columna, &b.codigo)));
    lista
}

/// La respuesta. En una repetición, `diagnosticos` y `totales` son los que se
/// guardaron, y el estado de cada fila sale de ellos.
pub(super) fn armar(
    lote_id: i64,
    version: String,
    analisis: &Analisis,
    revision: &Revision,
    diagnosticos: Vec<DiagnosticoDeFila>,
    totales: TotalesDeVistaPrevia,
) -> VistaPreviaDeImportacion {
    let mut por_fila: HashMap<i64, Vec<DiagnosticoDeFila>> = HashMap::new();
    for diagnostico in &diagnosticos {
        por_fila
            .entry(diagnostico.fila)
            .or_default()
            .push(diagnostico.clone());
    }
    let filas = revision
        .filas
        .iter()
        .map(|revisada| {
            let fila = &revisada.fila;
            let diagnosticos = por_fila.remove(&fila.numero).unwrap_or_default();
            let valores = analisis
                .columnas
                .keys()
                .chain(fila.valores.keys())
                .map(|campo| (campo.clave().to_owned(), fila.valores.get(campo).cloned()))
                .collect();
            FilaDeVistaPrevia {
                numero: fila.numero,
                estado: estado_de(&diagnosticos),
                valores,
                diagnosticos,
            }
        })
        .collect();
    VistaPreviaDeImportacion {
        lote_id,
        version,
        hoja: analisis.hoja.clone(),
        fila_encabezado: analisis.fila_encabezado.into(),
        filas,
        diagnosticos,
        totales,
    }
}

/// Los avisos de una fila omitida son los de `revision::comparar_con_la_base`.
fn estado_de(diagnosticos: &[DiagnosticoDeFila]) -> EstadoDeFila {
    let alguno = |cumple: fn(&DiagnosticoDeFila) -> bool| diagnosticos.iter().any(cumple);
    if alguno(|d| d.gravedad == GravedadDeDiagnostico::Error) {
        EstadoDeFila::ConErrores
    } else if alguno(|d| matches!(d.codigo.as_str(), YA_IMPORTADO | EN_PAPELERA)) {
        EstadoDeFila::Omitida
    } else {
        EstadoDeFila::Nueva
    }
}
