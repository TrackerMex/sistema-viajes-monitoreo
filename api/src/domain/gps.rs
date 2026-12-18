//! DOMAIN: reportes GPS de las unidades (mapa-en-vivo, R2): qué trae un
//! reporte, cuándo se acepta y de dónde puede venir.
//!
//! Función pura sin I/O: valida rangos y finitos, recorta el identificador
//! y acota el instante (hasta 5 minutos en el futuro y 30 días atrás,
//! contra el «ahora» del servidor que pasa quien llama).

/// Un reporte tal como llega, sin validar.
#[derive(Debug, Clone, PartialEq)]
pub struct ReporteGpsCrudo {
    pub economico_o_equipo: String,
    pub lat: f64,
    pub lng: f64,
    pub velocidad: f64,
    pub rumbo: f64,
    /// RFC 3339 con desfase, como `"2026-12-16T14:28:00-06:00"`.
    pub ts: String,
}

/// Un reporte GPS ya validado, listo para registrar.
#[derive(Debug, Clone, PartialEq)]
pub struct ReporteGps {
    /// El económico o equipo, sin espacios alrededor.
    pub identificador: String,
    pub lat: f64,
    pub lng: f64,
    /// Kilómetros por hora.
    pub velocidad: f64,
    /// Grados desde el norte, de 0 a 360.
    pub rumbo: f64,
    /// Segundos Unix del instante del reporte.
    pub ts_segundos: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorReporteGps {
    Identificador,
    Latitud,
    Longitud,
    Velocidad,
    Rumbo,
    Instante,
}

impl ErrorReporteGps {
    /// El parámetro y la regla para el error 400, sin repetir el valor.
    pub fn parametro_y_regla(self) -> (&'static str, &'static str) {
        match self {
            Self::Identificador => ("economico_o_equipo", "es obligatorio"),
            Self::Latitud => ("lat", "debe estar entre -90 y 90"),
            Self::Longitud => ("lng", "debe estar entre -180 y 180"),
            Self::Velocidad => ("velocidad", "debe ser finita y mayor o igual a 0"),
            Self::Rumbo => ("rumbo", "debe estar entre 0 y 360"),
            Self::Instante => (
                "ts",
                "debe ser un instante RFC 3339 válido, hasta 5 minutos en el futuro y 30 días atrás",
            ),
        }
    }
}

/// Cinco minutos en el futuro y treinta días atrás: la ventana del instante.
pub const FUTURO_PERMITIDO_SEG: i64 = 5 * 60;
pub const ANTIGUEDAD_PERMITIDA_SEG: i64 = 30 * 24 * 3_600;

impl ReporteGps {
    pub fn validar(crudo: ReporteGpsCrudo, ahora_seg: i64) -> Result<Self, ErrorReporteGps> {
        let identificador = crudo.economico_o_equipo.trim().to_owned();
        if identificador.is_empty() {
            return Err(ErrorReporteGps::Identificador);
        }
        if !crudo.lat.is_finite() || !(-90.0..=90.0).contains(&crudo.lat) {
            return Err(ErrorReporteGps::Latitud);
        }
        if !crudo.lng.is_finite() || !(-180.0..=180.0).contains(&crudo.lng) {
            return Err(ErrorReporteGps::Longitud);
        }
        // (0, 0) es el centinela de «sin lectura» de muchos equipos GPS:
        // el ecuador o el meridiano por separado sí son lugares reales.
        if crudo.lat == 0.0 && crudo.lng == 0.0 {
            return Err(ErrorReporteGps::Latitud);
        }
        if !crudo.velocidad.is_finite() || crudo.velocidad < 0.0 {
            return Err(ErrorReporteGps::Velocidad);
        }
        if !crudo.rumbo.is_finite() || !(0.0..=360.0).contains(&crudo.rumbo) {
            return Err(ErrorReporteGps::Rumbo);
        }
        let Some(ts_segundos) = segundos_de_rfc3339(&crudo.ts) else {
            return Err(ErrorReporteGps::Instante);
        };
        if ts_segundos > ahora_seg + FUTURO_PERMITIDO_SEG
            || ts_segundos < ahora_seg - ANTIGUEDAD_PERMITIDA_SEG
        {
            return Err(ErrorReporteGps::Instante);
        }
        Ok(Self {
            identificador,
            lat: crudo.lat,
            lng: crudo.lng,
            velocidad: crudo.velocidad,
            rumbo: crudo.rumbo,
            ts_segundos,
        })
    }
}

/// Días desde 1970-01-01 para una fecha civil (algoritmo de Hinnant).
fn dias_desde_civil(anio: i64, mes: u32, dia: u32) -> i64 {
    let y = if mes <= 2 { anio - 1 } else { anio };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if mes > 2 { mes - 3 } else { mes + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + dia as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `AAAA-MM-DDTHH:MM:SS` con `Z` o desfase `±HH:MM` a segundos Unix.
/// La forma la exige `estados::instante_valido`; aquí solo se convierte.
pub fn segundos_de_rfc3339(texto: &str) -> Option<i64> {
    if !crate::domain::estados::instante_valido(texto) {
        return None;
    }
    let dos = |desde: usize| texto[desde..desde + 2].parse::<i64>().ok();
    let anio: i64 = texto[0..4].parse().ok()?;
    let mes: u32 = texto[5..7].parse().ok()?;
    let dia: u32 = texto[8..10].parse().ok()?;
    let dias = dias_desde_civil(anio, mes, dia);
    let hora = dos(11)?;
    let minuto = dos(14)?;
    let segundo = dos(17)?;
    let desfase = if texto.ends_with('Z') {
        0
    } else {
        let signo: i64 = if texto.as_bytes()[19] == b'-' { -1 } else { 1 };
        signo * (dos(20)? * 3_600 + dos(23)? * 60)
    };
    Some(dias * 86_400 + hora * 3_600 + minuto * 60 + segundo - desfase)
}

#[cfg(test)]
mod pruebas {
    #![allow(clippy::unwrap_used)]

    use super::*;

    const AHORA: i64 = 1_700_000_000; // 2023-11-14T22:13:20Z

    fn crudo(ts: &str) -> ReporteGpsCrudo {
        ReporteGpsCrudo {
            economico_o_equipo: "  TN-101  ".to_owned(),
            lat: 21.1167,
            lng: -101.6833,
            velocidad: 50.0,
            rumbo: 90.0,
            ts: ts.to_owned(),
        }
    }

    #[test]
    fn r2_reporte_valido_recorta_el_identificador_y_convierte_el_instante() {
        // AHORA en Ciudad de México (-06:00) es 16:13:20 local.
        let reporte = ReporteGps::validar(crudo("2023-11-14T16:13:20-06:00"), AHORA).unwrap();
        assert_eq!(reporte.identificador, "TN-101");
        assert_eq!(reporte.ts_segundos, AHORA);
        // El mismo instante en Z y con desfase +02:00 convierten igual.
        assert_eq!(
            ReporteGps::validar(crudo("2023-11-14T22:13:20Z"), AHORA)
                .unwrap()
                .ts_segundos,
            AHORA
        );
        assert_eq!(
            ReporteGps::validar(crudo("2023-11-15T00:13:20+02:00"), AHORA)
                .unwrap()
                .ts_segundos,
            AHORA
        );
    }

    #[test]
    fn r2_bordes_de_coordenadas_velocidad_y_rumbo() {
        let mut en_el_borde = crudo("2023-11-14T16:13:20-06:00");
        en_el_borde.lat = 90.0;
        en_el_borde.lng = -180.0;
        en_el_borde.velocidad = 0.0;
        en_el_borde.rumbo = 360.0;
        assert!(ReporteGps::validar(en_el_borde, AHORA).is_ok());

        for (campo, valor) in [
            ("lat", 90.0001),
            ("lat", f64::NAN),
            ("lng", 180.0001),
            ("lng", f64::NEG_INFINITY),
            ("velocidad", -0.1),
        ] {
            let mut malo = crudo("2023-11-14T16:13:20-06:00");
            match campo {
                "lat" => malo.lat = valor,
                "lng" => malo.lng = valor,
                _ => malo.velocidad = valor,
            }
            assert!(ReporteGps::validar(malo, AHORA).is_err(), "{campo}={valor}");
        }
        let mut malo = crudo("2023-11-14T16:13:20-06:00");
        malo.rumbo = 360.1;
        assert_eq!(
            ReporteGps::validar(malo, AHORA),
            Err(ErrorReporteGps::Rumbo)
        );
        let mut vacio = crudo("2023-11-14T16:13:20-06:00");
        vacio.economico_o_equipo = "   ".to_owned();
        assert_eq!(
            ReporteGps::validar(vacio, AHORA),
            Err(ErrorReporteGps::Identificador)
        );
    }

    #[test]
    fn r2_bordes_del_instante() {
        // +5 minutos exactos entran; un segundo mas, no.
        assert!(ReporteGps::validar(crudo("2023-11-14T16:18:20-06:00"), AHORA).is_ok());
        assert_eq!(
            ReporteGps::validar(crudo("2023-11-14T16:18:21-06:00"), AHORA),
            Err(ErrorReporteGps::Instante)
        );
        // -30 dias exactos entran (2023-10-15T16:13:20-06:00).
        assert!(ReporteGps::validar(crudo("2023-10-15T16:13:20-06:00"), AHORA).is_ok());
        assert_eq!(
            ReporteGps::validar(crudo("2023-10-15T16:13:19-06:00"), AHORA),
            Err(ErrorReporteGps::Instante)
        );
        assert_eq!(
            ReporteGps::validar(crudo("ayer"), AHORA),
            Err(ErrorReporteGps::Instante)
        );
    }
}
