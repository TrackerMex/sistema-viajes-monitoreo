//! Límite de peticiones de la ruta pública sin sesión
//! (specs/enlace-publico-seguimiento, R9): ventana deslizante en memoria por
//! IP, sin crate nuevo. La memoria está acotada: nunca guarda más de
//! `max_direcciones` claves, podando las vencidas y desalojando la menos
//! reciente al llenarse.
//!
//! La IP del cliente es la de la conexión. `X-Forwarded-For` solo cuenta si
//! la conexión viene de un proxy declarado en `API_PROXIES_DE_CONFIANZA` (redes
//! separadas por comas, vacía por omisión): se toma la dirección más a la
//! derecha que no sea de un proxy de confianza. Las direcciones IPv6 se
//! agrupan por su red /64.

use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Peticiones permitidas por ventana (R9).
pub const MAXIMO_POR_MINUTO: usize = 120;
/// Ventana del límite.
pub const VENTANA: Duration = Duration::from_secs(60);
/// Tope de direcciones seguidas a la vez.
pub const MAX_DIRECCIONES: usize = 10_000;

/// Una red de proxies de confianza (host o CIDR).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Red {
    V4(Ipv4Addr, u8),
    V6(Ipv6Addr, u8),
}

impl Red {
    /// Interpreta `ip` o `ip/prefijo`; `None` si no es una red válida.
    pub fn leer(texto: &str) -> Option<Self> {
        let (direccion, prefijo): (&str, Option<u8>) = match texto.trim().split_once('/') {
            Some((direccion, prefijo)) => (direccion, Some(prefijo.trim().parse().ok()?)),
            None => (texto.trim(), None),
        };
        match direccion.parse::<IpAddr>().ok()? {
            IpAddr::V4(ip) => {
                let prefijo = prefijo.unwrap_or(32);
                if prefijo > 32 {
                    return None;
                }
                Some(Self::V4(ip, prefijo))
            }
            IpAddr::V6(ip) => {
                let prefijo = prefijo.unwrap_or(128);
                if prefijo > 128 {
                    return None;
                }
                Some(Self::V6(ip, prefijo))
            }
        }
    }

    fn contiene(&self, ip: IpAddr) -> bool {
        match (*self, ip) {
            (Self::V4(red, prefijo), IpAddr::V4(ip)) => {
                prefijo == 0
                    || mascara(u128::from(u32::from(ip)) << 96, prefijo)
                        == mascara(u128::from(u32::from(red)) << 96, prefijo)
            }
            (Self::V6(red, prefijo), IpAddr::V6(ip)) => {
                prefijo == 0
                    || mascara(u128::from(ip), prefijo) == mascara(u128::from(red), prefijo)
            }
            (Self::V4(_, _), IpAddr::V6(ip)) => match ip.to_ipv4_mapped() {
                Some(ip) => self.contiene(IpAddr::V4(ip)),
                None => false,
            },
            (Self::V6(_, _), IpAddr::V4(_)) => false,
        }
    }
}

fn mascara(valor: u128, prefijo: u8) -> u128 {
    if prefijo == 0 {
        0
    } else if prefijo >= 128 {
        valor
    } else {
        valor & (u128::MAX << (128 - prefijo))
    }
}

/// Las redes de `API_PROXIES_DE_CONFIANZA`: separadas por comas; las entradas
/// inválidas se ignoran (cerrar confianzas de más nunca abre la puerta).
pub fn leer_proxies(texto: &str) -> Vec<Red> {
    texto.split(',').filter_map(Red::leer).collect()
}

/// La clave del límite: la IPv4 tal cual; la IPv6, su red /64.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Clave {
    V4(Ipv4Addr),
    V6(u64),
}

fn clave_de(ip: IpAddr) -> Clave {
    match ip {
        IpAddr::V4(ip) => Clave::V4(ip),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(ip) => Clave::V4(ip),
            None => Clave::V6((u128::from(ip) >> 64) as u64),
        },
    }
}

/// El resultado de registrar una petición.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Permitido,
    /// Segundos hasta que la ventana deje pasar otra petición.
    Denegado {
        reintentar_en_segundos: u64,
    },
}

struct Estado {
    visitas: HashMap<Clave, VecDeque<Instant>>,
}

/// Contador en memoria de la ruta pública. Compartido tras un `Mutex`: cada
/// comprobación es corta y sin esperas dentro del bloqueo.
pub struct LimitePublico {
    estado: Mutex<Estado>,
    proxies: Vec<Red>,
    maximo: usize,
    ventana: Duration,
    max_direcciones: usize,
}

impl LimitePublico {
    /// Límite de la spec (120/min) con los proxies indicados.
    pub fn nuevo(proxies: Vec<Red>) -> Self {
        Self::con_parametros(proxies, MAXIMO_POR_MINUTO, VENTANA, MAX_DIRECCIONES)
    }

