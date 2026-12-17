//! DOMAIN: cálculo técnico de ETA, avance y estado detenido (mapa-en-vivo, R4).
//! Función pura sin I/O ni SQL.

/// Factor de sinuosidad para aproximar distancia vial desde distancia geodésica.
pub const FACTOR_SINUOSIDAD: f64 = 1.25;
/// Velocidad operativa promedio (km/h) usada cuando la velocidad reciente es <= 10 km/h.
pub const VELOCIDAD_OPERATIVA_KMH: f64 = 60.0;
/// Umbral (km/h) sobre el cual se usa la velocidad reciente en lugar de la operativa.
pub const UMBRAL_VELOCIDAD_RECIENTE_KMH: f64 = 10.0;
/// Umbral (km/h) <= el cual una unidad con reporte vigente se considera detenida.
pub const UMBRAL_DETENIDO_KMH: f64 = 2.0;
/// Antigüedad máxima (segundos) para considerar vigente la posición GPS (30 minutos).
pub const UMBRAL_SIN_GPS_SEG: i64 = 30 * 60;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntradaEta {
    pub metros_restantes: Option<f64>,
    pub metros_totales: Option<f64>,
    pub velocidad_kmh: Option<f64>,
    pub antiguedad_seg: Option<i64>,
    pub ahora_epoch_seg: i64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResultadoEta {
    pub km_restantes: Option<f64>,
    pub avance_pct: Option<u8>,
    pub detenido: Option<bool>,
    pub eta_epoch_seg: Option<i64>,
}

fn es_finito_no_negativo(valor: Option<f64>) -> Option<f64> {
    valor.filter(|v| v.is_finite() && *v >= 0.0)
}

pub fn calcular_eta(entrada: EntradaEta) -> ResultadoEta {
    let Some(antiguedad) = entrada.antiguedad_seg else {
        return ResultadoEta {
            km_restantes: None,
            avance_pct: None,
            detenido: None,
            eta_epoch_seg: None,
        };
    };

    let vigente = (0..=UMBRAL_SIN_GPS_SEG).contains(&antiguedad);
    let velocidad = es_finito_no_negativo(entrada.velocidad_kmh);
    let restantes = es_finito_no_negativo(entrada.metros_restantes);
    let totales = es_finito_no_negativo(entrada.metros_totales).filter(|t| *t > 0.0);

    let km_restantes = restantes.map(|m| {
        let km = (m * FACTOR_SINUOSIDAD) / 1000.0;
        (km * 10.0).round() / 10.0
    });

    let avance_pct = match (restantes, totales) {
        (Some(r), Some(t)) => Some(((1.0 - (r / t)) * 100.0).round().clamp(0.0, 100.0) as u8),
        _ => None,
    };

    let detenido = if vigente {
        velocidad.map(|v| v <= UMBRAL_DETENIDO_KMH)
    } else {
        None
    };

    let eta_epoch_seg = if vigente {
        match (restantes, velocidad) {
            (Some(m), Some(v)) => {
                let km_exactos = (m * FACTOR_SINUOSIDAD) / 1000.0;
                let v_efectiva = if v > UMBRAL_VELOCIDAD_RECIENTE_KMH {
                    v
                } else {
                    VELOCIDAD_OPERATIVA_KMH
                };
                let segundos = ((km_exactos / v_efectiva) * 3600.0).round() as i64;
                Some(entrada.ahora_epoch_seg + segundos)
            }
            _ => None,
        }
    } else {
        None
    };

    ResultadoEta {
        km_restantes,
        avance_pct,
        detenido,
        eta_epoch_seg,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AHORA: i64 = 1_700_000_000;

    #[test]
    fn r4_calculo_normal_con_velocidad_mayor_a_10_y_sinuosidad() {
        // 80_000 m * 1.25 = 100 km; a 50 km/h => 2 h = 7200 s
        let res = calcular_eta(EntradaEta {
            metros_restantes: Some(80_000.0),
            metros_totales: Some(200_000.0),
            velocidad_kmh: Some(50.0),
            antiguedad_seg: Some(60),
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(res.km_restantes, Some(100.0));
        assert_eq!(res.avance_pct, Some(60));
        assert_eq!(res.detenido, Some(false));
        assert_eq!(res.eta_epoch_seg, Some(AHORA + 7200));
    }

    #[test]
    fn r4_borde_exactamente_10_kmh_usa_velocidad_operativa_60() {
        // 48_000 m * 1.25 = 60 km; v = 10.0 <= 10 => usa 60 km/h => 3600 s
        let res_10 = calcular_eta(EntradaEta {
            metros_restantes: Some(48_000.0),
            metros_totales: Some(100_000.0),
            velocidad_kmh: Some(10.0),
            antiguedad_seg: Some(10),
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(res_10.eta_epoch_seg, Some(AHORA + 3600));
        assert_eq!(res_10.detenido, Some(false));

        // 10.1 > 10 => usa 10.1 km/h: 60 km entre 10.1 km/h = 21 386.13 s
        let res_10_1 = calcular_eta(EntradaEta {
            metros_restantes: Some(48_000.0),
            metros_totales: Some(100_000.0),
            velocidad_kmh: Some(10.1),
            antiguedad_seg: Some(10),
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(res_10_1.eta_epoch_seg, Some(AHORA + 21_386));
    }

    #[test]
    fn r4_redondeo_con_medios_hacia_arriba() {
        // 1 000 m x 1.25 = 1.25 km -> 12.5 decimales -> 13 -> 1.3 km.
        // Avance: 60 000 de 160 000 m -> 1 - 0.375 = 0.625 -> 62.5 % -> 63 %.
        let res = calcular_eta(EntradaEta {
            metros_restantes: Some(1_000.0),
            metros_totales: Some(160_000.0),
            velocidad_kmh: Some(60.0),
            antiguedad_seg: Some(10),
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(res.km_restantes, Some(1.3));

        let res_avance = calcular_eta(EntradaEta {
            metros_restantes: Some(60_000.0),
            metros_totales: Some(160_000.0),
            velocidad_kmh: Some(60.0),
            antiguedad_seg: Some(10),
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(res_avance.avance_pct, Some(63));
    }

    #[test]
    fn r4_borde_detenido_exactamente_2_kmh() {
        let res_2 = calcular_eta(EntradaEta {
            metros_restantes: Some(10_000.0),
            metros_totales: Some(20_000.0),
            velocidad_kmh: Some(2.0),
            antiguedad_seg: Some(120),
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(res_2.detenido, Some(true));

        let res_2_1 = calcular_eta(EntradaEta {
            metros_restantes: Some(10_000.0),
            metros_totales: Some(20_000.0),
            velocidad_kmh: Some(2.1),
            antiguedad_seg: Some(120),
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(res_2_1.detenido, Some(false));
    }

    #[test]
    fn r4_borde_antiguedad_exactamente_30_minutos_y_mas_de_30() {
        let res_30 = calcular_eta(EntradaEta {
            metros_restantes: Some(48_000.0),
            metros_totales: Some(100_000.0),
            velocidad_kmh: Some(1.0),
            antiguedad_seg: Some(1800),
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(res_30.detenido, Some(true));
        assert_eq!(res_30.eta_epoch_seg, Some(AHORA + 3600));

        let res_31 = calcular_eta(EntradaEta {
            metros_restantes: Some(48_000.0),
            metros_totales: Some(100_000.0),
            velocidad_kmh: Some(1.0),
            antiguedad_seg: Some(1801),
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(res_31.detenido, None);
        assert_eq!(res_31.eta_epoch_seg, None);
    }

    #[test]
    fn r4_total_cero_restante_mayor_que_total_sin_coords_y_no_finitos() {
        let sin_pos = calcular_eta(EntradaEta {
            metros_restantes: Some(10_000.0),
            metros_totales: Some(50_000.0),
            velocidad_kmh: Some(60.0),
            antiguedad_seg: None,
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(
            sin_pos,
            ResultadoEta {
                km_restantes: None,
                avance_pct: None,
                detenido: None,
                eta_epoch_seg: None,
            }
        );

        let total_cero = calcular_eta(EntradaEta {
            metros_restantes: Some(10_000.0),
            metros_totales: Some(0.0),
            velocidad_kmh: Some(60.0),
            antiguedad_seg: Some(10),
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(total_cero.avance_pct, None);
        assert_eq!(total_cero.km_restantes, Some(12.5));

        let restante_mayor = calcular_eta(EntradaEta {
            metros_restantes: Some(150_000.0),
            metros_totales: Some(100_000.0),
            velocidad_kmh: Some(60.0),
            antiguedad_seg: Some(10),
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(restante_mayor.avance_pct, Some(0));

        let no_finitos = calcular_eta(EntradaEta {
            metros_restantes: Some(f64::NAN),
            metros_totales: Some(f64::INFINITY),
            velocidad_kmh: Some(f64::NEG_INFINITY),
            antiguedad_seg: Some(10),
            ahora_epoch_seg: AHORA,
        });
        assert_eq!(
            no_finitos,
            ResultadoEta {
                km_restantes: None,
                avance_pct: None,
                detenido: None,
                eta_epoch_seg: None,
            }
        );
    }
}
