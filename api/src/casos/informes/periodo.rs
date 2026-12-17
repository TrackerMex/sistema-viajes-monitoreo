//! La pieza común del periodo (migracion-importar-informes, R17–R20):
//! un solo cálculo para la vista `vista_informe`, el PDF, el CSV y el
//! guardado de copias. Recibe la transacción de lectura de la persona, los
//! filtros y la hora de cálculo del servidor, y devuelve el informe completo
//! sin paginar, con su versión opaca de consulta.

use serde::Serialize;
use serde_json::{Value, json};

use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::fechas::Fecha;
use crate::domain::horarios::Instante;
use crate::domain::informes::{CategoriaTramo, ConteosInforme};
use crate::domain::roles::Usuario;

/// Qué selección temporal aplica (R17/R19): KPI por viajes que cruzan el
/// periodo; ejecutivo por salida de patio programada dentro del periodo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VistaInforme {
    Kpis,
    Ejecutivo,
}

/// Los filtros de un cálculo de periodo, ya validados por la ruta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FiltrosDePeriodo {
    pub desde: Fecha,
    pub hasta: Fecha,
    /// Clientes pedidos, ya cruzados con el alcance de la persona.
    pub clientes: Vec<i64>,
    pub unidad: Option<i64>,
    /// Estado del viaje (`planificado|en_curso|completado|cancelado`).
    pub estado_viaje: Option<String>,
    /// Categoría de tramo seleccionada (R18); `None` es el total.
    pub categoria: Option<CategoriaTramo>,
    pub vista: VistaInforme,
}

impl FiltrosDePeriodo {
    /// El objeto canónico de filtros para la identidad de la copia (omite
    /// los nulos, contrato de la parte 1): solo unidad y estado del viaje.
    pub fn filtros_canonicos(&self) -> Value {
        let mut filtros = serde_json::Map::new();
        if let Some(unidad) = self.unidad {
            filtros.insert("unidad".to_string(), json!(unidad));
        }
        if let Some(estado) = &self.estado_viaje {
            filtros.insert("estado".to_string(), json!(estado));
        }
        Value::Object(filtros)
    }
}

/// Una fila del detalle, ya clasificada y con su validación GPS resuelta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FilaCalculada {
    pub viaje_id: i64,
    pub folio: String,
    pub economico: String,
    pub cliente: Option<String>,
    pub cliente_id: Option<i64>,
    pub tramo_numero: Option<i64>,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub destino: Option<String>,
    pub estado: Option<String>,
    pub categoria: CategoriaTramo,
    pub salida_patio: Option<Instante>,
    pub salida_patio_real: Option<Instante>,
    pub cita_carga: Option<Instante>,
    pub cita_carga_real: Option<Instante>,
    pub salida_carga: Option<Instante>,
    pub salida_carga_real: Option<Instante>,
    pub descarga_programada: Option<Instante>,
    pub descarga_real: Option<Instante>,
    pub requiere_regreso_origen: Option<bool>,
    pub regreso_origen_programado: Option<Instante>,
    pub regreso_origen_real: Option<Instante>,
    /// Texto de la validación GPS («Validado», …) y su fecha si la hay.
    pub validacion_gps: Option<String>,
    pub validacion_gps_fecha: Option<Instante>,
    /// Incidencias no anuladas de este tramo (R20).
    pub incidencias: i64,
}

/// El informe completo sin paginar, con su versión de consulta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InformeCalculado {
    /// La única hora de cálculo de esta lectura (nunca la del solicitante).
    pub hora_calculo: Instante,
    /// Huella opaca de filtros, usuario, alcance, algoritmo y todos los
    /// valores proyectados (sin la hora ni las antigüedades relativas).
    pub version_consulta: String,
    /// Los cinco conteos de R18 (suman `total_tramos`).
    pub indicadores: ConteosInforme,
    pub total_incidencias: i64,
    /// Desglose por tipo normalizado, cantidad descendente (R20).
    pub tipos_incidencia: Vec<(String, i64)>,
    pub filas: Vec<FilaCalculada>,
}

/// Calcula el informe del periodo en la transacción de lectura de la
/// persona. La usan la vista (`vista_informe`), el PDF, el CSV y el
/// guardado de copias; todos comparan contra `version_consulta`.
/// La versión del algoritmo de huella: súbela si cambia qué valores entran
/// en la huella, para que una copia guardada con la anterior no se crea
/// vigente.
const VERSION_ALGORITMO: &str = "periodo-v1";

