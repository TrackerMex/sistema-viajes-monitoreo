//! `citas_empalmadas` (R6): dos citas de carga en el mismo lugar y el mismo
//! día (Ciudad de México), de viajes distintos, separadas por menos que el
//! umbral. Estrictamente `<`: separadas por exactamente el umbral no
//! disparan. Se genera un disparo por viaje implicado, cada uno solo con
//! los datos de su propia cita (R12: nunca se mezclan clientes).

use std::collections::BTreeMap;

use serde_json::json;

use super::{ConfigRegla, Disparo, TramoParaEvaluar};

fn lugar_normalizado(lugar: &str) -> String {
    lugar
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn evaluar_citas_empalmadas(
    config: &ConfigRegla,
    tramos: &[TramoParaEvaluar],
    _ahora: i64,
) -> Vec<Disparo> {
    // Candidatos con su cita ya resuelta: el filtro garantiza lugar y día.
    let candidatos: Vec<(&TramoParaEvaluar, i64)> = tramos
        .iter()
        .filter(|t| {
            t.viaje_vigente()
                && matches!(t.tramo_estado.as_str(), "pendiente" | "en_curso")
                && t.dia_cita.is_some()
                && t.lugar_carga
                    .as_deref()
                    .is_some_and(|lugar| !lugar.trim().is_empty())
        })
        .filter_map(|t| t.cita_carga.map(|cita| (t, cita)))
        .collect();

    // Por viaje: el par implicado con la menor diferencia (desempate estable
    // por la cita del otro viaje).
    let mut por_viaje: BTreeMap<i64, (i64, i64, i64, String, Option<String>)> = BTreeMap::new();
    for (i, (a, cita_a)) in candidatos.iter().enumerate() {
        for (b, cita_b) in &candidatos[i + 1..] {
            if a.viaje_id == b.viaje_id || a.dia_cita != b.dia_cita {
                continue;
            }
            if lugar_normalizado(a.lugar_carga.as_deref().unwrap_or_default())
                != lugar_normalizado(b.lugar_carga.as_deref().unwrap_or_default())
            {
                continue;
            }
            let diferencia = (cita_a - cita_b).abs();
            if diferencia >= config.umbral * 60 {
                continue;
            }
            for (propio, cita_propia, otro, cita_otra) in
                [(a, *cita_a, b, *cita_b), (b, *cita_b, a, *cita_a)]
            {
                let clave = (diferencia, cita_otra, otro.viaje_id);
                let entrada = por_viaje.entry(propio.viaje_id).or_insert_with(|| {
                    (
                        cita_propia,
                        cita_otra,
                        otro.viaje_id,
                        propio.lugar_carga.clone().unwrap_or_default(),
                        propio.cita_hora.clone(),
                    )
                });
                if clave < ((entrada.0 - entrada.1).abs(), entrada.1, entrada.2) {
                    *entrada = (
                        cita_propia,
                        cita_otra,
                        otro.viaje_id,
                        propio.lugar_carga.clone().unwrap_or_default(),
                        propio.cita_hora.clone(),
                    );
                }
            }
        }
    }

    por_viaje
        .into_iter()
        .map(
            |(viaje_id, (cita_propia, cita_otra, _otro_viaje, lugar, hora))| {
                let minutos = cita_propia.abs_diff(cita_otra) / 60;
                let hora_txt = hora.as_deref().unwrap_or("la hora de la cita");
                Disparo {
                    regla: config.clave.clone(),
                    alcance: format!("viaje:{viaje_id}"),
                    viaje_id: Some(viaje_id),
                    tramo_id: None,
                    datos: json!({
                        "lugar_carga": lugar,
                        "cita_propia": cita_propia,
                        "cita_otra": cita_otra,
                        "diferencia_minutos": minutos,
                    }),
                    tipo_accion: Some("avisar_cliente".to_owned()),
                    parametros: Some(json!({
                        "mensaje": format!(
                            "Tu cita de carga en {lugar} a las {hora_txt} quedó a \
                             {minutos} min de otra cita en el mismo lugar. \
                             Si hay un ajuste de horario, avísanos."
                        ),
                        "incluir_detalle": true,
                    })),
                }
            },
        )
        .collect()
}

#[cfg(test)]
mod pruebas {
    #![allow(clippy::unwrap_used)]

    use serde_json::json;

    use super::super::apoyo::{AHORA, tramo};
    use super::super::{ConfigRegla, TramoParaEvaluar};
    use crate::domain::reglas::evaluar::evaluar;

    fn config() -> ConfigRegla {
        ConfigRegla {
            clave: "citas_empalmadas".to_owned(),
            umbral: 30,
            activa: true,
            severidad: "baja".to_owned(),
        }
    }

    fn par(separacion_seg: i64) -> Vec<TramoParaEvaluar> {
        let a = tramo();
        let mut b = tramo();
        b.id = 11;
        b.viaje_id = 200;
        b.folio = "TN-2".to_owned();
        b.cita_carga = a.cita_carga.map(|c| c + separacion_seg);
        vec![a, b]
    }

    #[test]
    fn r6_citas_empalmadas_debajo_igual_y_encima_del_limite() {
        for (separacion, dispara) in [(29 * 60, true), (30 * 60, false), (31 * 60, false)] {
            let disparos = evaluar(&[config()], &par(separacion), AHORA);
            assert_eq!(
                disparos.len(),
                if dispara { 2 } else { 0 },
                "separación {}s dispara={dispara}",
                separacion
            );
        }
        // Un disparo por viaje; cada borrador solo trae su propia cita.
        let disparos = evaluar(&[config()], &par(20 * 60), AHORA);
        let alcances: Vec<&str> = disparos.iter().map(|d| d.alcance.as_str()).collect();
        assert_eq!(alcances, ["viaje:100", "viaje:200"]);
        for disparo in &disparos {
            assert_eq!(disparo.tipo_accion.as_deref(), Some("avisar_cliente"));
        }
        assert_eq!(disparos[0].datos["diferencia_minutos"], json!(20));
    }

    #[test]
    fn r6_citas_empalmadas_exige_lugar_dia_y_viajes_distintos() {
        // Mismo viaje: no dispara aunque las citas se empalmen.
        let mut mismo = par(10 * 60);
        mismo[1].viaje_id = mismo[0].viaje_id;
        assert!(evaluar(&[config()], &mismo, AHORA).is_empty());

        // Otro día: no dispara.
        let mut otro_dia = par(10 * 60);
        otro_dia[1].dia_cita = Some("2026-02-03".to_owned());
        assert!(evaluar(&[config()], &otro_dia, AHORA).is_empty());

        // Otro lugar (con espacios y mayúsculas normalizados): no dispara.
        let mut otro_lugar = par(10 * 60);
        otro_lugar[1].lugar_carga = Some("  planta   SILAO norte ".to_owned());
        assert!(evaluar(&[config()], &otro_lugar, AHORA).is_empty());

        // El mismo lugar con distinta escritura sí empalma.
        let mut mismo_lugar = par(10 * 60);
        mismo_lugar[1].lugar_carga = Some("  PLANTA   silao ".to_owned());
        assert_eq!(evaluar(&[config()], &mismo_lugar, AHORA).len(), 2);
    }
}
