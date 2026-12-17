//! DOMAIN: lo que el cliente programa (specs/migracion-portal-cliente,
//! R12–R16 y R27; design §3).
//!
//! Son restricciones del alta y de la corrección, no invariantes del
//! producto: un viaje heredado puede no cumplirlas y `horarios.rs` lo sigue
//! admitiendo. Se revisa tramo por tramo y, en cada uno, en este orden: datos
//! obligatorios, orden de los horarios, tramo anterior, regreso a origen y
//! fechas pasadas. Los casos compartidos con la web están en
//! `api/tests/fixtures/programacion/casos.json`.

use crate::domain::fechas::Fecha;
use crate::domain::horarios::{Instante, TramoProgramado, fecha_local_cdmx, inicio_del_dia_cdmx};

/// Tramos de un viaje, también contando los que se agregan (R11 y R23).
pub const MAXIMO_DE_TRAMOS: usize = 20;

pub const OBLIGATORIO: &str = "es obligatorio";
pub const CITA_ANTES: &str = "debe ser posterior a la salida de patio del tramo";
pub const SALIDA_CARGA_ANTES: &str = "debe ser posterior a la cita de carga del tramo";
pub const DESCARGA_ANTES: &str = "debe ser posterior a la salida de carga del tramo";
pub const TRAMO_ANTERIOR: &str = "debe ser posterior a la descarga del tramo anterior";
pub const REGRESO_ANTES: &str = "debe ser posterior a la descarga del tramo";
pub const REGRESO_SIN_PEDIR: &str = "solo se captura si el tramo requiere regreso a origen";
pub const FECHA_PASADA: &str = "no puede ser de un día anterior a hoy";
pub const FUERA_DEL_CALENDARIO: &str =
    "debe ser de un año entre el 1 y el 9999 en hora de Ciudad de México";

/// Lo que el cliente programa de un tramo, ya recortado: un texto vacío es
/// `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DatosDeTramo {
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
    pub instrucciones: Option<String>,
    pub salida_patio: Option<Instante>,
    pub cita_carga: Option<Instante>,
    pub salida_carga: Option<Instante>,
    pub descarga: Option<Instante>,
    pub requiere_regreso: bool,
    pub regreso: Option<Instante>,
}

impl DatosDeTramo {
    /// Para la ocupación y las fechas del viaje.
    pub fn programado(&self, numero: i64, cancelado: bool) -> TramoProgramado {
        TramoProgramado {
            numero,
            cancelado,
            salida_patio: self.salida_patio,
            cita_carga: self.cita_carga,
            salida_carga: self.salida_carga,
            descarga: self.descarga,
            regreso: self.regreso,
        }
    }
}

/// El primer campo del tramo que no cumple y su regla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Falla {
    pub campo: &'static str,
    pub regla: &'static str,
}

fn falla(campo: &'static str, regla: &'static str) -> Result<(), Falla> {
    Err(Falla { campo, regla })
}

/// R12–R16 para un tramo nuevo, o para uno que cambia respecto de `guardado`:
/// entonces solo los horarios con otro valor se comparan con hoy. `anterior`
/// es la descarga del tramo vigente anterior ([`limite_anterior`]) y `hoy`, la
/// fecha en Ciudad de México.
pub fn revisar_tramo(
    tramo: &DatosDeTramo,
    guardado: Option<&DatosDeTramo>,
    anterior: Option<Instante>,
    hoy: Fecha,
) -> Result<(), Falla> {
    if tramo.origen.is_none() {
        return falla("origen", OBLIGATORIO);
    }
    if tramo.destino.is_none() {
        return falla("destino", OBLIGATORIO);
    }
    let Some(salida) = tramo.salida_patio else {
        return falla("salida_patio", OBLIGATORIO);
    };
    let Some(cita) = tramo.cita_carga else {
        return falla("cita_carga", OBLIGATORIO);
    };
    let Some(salida_carga) = tramo.salida_carga else {
        return falla("salida_carga", OBLIGATORIO);
    };
    let Some(descarga) = tramo.descarga else {
        return falla("descarga_programada", OBLIGATORIO);
    };
    if cita <= salida {
        return falla("cita_carga", CITA_ANTES);
    }
    if salida_carga <= cita {
        return falla("salida_carga", SALIDA_CARGA_ANTES);
    }
    if descarga <= salida_carga {
        return falla("descarga_programada", DESCARGA_ANTES);
    }
    revisar_enlace(Some(salida), anterior)?;
    if let Some(regreso) = tramo.regreso {
        if !tramo.requiere_regreso {
            return falla("regreso_origen_programado", REGRESO_SIN_PEDIR);
        }
        if regreso <= descarga {
            return falla("regreso_origen_programado", REGRESO_ANTES);
        }
    }
    let previo = |horario: fn(&DatosDeTramo) -> Option<Instante>| guardado.and_then(horario);
    for (campo, horario, previo) in [
        (
            "salida_patio",
            tramo.salida_patio,
            previo(|t| t.salida_patio),
        ),
        ("cita_carga", tramo.cita_carga, previo(|t| t.cita_carga)),
        (
            "salida_carga",
            tramo.salida_carga,
            previo(|t| t.salida_carga),
        ),
        (
            "descarga_programada",
            tramo.descarga,
            previo(|t| t.descarga),
        ),
        (
            "regreso_origen_programado",
            tramo.regreso,
            previo(|t| t.regreso),
        ),
    ] {
        let Some(instante) = horario.filter(|_| horario != previo) else {
            continue;
        };
        // Otro desfase puede llevar un horario bien escrito al año 0 o al
        // 10000 de Ciudad de México, que no tienen fecha.
        match fecha_local_cdmx(instante) {
            None => return falla(campo, FUERA_DEL_CALENDARIO),
            Some(fecha) if fecha < hoy => return falla(campo, FECHA_PASADA),
            Some(_) => {}
        }
    }
    Ok(())
}

