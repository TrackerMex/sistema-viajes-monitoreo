//! Tras la limpieza (migracion-limpieza, R3/R4): los subcomandos heredados
//! ya no existen. El binario los rechaza con el uso, sin tocar ninguna base,
//! y los comandos que quedan (`accesos`, `gps`, `clerk invitar`…) siguen.
#![allow(clippy::unwrap_used)]
mod comun;

use comun::{binario, todo};
use std::time::Duration;

#[test]
fn r3_los_subcomandos_heredados_ya_no_existen() {
    for args in [
        &["importar", "completo"][..],
        &["importar", "incremental"],
        &["refrescar"],
        &["reversa", "inspeccionar"],
        &["clerk", "importar", "--usuario", "1"],
        &["clerk", "sincronizar"],
        &["clerk", "sincronizar", "--simular"],
    ] {
        let salida = binario(args, &[], Duration::from_secs(10));
        assert_ne!(salida.status.code(), Some(0), "{args:?}");
        // `clerk importar|sincronizar` cae en «subcomando desconocido» del
        // propio `clerk`; el resto, en el uso general del binario.
        assert!(
            todo(&salida).contains("tracker-api"),
            "{args:?}: {}",
            todo(&salida)
        );
    }
}

#[test]
fn r3_los_comandos_que_quedan_siguen_en_el_uso() {
    let salida = binario(&["clerk"], &[], Duration::from_secs(10));
    let texto = todo(&salida);
    assert_ne!(salida.status.code(), Some(0));
    for esperado in ["invitar", "vincular", "reconciliar", "correo"] {
        assert!(texto.contains(esperado), "{esperado}: {texto}");
    }
}
