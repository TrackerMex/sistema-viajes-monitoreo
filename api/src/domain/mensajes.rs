//! Reglas de la conversación de un viaje y del aviso al operador por WhatsApp
//! (mensajes-viaje, R2, R3, R6 y R7).

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

/// Caracteres de un mensaje, sin contar los espacios de los lados (R3).
pub const MENSAJE_MAXIMO: usize = 2000;
/// Caracteres de un aviso al operador (R6).
pub const AVISO_MAXIMO: usize = 1000;
/// Mensajes de una lectura (R2). Más atrás se llega con `antes_de`.
pub const LIMITE_MAXIMO: i64 = 100;
pub const LIMITE_POR_OMISION: i64 = 50;

/// `texto` sin los espacios de los lados, si tiene de 1 a `maximo` caracteres.
/// PostgreSQL no guarda el carácter nulo.
pub fn texto_valido(texto: &str, maximo: usize) -> Option<&str> {
    let texto = texto.trim();
    let cabe = (1..=maximo).contains(&texto.chars().count());
    (cabe && !texto.contains('\0')).then_some(texto)
}

/// Los teléfonos a los que se avisa (R6): los del operador asignado y, solo si
/// no hay operador o no tiene ninguno, los de la unidad. Un teléfono del
/// operador que está pero no sirve no pasa al respaldo: quien avisa tiene que
/// enterarse de que esa ficha está mal.
pub fn telefonos_para_avisar<'a>(
    del_operador: Option<&'a str>,
    de_la_unidad: Option<&'a str>,
) -> Option<&'a str> {
    let con_algo = |telefonos: &&str| !telefonos.trim().is_empty();
    del_operador
        .filter(con_algo)
        .or_else(|| de_la_unidad.filter(con_algo))
}

/// Prefijos con los que se marcaba dentro de México hasta 2019. Los datos
/// heredados los traen y ya no se marcan.
const PREFIJOS_VIEJOS: [&str; 3] = ["044", "045", "01"];

/// Los dígitos para `wa.me` del primer número de una lista separada por comas o
/// diagonales, o `None` si no es un número completo.
///
/// - El número termina en la primera letra: una extensión (`ext. 12`) no se le
///   pega.
/// - Uno de México queda en `52` y sus 10 dígitos, también si trae un prefijo
///   viejo (`044`, `045`, `01` o el `1` de `+52 1`).
/// - Sin `+` solo se reconocen los de México. Un número de 11 dígitos que
///   empieza con 1 sin `+` no se toma como de Estados Unidos/Canadá (R6
///   enmendado): `1 477…` o `Cel 1: 477…` abriría el chat de otra persona.
///   Cualquier otro largo puede ser una extensión pegada y no se adivina.
/// - Con `+`, el número ya trae su código de país: de 10 a 15 dígitos.
pub fn telefono_de_whatsapp(telefonos: &str) -> Option<String> {
    let numero = telefonos
        .split([',', '/'])
        .find(|numero| !numero.trim().is_empty())?
        .trim_start_matches(|c: char| !c.is_ascii_digit() && c != '+');
    let con_codigo = numero.starts_with('+');
    let digitos: String = numero
        .chars()
        .take_while(|c| !c.is_alphabetic())
        .filter(char::is_ascii_digit)
        .collect();
    // Ninguna clave LADA empieza con 0 ni con 1.
    let de_mexico = |nacional: &str| {
        (nacional.len() == 10 && !nacional.starts_with(['0', '1'])).then(|| format!("52{nacional}"))
    };
    if !con_codigo {
        let sin_prefijo = PREFIJOS_VIEJOS
            .iter()
            .find_map(|prefijo| digitos.strip_prefix(prefijo))
            .unwrap_or(&digitos);
        if let Some(numero) = de_mexico(sin_prefijo) {
            return Some(numero);
        }
    }
    if let Some(nacional) = digitos.strip_prefix("52") {
        let sin_prefijo = if nacional.len() == 11 {
            nacional.strip_prefix('1')?
        } else {
            nacional
        };
        return de_mexico(sin_prefijo);
    }
    let completo = if digitos.starts_with('1') {
        con_codigo && digitos.len() == 11
    } else {
        con_codigo && (10..=15).contains(&digitos.len()) && !digitos.starts_with('0')
    };
    completo.then_some(digitos)
}

