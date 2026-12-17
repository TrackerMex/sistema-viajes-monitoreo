//! DOMAIN: lo que enseña un mapa (mapa-en-vivo, R4, R5 y R12): posición,
//! paradas y los datos que se calculan con las dos.

use crate::domain::eta::{EntradaEta, UMBRAL_SIN_GPS_SEG, calcular_eta};

/// El aviso de una ruta sin coordenadas de origen o de destino (R5).
pub const AVISO_SIN_GEORREFERENCIAR: &str = "Falta georreferenciar esta ruta personalizada.";

/// Lo que puede adelantarse el reloj de un GPS; más allá, su instante no sirve
/// para decir si es reciente. El receptor usa el mismo margen.
pub const ADELANTO_DEL_GPS_SEG: f64 = 5.0 * 60.0;

/// El último reporte de una unidad.
#[derive(Debug, Clone, PartialEq)]
pub struct Posicion {
    pub lat: f64,
    pub lng: f64,
    pub velocidad: f64,
    pub rumbo: f64,
    /// RFC 3339 en `America/Mexico_City`.
    pub ts: String,
    pub segundos: f64,
}

/// Lo que se sabe de un viaje para calcular su avance.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Medidas {
    pub posicion: Option<Posicion>,
    /// Segundos Unix del primer real del viaje; `None` si no tiene.
    pub inicio_segundos: Option<f64>,
    /// En línea recta, de la posición al destino del tramo.
    pub metros_restantes: Option<f64>,
    /// En línea recta, del origen al destino del tramo.
    pub metros_totales: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Recorrido {
    pub posicion: Option<Posicion>,
    pub detenido: bool,
    pub km_restantes: Option<f64>,
    pub avance_pct: Option<u8>,
    /// Segundos Unix; PostgreSQL le da formato con su zona.
    pub eta_segundos: Option<i64>,
}