/// Un instante en segundos unix a texto RFC 3339 con el desfase fijo de
/// Ciudad de México (-06:00) que ya usa el dominio de horarios.
pub fn texto_de_instante(segundos: Instante) -> String {
    let local = segundos - 6 * 3_600;
    let dias = local.div_euclid(86_400);
    let resto = local.rem_euclid(86_400);
    let (anio, mes, dia) = civil_desde_dias(dias);
    format!(
        "{anio:04}-{mes:02}-{dia:02}T{:02}:{:02}:{:02}-06:00",
        resto / 3_600,
        (resto % 3_600) / 60,
        resto % 60
    )
}

pub fn civil_desde_dias(dias: i64) -> (i64, u32, u32) {
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let anio = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    (
        if mes <= 2 { anio + 1 } else { anio },
        mes as u32,
        dia as u32,
    )
}

pub async fn calcular_periodo(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    filtros: &FiltrosDePeriodo,
    ahora: Instante,
) -> Result<InformeCalculado, sqlx::Error> {
    use std::collections::HashMap;

    use sha2::{Digest, Sha256};

    use crate::db::informes_periodo;
    use crate::domain::informes::{
        ConteosInforme, clasificar_gps, clasificar_tramo, etiqueta_tipo_incidencia, resumen_gps,
    };
    use crate::domain::viajes::FiltroDeCliente;

    // El alcance sale de la sesión, nunca solo de lo pedido (R4/R19).
    let pedidos = if filtros.clientes.is_empty() {
        None
    } else {
        Some(filtros.clientes.as_slice())
    };
    let clientes = FiltroDeCliente::para(usuario, pedidos);
    let filas = informes_periodo::filas_del_periodo(tx, ahora as f64, filtros, &clientes).await?;
    let tramo_ids: Vec<i64> = filas.iter().map(|f| f.tramo_id).collect();
    let incidencias = informes_periodo::incidencias_del_periodo(tx, &tramo_ids).await?;

    let mut por_tramo: HashMap<i64, usize> = HashMap::new();
    for (tramo_id, _) in &incidencias {
        *por_tramo.entry(*tramo_id).or_insert(0) += 1;
    }

    let mut indicadores = ConteosInforme::default();
    let mut calculadas: Vec<FilaCalculada> = Vec::with_capacity(filas.len());
    for fila in &filas {
        let categoria = clasificar_tramo(&fila.para_clasificar(), ahora);
        indicadores.sumar(categoria);
        let resumen = resumen_gps(fila.gps_estado.as_deref());
        let gps = clasificar_gps(&resumen);
        calculadas.push(FilaCalculada {
            viaje_id: fila.viaje_id,
            folio: fila.folio.clone(),
            economico: fila.economico.clone(),
            cliente: Some(fila.cliente.clone()),
            cliente_id: Some(fila.cliente_id),
            tramo_numero: Some(fila.tramo_numero),
            ruta: fila.ruta.clone(),
            origen: fila.origen.clone(),
            destino: fila.destino.clone(),
            estado: Some(fila.estado_tramo.clone()),
            categoria,
            salida_patio: fila.salida_patio_seg,
            salida_patio_real: fila.salida_patio_real_seg,
            cita_carga: fila.cita_carga_seg,
            cita_carga_real: fila.cita_carga_real_seg,
            salida_carga: fila.salida_carga_seg,
            salida_carga_real: fila.salida_carga_real_seg,
            descarga_programada: fila.descarga_programada_seg,
            descarga_real: fila.descarga_real_seg,
            requiere_regreso_origen: Some(fila.requiere_regreso_origen),
            regreso_origen_programado: fila.regreso_origen_programado_seg,
            regreso_origen_real: fila.regreso_origen_real_seg,
            validacion_gps: Some(gps.texto().to_string()),
            validacion_gps_fecha: fila.gps_timestamp_seg,
            incidencias: (*por_tramo.get(&fila.tramo_id).unwrap_or(&0)) as i64,
        });
    }

    let mut conteos_tipos: HashMap<&'static str, i64> = HashMap::new();
    for tipo in incidencias
        .iter()
        .map(|(_, tipo)| tipo.as_deref().unwrap_or(""))
    {
        *conteos_tipos
            .entry(etiqueta_tipo_incidencia(tipo))
            .or_insert(0) += 1;
    }
    let mut tipos_incidencia: Vec<(String, i64)> = conteos_tipos
        .into_iter()
        .map(|(etiqueta, cantidad)| (etiqueta.to_string(), cantidad))
        .collect();
    tipos_incidencia.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
    });

    // Versión opaca: algoritmo + usuario + alcance + filtros + huella de
    // todos los valores proyectados. Excluye la hora de cálculo y las
    // antigüedades relativas (design §7).
    let alcance = match &clientes {
        FiltroDeCliente::Todos => "*".to_string(),
        FiltroDeCliente::Clientes(ids) => {
            let mut ordenados = ids.clone();
            ordenados.sort_unstable();
            ordenados
                .iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join(",")
        }
    };
    let mut huella = Sha256::new();
    huella.update(
        format!(
            "{VERSION_ALGORITMO}|{}|{}|{}|{}|{:?}|{}|{}|{}|{}|{}|{}|{}|{}",
            usuario.id,
            alcance,
            filtros.desde,
            filtros.hasta,
            filtros.unidad,
            filtros.estado_viaje.as_deref().unwrap_or(""),
            matches!(filtros.vista, VistaInforme::Ejecutivo) as u8,
            indicadores.total(),
            indicadores.a_tiempo,
            indicadores.con_retraso,
            indicadores.en_curso,
            indicadores.pendientes,
            indicadores.cancelados,
        )
        .as_bytes(),
    );
    for (etiqueta, cantidad) in &tipos_incidencia {
        huella.update(format!("tipo:{etiqueta}={cantidad};").as_bytes());
    }
    for fila in &calculadas {
        huella.update(serde_json::to_string(fila).unwrap_or_default().as_bytes());
    }
    let version_consulta: String = huella
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();

    Ok(InformeCalculado {
        hora_calculo: ahora,
        version_consulta,
        indicadores,
        total_incidencias: incidencias.len() as i64,
        tipos_incidencia,
        filas: calculadas,
    })
}

