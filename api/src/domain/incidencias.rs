//! Identidad y estados de una incidencia. La anulación es independiente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origen {
    Viaje,
    Seguimiento,
}

impl Origen {
    pub fn leer(valor: &str) -> Option<Self> {
        match valor {
            "viaje" => Some(Self::Viaje),
            "seguimiento" => Some(Self::Seguimiento),
            _ => None,
        }
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Viaje => "viaje",
            Self::Seguimiento => "seguimiento",
        }
    }
}

pub fn permite_avance(actual: &str, siguiente: &str) -> bool {
    matches!(
        (actual, siguiente),
        ("abierta", "en_seguimiento") | ("en_seguimiento", "resuelta")
    )
}