    /// Como [`nuevo`](Self::nuevo) con topes explícitos (pruebas).
    pub fn con_parametros(
        proxies: Vec<Red>,
        maximo: usize,
        ventana: Duration,
        max_direcciones: usize,
    ) -> Self {
        Self {
            estado: Mutex::new(Estado {
                visitas: HashMap::new(),
            }),
            proxies,
            maximo,
            ventana,
            max_direcciones,
        }
    }

    /// Lee `API_PROXIES_DE_CONFIANZA` del entorno (vacía por omisión).
    pub fn desde_entorno() -> Self {
        let texto = std::env::var("API_PROXIES_DE_CONFIANZA").unwrap_or_default();
        Self::nuevo(leer_proxies(&texto))
    }

    /// La IP que cuenta para el límite: la de la conexión, salvo que venga
    /// de un proxy de confianza y la cabecera traiga una dirección anterior
    /// no confiable (la más a la derecha). Una cabecera mal formada se
    /// ignora entera: cuenta la conexión.
    pub fn ip_del_cliente(&self, conexion: IpAddr, xff: Option<&str>) -> IpAddr {
        if !self.es_proxy(conexion) {
            return conexion;
        }
        let Some(xff) = xff else { return conexion };
        let mut direcciones = Vec::new();
        for parte in xff.split(',') {
            match parte.trim().parse::<IpAddr>() {
                Ok(ip) => direcciones.push(ip),
                Err(_) => return conexion,
            }
        }
        for ip in direcciones.iter().rev() {
            if !self.es_proxy(*ip) {
                return *ip;
            }
        }
        direcciones.first().copied().unwrap_or(conexion)
    }

    fn es_proxy(&self, ip: IpAddr) -> bool {
        self.proxies.iter().any(|red| red.contiene(ip))
    }

    /// Registra una petición de `ip` en `ahora` y dice si pasa. Las
    /// denegadas no se cuentan: la ventana solo guarda las admitidas.
    pub fn registrar(&self, ip: IpAddr, ahora: Instant) -> Decision {
        let clave = clave_de(ip);
        let mut estado = self
            .estado
            .lock()
            .unwrap_or_else(|veneno| veneno.into_inner());
        if !estado.visitas.contains_key(&clave) && estado.visitas.len() >= self.max_direcciones {
            self.desalojar(&mut estado, ahora);
        }
        let visitas = estado.visitas.entry(clave).or_default();
        while visitas
            .front()
            .is_some_and(|instante| ahora.duration_since(*instante) >= self.ventana)
        {
            visitas.pop_front();
        }
        if visitas.len() >= self.maximo {
            let primero = *visitas.front().unwrap_or(&ahora);
            let espera = self.ventana.saturating_sub(ahora.duration_since(primero));
            return Decision::Denegado {
                reintentar_en_segundos: espera.as_secs().max(1),
            };
        }
        visitas.push_back(ahora);
        Decision::Permitido
    }