/// El texto interno que se guarda de la copia: el informe calculado
/// completo, en un formato versionado propio de esta pieza.
pub fn interno_json(informe: &InformeCalculado) -> String {
    serde_json::to_string(informe).unwrap_or_default()
}

/// La proyección de cliente de la copia (R21): solo campos permitidos, sin
/// autor, título, contactos, notas ni JSON interno. La restricción de la
/// 0017 rechaza cualquier clave prohibida en cualquier nivel.
pub fn visible_json(informe: &InformeCalculado) -> Value {
    let filas: Vec<Value> = informe
        .filas
        .iter()
        .map(|fila| {
            json!({
                // Sin viaje_id (cruce 5): es el identificador técnico de
                // la copia, no se guarda en la proyección del cliente.
                "folio": fila.folio,
                "economico": fila.economico,
                "tramo_numero": fila.tramo_numero,
                "ruta": fila.ruta,
                "origen": fila.origen,
                "destino": fila.destino,
                "estado": fila.estado,
                "categoria": fila.categoria.codigo(),
                "salida_patio": fila.salida_patio.map(texto_de_instante),
                "salida_patio_real": fila.salida_patio_real.map(texto_de_instante),
                "cita_carga": fila.cita_carga.map(texto_de_instante),
                "cita_carga_real": fila.cita_carga_real.map(texto_de_instante),
                "salida_carga": fila.salida_carga.map(texto_de_instante),
                "salida_carga_real": fila.salida_carga_real.map(texto_de_instante),
                "descarga_programada": fila.descarga_programada.map(texto_de_instante),
                "descarga_real": fila.descarga_real.map(texto_de_instante),
                "requiere_regreso_origen": fila.requiere_regreso_origen,
                "regreso_origen_programado": fila.regreso_origen_programado.map(texto_de_instante),
                "regreso_origen_real": fila.regreso_origen_real.map(texto_de_instante),
                "validacion_gps": fila.validacion_gps.as_ref().map(|estado| json!({
                    "estado": estado,
                    "fecha": fila.validacion_gps_fecha.map(texto_de_instante),
                    "antiguedad_minutos": fila.validacion_gps_fecha.map(|f| ((informe.hora_calculo - f).max(0)) / 60),
                })),
                "incidencias": fila.incidencias,
            })
        })
        .collect();
    json!({
        "filas": filas,
        // Desglose normalizado para la proyección del cliente (R21, 2h):
        // solo tipo y cantidad; el tipo no reconocido ya va como «Otro»
        // sin su texto libre en `tipos_incidencia` del cálculo.
        "tipos_incidencia": informe
            .tipos_incidencia
            .iter()
            .map(|(tipo, cantidad)| json!({"tipo": tipo, "cantidad": cantidad}))
            .collect::<Vec<_>>(),
    })
}
