//! DOMAIN: fechas de calendario (`AAAA-MM-DD`) de los filtros de las rutas
//! de lectura (specs/migracion-lectura-viajes, R2).
//!
//! Solo la fecha, sin hora ni zona: «hoy» y los instantes los calcula
//! PostgreSQL con su base de zonas horarias (design, «Transacción de lectura
//! y zona horaria»).

use std::fmt;

/// Una fecha que existe, del año 0001 al 9999.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fecha {
    anio: u16,
    mes: u8,
    dia: u8,
}

impl Fecha {
    /// `AAAA-MM-DD` exacto (con ceros a la izquierda) de un día que existe.
    pub fn desde_texto(texto: &str) -> Option<Self> {
        let bytes = texto.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return None;
        }
        let numero = |desde: usize, hasta: usize| -> Option<u16> {
            let parte = texto.get(desde..hasta)?;
            if !parte.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            parte.parse().ok()
        };
        let anio = numero(0, 4)?;
        let mes = u8::try_from(numero(5, 7)?).ok()?;
        let dia = u8::try_from(numero(8, 10)?).ok()?;
        if anio == 0 || !(1..=12).contains(&mes) || dia == 0 || dia > dias_del_mes(anio, mes) {
            return None;
        }
        Some(Self { anio, mes, dia })
    }
}

fn es_bisiesto(anio: u16) -> bool {
    (anio.is_multiple_of(4) && !anio.is_multiple_of(100)) || anio.is_multiple_of(400)
}

fn dias_del_mes(anio: u16, mes: u8) -> u8 {
    match mes {
        2 if es_bisiesto(anio) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl fmt::Display for Fecha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.anio, self.mes, self.dia)
    }
}

#[cfg(test)]
mod pruebas {
    use super::Fecha;

    #[test]
    fn r2_acepta_solo_dias_que_existen_en_aaaa_mm_dd() {
        for valida in [
            "2026-12-11",
            "2024-02-29",
            "2000-02-29",
            "0001-01-01",
            "9999-12-31",
        ] {
            let fecha = Fecha::desde_texto(valida).unwrap_or_else(|| panic!("{valida}"));
            assert_eq!(fecha.to_string(), valida);
        }
        for invalida in [
            "2026-02-30",
            "2025-02-29",
            "1900-02-29",
            "2026-13-01",
            "2026-00-10",
            "2026-04-31",
            "0000-01-01",
            "2026-12-1",
            "11/12/2026",
            "2026-12-11T00:00:00",
            "+026-12-11",
            "2026-1a-11",
            "",
        ] {
            assert_eq!(Fecha::desde_texto(invalida), None, "{invalida}");
        }
    }

    #[test]
    fn r2_las_fechas_se_ordenan_por_dia() {
        let antes = Fecha::desde_texto("2026-12-11");
        let despues = Fecha::desde_texto("2027-01-01");
        assert!(antes < despues);
    }
}