/// Todo menos lo que una URL admite sin codificar (RFC 3986, «unreserved»).
const EN_LA_CONSULTA: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// El enlace que abre WhatsApp con el texto ya escrito (R6). `telefono` son los
/// dígitos que guardó el aviso.
pub fn enlace_de_whatsapp(telefono: &str, mensaje: &str) -> String {
    format!(
        "https://wa.me/{telefono}?text={}",
        utf8_percent_encode(mensaje, EN_LA_CONSULTA)
    )
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r3_r6_el_tope_cuenta_caracteres_sin_los_espacios_de_los_lados() {
        assert_eq!(texto_valido("  hola\n", 4), Some("hola"));
        assert_eq!(texto_valido("ñññ", 3), Some("ñññ"));
        assert_eq!(texto_valido("ññññ", 3), None);
        assert_eq!(texto_valido(" \n\t", 3), None);
        assert_eq!(texto_valido("a\0b", 3), None);
    }

    #[test]
    fn r6_la_unidad_es_respaldo_solo_si_el_operador_no_tiene_telefono() {
        assert_eq!(telefonos_para_avisar(Some("1"), Some("2")), Some("1"));
        assert_eq!(telefonos_para_avisar(Some("no"), Some("2")), Some("no"));
        assert_eq!(telefonos_para_avisar(Some("  "), Some("2")), Some("2"));
        assert_eq!(telefonos_para_avisar(None, Some("2")), Some("2"));
        assert_eq!(telefonos_para_avisar(None, Some(" ")), None);
        assert_eq!(telefonos_para_avisar(None, None), None);
    }

    #[test]
    fn r6_toma_el_primer_numero_y_le_pone_el_codigo_de_mexico() {
        for (telefonos, digitos) in [
            ("4771234567", "524771234567"),
            ("(477) 123-45 67", "524771234567"),
            ("477 123 4567, 55 1111 2222", "524771234567"),
            ("477 123 4567 / 55 1111 2222", "524771234567"),
            (" , 477.123.4567", "524771234567"),
            ("Cel. 477 123 4567", "524771234567"),
            ("477 123 4567 ext. 12", "524771234567"),
            ("477 123 4567 (Juan)", "524771234567"),
            ("+52 477 123 4567", "524771234567"),
            ("52 477 123 4567", "524771234567"),
            // Prefijos viejos: después quedan los mismos 10 dígitos.
            ("+52 1 477 123 4567", "524771234567"),
            ("521 477 123 4567", "524771234567"),
            ("044 477 123 4567", "524771234567"),
            ("045 (477) 123-4567", "524771234567"),
            ("01 477 123 4567", "524771234567"),
            // Con `+`, los 10 dígitos ya incluyen su código de país.
            ("+47 1234 5678", "4712345678"),
            ("+1 956 123 4567", "19561234567"),
            ("+234567890123456", "234567890123456"),
        ] {
            assert_eq!(
                telefono_de_whatsapp(telefonos).as_deref(),
                Some(digitos),
                "{telefonos}"
            );
        }
    }

    #[test]
    fn r6_un_numero_que_no_sirve_no_se_completa_ni_se_cambia_por_otro() {
        for telefonos in [
            "",
            " , / ",
            "sin teléfono",
            "123 4567",
            "477 123 456, 477 123 4567",
            "+2345678901234567",
            "0123456789",
            "1234567890",
            "00 52 477 123 4567",
            "+044 477 123 4567",
            // Un prefijo viejo vale solo con 10 dígitos detrás.
            "044 477 123 456",
            "01 477 123 4567 8",
            "01 077 123 4567",
            "+52 1 477 123 456",
            "+52 477 123 456",
            // Una extensión pegada solo con dígitos no se adivina.
            "477 123 4567 12",
            "477 123 4567 8",
            "52 477 123 4567 12",
            "+52 477 123 4567 12",
            "1 956 123 4567 89",
            // Sin `+`, un número de otro país no se distingue de eso.
            "47 1234 5678 90",
            // Once dígitos desde 1 sin `+` serían de EE. UU./Canadá (R6 enmendado):
            // sin el código explícito abrirían el chat de otra persona.
            "14771234567",
            "1 477 123 4567",
            "Cel 1: 477 123 4567",
            "1 956 123 4567",
            "pendiente / 4771234567",
        ] {
            assert_eq!(telefono_de_whatsapp(telefonos), None, "{telefonos}");
        }
    }

    #[test]
    fn r6_el_texto_viaja_entero_en_la_url() {
        assert_eq!(
            enlace_de_whatsapp("524771234567", "Ángel 🚚: a&b #1 100% +5\nfin-.~_"),
            "https://wa.me/524771234567?text=%C3%81ngel%20%F0%9F%9A%9A%3A%20a%26b%20%231%20100%25\
             %20%2B5%0Afin-.~_"
        );
    }
}