/// R14 para un tramo que no cambia, pero cuyo anterior sí (R27).
pub fn revisar_enlace(salida: Option<Instante>, anterior: Option<Instante>) -> Result<(), Falla> {
    match (salida, anterior) {
        (Some(salida), Some(anterior)) if salida <= anterior => {
            falla("salida_patio", TRAMO_ANTERIOR)
        }
        _ => Ok(()),
    }
}

/// Después de cuándo puede salir el tramo siguiente: la descarga del
/// anterior o, si es heredado y no la tiene, el último segundo del último
/// día del viaje (R14).
pub fn limite_anterior(descarga: Option<Instante>, ultimo_dia: Fecha) -> Instante {
    descarga.unwrap_or_else(|| inicio_del_dia_cdmx(ultimo_dia) + 86_399)
}

/// Etapa de un tramo frente a la corrección directa (R26).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Correccion {
    Directa,
    /// `completado` o `cancelado`.
    Cerrado,
    /// Sin despacho vinculado único fuera de la papelera.
    SinDespacho,
    /// Se capturó otro día.
    OtroDia,
}

/// La matriz de R26 y R62, en el orden en que se informa la causa.
pub fn correccion(abierto: bool, dia_captura: Option<Fecha>, hoy: Fecha) -> Correccion {
    match dia_captura {
        _ if !abierto => Correccion::Cerrado,
        None => Correccion::SinDespacho,
        Some(dia) if dia != hoy => Correccion::OtroDia,
        Some(_) => Correccion::Directa,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod pruebas {
    use super::*;
    use crate::domain::horarios::segundos_de;
    use serde_json::Value;

    fn fecha(texto: &str) -> Fecha {
        Fecha::desde_texto(texto).unwrap()
    }

    fn tramo(valor: &Value) -> DatosDeTramo {
        let texto = |campo: &str| {
            let texto = valor[campo].as_str().map(str::trim)?;
            (!texto.is_empty()).then(|| texto.to_owned())
        };
        let horario = |campo: &str| texto(campo).map(|t| segundos_de(&t).unwrap());
        DatosDeTramo {
            ruta: None,
            origen: texto("origen"),
            lugar_carga: None,
            destino: texto("destino"),
            instrucciones: None,
            salida_patio: horario("salida_patio"),
            cita_carga: horario("cita_carga"),
            salida_carga: horario("salida_carga"),
            descarga: horario("descarga_programada"),
            requiere_regreso: valor["requiere_regreso_origen"].as_bool().unwrap_or(false),
            regreso: horario("regreso_origen_programado"),
        }
    }

    /// Los casos compartidos con `web/src/lib/dominio/programacion.ts`.
    #[test]
    fn r12_a_r16_casos_compartidos_con_la_web() {
        let archivo: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/programacion/casos.json"))
                .unwrap();
        let casos = archivo["casos"].as_array().unwrap();
        assert!(casos.len() >= 25, "{}", casos.len());
        for caso in casos {
            let nombre = caso["nombre"].as_str().unwrap();
            let hoy = fecha(caso["hoy"].as_str().unwrap());
            let guardados = caso["guardados"].as_array();
            let mut anterior = None;
            let mut error = None;
            for (i, propuesto) in caso["tramos"].as_array().unwrap().iter().enumerate() {
                let guardado = guardados.and_then(|g| g.get(i)).map(tramo);
                let revisado = tramo(propuesto);
                let resultado = if guardado.as_ref() == Some(&revisado) {
                    revisar_enlace(revisado.salida_patio, anterior)
                } else {
                    revisar_tramo(&revisado, guardado.as_ref(), anterior, hoy)
                };
                if let Err(falla) = resultado {
                    error = Some((format!("tramos[{}].{}", i + 1, falla.campo), falla.regla));
                    break;
                }
                anterior = revisado.descarga;
            }
            let esperado = caso["error"].as_object().map(|e| {
                (
                    e["campo"].as_str().unwrap().to_owned(),
                    e["regla"].as_str().unwrap(),
                )
            });
            assert_eq!(error, esperado, "{nombre}");
        }
    }

    #[test]
    fn r14_un_tramo_heredado_sin_descarga_termina_con_el_ultimo_dia_del_viaje() {
        let limite = limite_anterior(None, fecha("2026-12-16"));
        let a_las = |t: &str| segundos_de(t);
        assert!(revisar_enlace(a_las("2026-12-16T23:59:59-06:00"), Some(limite)).is_err());
        assert!(revisar_enlace(a_las("2026-12-17T00:00:00-06:00"), Some(limite)).is_ok());
        assert_eq!(limite_anterior(Some(7), fecha("2026-12-16")), 7);
    }

    #[test]
    fn r12_a_r16_se_informan_en_orden() {
        let hoy = fecha("2026-12-16");
        let ayer = segundos_de("2026-12-15T08:00:00-06:00").unwrap();
        // Falta todo, fuera de orden, encadenado mal, regreso mal y pasado:
        // cada corrección deja ver la causa siguiente.
        let mut t = DatosDeTramo {
            cita_carga: Some(ayer),
            salida_carga: Some(ayer),
            descarga: Some(ayer),
            regreso: Some(ayer),
            ..DatosDeTramo::default()
        };
        let campo = |t: &DatosDeTramo| {
            revisar_tramo(t, None, Some(ayer), hoy)
                .err()
                .map(|f| (f.campo, f.regla))
        };
        assert_eq!(campo(&t), Some(("origen", OBLIGATORIO)));
        t.origen = Some("León".to_owned());
        assert_eq!(campo(&t), Some(("destino", OBLIGATORIO)));
        t.destino = Some("Celaya".to_owned());
        assert_eq!(campo(&t), Some(("salida_patio", OBLIGATORIO)));
        t.salida_patio = Some(ayer);
        assert_eq!(campo(&t), Some(("cita_carga", CITA_ANTES)));
        t.cita_carga = Some(ayer + 1);
        assert_eq!(campo(&t), Some(("salida_carga", SALIDA_CARGA_ANTES)));
        t.salida_carga = Some(ayer + 2);
        assert_eq!(campo(&t), Some(("descarga_programada", DESCARGA_ANTES)));
        t.descarga = Some(ayer + 3);
        assert_eq!(campo(&t), Some(("salida_patio", TRAMO_ANTERIOR)));
        t.salida_patio = Some(ayer + 1);
        t.cita_carga = Some(ayer + 2);
        t.salida_carga = Some(ayer + 3);
        t.descarga = Some(ayer + 4);
        assert_eq!(
            campo(&t),
            Some(("regreso_origen_programado", REGRESO_SIN_PEDIR))
        );
        t.requiere_regreso = true;
        assert_eq!(
            campo(&t),
            Some(("regreso_origen_programado", REGRESO_ANTES))
        );
        t.regreso = Some(ayer + 5);
        assert_eq!(campo(&t), Some(("salida_patio", FECHA_PASADA)));
    }

    #[test]
    fn r26_la_causa_sale_en_el_orden_de_la_matriz() {
        let hoy = fecha("2026-12-16");
        let ayer = fecha("2026-12-15");
        assert_eq!(correccion(true, Some(hoy), hoy), Correccion::Directa);
        assert_eq!(correccion(true, Some(ayer), hoy), Correccion::OtroDia);
        assert_eq!(correccion(true, None, hoy), Correccion::SinDespacho);
        assert_eq!(correccion(false, None, hoy), Correccion::Cerrado);
        assert_eq!(correccion(false, Some(hoy), hoy), Correccion::Cerrado);
    }
}