impl Medidas {
    /// La posición sale siempre, por vieja que sea: con su `ts` la pantalla
    /// decide si es «Sin GPS». Los kilómetros y el avance, solo si es
    /// reciente o del propio viaje: una anterior puede ser del viaje pasado.
    pub fn calcular(self, ahora: f64) -> Recorrido {
        // Hacia arriba: con 1800.9 s ya pasaron los 30 minutos.
        let antiguedad = self
            .posicion
            .as_ref()
            .map(|posicion| ahora - posicion.segundos)
            .filter(|segundos| *segundos >= -ADELANTO_DEL_GPS_SEG)
            .map(|segundos| segundos.max(0.0).ceil() as i64);
        let es_del_viaje = antiguedad.is_some_and(|segundos| {
            segundos <= UMBRAL_SIN_GPS_SEG
                || self
                    .posicion
                    .as_ref()
                    .zip(self.inicio_segundos)
                    .is_some_and(|(posicion, inicio)| posicion.segundos >= inicio)
        });
        let resultado = calcular_eta(EntradaEta {
            // Sin el origen tampoco hay ruta, aunque haya distancia al destino.
            metros_restantes: self
                .metros_restantes
                .filter(|_| es_del_viaje && self.metros_totales.is_some()),
            metros_totales: self.metros_totales,
            velocidad_kmh: self.posicion.as_ref().map(|posicion| posicion.velocidad),
            antiguedad_seg: antiguedad,
            ahora_epoch_seg: ahora.floor() as i64,
        });
        Recorrido {
            posicion: self.posicion,
            detenido: resultado.detenido.unwrap_or(false),
            km_restantes: resultado.km_restantes,
            avance_pct: resultado.avance_pct,
            eta_segundos: resultado.eta_epoch_seg,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoDeParada {
    Origen,
    Parada,
    Destino,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Parada {
    pub tipo: TipoDeParada,
    pub etiqueta: String,
    pub lat: f64,
    pub lng: f64,
}

/// Un lugar del tramo: su texto y, si está georreferenciado, sus coordenadas.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lugar {
    pub texto: Option<String>,
    pub lng: Option<f64>,
    pub lat: Option<f64>,
}

impl Lugar {
    pub fn coordenadas(&self) -> Option<[f64; 2]> {
        Some([self.lng?, self.lat?])
    }

    /// El texto es el del viaje, no la etiqueta interna de la ubicación.
    fn como_parada(&self, tipo: TipoDeParada) -> Option<Parada> {
        let [lng, lat] = self.coordenadas()?;
        Some(Parada {
            tipo,
            etiqueta: self.texto.clone()?,
            lat,
            lng,
        })
    }
}

/// Los lugares del tramo en curso.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LugaresDelTramo {
    pub origen: Lugar,
    pub carga: Lugar,
    pub destino: Lugar,
}

impl LugaresDelTramo {
    /// Con origen y destino en el mapa hay ruta, distancia y ETA.
    pub fn geocodificado(&self) -> bool {
        self.origen.coordenadas().is_some() && self.destino.coordenadas().is_some()
    }

    pub fn aviso(&self) -> Option<&'static str> {
        (!self.geocodificado()).then_some(AVISO_SIN_GEORREFERENCIAR)
    }

    /// Origen, lugar de carga si es otro punto, y destino; solo los que
    /// tienen coordenadas.
    pub fn paradas(&self) -> Vec<Parada> {
        let carga = Some(&self.carga).filter(|carga| {
            let punto = carga.coordenadas();
            punto != self.origen.coordenadas() && punto != self.destino.coordenadas()
        });
        [
            self.origen.como_parada(TipoDeParada::Origen),
            carga.and_then(|carga| carga.como_parada(TipoDeParada::Parada)),
            self.destino.como_parada(TipoDeParada::Destino),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// `[lng, lat]` de lo que falta, en línea recta: de la posición al destino.
    /// Si la posición no sirve para medir este viaje, sale del origen.
    pub fn por_recorrer(&self, recorrido: &Recorrido) -> Vec<[f64; 2]> {
        let Some((origen, destino)) = self.origen.coordenadas().zip(self.destino.coordenadas())
        else {
            return Vec::new();
        };
        let desde = recorrido
            .posicion
            .as_ref()
            .filter(|_| recorrido.km_restantes.is_some())
            .map_or(origen, |posicion| [posicion.lng, posicion.lat]);
        vec![desde, destino]
    }
}

#[cfg(test)]
mod pruebas {
    #![allow(clippy::unwrap_used)]

    use super::*;

    const AHORA: f64 = 1_700_000_000.0;

    fn posicion(hace: f64, velocidad: f64) -> Posicion {
        Posicion {
            lat: 20.7333,
            lng: -101.0167,
            velocidad,
            rumbo: 90.0,
            ts: "2023-11-14T16:13:20-06:00".to_owned(),
            segundos: AHORA - hace,
        }
    }

    /// A 80 km en línea recta de su destino, de 200: 100 km por carretera y
    /// 60 % de avance.
    fn medidas(posicion: Posicion, inicio_hace: Option<f64>) -> Medidas {
        Medidas {
            posicion: Some(posicion),
            inicio_segundos: inicio_hace.map(|hace| AHORA - hace),
            metros_restantes: Some(80_000.0),
            metros_totales: Some(200_000.0),
        }
    }

    #[test]
    fn r4_a_los_30_minutos_justos_es_reciente_y_un_instante_despues_ya_no() {
        let justo = medidas(posicion(1_800.0, 1.0), Some(7_200.0)).calcular(AHORA);
        assert!(justo.detenido);
        assert_eq!(justo.eta_segundos, Some(AHORA as i64 + 6_000));

        let pasado = medidas(posicion(1_800.9, 1.0), Some(7_200.0)).calcular(AHORA);
        assert!(!pasado.detenido, "sin reporte reciente no se sabe");
        assert_eq!(pasado.eta_segundos, None);
        assert_eq!(pasado.km_restantes, Some(100.0), "es del viaje");
        assert_eq!(pasado.avance_pct, Some(60));
        assert!(pasado.posicion.is_some(), "sale con su ts aunque sea vieja");

        // Sin reales capturados, el límite decide también kilómetros y avance.
        let justo = medidas(posicion(1_800.0, 50.0), None).calcular(AHORA);
        assert_eq!(justo.km_restantes, Some(100.0));
        assert_eq!(justo.avance_pct, Some(60));
        assert_eq!(justo.eta_segundos, Some(AHORA as i64 + 7_200));
        let pasado = medidas(posicion(1_800.9, 50.0), None).calcular(AHORA);
        assert_eq!(pasado.km_restantes, None);
        assert_eq!(pasado.avance_pct, None);
        assert_eq!(pasado.eta_segundos, None);
    }

    #[test]
    fn r4_un_reloj_adelantado_hasta_5_minutos_cuenta_como_ahora() {
        let adelantado = medidas(posicion(-300.0, 50.0), None).calcular(AHORA);
        assert_eq!(adelantado.eta_segundos, Some(AHORA as i64 + 7_200));
        assert_eq!(adelantado.km_restantes, Some(100.0));

        let del_futuro = medidas(posicion(-300.5, 1.0), Some(7_200.0)).calcular(AHORA);
        assert_eq!(del_futuro.eta_segundos, None);
        assert_eq!(del_futuro.km_restantes, None);
        assert_eq!(del_futuro.avance_pct, None);
        assert!(!del_futuro.detenido);
    }

    #[test]
    fn r4_una_posicion_vieja_de_antes_del_viaje_no_mide_el_viaje() {
        for inicio_hace in [Some(3_600.0), None] {
            let anterior = medidas(posicion(7_200.0, 50.0), inicio_hace).calcular(AHORA);
            assert_eq!(anterior.km_restantes, None, "{inicio_hace:?}");
            assert_eq!(anterior.avance_pct, None, "{inicio_hace:?}");
            assert_eq!(anterior.eta_segundos, None, "{inicio_hace:?}");
            assert!(anterior.posicion.is_some());
        }
        // Reciente: la unidad está ahí, aunque falte capturar la salida.
        let reciente = medidas(posicion(60.0, 50.0), None).calcular(AHORA);
        assert_eq!(reciente.km_restantes, Some(100.0));
    }

    #[test]
    fn r4_sin_posicion_o_sin_coordenadas_no_se_inventa_nada() {
        let sin_posicion = Medidas {
            posicion: None,
            ..medidas(posicion(0.0, 0.0), Some(60.0))
        };
        assert_eq!(sin_posicion.calcular(AHORA), Recorrido::default());

        // Falta el origen o falta el destino: ni distancia, ni avance, ni ETA.
        for (restantes, totales) in [(Some(80_000.0), None), (None, None)] {
            let recorrido = Medidas {
                metros_restantes: restantes,
                metros_totales: totales,
                ..medidas(posicion(60.0, 0.0), Some(7_200.0))
            }
            .calcular(AHORA);
            assert_eq!(recorrido.km_restantes, None);
            assert_eq!(recorrido.avance_pct, None);
            assert_eq!(recorrido.eta_segundos, None);
            assert!(recorrido.detenido, "la velocidad no depende de la ruta");
        }
    }

    fn lugar(texto: &str, punto: Option<[f64; 2]>) -> Lugar {
        Lugar {
            texto: Some(texto.to_owned()),
            lng: punto.map(|punto| punto[0]),
            lat: punto.map(|punto| punto[1]),
        }
    }

    const LEON: [f64; 2] = [-101.6833, 21.1167];
    const SILAO: [f64; 2] = [-101.4333, 20.9333];
    const QUERETARO: [f64; 2] = [-100.3899, 20.5888];

    fn lugares(
        origen: Option<[f64; 2]>,
        carga: Option<[f64; 2]>,
        destino: Option<[f64; 2]>,
    ) -> LugaresDelTramo {
        LugaresDelTramo {
            origen: lugar("Patio León", origen),
            carga: lugar("Planta Silao", carga),
            destino: lugar("Patio Querétaro", destino),
        }
    }

    #[test]
    fn r5_sin_origen_o_sin_destino_sale_el_aviso() {
        let completa = lugares(Some(LEON), None, Some(QUERETARO));
        assert!(completa.geocodificado());
        assert_eq!(completa.aviso(), None);
        for incompleta in [
            lugares(None, Some(SILAO), Some(QUERETARO)),
            lugares(Some(LEON), Some(SILAO), None),
            LugaresDelTramo::default(),
        ] {
            assert!(!incompleta.geocodificado());
            assert_eq!(
                incompleta.aviso(),
                Some("Falta georreferenciar esta ruta personalizada.")
            );
        }
    }

    #[test]
    fn r5_las_paradas_son_las_que_tienen_coordenadas_sin_repetir_el_punto() {
        let tipos = |lugares: LugaresDelTramo| -> Vec<TipoDeParada> {
            lugares.paradas().iter().map(|parada| parada.tipo).collect()
        };
        use TipoDeParada::{Destino, Origen, Parada};
        assert_eq!(
            tipos(lugares(Some(LEON), Some(SILAO), Some(QUERETARO))),
            [Origen, Parada, Destino]
        );
        assert_eq!(
            tipos(lugares(Some(LEON), Some(LEON), Some(QUERETARO))),
            [Origen, Destino]
        );
        assert_eq!(tipos(lugares(None, Some(SILAO), None)), [Parada]);
        let paradas = lugares(Some(LEON), None, None).paradas();
        assert_eq!(paradas[0].etiqueta, "Patio León");
        assert_eq!([paradas[0].lng, paradas[0].lat], LEON);
    }

    #[test]
    fn r5_lo_que_falta_va_de_la_posicion_o_del_origen_al_destino() {
        let ruta = lugares(Some(LEON), Some(SILAO), Some(QUERETARO));
        let en_ruta = medidas(posicion(60.0, 50.0), Some(7_200.0)).calcular(AHORA);
        let aqui = en_ruta.posicion.as_ref().unwrap();
        assert_eq!(
            ruta.por_recorrer(&en_ruta),
            [[aqui.lng, aqui.lat], QUERETARO]
        );
        assert_eq!(ruta.por_recorrer(&Recorrido::default()), [LEON, QUERETARO]);
        // Una posición vieja de antes del viaje no es donde va la unidad.
        let anterior = medidas(posicion(7_200.0, 50.0), Some(3_600.0)).calcular(AHORA);
        assert_eq!(ruta.por_recorrer(&anterior), [LEON, QUERETARO]);
        for incompleta in [
            lugares(None, None, Some(QUERETARO)),
            lugares(Some(LEON), None, None),
        ] {
            assert!(incompleta.por_recorrer(&en_ruta).is_empty());
        }
    }
}
