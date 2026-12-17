//! `monitorista_saturado` (R6): un GEO con más tramos activos que el umbral.
//! Estrictamente `>`: con exactamente el umbral no dispara. Propone reasignar
//! al GEO con menos carga (GEO-01…GEO-06, el universo de monitoreo).

use std::collections::BTreeMap;

use serde_json::json;

use super::{ConfigRegla, Disparo, TramoParaEvaluar};

pub const GEOS: [&str; 6] = ["GEO-01", "GEO-02", "GEO-03", "GEO-04", "GEO-05", "GEO-06"];

pub fn evaluar_monitorista_saturado(
    config: &ConfigRegla,
    tramos: &[TramoParaEvaluar],
    ahora: i64,
) -> Vec<Disparo> {
    let mut por_geo: BTreeMap<String, Vec<i64>> = BTreeMap::new();
    for tramo in tramos {
        if !matches!(tramo.tramo_estado.as_str(), "pendiente" | "en_curso") {
            continue;
        }
        if !tramo.viaje_vigente() || !tramo.dentro_de_ventana(ahora) {
            continue;
        }
        let Some(geo) = tramo
            .geo
            .as_deref()
            .map(str::trim)
            .filter(|geo| !geo.is_empty())
        else {
            continue;
        };
        por_geo.entry(geo.to_owned()).or_default().push(tramo.id);
    }

    let conteo_de = |geo: &str| por_geo.get(geo).map_or(0, Vec::len) as i64;
    let mut disparos = Vec::new();
    for (geo, ids) in &por_geo {
        let conteo = ids.len() as i64;
        if conteo <= config.umbral {
            continue;
        }
        let destino = GEOS
            .iter()
            .filter(|g| **g != geo.as_str())
            .min_by_key(|g| (conteo_de(g), **g))
            .copied()
            .unwrap_or(geo.as_str())
            .to_owned();
        let mut tramo_ids = ids.clone();
        tramo_ids.sort_unstable();
        disparos.push(Disparo {
            regla: config.clave.clone(),
            alcance: format!("geo:{geo}"),
            viaje_id: None,
            tramo_id: None,
            datos: json!({
                "geo": geo,
                "conteo": conteo,
                "destino_sugerido": destino,
            }),
            tipo_accion: Some("reasignar_monitorista".to_owned()),
            parametros: Some(json!({
                "de": geo,
                "a": destino,
                "tramo_ids": tramo_ids,
            })),
        });
    }
    disparos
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
            clave: "monitorista_saturado".to_owned(),
            umbral: 3,
            activa: true,
            severidad: "media".to_owned(),
        }
    }

    fn tramos(n: usize, geo: &str) -> Vec<TramoParaEvaluar> {
        (0..n)
            .map(|i| {
                let mut t = tramo();
                t.id = 10 + i as i64;
                t.viaje_id = 100 + i as i64;
                t.geo = Some(geo.to_owned());
                t
            })
            .collect()
    }

    #[test]
    fn r6_monitorista_saturado_debajo_igual_y_encima_del_limite() {
        for (n, dispara) in [(2, false), (3, false), (4, true)] {
            let disparos = evaluar(&[config()], &tramos(n, "GEO-01"), AHORA);
            assert_eq!(
                disparos.len(),
                if dispara { 1 } else { 0 },
                "{n} tramos con umbral 3 dispara={dispara}"
            );
        }
        let disparos = evaluar(&[config()], &tramos(4, "GEO-01"), AHORA);
        let d = &disparos[0];
        assert_eq!(d.alcance, "geo:GEO-01");
        assert_eq!(d.datos["conteo"], json!(4));
        // Sin carga en los demás GEO, el destino es el primero libre.
        assert_eq!(d.parametros.as_ref().unwrap()["a"], json!("GEO-02"));
        assert_eq!(d.parametros.as_ref().unwrap()["de"], json!("GEO-01"));
        assert_eq!(
            d.parametros.as_ref().unwrap()["tramo_ids"],
            json!([10, 11, 12, 13])
        );
    }

    #[test]
    fn r6_monitorista_saturado_solo_cuenta_tramos_activos_de_viajes_vigentes() {
        let mut lista = tramos(4, "GEO-01");
        lista[0].tramo_estado = "completado".to_owned();
        assert!(
            evaluar(&[config()], &lista, AHORA).is_empty(),
            "3 activos: en el límite"
        );

        let mut lista = tramos(4, "GEO-01");
        lista[0].viaje_estado = "cancelado".to_owned();
        assert!(evaluar(&[config()], &lista, AHORA).is_empty());

        let mut lista = tramos(4, "GEO-01");
        lista[0].ultimo_horario = Some(AHORA - 8 * 24 * 3600);
        assert!(
            evaluar(&[config()], &lista, AHORA).is_empty(),
            "uno fuera de la ventana"
        );
    }
}
