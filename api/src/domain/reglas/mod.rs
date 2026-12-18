//! MOTOR: reglas con umbral editable (motor-reglas, R4–R7). Evaluación pura,
//! sin SQL ni reloj de sistema: `evaluar` recibe las entradas ya leídas y el
//! «ahora» del motor (epoch en segundos) y devuelve los disparos. Los límites
//! exactos de R6 se prueban aquí, sin base.

pub mod citas_empalmadas;
pub mod evaluar;
pub mod monitorista_saturado;
pub mod retraso_acumulado;
pub mod salida_tarde;

use serde_json::Value;

pub use evaluar::evaluar;

/// Ventana de operación (decisión 9 del reparto): las reglas miran solo los
/// viajes cuyo último horario (programado o real) no tenga más de estos días.
/// No es un umbral editable; es una constante del dominio.
pub const VENTANA_SEGUNDOS: i64 = 7 * 24 * 60 * 60;

/// Una regla tal como la lee el job (`reglas`), con su umbral vigente.
#[derive(Debug, Clone)]
pub struct ConfigRegla {
    pub clave: String,
    pub umbral: i64,
    pub activa: bool,
    pub severidad: String,
}

/// Un hito comparable: programado y real ya resueltos a epoch.
#[derive(Debug, Clone, Copy)]
pub struct HitoRetraso {
    pub programado: i64,
    pub real: i64,
}

/// Un tramo tal como lo necesita la evaluación. Los instantes van en epoch
/// (segundos); el día de la cita y su hora ya vienen en horario de Ciudad de
/// México, calculados por la lectura (`db`), que es quien conoce la zona.
#[derive(Debug, Clone)]
pub struct TramoParaEvaluar {
    pub id: i64,
    pub viaje_id: i64,
    pub folio: String,
    pub viaje_estado: String,
    pub tramo_estado: String,
    pub geo: Option<String>,
    pub lugar_carga: Option<String>,
    pub dia_cita: Option<String>,
    pub cita_hora: Option<String>,
    pub cita_carga: Option<i64>,
    pub salida_carga: Option<i64>,
    pub salida_carga_real: Option<i64>,
    pub hitos: Vec<HitoRetraso>,
    /// Último horario del viaje (programado o real), epoch.
    pub ultimo_horario: Option<i64>,
    /// El viaje tiene algún tramo pendiente o en curso (descarga pendiente).
    pub descarga_pendiente: bool,
}

/// Un disparo encontrado: crear la alerta y, si la regla lo pide, su acción.
#[derive(Debug, Clone)]
pub struct Disparo {
    pub regla: String,
    pub alcance: String,
    pub viaje_id: Option<i64>,
    pub tramo_id: Option<i64>,
    pub datos: Value,
    pub tipo_accion: Option<String>,
    pub parametros: Option<Value>,
}

impl TramoParaEvaluar {
    pub fn viaje_vigente(&self) -> bool {
        self.viaje_estado != "cancelado"
    }

    /// Decision 9: dentro de la ventana si el último horario no tiene más de
    /// siete días (el límite exacto de siete días sí entra).
    pub fn dentro_de_ventana(&self, ahora: i64) -> bool {
        match self.ultimo_horario {
            Some(ultimo) => ahora - ultimo <= VENTANA_SEGUNDOS,
            None => false,
        }
    }
}

/// Rango válido del umbral de cada regla inicial (design, R2).
pub fn rango_de_umbral(clave: &str) -> Option<(i64, i64)> {
    match clave {
        "salida_tarde" => Some((5, 240)),
        "retraso_acumulado" => Some((15, 480)),
        "citas_empalmadas" => Some((5, 120)),
        "monitorista_saturado" => Some((5, 200)),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorDeUmbral {
    ClaveDesconocida,
    FueraDeRango { minimo: i64, maximo: i64 },
}

impl std::fmt::Display for ErrorDeUmbral {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ClaveDesconocida => write!(f, "no existe una regla con esa clave"),
            Self::FueraDeRango { minimo, maximo } => {
                write!(f, "el umbral debe estar entre {minimo} y {maximo}")
            }
        }
    }
}

