//! DOMAIN: paginación por número de página de los listados de lectura
//! (specs/migracion-lectura-viajes, R9). Sin cursor: ver design,
//! «Alternativas descartadas».

/// `limite` por omisión.
pub const LIMITE_POR_OMISION: i64 = 50;
/// `limite` máximo: acota el trabajo de una petición.
pub const LIMITE_MAXIMO: i64 = 500;
/// `pagina` máxima: acota el costo del desplazamiento.
pub const PAGINA_MAXIMA: i64 = 10_000;

/// Una página ya validada: `limite` de 1 a 500 y `pagina` de 1 a 10 000.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paginacion {
    pub limite: i64,
    pub pagina: i64,
}

impl Default for Paginacion {
    fn default() -> Self {
        Self {
            limite: LIMITE_POR_OMISION,
            pagina: 1,
        }
    }
}

impl Paginacion {
    /// Filas que se saltan: `(pagina − 1) × limite`.
    pub fn desplazamiento(self) -> i64 {
        (self.pagina - 1) * self.limite
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r9_la_pagina_n_empieza_despues_de_las_anteriores() {
        assert_eq!(Paginacion::default().desplazamiento(), 0);
        let tercera = Paginacion {
            limite: 2,
            pagina: 3,
        };
        assert_eq!(tercera.desplazamiento(), 4);
        let ultima = Paginacion {
            limite: LIMITE_MAXIMO,
            pagina: PAGINA_MAXIMA,
        };
        assert_eq!(ultima.desplazamiento(), 4_999_500);
    }
}
