//! DOMAIN: programación de viajes (migracion-escritura-monitoreo, R29 y
//! design §7): orden de horarios dentro y entre tramos del viaje afectado,
//! intervalos de ocupación y empalmes con viajes vecinos.
//!
//! Reglas puras, sin SQL: quien llama aporta los horarios ya leídos (en
//! segundos unix) y decide el contexto (viaje afectado o vecino histórico).
//! Las restricciones de alta y de fechas pasadas viven fuera de este módulo;
//! aquí solo van los invariantes de producto que también valen al reabrir o
//! restaurar un viaje existente (R29).

use std::fmt;

use crate::domain::estados::instante_valido;
use crate::domain::fechas::Fecha;

/// Un instante en segundos desde la época unix (UTC).
pub type Instante = i64;

/// Desfase fijo de `America/Mexico_City` en segundos (sin horario de verano
/// desde 2022; el importador ya trabaja con `-06:00` fijo).
const DESFASE_CDMX: i64 = -6 * 3_600;

/// Los horarios programados de un tramo, tal como salen de la base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TramoProgramado {
    pub numero: i64,
    /// Un tramo cancelado no cuenta para la secuencia ni la ocupación.
    pub cancelado: bool,
    pub salida_patio: Option<Instante>,
    pub cita_carga: Option<Instante>,
    pub salida_carga: Option<Instante>,
    pub descarga: Option<Instante>,
    /// Capturado por monitoreo cuando aplica; es opcional y, si existe,
    /// debe ser posterior a la descarga.
    pub regreso: Option<Instante>,
}

impl TramoProgramado {
    /// Los cuatro horarios obligatorios están presentes.
    fn completo(&self) -> bool {
        self.salida_patio.is_some()
            && self.cita_carga.is_some()
            && self.salida_carga.is_some()
            && self.descarga.is_some()
    }

    /// Fin de la ocupación de este tramo: el regreso si fue capturado
    /// después de la descarga; la descarga en caso contrario (design §7).
    fn fin(&self) -> Option<Instante> {
        match (self.descarga, self.regreso) {
            (Some(descarga), Some(regreso)) if regreso > descarga => Some(regreso),
            (Some(descarga), _) => Some(descarga),
            _ => None,
        }
    }
}

/// Por qué la programación del viaje afectado no procede (R29).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MotivoConflicto {
    /// Sin tramos vigentes (no cancelados) que comprobar.
    SinTramosVigentes,
    /// Falta alguno de los cuatro horarios obligatorios del tramo.
    HorarioFaltante { tramo: i64 },
    /// `salida de patio < cita de carga < salida de carga < descarga`
    /// no se cumple en estricto.
    SecuenciaInvalida { tramo: i64 },
    /// El regreso capturado no es posterior a la descarga.
    RegresoNoPosterior { tramo: i64 },
    /// El tramo siguiente arranca antes o justo cuando termina la descarga
    /// del anterior.
    TramosFueraDeOrden { anterior: i64, siguiente: i64 },
}

impl fmt::Display for MotivoConflicto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SinTramosVigentes => write!(f, "el viaje no tiene tramos vigentes"),
            Self::HorarioFaltante { tramo } => {
                write!(f, "al tramo {tramo} le falta un horario programado")
            }
            Self::SecuenciaInvalida { tramo } => {
                write!(f, "los horarios del tramo {tramo} están fuera de orden")
            }
            Self::RegresoNoPosterior { tramo } => {
                write!(
                    f,
                    "el regreso del tramo {tramo} no es posterior a su descarga"
                )
            }
            Self::TramosFueraDeOrden {
                anterior,
                siguiente,
            } => write!(
                f,
                "el tramo {siguiente} arranca antes de que termine el {anterior}"
            ),
        }
    }
}

impl std::error::Error for MotivoConflicto {}

/// Intervalo de ocupación de un viaje: de la primera salida programada al
/// último fin programado entre sus tramos vigentes no cancelados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ocupacion {
    pub desde: Instante,
    pub hasta: Instante,
    /// `false` cuando falta algún horario y el intervalo cubre días
    /// completos o solo los extremos presentes (vecinos históricos, §7).
    pub completa: bool,
}

