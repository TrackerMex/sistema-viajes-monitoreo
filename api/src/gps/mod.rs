//! APPLICATION: el adaptador del proveedor GPS (mapa-en-vivo, R2): de dónde
//! vienen los reportes, el secreto del receptor y su límite de peticiones.
//! El proveedor real se conecta cuando se confirmen sus credenciales; aquí
//! no se inventa su protocolo: el modo `http` es el receptor webhook.

pub mod ingesta;
pub mod retencion;

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::config::{ConfigGps, ModoProveedorGps};
use crate::domain::gps::ReporteGps;

/// De dónde puede venir el siguiente reporte. Síncrono a propósito: el
/// falso solo guarda en memoria y el `http` no consulta nada todavía (el
/// proveedor real empuja por el receptor; la consulta periódica se agrega
/// cuando exista su protocolo).
pub trait ProveedorGps: Send + Sync {
    fn modo(&self) -> ModoProveedorGps;
    fn siguiente(&self) -> Option<ReporteGps>;
}

/// Proveedor falso para pruebas: acumula reportes publicados en memoria.
#[derive(Default)]
pub struct ProveedorGpsFalso {
    cola: Mutex<VecDeque<ReporteGps>>,
}

impl ProveedorGpsFalso {
    pub fn nuevo() -> Self {
        Self::default()
    }

    pub fn publicar(&self, reporte: ReporteGps) {
        self.cola
            .lock()
            .unwrap_or_else(|veneno| veneno.into_inner())
            .push_back(reporte);
    }
}

impl ProveedorGps for ProveedorGpsFalso {
    fn modo(&self) -> ModoProveedorGps {
        ModoProveedorGps::Falso
    }

    fn siguiente(&self) -> Option<ReporteGps> {
        self.cola
            .lock()
            .unwrap_or_else(|veneno| veneno.into_inner())
            .pop_front()
    }
}

/// Proveedor HTTP preparado: sin protocolo confirmado devuelve nada; los
/// reportes llegan por el webhook de `routes/gps.rs`.
pub struct ProveedorGpsHttp;

impl ProveedorGps for ProveedorGpsHttp {
    fn modo(&self) -> ModoProveedorGps {
        ModoProveedorGps::Http
    }

    fn siguiente(&self) -> Option<ReporteGps> {
        None
    }
}

/// Intentos por minuto y origen que admite el receptor por omisión.
pub const MAX_INTENTOS_POR_MINUTO: usize = 600;

/// Lo que el receptor necesita en memoria: modo, secreto y el límite de
/// peticiones por origen. El secreto nunca va a un log.
pub struct ConfigGpsRuntime {
    modo: ModoProveedorGps,
    secreto: Option<String>,
    max_por_minuto: usize,
    intentos: Mutex<HashMap<String, VecDeque<Instant>>>,
}

impl ConfigGpsRuntime {
    pub fn desde_config(config: &ConfigGps) -> Self {
        Self {
            modo: config.modo,
            secreto: config.secreto.clone(),
            max_por_minuto: MAX_INTENTOS_POR_MINUTO,
            intentos: Mutex::new(HashMap::new()),
        }
    }

    pub fn para_pruebas(
        modo: ModoProveedorGps,
        secreto: Option<&str>,
        max_por_minuto: usize,
    ) -> Self {
        Self {
            modo,
            secreto: secreto.map(str::to_owned),
            max_por_minuto,
            intentos: Mutex::new(HashMap::new()),
        }
    }

    /// Receptor apagado: el estado por omisión de las pruebas ajenas.
    pub fn apagado() -> Self {
        Self::para_pruebas(ModoProveedorGps::Apagado, None, MAX_INTENTOS_POR_MINUTO)
    }

    pub fn modo(&self) -> ModoProveedorGps {
        self.modo
    }

    /// Registra un intento del origen y dice si sigue bajo el límite
    /// (ventana deslizante de un minuto, en memoria).
    pub fn intentarlo(&self, origen: &str) -> bool {
        let ahora = Instant::now();
        let corte = ahora - Duration::from_secs(60);
        let mut intentos = self
            .intentos
            .lock()
            .unwrap_or_else(|veneno| veneno.into_inner());
        let cola = intentos.entry(origen.to_owned()).or_default();
        while cola.front().is_some_and(|instante| *instante <= corte) {
            cola.pop_front();
        }
        if cola.len() >= self.max_por_minuto {
            return false;
        }
        cola.push_back(ahora);
        true
    }

    /// El secreto recibido contra el configurado, en tiempo constante y
    /// sin early-exit. Sin secreto configurado o con el proveedor apagado,
    /// nada autoriza.
    pub fn autorizado(&self, recibido: Option<&str>) -> bool {
        if self.modo == ModoProveedorGps::Apagado {
            return false;
        }
        let (Some(esperado), Some(recibido)) = (&self.secreto, recibido) else {
            return false;
        };
        secreto_coincide(esperado.as_bytes(), recibido.as_bytes())
    }
}

/// Comparación de secretos sin salida temprana: recorre el máximo de las
/// dos longitudes y acumula las diferencias.
fn secreto_coincide(esperado: &[u8], recibido: &[u8]) -> bool {
    let mut diferencia = (esperado.len() ^ recibido.len()) as u32;
    for i in 0..esperado.len().max(recibido.len()) {
        let a = esperado.get(i).copied().unwrap_or(0);
        let b = recibido.get(i).copied().unwrap_or(0);
        diferencia |= u32::from(a ^ b);
    }
    diferencia == 0
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r2_el_secreto_se_compara_sin_cortocircuito_y_acepta_el_correcto() {
        assert!(secreto_coincide(b"secreto", b"secreto"));
        assert!(!secreto_coincide(b"secreto", b"secretX"));
        assert!(!secreto_coincide(b"secreto", b"secret"));
        assert!(!secreto_coincide(b"secreto", b"secreto-largo"));
        assert!(!secreto_coincide(b"", b"x"));
    }

    #[test]
    fn r2_el_limite_cuenta_por_origen() {
        let runtime = ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some("s"), 2);
        assert!(runtime.intentarlo("127.0.0.1"));
        assert!(runtime.intentarlo("127.0.0.1"));
        assert!(!runtime.intentarlo("127.0.0.1"));
        assert!(
            runtime.intentarlo("10.0.0.9"),
            "otro origen tiene su ventana"
        );
    }
}