/// R2 (validación del dominio): el umbral de una regla conocida dentro de su
/// rango. El caso lo traduce a `400 datos_invalidos` (o 404 si la clave no
/// existe).
pub fn validar_umbral(clave: &str, umbral: i64) -> Result<(), ErrorDeUmbral> {
    let Some((minimo, maximo)) = rango_de_umbral(clave) else {
        return Err(ErrorDeUmbral::ClaveDesconocida);
    };
    if (minimo..=maximo).contains(&umbral) {
        Ok(())
    } else {
        Err(ErrorDeUmbral::FueraDeRango { minimo, maximo })
    }
}

#[cfg(test)]
pub(crate) mod apoyo {
    use super::{HitoRetraso, TramoParaEvaluar};

    pub const AHORA: i64 = 1_769_904_000; // 2026-02-02 12:00:00 UTC

    pub fn tramo() -> TramoParaEvaluar {
        TramoParaEvaluar {
            id: 10,
            viaje_id: 100,
            folio: "TN-1".to_owned(),
            viaje_estado: "en_curso".to_owned(),
            tramo_estado: "en_curso".to_owned(),
            geo: Some("GEO-01".to_owned()),
            lugar_carga: Some("Planta Silao".to_owned()),
            dia_cita: Some("2026-02-02".to_owned()),
            cita_hora: Some("08:00".to_owned()),
            cita_carga: Some(AHORA - 4 * 3600),
            salida_carga: Some(AHORA - 2 * 3600),
            salida_carga_real: None,
            hitos: Vec::new(),
            ultimo_horario: Some(AHORA - 3600),
            descarga_pendiente: true,
        }
    }

    pub fn hito(programado: i64, retraso_seg: i64) -> HitoRetraso {
        HitoRetraso {
            programado,
            real: programado + retraso_seg,
        }
    }
}

#[cfg(test)]
mod pruebas {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn r2_los_rangos_de_umbral_se_validan_por_regla() {
        for (clave, (minimo, maximo)) in [
            ("salida_tarde", (5, 240)),
            ("retraso_acumulado", (15, 480)),
            ("citas_empalmadas", (5, 120)),
            ("monitorista_saturado", (5, 200)),
        ] {
            assert_eq!(
                validar_umbral(clave, minimo - 1),
                Err(ErrorDeUmbral::FueraDeRango { minimo, maximo }),
                "{clave} debajo"
            );
            assert_eq!(
                validar_umbral(clave, minimo),
                Ok(()),
                "{clave} en el mínimo"
            );
            assert_eq!(
                validar_umbral(clave, maximo),
                Ok(()),
                "{clave} en el máximo"
            );
            assert_eq!(
                validar_umbral(clave, maximo + 1),
                Err(ErrorDeUmbral::FueraDeRango { minimo, maximo }),
                "{clave} encima"
            );
        }
        assert_eq!(
            validar_umbral("no_existe", 30),
            Err(ErrorDeUmbral::ClaveDesconocida)
        );
    }

    #[test]
    fn r6_la_ventana_de_siete_dias_incluye_el_limite_y_excluye_lo_que_pasa() {
        let mut tramo = apoyo::tramo();
        tramo.ultimo_horario = Some(apoyo::AHORA - VENTANA_SEGUNDOS);
        assert!(
            tramo.dentro_de_ventana(apoyo::AHORA),
            "exactamente 7 días entra"
        );
        tramo.ultimo_horario = Some(apoyo::AHORA - VENTANA_SEGUNDOS - 1);
        assert!(
            !tramo.dentro_de_ventana(apoyo::AHORA),
            "7 días y un segundo queda fuera"
        );
        tramo.ultimo_horario = None;
        assert!(!tramo.dentro_de_ventana(apoyo::AHORA));
    }
}
