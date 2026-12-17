//! Reglas del enlace público de un viaje (enlace-publico-seguimiento, R1, R3 y
//! R5): cuánto vale, qué muestra y cómo es su token.

use std::fmt;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::rand::{SecureRandom, SystemRandom};
use sha2::{Digest, Sha256};

/// Cuánto vale un enlace desde que se creó. En horas exactas: un día de
/// calendario puede tener 23 o 25.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vigencia {
    UnDia,
    SieteDias,
    TreintaDias,
}

impl Vigencia {
    pub fn leer(texto: &str) -> Option<Self> {
        match texto {
            "24h" => Some(Self::UnDia),
            "7d" => Some(Self::SieteDias),
            "30d" => Some(Self::TreintaDias),
            _ => None,
        }
    }

    pub fn como_texto(self) -> &'static str {
        match self {
            Self::UnDia => "24h",
            Self::SieteDias => "7d",
            Self::TreintaDias => "30d",
        }
    }

    pub fn horas(self) -> i32 {
        match self {
            Self::UnDia => 24,
            Self::SieteDias => 7 * 24,
            Self::TreintaDias => 30 * 24,
        }
    }
}

/// Un enlace por crear. El operador nace apagado: es un dato personal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnlaceNuevo {
    pub mostrar_mapa: bool,
    pub mostrar_horarios: bool,
    pub mostrar_operador: bool,
    pub vigencia: Vigencia,
}

impl Default for EnlaceNuevo {
    fn default() -> Self {
        Self {
            mostrar_mapa: true,
            mostrar_horarios: true,
            mostrar_operador: false,
            vigencia: Vigencia::UnDia,
        }
    }
}

/// Lo que cambia en un enlace. `None` conserva el valor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CambioDeEnlace {
    pub mostrar_mapa: Option<bool>,
    pub mostrar_horarios: Option<bool>,
    pub mostrar_operador: Option<bool>,
    pub vigencia: Option<Vigencia>,
}

/// El secreto de la URL: 32 bytes aleatorios en base64url sin relleno, 43
/// caracteres. Quien lo tiene ve el viaje, así que `Debug` no lo muestra.
pub struct Token(String);

impl Token {
    /// `None` si el sistema no da bytes aleatorios.
    pub fn nuevo() -> Option<Self> {
        let mut bytes = [0_u8; 32];
        SystemRandom::new().fill(&mut bytes).ok()?;
        Some(Self(URL_SAFE_NO_PAD.encode(bytes)))
    }

    pub fn como_texto(&self) -> &str {
        &self.0
    }

    /// sha256 en hexadecimal del texto del token: lo que busca la ruta pública.
    pub fn huella(&self) -> String {
        Sha256::digest(self.0.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(…)")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod pruebas {
    use super::*;

    #[test]
    fn r5_solo_hay_tres_vigencias_en_horas_exactas() {
        for (texto, horas) in [("24h", 24), ("7d", 168), ("30d", 720)] {
            let vigencia = Vigencia::leer(texto).unwrap();
            assert_eq!(vigencia.horas(), horas);
            assert_eq!(vigencia.como_texto(), texto);
        }
        for texto in ["", "1d", "24H", " 24h", "90d", "0h"] {
            assert_eq!(Vigencia::leer(texto), None, "{texto}");
        }
    }

    #[test]
    fn r1_el_token_tiene_32_bytes_es_distinto_cada_vez_y_no_sale_en_debug() {
        let (a, b) = (Token::nuevo().unwrap(), Token::nuevo().unwrap());
        assert_ne!(a.como_texto(), b.como_texto());
        assert_eq!(a.como_texto().len(), 43);
        assert_eq!(URL_SAFE_NO_PAD.decode(a.como_texto()).unwrap().len(), 32);
        assert_eq!(format!("{a:?}"), "Token(…)");
    }

    #[test]
    fn r1_la_huella_es_el_sha256_del_texto_del_token() {
        assert_eq!(
            Token("abc".to_owned()).huella(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
