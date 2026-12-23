//! Regresión de `comun::clerk::capturar_trazas`. Va sola en su binario: otra
//! prueba del mismo proceso que capture trazas cambiaría el estado global de
//! `tracing` y escondería la falla.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::clerk::capturar_trazas;

fn avisar() {
    tracing::warn!("aviso de la regresión");
}

#[test]
fn la_captura_ve_un_evento_que_otro_hilo_sin_suscriptor_registro_primero() {
    let (trazas, _guarda) = capturar_trazas();
    std::thread::spawn(avisar).join().unwrap();
    assert_eq!(trazas.texto(), "", "la captura es solo de su hilo");

    avisar();

    let texto = trazas.texto();
    assert_eq!(
        texto.matches("aviso de la regresión").count(),
        1,
        "la captura perdió el evento: {texto:?}"
    );
}