/// Valida los invariantes de R29 sobre el viaje afectado: cada tramo
/// vigente tiene sus cuatro horarios, la secuencia interna es estricta,
/// el regreso capturado es posterior a la descarga y cada tramo arranca
/// después de la descarga programada del anterior. Los cancelados no se
/// comprueban ni cuentan.
/// Los tramos vigentes (no cancelados) en orden de número.
fn vigentes_ordenados(tramos: &[TramoProgramado]) -> Vec<&TramoProgramado> {
    let mut vigentes: Vec<&TramoProgramado> = tramos.iter().filter(|t| !t.cancelado).collect();
    vigentes.sort_by_key(|t| t.numero);
    vigentes
}

pub fn validar_programacion(tramos: &[TramoProgramado]) -> Result<(), MotivoConflicto> {
    let vigentes = vigentes_ordenados(tramos);
    if vigentes.is_empty() {
        return Err(MotivoConflicto::SinTramosVigentes);
    }
    for tramo in &vigentes {
        let (Some(salida), Some(cita), Some(salida_carga), Some(descarga)) = (
            tramo.salida_patio,
            tramo.cita_carga,
            tramo.salida_carga,
            tramo.descarga,
        ) else {
            return Err(MotivoConflicto::HorarioFaltante {
                tramo: tramo.numero,
            });
        };
        if !(salida < cita && cita < salida_carga && salida_carga < descarga) {
            return Err(MotivoConflicto::SecuenciaInvalida {
                tramo: tramo.numero,
            });
        }
        if let Some(regreso) = tramo.regreso
            && regreso <= descarga
        {
            return Err(MotivoConflicto::RegresoNoPosterior {
                tramo: tramo.numero,
            });
        }
    }
    for (anterior, siguiente) in vigentes.iter().zip(vigentes.iter().skip(1)) {
        // Ambos tienen los cuatro horarios (comprobado arriba); la salida
        // del siguiente debe ser estrictamente posterior a la descarga del
        // anterior (R29).
        if siguiente.salida_patio <= anterior.descarga {
            return Err(MotivoConflicto::TramosFueraDeOrden {
                anterior: anterior.numero,
                siguiente: siguiente.numero,
            });
        }
    }
    Ok(())
}

/// Intervalo de ocupación del conjunto (design §7): `None` si ningún tramo
/// vigente aporta salida o fin.
pub fn ocupacion(tramos: &[TramoProgramado]) -> Option<Ocupacion> {
    let vigentes = vigentes_ordenados(tramos);
    let desde = vigentes.iter().filter_map(|t| t.salida_patio).min()?;
    let hasta = vigentes.iter().filter_map(|t| t.fin()).max()?;
    Some(Ocupacion {
        desde,
        hasta,
        completa: vigentes.iter().all(|t| t.completo()),
    })
}

/// Intervalo por días completos en hora de Ciudad de México, para vecinos
/// históricos con horarios incompletos: del inicio del día `desde` al fin
/// del día `hasta` (o del día `desde`, si falta, design §7).
pub fn ocupacion_dias_completos(desde: Fecha, hasta: Option<Fecha>) -> Ocupacion {
    Ocupacion {
        desde: inicio_del_dia_cdmx(desde),
        hasta: inicio_del_dia_cdmx(hasta.unwrap_or(desde)) + 86_400,
        completa: false,
    }
}

