//! Reglas de las fichas de cliente y de cuenta (migracion-administracion,
//! R15) y los cambios que la web puede pedir. Lo que depende de otras filas
//! (repetidos, último admin, cliente activo) se decide en la base.

use super::roles::Rol;

const NOMBRE_MAXIMO: usize = 150;
const CORREO_MAXIMO: usize = 190;

/// Un nombre recortado, en un renglón y dentro del largo de su columna.
pub fn nombre(texto: &str) -> Option<String> {
    let texto = texto.trim();
    let valido = !texto.is_empty()
        && texto.chars().count() <= NOMBRE_MAXIMO
        && !texto.chars().any(char::is_control);
    valido.then(|| texto.to_owned())
}

/// Un correo recortado y en minúsculas: ASCII, una sola arroba y un dominio
/// con punto, como pedía `FILTER_VALIDATE_EMAIL` en el PHP.
pub fn correo(texto: &str) -> Option<String> {
    let texto = texto.trim().to_ascii_lowercase();
    let (buzon, dominio) = texto.split_once('@')?;
    let buzon_valido = buzon.len() <= 64
        && buzon.split('.').all(|parte| {
            !parte.is_empty()
                && parte
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+/=?^_`{|}~-".contains(&b))
        });
    let dominio_valido = dominio.contains('.')
        && dominio.split('.').all(|parte| {
            !parte.is_empty()
                && parte.len() <= 63
                && !parte.starts_with('-')
                && !parte.ends_with('-')
                && parte
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        });
    (texto.len() <= CORREO_MAXIMO && buzon_valido && dominio_valido).then_some(texto)
}

/// Lo que cambia en un cliente: una cosa a la vez (R6, R13).
#[derive(Debug, PartialEq, Eq)]
pub enum CambioDeCliente {
    Nombre(String),
    Activo(bool),
}

/// Una cuenta por crear (R7). `clientes` va vacío para `monitorista`.
#[derive(Debug, PartialEq, Eq)]
pub struct CuentaNueva {
    pub nombre: String,
    pub correo: String,
    pub rol: Rol,
    pub clientes: Vec<i64>,
}

/// Lo que cambia en una cuenta: su ficha o su estado (R9, R12).
#[derive(Debug, PartialEq, Eq)]
pub enum CambioDeCuenta {
    Ficha {
        nombre: Option<String>,
        rol: Option<Rol>,
    },
    Activo(bool),
}

/// El cliente del alta combinada (R10).
#[derive(Debug, PartialEq, Eq)]
pub enum ClienteDelAlta {
    Existente(i64),
    Nuevo(String),
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r15_un_nombre_va_recortado_en_un_renglon_y_hasta_150_caracteres() {
        assert_eq!(nombre("  Logística Bajío "), Some("Logística Bajío".into()));
        assert_eq!(nombre(&"ñ".repeat(150)), Some("ñ".repeat(150)));
        for malo in ["", "   ", "\u{a0}", "dos\nrenglones", "\u{1b}[31mrojo"] {
            assert_eq!(nombre(malo), None, "{malo:?}");
        }
        assert_eq!(nombre(&"a".repeat(151)), None);
    }

    #[test]
    fn r15_un_correo_se_normaliza_y_se_valida_sin_pasar_de_190() {
        assert_eq!(
            correo(" Nueva.Cuenta+1@Bitacora.local "),
            Some("nueva.cuenta+1@bitacora.local".into())
        );
        for malo in [
            "",
            "sin-arroba",
            "@dominio.mx",
            "a@",
            "a@dominio",
            "a@b@c.mx",
            "a b@c.mx",
            "a..b@c.mx",
            ".a@c.mx",
            "a@-c.mx",
            "a@c..mx",
            "ñandú@c.mx",
            "a@c.mx\nBcc: x@y.mx",
            "<a@c.mx>",
        ] {
            assert_eq!(correo(malo), None, "{malo:?}");
        }
        let dominio = format!("{}.{}.mx", "d".repeat(63), "e".repeat(56));
        assert_eq!(dominio.len(), 123);
        assert!(correo(&format!("{}@{dominio}", "a".repeat(64))).is_some());
        let largo = format!("{}.{}.mx", "d".repeat(63), "e".repeat(60));
        assert!(correo(&format!("{}@{largo}", "a".repeat(64))).is_none());
    }
}
