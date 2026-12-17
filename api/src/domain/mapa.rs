//! DOMAIN: lo que enseña un mapa (mapa-en-vivo, R4, R5 y R12): posición,
//! paradas y los datos que se calculan con las dos.

use crate::domain::eta::{EntradaEta, UMBRAL_SIN_GPS_SEG, calcular_eta};

/// El aviso de una ruta sin coordenadas de origen o de destino (R5).
pub const AVISO_SIN_GEORREFERENCIAR: &str = "Falta georreferenciar esta ruta personalizada.";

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
        let antiguedad = self
            .posicion
            .as_ref()
            // El reloj del GPS puede ir unos minutos adelantado.
            .map(|posicion| (ahora - posicion.segundos).max(0.0).floor() as i64);
        let es_del_viaje = antiguedad.is_some_and(|segundos| segundos <= UMBRAL_SIN_GPS_SEG)
            || self
                .posicion
                .as_ref()
                .zip(self.inicio_segundos)
                .is_some_and(|(posicion, inicio)| posicion.segundos >= inicio);
        let resultado = calcular_eta(EntradaEta {
            metros_restantes: self.metros_restantes.filter(|_| es_del_viaje),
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
}
