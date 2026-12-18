//! Orquestación pura (R6): aplica cada regla `activa` sobre las entradas y
//! junta sus disparos. Una regla inactiva no dispara nada.

use super::citas_empalmadas::evaluar_citas_empalmadas;
use super::monitorista_saturado::evaluar_monitorista_saturado;
use super::retraso_acumulado::evaluar_retraso_acumulado;
use super::salida_tarde::evaluar_salida_tarde;
use super::{ConfigRegla, Disparo, TramoParaEvaluar};

pub fn evaluar(reglas: &[ConfigRegla], tramos: &[TramoParaEvaluar], ahora: i64) -> Vec<Disparo> {
    let mut disparos = Vec::new();
    for config in reglas.iter().filter(|r| r.activa) {
        match config.clave.as_str() {
            "salida_tarde" => disparos.extend(evaluar_salida_tarde(config, tramos, ahora)),
            "retraso_acumulado" => {
                disparos.extend(evaluar_retraso_acumulado(config, tramos, ahora))
            }
            "citas_empalmadas" => disparos.extend(evaluar_citas_empalmadas(config, tramos, ahora)),
            "monitorista_saturado" => {
                disparos.extend(evaluar_monitorista_saturado(config, tramos, ahora))
            }
            _ => {}
        }
    }
    disparos
}
