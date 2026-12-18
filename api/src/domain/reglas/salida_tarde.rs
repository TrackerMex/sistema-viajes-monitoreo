//! `salida_tarde` (R6): tramo `en_curso` cuya salida de carga real supera a
//! la programada en más que el umbral (minutos). Estrictamente `>`: en el
//! límite exacto no dispara.

use serde_json::json;

use super::{ConfigRegla, Disparo, TramoParaEvaluar};

pub fn evaluar_salida_tarde(
    config: &ConfigRegla,
    tramos: &[TramoParaEvaluar],
    ahora: i64,
) -> Vec<Disparo> {
    let mut disparos = Vec::new();
    for tramo in tramos {
        if tramo.tramo_estado != "en_curso" || !tramo.viaje_vigente() {
            continue;
        }
        if !tramo.dentro_de_ventana(ahora) {
            continue;
        }
        let (Some(programada), Some(real)) = (tramo.salida_carga, tramo.salida_carga_real) else {
            continue;
        };
        let retraso_seg = real - programada;
        if retraso_seg <= config.umbral * 60 {
            continue;
        }
        let minutos = retraso_seg / 60;
        disparos.push(Disparo {
            regla: config.clave.clone(),
            alcance: format!("tramo:{}", tramo.id),
            viaje_id: Some(tramo.viaje_id),
            tramo_id: Some(tramo.id),
            datos: json!({
                "minutos_retraso": minutos,
                "salida_carga_programada": programada,
                "salida_carga_real": real,
            }),
            tipo_accion: Some("abrir_incidencia".to_owned()),
            parametros: Some(json!({
                "tipo": "Salida de carga tardía",
                "severidad": config.severidad,
                "notas": format!(
                    "La salida de carga fue {minutos} min después de lo programado."
                ),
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
            clave: "salida_tarde".to_owned(),
            umbral: 30,
            activa: true,
            severidad: "media".to_owned(),
        }
    }

    fn con_retraso_min(minutos: i64) -> TramoParaEvaluar {
        let mut t = tramo();
        t.salida_carga_real = t.salida_carga.map(|p| p + minutos * 60);
        t.hitos = vec![hito(t.salida_carga.unwrap(), minutos * 60)];
        t
    }

    #[test]
    fn r6_salida_tarde_debajo_igual_y_encima_del_limite() {
        case(29, false);
        case(30, false);
        case(31, true);

        fn case(minutos: i64, dispara: bool) {
            let disparos = evaluar(&[config()], &[con_retraso_min(minutos)], AHORA);
            assert_eq!(
                disparos.len(),
                if dispara { 1 } else { 0 },
                "{minutos} min con umbral 30 dispara={dispara}"
            );
            if dispara {
                let d = &disparos[0];
                assert_eq!(d.alcance, "tramo:10");
                assert_eq!(d.datos["minutos_retraso"], json!(minutos));
                assert_eq!(d.tipo_accion.as_deref(), Some("abrir_incidencia"));
                assert_eq!(d.parametros.as_ref().unwrap()["severidad"], json!("media"));
            }
        }
    }

    #[test]
    fn r6_salida_tarde_sin_real_o_fuera_de_tramo_en_curso_no_dispara() {
        let sin_real = tramo();
        assert!(evaluar(&[config()], &[sin_real], AHORA).is_empty());

        let mut pendiente = con_retraso_min(90);
        pendiente.tramo_estado = "pendiente".to_owned();
        assert!(evaluar(&[config()], &[pendiente], AHORA).is_empty());

        let mut viejo = con_retraso_min(90);
        viejo.ultimo_horario = Some(AHORA - 8 * 24 * 3600);
        assert!(
            evaluar(&[config()], &[viejo], AHORA).is_empty(),
            "fuera de la ventana"
        );
    }
}