    /// Baja las claves vencidas; si aún falta hueco, sale la de visita más
    /// antigua. Nunca deja el mapa por encima del tope.
    fn desalojar(&self, estado: &mut Estado, ahora: Instant) {
        estado.visitas.retain(|_, cola| {
            while cola
                .front()
                .is_some_and(|instante| ahora.duration_since(*instante) >= self.ventana)
            {
                cola.pop_front();
            }
            !cola.is_empty()
        });
        while estado.visitas.len() >= self.max_direcciones {
            let mas_vieja = estado
                .visitas
                .iter()
                .min_by_key(|(_, cola)| cola.back().copied())
                .map(|(clave, _)| *clave);
            match mas_vieja {
                Some(clave) => {
                    estado.visitas.remove(&clave);
                }
                None => break,
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn ip(texto: &str) -> IpAddr {
        texto.parse().unwrap()
    }

    #[test]
    fn r9_permite_120_y_deniega_la_121_con_espera() {
        let limite = LimitePublico::nuevo(vec![]);
        let base = Instant::now();
        let cliente = ip("203.0.113.7");
        for i in 0..MAXIMO_POR_MINUTO {
            assert_eq!(
                limite.registrar(cliente, base + Duration::from_millis(i as u64)),
                Decision::Permitido,
                "petición {i}"
            );
        }
        match limite.registrar(cliente, base + Duration::from_millis(200)) {
            Decision::Denegado {
                reintentar_en_segundos,
            } => assert!((59..=60).contains(&reintentar_en_segundos)),
            otra => panic!("debió denegar: {otra:?}"),
        }
        // Otra dirección no hereda el límite.
        assert_eq!(
            limite.registrar(ip("203.0.113.8"), base),
            Decision::Permitido
        );
        // Pasada la ventana, la primera dirección vuelve a pasar.
        assert_eq!(
            limite.registrar(cliente, base + VENTANA + Duration::from_secs(1)),
            Decision::Permitido
        );
    }

    #[test]
    fn r9_ipv6_cuenta_por_red_64() {
        let limite = LimitePublico::con_parametros(vec![], 2, VENTANA, MAX_DIRECCIONES);
        let base = Instant::now();
        assert_eq!(
            limite.registrar(ip("2001:db8:abcd:12::1"), base),
            Decision::Permitido
        );
        assert_eq!(
            limite.registrar(ip("2001:db8:abcd:12::ffff"), base),
            Decision::Permitido
        );
        // La tercera en la misma /64 ya no pasa, aunque sea otra dirección.
        assert!(matches!(
            limite.registrar(ip("2001:db8:abcd:12::2"), base),
            Decision::Denegado { .. }
        ));
        // Otra /64 es otra clave.
        assert_eq!(
            limite.registrar(ip("2001:db8:abcd:13::1"), base),
            Decision::Permitido
        );
    }

    #[test]
    fn r9_ipv6_mapeada_cuenta_como_ipv4() {
        let limite = LimitePublico::con_parametros(vec![], 1, VENTANA, MAX_DIRECCIONES);
        let base = Instant::now();
        assert_eq!(limite.registrar(ip("192.0.2.9"), base), Decision::Permitido);
        assert!(matches!(
            limite.registrar(ip("::ffff:c000:209"), base),
            Decision::Denegado { .. }
        ));
    }

    #[test]
    fn r9_sin_proxy_la_cabecera_no_cuenta() {
        let limite = LimitePublico::nuevo(vec![]);
        assert_eq!(
            limite.ip_del_cliente(ip("198.51.100.4"), Some("203.0.113.9")),
            ip("198.51.100.4")
        );
    }

    #[test]
    fn r9_con_proxy_manda_la_derecha_no_confiable() {
        let limite = LimitePublico::nuevo(leer_proxies("10.0.0.0/8, 192.168.1.1"));
        // Cadena: cliente falso, cliente real, dos proxies de confianza.
        assert_eq!(
            limite.ip_del_cliente(ip("10.1.2.3"), Some("203.0.113.9, 198.51.100.8, 10.9.9.9")),
            ip("198.51.100.8")
        );
        // Toda la cadena es de confianza: manda la primera.
        assert_eq!(
            limite.ip_del_cliente(ip("10.1.2.3"), Some("10.5.5.5, 192.168.1.1")),
            ip("10.5.5.5")
        );
        // Sin cabecera, la conexión.
        assert_eq!(limite.ip_del_cliente(ip("10.1.2.3"), None), ip("10.1.2.3"));
    }

    #[test]
    fn r9_cabecera_mal_formada_se_ignora_entera() {
        let limite = LimitePublico::nuevo(leer_proxies("10.0.0.0/8"));
        assert_eq!(
            limite.ip_del_cliente(ip("10.1.2.3"), Some("203.0.113.9, no-es-una-ip")),
            ip("10.1.2.3")
        );
        assert_eq!(
            limite.ip_del_cliente(ip("10.1.2.3"), Some("")),
            ip("10.1.2.3")
        );
    }

    #[test]
    fn r9_tope_de_direcciones_no_crece_sin_fin() {
        let limite = LimitePublico::con_parametros(vec![], 1, VENTANA, 3);
        let base = Instant::now();
        for n in 0..50u8 {
            assert_eq!(
                limite.registrar(IpAddr::V4(Ipv4Addr::new(203, 0, 113, n)), base),
                Decision::Permitido
            );
        }
        let guardadas = limite.estado.lock().unwrap().visitas.len();
        assert!(guardadas <= 3, "mapa con {guardadas} claves");
        // Las ya admitidas dentro de la ventana siguen contando.
        assert!(matches!(
            limite.registrar(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 49)), base),
            Decision::Denegado { .. }
        ));
    }

    #[test]
    fn r9_leer_proxies_ignora_entradas_invalidas() {
        let redes = leer_proxies(" 10.0.0.0/8, basura, 192.168.1.1, 2001:db8::/32, 1.2.3.4/99 ");
        assert_eq!(redes.len(), 3);
    }

    #[test]
    fn r9_ventana_deslizante_libera_de_a_poco() {
        let limite = LimitePublico::con_parametros(vec![], 2, Duration::from_secs(10), 100);
        let base = Instant::now();
        let cliente = ip("203.0.113.7");
        assert_eq!(limite.registrar(cliente, base), Decision::Permitido);
        assert_eq!(
            limite.registrar(cliente, base + Duration::from_secs(5)),
            Decision::Permitido
        );
        assert!(matches!(
            limite.registrar(cliente, base + Duration::from_secs(6)),
            Decision::Denegado { .. }
        ));
        // A los 11 s salió la primera visita y cabe otra.
        assert_eq!(
            limite.registrar(cliente, base + Duration::from_secs(11)),
            Decision::Permitido
        );
    }
}
