//! `retraso_acumulado` (R6): viaje `en_curso` con la descarga pendiente
//! cuya suma de retrasos de hitos con real supera el umbral (minutos).
//! Estrictamente `>`: en el límite exacto no dispara. Solo cuenta lo ya
//! ocurrido (reales), nunca una predicción.

use std::collections::BTreeMap;

use serde_json::json;

use super::{ConfigRegla, Disparo, TramoParaEvaluar};

pub fn evaluar_retraso_acumulado(
    config: &ConfigRegla,
    tramos: &[TramoParaEvaluar],
    ahora: i64,
) -> Vec<Disparo> {
    let mut por_viaje: BTreeMap<i64, (String, i64, i64, bool, Option<i64>)> = BTreeMap::new();
    for tramo in tramos {
        if tramo.viaje_estado != "en_curso" || !tramo.viaje_vigente() {
            continue;
        }
        let entrada = por_viaje.entry(tramo.viaje_id).or_insert_with(|| {
            (
                tramo.folio.clone(),
                0,
                0,
                tramo.descarga_pendiente,
                tramo.ultimo_horario,
            )
        });
        entrada.3 = entrada.3 || tramo.descarga_pendiente;
        entrada.4 = entrada.4.max(tramo.ultimo_horario);
        for hito in &tramo.hitos {
            let retraso = (hito.real - hito.programado).max(0);
            entrada.1 += retraso;
            if retraso > 0 {
                entrada.2 += 1;
            }
        }
    }

    let mut disparos = Vec::new();
    for (viaje_id, (folio, suma_seg, hitos_tarde, descarga_pendiente, ultimo)) in por_viaje {
        if !descarga_pendiente {
            continue;
        }
        let dentro = ultimo.is_some_and(|u| ahora - u <= super::VENTANA_SEGUNDOS);
        if !dentro {
            continue;
        }
        if suma_seg <= config.umbral * 60 {
            continue;
        }
        let minutos = suma_seg / 60;
        disparos.push(Disparo {
            regla: config.clave.clone(),
            alcance: format!("viaje:{viaje_id}"),
            viaje_id: Some(viaje_id),
            tramo_id: None,
            datos: json!({
                "minutos_retraso": minutos,
                "hitos_con_retraso": hitos_tarde,
            }),
            tipo_accion: Some("avisar_cliente".to_owned()),
            parametros: Some(json!({
                "mensaje": format!(
                    "Tu viaje {folio} acumula {minutos} minutos de retraso en los \
                     hitos ya registrados. Te avisamos cualquier cambio."
                ),
                "incluir_detalle": true,
            })),
        });
    }
    disparos
}

#[cfg(test)]
mod pruebas {
    #![allow(clippy::unwrap_used)]

    use serde_json::json;

    use super::super::apoyo::{AHORA, hito, tramo};
    use super::super::{ConfigRegla, TramoParaEvaluar};
    use crate::domain::reglas::evaluar::evaluar;

    fn config() -> ConfigRegla {
        ConfigRegla {
            clave: "retraso_acumulado".to_owned(),
            umbral: 45,
            activa: true,
            severidad: "media".to_owned(),
        }
    }

    fn con_hitos(retrasos_min: &[i64]) -> Vec<TramoParaEvaluar> {
        let mut t = tramo();
        let base = t.salida_carga.unwrap();
        t.hitos = retrasos_min
            .iter()
            .enumerate()
            .map(|(i, m)| hito(base + i as i64 * 3600, m * 60))
            .collect();
        vec![t]
    }

    #[test]
    fn r6_retraso_acumulado_debajo_igual_y_encima_del_limite() {
        for (retrasos, dispara) in [
            (&[20, 24][..], false),
            (&[20, 25][..], false),
            (&[20, 26][..], true),
        ] {
            let disparos = evaluar(&[config()], &con_hitos(retrasos), AHORA);
            assert_eq!(
                disparos.len(),
                if dispara { 1 } else { 0 },
                "suma {retrasos:?} con umbral 45 dispara={dispara}"
            );
        }
        let disparos = evaluar(&[config()], &con_hitos(&[20, 26]), AHORA);
        assert_eq!(disparos[0].alcance, "viaje:100");
        assert_eq!(disparos[0].datos["minutos_retraso"], json!(46));
        assert_eq!(disparos[0].datos["hitos_con_retraso"], json!(2));
        assert_eq!(disparos[0].tipo_accion.as_deref(), Some("avisar_cliente"));
        let mensaje = disparos[0].parametros.as_ref().unwrap()["mensaje"]
            .as_str()
            .unwrap();
        assert!(mensaje.contains("46 minutos"), "{mensaje}");
        assert!(!mensaje.to_lowercase().contains("eta"), "{mensaje}");
    }

    #[test]
    fn r6_retraso_acumulado_no_cuenta_hitos_adelantados_ni_sin_descarga_pendiente() {
        // Un hito adelantado aporta 0, no resta.
        let disparos = evaluar(&[config()], &con_hitos(&[-30, 46]), AHORA);
        assert_eq!(disparos.len(), 1);
        assert_eq!(disparos[0].datos["minutos_retraso"], json!(46));

        let mut tramos = con_hitos(&[60]);
        tramos[0].descarga_pendiente = false;
        assert!(evaluar(&[config()], &tramos, AHORA).is_empty());

        let mut tramos = con_hitos(&[60]);
        tramos[0].viaje_estado = "planificado".to_owned();
        assert!(evaluar(&[config()], &tramos, AHORA).is_empty());
    }
}