/// La ocupación de un viaje para buscar empalmes (migracion-portal-cliente,
/// R17 y R28): a un tramo heredado sin salida de patio o sin descarga se le
/// estima el día completo de `desde` o de `hasta`, los del viaje. Nunca queda
/// más corta que lo capturado, así que solo deja pasar lo que no puede
/// empalmarse. `completa` es falso si algo se estimó; `None`, sin tramos
/// vigentes.
pub fn ocupacion_estimada(
    tramos: &[TramoProgramado],
    desde: Fecha,
    hasta: Option<Fecha>,
) -> Option<Ocupacion> {
    let dias = ocupacion_dias_completos(desde, hasta);
    vigentes_ordenados(tramos)
        .into_iter()
        .map(|tramo| match (tramo.salida_patio, tramo.fin()) {
            (Some(desde), Some(hasta)) => Ocupacion {
                desde,
                hasta,
                completa: true,
            },
            (salida, fin) => {
                // El día completo de lo capturado, por si cae fuera de los
                // días del viaje.
                let dia = |instante| fecha_local_cdmx(instante).map(inicio_del_dia_cdmx);
                let inicio = fin.and_then(dia).map_or(dias.desde, |d| d.min(dias.desde));
                let termino = salida
                    .and_then(dia)
                    .map_or(dias.hasta, |d| (d + 86_400).max(dias.hasta));
                Ocupacion {
                    desde: salida.unwrap_or(inicio),
                    hasta: fin.unwrap_or(termino),
                    completa: false,
                }
            }
        })
        .reduce(|a, b| Ocupacion {
            desde: a.desde.min(b.desde),
            hasta: a.hasta.max(b.hasta),
            completa: a.completa && b.completa,
        })
}

/// Dos ocupaciones se empalman si comparten tiempo; los extremos que se
/// tocan no se empalman (design §7).
pub fn se_empalman(a: &Ocupacion, b: &Ocupacion) -> bool {
    a.desde < b.hasta && b.desde < a.hasta
}

/// Fechas locales (CDMX) del primer arranque y del último fin programados
/// entre los tramos vigentes. `None` si falta alguno de los dos extremos.
pub fn fechas_del_viaje(tramos: &[TramoProgramado]) -> Option<(Fecha, Fecha)> {
    let vigentes = vigentes_ordenados(tramos);
    let desde = vigentes
        .iter()
        .filter_map(|t| t.salida_patio)
        .min()
        .and_then(fecha_local_cdmx)?;
    let hasta = vigentes
        .iter()
        .filter_map(|t| t.fin())
        .max()
        .and_then(fecha_local_cdmx)?;
    Some((desde, hasta))
}

/// Los segundos unix de un instante RFC 3339 ya validado con
/// `estados::instante_valido`; `None` si no lo es.
pub fn segundos_de(texto: &str) -> Option<Instante> {
    if !instante_valido(texto) {
        return None;
    }
    let numero = |desde: usize, hasta: usize| texto.get(desde..hasta)?.parse::<i64>().ok();
    let dias = dias_desde_civil(numero(0, 4)?, numero(5, 7)?, numero(8, 10)?);
    let hora = numero(11, 13)? * 3_600 + numero(14, 16)? * 60 + numero(17, 19)?;
    let desfase = if texto.ends_with('Z') {
        0
    } else {
        let signo = if texto.as_bytes().get(19) == Some(&b'-') {
            -1
        } else {
            1
        };
        signo * (numero(20, 22)? * 3_600 + numero(23, 25)? * 60)
    };
    Some(dias * 86_400 + hora - desfase)
}

/// La fecha local (CDMX) de un instante.
pub fn fecha_local_cdmx(instante: Instante) -> Option<Fecha> {
    let dias = (instante + DESFASE_CDMX).div_euclid(86_400);
    let (anio, mes, dia) = civil_desde_dias(dias);
    Fecha::desde_texto(&format!("{anio:04}-{mes:02}-{dia:02}"))
}

/// RFC 3339 con el desfase de Ciudad de México, como salen los horarios en
/// la API; para la bitácora de eventos.
pub fn texto_cdmx(instante: Instante) -> String {
    let local = instante + DESFASE_CDMX;
    let (anio, mes, dia) = civil_desde_dias(local.div_euclid(86_400));
    let segundos = local.rem_euclid(86_400);
    format!(
        "{anio:04}-{mes:02}-{dia:02}T{:02}:{:02}:{:02}-06:00",
        segundos / 3_600,
        segundos / 60 % 60,
        segundos % 60
    )
}

