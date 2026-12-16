//! Regla de frescura de la copia de MariaDB. El corte desactiva el límite.
pub const UMBRAL_ATRASO: f64 = 15.0 * 60.0;

pub fn esta_atrasado(encendida: bool, ultimo: Option<f64>, ahora: f64) -> bool {
    !encendida && ultimo.is_none_or(|marca| ahora - marca > UMBRAL_ATRASO)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Aviso {
    Atraso(Option<u64>),
    Recuperada,
}

#[derive(Default)]
pub struct VigiaAtraso {
    ultimo_aviso: Option<f64>,
}

impl VigiaAtraso {
    pub fn evaluar(&mut self, encendida: bool, ultimo: Option<f64>, ahora: f64) -> Option<Aviso> {
        if encendida {
            self.ultimo_aviso = None;
            return None;
        }
        if !esta_atrasado(encendida, ultimo, ahora) {
            return self.ultimo_aviso.take().map(|_| Aviso::Recuperada);
        }
        if self.ultimo_aviso.is_some_and(|aviso| ahora - aviso < 3600.) {
            return None;
        }
        self.ultimo_aviso = Some(ahora);
        Some(Aviso::Atraso(
            ultimo.map(|marca| ((ahora - marca) / 60.) as u64),
        ))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn r21_atraso_inicial_recordatorio_recuperacion_y_corte() {
        let mut vigia = VigiaAtraso::default();
        assert_eq!(vigia.evaluar(false, None, 0.), Some(Aviso::Atraso(None)));
        assert_eq!(vigia.evaluar(false, None, 3599.), None);
        assert_eq!(
            vigia.evaluar(false, Some(1.), 3600.),
            Some(Aviso::Atraso(Some(59)))
        );
        assert_eq!(
            vigia.evaluar(false, Some(2701.), 3601.),
            Some(Aviso::Recuperada)
        );
        assert_eq!(
            vigia.evaluar(false, Some(2701.), 3602.),
            Some(Aviso::Atraso(Some(15)))
        );
        assert_eq!(vigia.evaluar(true, None, 8000.), None);
        assert_eq!(vigia.evaluar(false, None, 8001.), Some(Aviso::Atraso(None)));
    }
}
