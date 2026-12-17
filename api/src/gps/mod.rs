//! APPLICATION: el adaptador del proveedor GPS (mapa-en-vivo, R2): de dónde
//! vienen los reportes, el secreto del receptor y su límite de peticiones.
//! El proveedor real se conecta cuando se confirmen sus credenciales; aquí
//! no se inventa su protocolo: el modo `http` es el receptor webhook.

pub mod ingesta;
pub mod retencion;

use std::collections::VecDeque;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::Instant;

use crate::config::{ConfigGps, ModoProveedorGps};
use crate::domain::gps::ReporteGps;
use crate::limite::{Decision, LimitePublico, Red};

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

/// Intentos **rechazados** por minuto y origen. Van en una ventana aparte de
/// la del proveedor: un tercero que agote la suya no deja fuera al legítimo,
/// aunque venga de la misma IP.
pub const MAX_FALLOS_POR_MINUTO: usize = 60;

/// Lo que el receptor necesita en memoria: modo, secreto y los límites por
/// origen. El secreto nunca va a un log. Las tres ventanas reusan el
/// limitador acotado de la 19.
pub struct ConfigGpsRuntime {
    modo: ModoProveedorGps,
    secreto: Option<String>,
    /// Solo para resolver la IP del cliente detrás del proxy.
    direcciones: LimitePublico,
    autenticados: LimitePublico,
    fallidos: LimitePublico,
}

fn ventana(maximo: usize) -> LimitePublico {
    LimitePublico::con_parametros(
        Vec::new(),
        maximo,
        crate::limite::VENTANA,
        crate::limite::MAX_DIRECCIONES,
    )
}

impl ConfigGpsRuntime {
    pub fn desde_config(config: &ConfigGps) -> Self {
        Self {
            modo: config.modo,
            secreto: config.secreto.clone(),
            direcciones: LimitePublico::desde_entorno(),
            autenticados: ventana(MAX_INTENTOS_POR_MINUTO),
            fallidos: ventana(MAX_FALLOS_POR_MINUTO),
        }
    }

    pub fn para_pruebas(
        modo: ModoProveedorGps,
        secreto: Option<&str>,
        max_por_minuto: usize,
    ) -> Self {
        Self::para_pruebas_con_proxies(modo, secreto, max_por_minuto, Vec::new())
    }

    /// Como [`para_pruebas`](Self::para_pruebas), con proxies de confianza
    /// para probar la resolución de la IP.
    pub fn para_pruebas_con_proxies(
        modo: ModoProveedorGps,
        secreto: Option<&str>,
        max_por_minuto: usize,
        proxies: Vec<Red>,
    ) -> Self {
        Self {
            modo,
            secreto: secreto.map(str::to_owned),
            direcciones: LimitePublico::nuevo(proxies),
            autenticados: ventana(max_por_minuto),
            fallidos: ventana(max_por_minuto),
        }
    }

    /// Receptor apagado: el estado por omisión de las pruebas ajenas.
    pub fn apagado() -> Self {
        Self::para_pruebas(ModoProveedorGps::Apagado, None, MAX_INTENTOS_POR_MINUTO)
    }

    pub fn modo(&self) -> ModoProveedorGps {
        self.modo
    }

    /// La IP que cuenta para el límite, con la cadena de proxies de confianza
    /// de la 19 (`API_PROXIES_DE_CONFIANZA`).
    pub fn ip_del_cliente(&self, conexion: IpAddr, cabeceras: &[&str]) -> IpAddr {
        self.direcciones.ip_del_cliente(conexion, cabeceras)
    }

    /// Cuota de los reportes con el secreto correcto.
    pub fn registrar_autenticado(&self, origen: IpAddr) -> Decision {
        self.autenticados.registrar(origen, Instant::now())
    }

    /// Cuota de los intentos rechazados, aparte de la del proveedor.
    pub fn registrar_fallido(&self, origen: IpAddr) -> Decision {
        self.fallidos.registrar(origen, Instant::now())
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
    fn r2_el_limite_cuenta_por_origen_y_por_clase() {
        let runtime = ConfigGpsRuntime::para_pruebas(ModoProveedorGps::Http, Some("s"), 2);
        let ip: IpAddr = "127.0.0.1".parse().unwrap();
        let otra: IpAddr = "10.0.0.9".parse().unwrap();
        assert_eq!(runtime.registrar_autenticado(ip), Decision::Permitido);
        assert_eq!(runtime.registrar_autenticado(ip), Decision::Permitido);
        assert!(matches!(
            runtime.registrar_autenticado(ip),
            Decision::Denegado { .. }
        ));
        assert_eq!(runtime.registrar_autenticado(otra), Decision::Permitido);
        // Los fallos van en su propia ventana: no gastan la del proveedor.
        assert_eq!(runtime.registrar_fallido(ip), Decision::Permitido);
    }
}