/// El instante en que empieza el día local (CDMX) indicado.
pub fn inicio_del_dia_cdmx(fecha: Fecha) -> Instante {
    let texto = fecha.to_string();
    let mut partes = texto.split('-');
    let anio: i64 = partes
        .next()
        .and_then(|p| p.parse().ok())
        .unwrap_or_default();
    let mes: i64 = partes
        .next()
        .and_then(|p| p.parse().ok())
        .unwrap_or_default();
    let dia: i64 = partes
        .next()
        .and_then(|p| p.parse().ok())
        .unwrap_or_default();
    dias_desde_civil(anio, mes, dia) * 86_400 - DESFASE_CDMX
}

/// Días desde 1970-01-01 hasta la fecha civil indicada (algoritmo de
/// Howard Hinnant, `days_from_civil`).
fn dias_desde_civil(anio: i64, mes: i64, dia: i64) -> i64 {
    let anio = if mes <= 2 { anio - 1 } else { anio };
    let era = anio.div_euclid(400);
    let yoe = anio - era * 400;
    let mp = if mes > 2 { mes - 3 } else { mes + 9 };
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// La fecha civil de unos días desde 1970-01-01 (inversa de la anterior).
fn civil_desde_dias(dias: i64) -> (i64, i64, i64) {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    let anio = yoe + era * 400 + if mes <= 2 { 1 } else { 0 };
    (anio, mes, dia)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod pruebas {
    use super::*;

    fn instante(anio: i64, mes: i64, dia: i64, hora: i64, minuto: i64) -> Instante {
        dias_desde_civil(anio, mes, dia) * 86_400 + hora * 3_600 + minuto * 60
    }

    /// Instante de la hora de pared `hora:minuto` en CDMX de ese día.
    fn hora_cdmx(anio: i64, mes: i64, dia: i64, hora: i64, minuto: i64) -> Instante {
        instante(anio, mes, dia, hora, minuto) - DESFASE_CDMX
    }

    fn tramo(numero: i64) -> TramoProgramado {
        TramoProgramado {
            numero,
            cancelado: false,
            salida_patio: Some(hora_cdmx(2026, 12, 16, 8, 0)),
            cita_carga: Some(hora_cdmx(2026, 12, 16, 9, 0)),
            salida_carga: Some(hora_cdmx(2026, 12, 16, 10, 0)),
            descarga: Some(hora_cdmx(2026, 12, 16, 12, 0)),
            regreso: None,
        }
    }

    #[test]
    fn r17_r28_a_un_tramo_heredado_se_le_estiman_los_dias_del_viaje() {
        let dia = |texto| Fecha::desde_texto(texto).expect("fecha");
        let (desde, hasta) = (dia("2026-12-16"), dia("2026-12-18"));
        let estimar = |tramos: &[TramoProgramado]| ocupacion_estimada(tramos, desde, Some(hasta));
        // Completo, o sin las horas intermedias: no se estima nada.
        let mut intermedias = tramo(1);
        intermedias.cita_carga = None;
        intermedias.salida_carga = None;
        for t in [tramo(1), intermedias] {
            assert_eq!(
                estimar(&[t]),
                Some(Ocupacion {
                    desde: hora_cdmx(2026, 12, 16, 8, 0),
                    hasta: hora_cdmx(2026, 12, 16, 12, 0),
                    completa: true
                })
            );
        }
        // Sin descarga termina con el último día; sin salida empieza con el
        // primero, y el tramo completo no acorta al otro.
        let mut sin_descarga = tramo(2);
        sin_descarga.descarga = None;
        assert_eq!(
            estimar(&[tramo(1), sin_descarga.clone()]),
            Some(Ocupacion {
                desde: hora_cdmx(2026, 12, 16, 8, 0),
                hasta: hora_cdmx(2026, 12, 19, 0, 0),
                completa: false
            })
        );
        let mut vacio = tramo(1);
        vacio.salida_patio = None;
        vacio.descarga = None;
        assert_eq!(
            ocupacion_estimada(std::slice::from_ref(&vacio), desde, None),
            Some(ocupacion_dias_completos(desde, None))
        );
        // Un horario fuera de los días del viaje los alarga, nunca los acorta.
        sin_descarga.salida_patio = Some(hora_cdmx(2026, 12, 20, 8, 0));
        assert_eq!(
            estimar(&[sin_descarga]).map(|o| (o.desde, o.hasta)),
            Some((hora_cdmx(2026, 12, 20, 8, 0), hora_cdmx(2026, 12, 21, 0, 0)))
        );
        let mut cancelado = tramo(1);
        cancelado.cancelado = true;
        assert_eq!(estimar(&[cancelado]), None);
    }

    #[test]
    fn r5_los_instantes_se_leen_con_su_zona_y_salen_en_la_de_mexico() {
        let esperado = hora_cdmx(2026, 12, 16, 23, 30);
        for texto in [
            "2026-12-16T23:30:00-06:00",
            "2026-12-17T05:30:00Z",
            "2026-12-17T11:00:00+05:30",
        ] {
            assert_eq!(segundos_de(texto), Some(esperado), "{texto}");
        }
        assert_eq!(segundos_de("2026-12-16T23:30:00"), None);
        assert_eq!(texto_cdmx(esperado), "2026-12-16T23:30:00-06:00");
        assert_eq!(texto_cdmx(-1), "1969-12-31T17:59:59-06:00");
    }

    #[test]
    fn r29_acepta_secuencia_estricta_y_regreso_posterior() {
        let mut t = tramo(1);
        t.regreso = Some(hora_cdmx(2026, 12, 16, 15, 0));
        assert_eq!(validar_programacion(std::slice::from_ref(&t)), Ok(()));
    }

    #[test]
    fn r29_horas_iguales_en_la_secuencia_son_conflicto() {
        let mut t = tramo(1);
        t.cita_carga = t.salida_patio;
        assert_eq!(
            validar_programacion(std::slice::from_ref(&t)),
            Err(MotivoConflicto::SecuenciaInvalida { tramo: 1 })
        );
    }

    #[test]
    fn r29_falta_un_horario_obligatorio_es_conflicto() {
        let mut t = tramo(1);
        t.salida_carga = None;
        assert_eq!(
            validar_programacion(std::slice::from_ref(&t)),
            Err(MotivoConflicto::HorarioFaltante { tramo: 1 })
        );
    }

    #[test]
    fn r29_regreso_igual_o_antes_de_la_descarga_es_conflicto() {
        let mut t = tramo(1);
        t.regreso = t.descarga;
        assert_eq!(
            validar_programacion(std::slice::from_ref(&t)),
            Err(MotivoConflicto::RegresoNoPosterior { tramo: 1 })
        );
    }

    #[test]
    fn r29_el_siguiente_arranca_tras_la_descarga_anterior() {
        let mut siguiente = tramo(2);
        siguiente.salida_patio = Some(hora_cdmx(2026, 12, 16, 12, 0));
        siguiente.cita_carga = Some(hora_cdmx(2026, 12, 16, 13, 0));
        siguiente.salida_carga = Some(hora_cdmx(2026, 12, 16, 14, 0));
        siguiente.descarga = Some(hora_cdmx(2026, 12, 16, 16, 0));
        assert_eq!(
            validar_programacion(&[tramo(1), siguiente.clone()]),
            Err(MotivoConflicto::TramosFueraDeOrden {
                anterior: 1,
                siguiente: 2
            })
        );
        siguiente.salida_patio = Some(hora_cdmx(2026, 12, 16, 12, 1));
        assert_eq!(validar_programacion(&[tramo(1), siguiente]), Ok(()));
    }

    #[test]
    fn r29_los_cancelados_no_cuentan_y_sin_vigentes_no_procede() {
        let mut cancelado = tramo(9);
        cancelado.cancelado = true;
        cancelado.cita_carga = None;
        assert_eq!(validar_programacion(&[tramo(1), cancelado.clone()]), Ok(()));
        assert_eq!(
            validar_programacion(std::slice::from_ref(&cancelado)),
            Err(MotivoConflicto::SinTramosVigentes)
        );
        assert_eq!(
            validar_programacion(&[]),
            Err(MotivoConflicto::SinTramosVigentes)
        );
    }

    #[test]
    fn r29_el_orden_de_entrada_no_importa() {
        let mut segundo = tramo(2);
        segundo.salida_patio = Some(hora_cdmx(2026, 12, 16, 13, 0));
        segundo.cita_carga = Some(hora_cdmx(2026, 12, 16, 14, 0));
        segundo.salida_carga = Some(hora_cdmx(2026, 12, 16, 15, 0));
        segundo.descarga = Some(hora_cdmx(2026, 12, 16, 17, 0));
        assert_eq!(validar_programacion(&[segundo.clone(), tramo(1)]), Ok(()));
        assert_eq!(validar_programacion(&[tramo(1), segundo]), Ok(()));
    }

    #[test]
    fn ocupacion_usa_el_regreso_posterior_como_fin() {
        let mut t = tramo(1);
        t.regreso = Some(hora_cdmx(2026, 12, 16, 15, 0));
        let ocupacion = ocupacion(std::slice::from_ref(&t)).expect("hay ocupación");
        assert_eq!(ocupacion.desde, t.salida_patio.expect("salida"));
        assert_eq!(ocupacion.hasta, hora_cdmx(2026, 12, 16, 15, 0));
        assert!(ocupacion.completa);
    }

    #[test]
    fn ocupacion_ignora_un_regreso_no_posterior_y_marca_incompleta() {
        let mut t = tramo(1);
        t.regreso = Some(hora_cdmx(2026, 12, 16, 11, 0));
        t.cita_carga = None;
        let ocupacion = ocupacion(std::slice::from_ref(&t)).expect("hay ocupación");
        assert_eq!(ocupacion.hasta, t.descarga.expect("descarga"));
        assert!(!ocupacion.completa);
    }

    #[test]
    fn ocupacion_vacia_es_none() {
        assert_eq!(ocupacion(&[]), None);
        let mut t = tramo(1);
        t.cancelado = true;
        assert_eq!(ocupacion(std::slice::from_ref(&t)), None);
    }

    #[test]
    fn se_empalman_solo_si_comparten_tiempo() {
        let a = Ocupacion {
            desde: 100,
            hasta: 200,
            completa: true,
        };
        let toca = Ocupacion {
            desde: 200,
            hasta: 300,
            completa: true,
        };
        let cruza = Ocupacion {
            desde: 199,
            hasta: 300,
            completa: true,
        };
        assert!(!se_empalman(&a, &toca));
        assert!(!se_empalman(&toca, &a));
        assert!(se_empalman(&a, &cruza));
    }

    #[test]
    fn dias_completos_cubre_del_inicio_al_fin_del_dia_local() {
        let desde = Fecha::desde_texto("2026-12-16").expect("fecha");
        let hasta = Fecha::desde_texto("2026-12-18").expect("fecha");
        let ocupacion = ocupacion_dias_completos(desde, Some(hasta));
        assert_eq!(ocupacion.desde, hora_cdmx(2026, 12, 16, 0, 0));
        assert_eq!(ocupacion.hasta, hora_cdmx(2026, 12, 19, 0, 0));
        assert!(!ocupacion.completa);

        let un_dia = ocupacion_dias_completos(desde, None);
        assert_eq!(un_dia.hasta, hora_cdmx(2026, 12, 17, 0, 0));
    }

    #[test]
    fn fechas_del_viaje_se_expresan_en_hora_de_cdmx() {
        let mut t = tramo(1);
        // 04:30 UTC del 16 es 22:30 del 15 en CDMX.
        t.salida_patio = Some(instante(2026, 12, 16, 4, 30));
        let (desde, hasta) = fechas_del_viaje(std::slice::from_ref(&t)).expect("hay fechas");
        assert_eq!(desde.to_string(), "2026-12-15");
        assert_eq!(hasta.to_string(), "2026-12-16");
    }
}
