//! El hash de contraseña que viaja a Clerk (migracion-auth-roles, R21).
//! Funciones puras.

use sha2::{Digest, Sha256};

/// Alfabeto de la sal y el hash de bcrypt.
fn es_de_bcrypt(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'.' || c == b'/'
}

/// El `password_digest` para Clerk: un bcrypt `$2y$`, `$2a$` o `$2b$` con
/// coste de 04 a 15 y 53 caracteres de sal y hash. `$2y$` (el del PHP) se
/// envía como `$2b$`, el mismo algoritmo. `None` si no cumple.
pub fn digest_bcrypt(hash: &str) -> Option<String> {
    let bytes = hash.as_bytes();
    let [b'$', b'2', version, b'$', d1, d2, b'$', resto @ ..] = bytes else {
        return None;
    };
    let coste = matches!((d1, d2), (b'0', b'4'..=b'9') | (b'1', b'0'..=b'5'));
    let version = match version {
        b'y' | b'b' => "2b",
        b'a' => "2a",
        _ => return None,
    };
    if !coste || resto.len() != 53 || !resto.iter().all(|c| es_de_bcrypt(*c)) {
        return None;
    }
    Some(format!("${version}${}", &hash[4..]))
}

/// sha256 en hexadecimal del hash tal como está en `usuarios`: dice si
/// cambió sin guardarlo dos veces. No sirve para entrar.
pub fn huella(hash: &str) -> String {
    Sha256::digest(hash.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
