//! Reglas de la conversación de un viaje y del aviso al operador por WhatsApp
//! (mensajes-viaje, R2, R3, R6 y R7).

/// Caracteres de un mensaje, sin contar los espacios de los lados (R3).
pub const MENSAJE_MAXIMO: usize = 2000;
/// Caracteres de un aviso al operador (R6).
pub const AVISO_MAXIMO: usize = 1000;
/// Mensajes de una lectura (R2). Más atrás se llega con `antes_de`.
pub const LIMITE_MAXIMO: i64 = 100;
pub const LIMITE_POR_OMISION: i64 = 50;

/// El enlace que abre WhatsApp con el texto ya escrito (R6). `telefono` son los
/// dígitos que guardó el aviso.
pub fn enlace_de_whatsapp(telefono: &str, mensaje: &str) -> String {
    format!("https://wa.me/{telefono}?text={mensaje}")
}
