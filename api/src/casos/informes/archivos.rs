//! Archivos de salida del informe (migracion-importar-informes, R26–R28):
//! arma el modelo de `pdf.rs` desde un informe ya calculado y delega la
//! generación. Quien llama desde una ruta genera el PDF con la envoltura
//! en segundo plano (`generar_pdf_async`).

use crate::casos::informes::guardados::{DetalleGuardado, FilaGuardada, ResumenGuardado};
use crate::domain::fechas::Fecha;
use crate::pdf::{FechaHoraInforme, InformeArchivo};

use super::periodo::{FiltrosDePeriodo, InformeCalculado, texto_de_instante};

/// El modelo de archivo desde el cálculo: título fijo del ejecutivo,
/// periodo y filtros expresados en texto, indicadores y tabla de detalle.
pub fn modelo_archivo(
    informe: &InformeCalculado,
    filtros: &FiltrosDePeriodo,
    cliente: &str,
    unidad: Option<&str>,
) -> InformeArchivo {
    // Filtros expresados en nombres (design §9): cliente, unidad y estado.
    let mut partes_filtros: Vec<String> = Vec::new();
    if !cliente.is_empty() {
        partes_filtros.push(format!("Cliente: {cliente}"));
    }
    if let Some(unidad) = unidad {
        partes_filtros.push(format!("Unidad: {unidad}"));
    }
    if let Some(estado) = &filtros.estado_viaje {
        partes_filtros.push(format!("Estado: {estado}"));
    }
    let indicadores = vec![
        (
            "Total de tramos".to_string(),
            informe.indicadores.total().to_string(),
        ),
        (
            "A tiempo".to_string(),
            informe.indicadores.a_tiempo.to_string(),
        ),
        (
            "Con retraso".to_string(),
            informe.indicadores.con_retraso.to_string(),
        ),
        (
            "En curso".to_string(),
            informe.indicadores.en_curso.to_string(),
        ),
        (
            "Pendientes".to_string(),
            informe.indicadores.pendientes.to_string(),
        ),
        (
            "Cancelados".to_string(),
            informe.indicadores.cancelados.to_string(),
        ),
        (
            "Total de incidencias".to_string(),
            informe.total_incidencias.to_string(),
        ),
    ];
    InformeArchivo {
        titulo: "Informe ejecutivo".to_string(),
        periodo: format!(
            "{} a {}",
            texto_fecha(&filtros.desde),
            texto_fecha(&filtros.hasta)
        ),
        filtros: partes_filtros.join(" · "),
        referencia: Some(texto_de_instante(informe.hora_calculo)),
        indicadores,
        desglose: informe.tipos_incidencia.clone(),
        encabezados: encabezados(),
        filas: informe
            .filas
            .iter()
            .map(|fila| {
                vec![
                    fila.folio.clone(),
                    fila.cliente.clone().unwrap_or_default(),
                    fila.economico.clone(),
                    fila.tramo_numero.map(|n| n.to_string()).unwrap_or_default(),
                    fila.ruta.clone().unwrap_or_default(),
                    fila.estado.clone().unwrap_or_default(),
                    fila.categoria.texto().to_string(),
                    hora_texto(fila.salida_patio),
                    hora_texto(fila.descarga_programada),
                    hora_texto(fila.descarga_real),
                    fila.validacion_gps.clone().unwrap_or_default(),
                    fila.incidencias.to_string(),
                ]
            })
            .collect(),
    }
}

pub fn encabezados() -> Vec<String> {
    [
        "Folio",
        "Cliente",
        "Unidad",
        "Tramo",
        "Ruta",
        "Estado",
        "Categoría",
        "Salida de patio prog.",
        "Descarga prog.",
        "Descarga real",
        "Validación GPS",
        "Incidencias",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

fn texto_fecha(fecha: &Fecha) -> String {
    fecha.to_string()
}

fn hora_texto(valor: Option<crate::domain::horarios::Instante>) -> String {
    valor.map(|v| v.to_string()).unwrap_or_default()
}

/// La fecha de generación en el formato que pide el adaptador de PDF.
pub fn fecha_de_archivo(fecha: &FechaHoraInforme) -> FechaHoraInforme {
    *fecha
}

/// El modelo de archivo desde un informe guardado ya leído (detalle
/// completo, sin paginar): título y periodo de la copia, sus indicadores y
/// las filas tal como quedaron guardadas.
pub fn modelo_de_guardado(detalle: &DetalleGuardado, filas: &[FilaGuardada]) -> InformeArchivo {
    let resumen: &ResumenGuardado = &detalle.resumen;
    let totales = &resumen.totales;
    // Filtros en nombres y hora **de la copia** (`calculado_en` del detalle
    // guardado, no la de la descarga; 2j/3).
    let mut partes_filtros: Vec<String> = Vec::new();
    if let Some(cliente) = &resumen.cliente {
        partes_filtros.push(format!("Cliente: {cliente}"));
    }
    if let Some(unidad) = &detalle.unidad {
        partes_filtros.push(format!("Unidad: {unidad}"));
    }
    if let Some(estado) = &detalle.estado {
        partes_filtros.push(format!("Estado: {estado}"));
    }
    InformeArchivo {
        titulo: resumen.titulo.clone(),
        periodo: format!("{} a {}", resumen.desde, resumen.hasta),
        filtros: partes_filtros.join(" · "),
        referencia: detalle.calculado_en.clone(),
        indicadores: vec![
            (
                "Total de tramos".to_string(),
                totales.total_tramos.to_string(),
            ),
            ("A tiempo".to_string(), totales.a_tiempo.to_string()),
            ("Con retraso".to_string(), totales.con_retraso.to_string()),
            ("En curso".to_string(), totales.en_ruta.to_string()),
            ("Pendientes".to_string(), totales.programados.to_string()),
            ("Cancelados".to_string(), totales.cancelados.to_string()),
            (
                "Total de incidencias".to_string(),
                totales.total_incidencias.to_string(),
            ),
        ],
        desglose: detalle.tipos_incidencia.clone(),
        encabezados: encabezados(),
        filas: filas
            .iter()
            .map(|fila| {
                vec![
                    fila.folio.clone(),
                    fila.cliente.clone().unwrap_or_default(),
                    fila.economico.clone(),
                    fila.tramo_numero.map(|n| n.to_string()).unwrap_or_default(),
                    fila.ruta.clone().unwrap_or_default(),
                    fila.estado.clone().unwrap_or_default(),
                    fila.categoria.clone().unwrap_or_default(),
                    fila.salida_patio.clone().unwrap_or_default(),
                    fila.descarga_programada.clone().unwrap_or_default(),
                    fila.descarga_real.clone().unwrap_or_default(),
                    fila.validacion_gps
                        .as_ref()
                        .map(|v| v.estado.clone())
                        .unwrap_or_default(),
                    fila.incidencias.map(|n| n.to_string()).unwrap_or_default(),
                ]
            })
            .collect(),
    }
}
