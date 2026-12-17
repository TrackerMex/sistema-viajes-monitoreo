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

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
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

/// Cuántas entradas no vacías de `API_PROXIES_DE_CONFIANZA` no se pudieron
/// leer (H15): solo el conteo, nunca los valores, para el aviso al arrancar.
fn entradas_invalidas(texto: &str) -> usize {
    texto
        .split(',')
        .map(str::trim)
        .filter(|entrada| !entrada.is_empty())
        .filter(|entrada| Red::leer(entrada).is_none())
        .count()
}

/// La clave del límite: la IPv4 tal cual; la IPv6, su red /64.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

/// Segundos enteros hasta `hasta` desde `ahora`, redondeando hacia arriba.
fn segundos_hasta(ahora: Instant, hasta: Instant) -> u64 {
    let espera = hasta.saturating_duration_since(ahora);
    espera.as_secs() + if espera.subsec_nanos() > 0 { 1 } else { 0 }
}

struct Estado {
    visitas: HashMap<Clave, VecDeque<Instant>>,
    /// Candidatas a desalojo por su visita más reciente (montículo mínimo con
    /// borrado perezoso: una entrada solo vale si coincide con el final de su
    /// cola). Se reconstruye si crece más de cuatro veces el tope de claves.
    candidatas: BinaryHeap<Reverse<(Instant, u64, Clave)>>,
    secuencia: u64,
    ultima_poda: Instant,
    /// Hasta cuándo no hay hueco porque todas las claves están bloqueadas:
    /// mientras dure, una dirección nueva se deniega sin recorrer la tabla.
    bloqueado_hasta: Option<Instant>,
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
                candidatas: BinaryHeap::new(),
                secuencia: 0,
                ultima_poda: Instant::now(),
                bloqueado_hasta: None,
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
        // H15: un valor mal escrito se ignora en silencio y todos los
        // visitantes compartirían un solo límite. Solo aviso (sin imprimir
        // los valores): no detiene el servidor.
        let invalidas = entradas_invalidas(&texto);
        if invalidas > 0 {
            tracing::warn!(
                invalidas,
                "API_PROXIES_DE_CONFIANZA tiene entradas inválidas; se ignoran"
            );
        }
        Self::nuevo(leer_proxies(&texto))
    }

    /// La IP que cuenta para el límite: la de la conexión, salvo que venga
    /// de un proxy de confianza y las cabeceras traigan una dirección
    /// anterior no confiable (la más a la derecha). `cabeceras` son **todas**
    /// las cabeceras `X-Forwarded-For` en orden (un proxy puede añadir la
    /// suya como cabecera aparte en vez de fusionarla): se leen como una
    /// sola lista. Una dirección mal formada ignora la cadena entera: cuenta
    /// la conexión.
    pub fn ip_del_cliente(&self, conexion: IpAddr, cabeceras: &[&str]) -> IpAddr {
        if !self.es_proxy(conexion) {
            return conexion;
        }
        let mut direcciones = Vec::new();
        for cabecera in cabeceras {
            for parte in cabecera.split(',') {
                match parte.trim().parse::<IpAddr>() {
                    Ok(ip) => direcciones.push(ip),
                    Err(_) => return conexion,
                }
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
    /// Con la tabla llena, una dirección nueva nunca expulsa a otra
    /// bloqueada: primero salen las vencidas (poda completa como mucho una
    /// vez por segundo) y luego, si hace falta, la no bloqueada más antigua
    /// según el montículo de candidatas; si todas están bloqueadas, la nueva
    /// se deniega hasta que la más próxima se desbloquee.
    pub fn registrar(&self, ip: IpAddr, ahora: Instant) -> Decision {
        let clave = clave_de(ip);
        let mut estado = self
            .estado
            .lock()
            .unwrap_or_else(|veneno| veneno.into_inner());
        if estado.visitas.contains_key(&clave) {
            return self.registrar_en_existente(&mut estado, clave, ahora);
        }
        if estado.visitas.len() >= self.max_direcciones {
            if let Some(hasta) = estado.bloqueado_hasta {
                if ahora < hasta {
                    return Decision::Denegado {
                        reintentar_en_segundos: segundos_hasta(ahora, hasta),
                    };
                }
                estado.bloqueado_hasta = None;
            }
            if ahora.duration_since(estado.ultima_poda) >= Duration::from_secs(1) {
                self.podar(&mut estado, ahora);
                estado.ultima_poda = ahora;
            }
            if estado.visitas.len() >= self.max_direcciones {
                match self.desalojar_una_no_bloqueada(&mut estado, ahora) {
                    Ok(()) => {}
                    Err(hasta) => {
                        estado.bloqueado_hasta = Some(hasta);
                        return Decision::Denegado {
                            reintentar_en_segundos: segundos_hasta(ahora, hasta),
                        };
                    }
                }
            }
        }
        estado.visitas.entry(clave).or_default().push_back(ahora);
        self.apuntar(&mut estado, clave, ahora);
        Decision::Permitido
    }

    fn registrar_en_existente(
        &self,
        estado: &mut Estado,
        clave: Clave,
        ahora: Instant,
    ) -> Decision {
        let visitas = estado
            .visitas
            .get_mut(&clave)
            .unwrap_or_else(|| unreachable!());
        while visitas
            .front()
            .is_some_and(|instante| ahora.duration_since(*instante) >= self.ventana)
        {
            visitas.pop_front();
        }
        if visitas.len() >= self.maximo {
            let primero = *visitas.front().unwrap_or(&ahora);
            // H6/R9: hacia arriba, como en las otras dos denegaciones; con
            // `as_secs()` quedaba hasta un segundo corto y, pasado el tiempo
            // anunciado, la petición volvía a ser denegada.
            return Decision::Denegado {
                reintentar_en_segundos: segundos_hasta(ahora, primero + self.ventana),
            };
        }
        visitas.push_back(ahora);
        self.apuntar(estado, clave, ahora);
        Decision::Permitido
    }

    /// Anota la visita más reciente de una clave como candidata a desalojo.
    /// Si el montículo crece demasiado sobre el tope, se reconstruye desde el
    /// mapa (coste amortizado, nunca por petición en régimen).
    fn apuntar(&self, estado: &mut Estado, clave: Clave, ahora: Instant) {
        estado.secuencia += 1;
        let secuencia = estado.secuencia;
        estado.candidatas.push(Reverse((ahora, secuencia, clave)));
        if estado.candidatas.len() > self.max_direcciones.saturating_mul(4).max(16) {
            estado.candidatas = estado
                .visitas
                .iter()
                .filter_map(|(clave, cola)| {
                    cola.back()
                        .map(|instante| Reverse((*instante, secuencia, *clave)))
                })
                .collect();
        }
    }

    /// Baja las claves cuyas visitas ya salieron de la ventana.
    fn podar(&self, estado: &mut Estado, ahora: Instant) {
        estado.visitas.retain(|_, cola| {
            while cola
                .front()
                .is_some_and(|instante| ahora.duration_since(*instante) >= self.ventana)
            {
                cola.pop_front();
            }
            !cola.is_empty()
        });
    }

    /// Saca la clave no bloqueada de visita más antigua, si la hay. Las
    /// entradas obsoletas del montículo se descartan al pasar. Si todas las
    /// claves están bloqueadas, devuelve hasta cuándo hay que esperar a que
    /// la más próxima se desbloquee, sin expulsar a ninguna.
    fn desalojar_una_no_bloqueada(
        &self,
        estado: &mut Estado,
        ahora: Instant,
    ) -> Result<(), Instant> {
        let mut revisadas: Vec<Reverse<(Instant, u64, Clave)>> = Vec::new();
        let mut hasta: Option<Instant> = None;
        let resultado = loop {
            let Some(candidata @ Reverse((instante, _, clave))) = estado.candidatas.pop() else {
                break Err(hasta.unwrap_or(ahora + self.ventana));
            };
            let Some(cola) = estado.visitas.get_mut(&clave) else {
                continue;
            };
            if cola.back() != Some(&instante) {
                continue;
            }
            while cola
                .front()
                .is_some_and(|frente| ahora.duration_since(*frente) >= self.ventana)
            {
                cola.pop_front();
            }
            if cola.is_empty() {
                estado.visitas.remove(&clave);
                continue;
            }
            if cola.len() < self.maximo {
                estado.visitas.remove(&clave);
                break Ok(());
            }
            let desbloqueo = cola.front().copied().unwrap_or(ahora) + self.ventana;
            hasta = Some(hasta.map_or(desbloqueo, |actual: Instant| actual.min(desbloqueo)));
            revisadas.push(candidata);
        };
        for candidata in revisadas {
            estado.candidatas.push(candidata);
        }
        resultado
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
            limite.ip_del_cliente(ip("198.51.100.4"), &["203.0.113.9"]),
            ip("198.51.100.4")
        );
    }

    #[test]
    fn r9_con_proxy_manda_la_derecha_no_confiable() {
        let limite = LimitePublico::nuevo(leer_proxies("10.0.0.0/8, 192.168.1.1"));
        // Cadena: cliente falso, cliente real, dos proxies de confianza.
        assert_eq!(
            limite.ip_del_cliente(ip("10.1.2.3"), &["203.0.113.9, 198.51.100.8, 10.9.9.9"]),
            ip("198.51.100.8")
        );
        // Toda la cadena es de confianza: manda la primera.
        assert_eq!(
            limite.ip_del_cliente(ip("10.1.2.3"), &["10.5.5.5, 192.168.1.1"]),
            ip("10.5.5.5")
        );
        // Sin cabecera, la conexión.
        assert_eq!(limite.ip_del_cliente(ip("10.1.2.3"), &[]), ip("10.1.2.3"));
    }

    #[test]
    fn r9_cabecera_mal_formada_se_ignora_entera() {
        let limite = LimitePublico::nuevo(leer_proxies("10.0.0.0/8"));
        assert_eq!(
            limite.ip_del_cliente(ip("10.1.2.3"), &["203.0.113.9, no-es-una-ip"]),
            ip("10.1.2.3")
        );
        assert_eq!(limite.ip_del_cliente(ip("10.1.2.3"), &[""]), ip("10.1.2.3"));
    }

    #[test]
    fn r9_tope_de_direcciones_no_crece_sin_fin() {
        // Máximo 2 por ventana: con una visita por clave ninguna está
        // bloqueada y la tabla se mantiene en 3 desalojando las no bloqueadas.
        let limite = LimitePublico::con_parametros(vec![], 2, VENTANA, 3);
        let base = Instant::now();
        for n in 0..50u8 {
            assert_eq!(
                limite.registrar(IpAddr::V4(Ipv4Addr::new(203, 0, 113, n)), base),
                Decision::Permitido
            );
        }
        let guardadas = limite.estado.lock().unwrap().visitas.len();
        assert!(guardadas <= 3, "mapa con {guardadas} claves");
        // La última admitida sigue contando dentro de la ventana.
        assert_eq!(
            limite.registrar(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 49)), base),
            Decision::Permitido
        );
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
    fn r9_entradas_invalidas_de_proxies_se_cuentan_sin_valores() {
        assert_eq!(entradas_invalidas(""), 0);
        assert_eq!(entradas_invalidas("10.0.0.0/8, 192.168.1.1"), 0);
        assert_eq!(entradas_invalidas("basura, 1.2.3.4/99, , 10.0.0.0/8"), 2);
    }

    #[test]
    fn r9_retry_after_redondea_hacia_arriba_y_al_vencer_entra() {
        // H6: denegada con fracción de segundo pendiente, el aviso cubre el
        // entero siguiente; pasado ese tiempo, la petición ya entra.
        let limite = LimitePublico::con_parametros(vec![], 1, Duration::from_secs(60), 100);
        let base = Instant::now();
        let cliente = ip("203.0.113.7");
        assert_eq!(limite.registrar(cliente, base), Decision::Permitido);
        let media = base + Duration::from_millis(500);
        assert_eq!(
            limite.registrar(cliente, media),
            Decision::Denegado {
                reintentar_en_segundos: 60,
            }
        );
        // A los 59,5 s todavía no: queda medio segundo y se anuncia 1.
        assert_eq!(
            limite.registrar(cliente, base + Duration::from_millis(59_500)),
            Decision::Denegado {
                reintentar_en_segundos: 1,
            }
        );
        // Pasado el tiempo anunciado de la primera denegación, entra.
        assert_eq!(
            limite.registrar(cliente, base + Duration::from_secs(60)),
            Decision::Permitido
        );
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

    #[test]
    fn r9_tabla_llena_no_expulsa_direcciones_bloqueadas() {
        // Tope de 3 direcciones, máximo 1 por ventana: las tres quedan
        // bloqueadas y la cuarta no expulsa a ninguna.
        let limite = LimitePublico::con_parametros(vec![], 1, VENTANA, 3);
        let base = Instant::now();
        for n in 1..=3u8 {
            assert_eq!(
                limite.registrar(IpAddr::V4(Ipv4Addr::new(203, 0, 113, n)), base),
                Decision::Permitido
            );
        }
        assert!(matches!(
            limite.registrar(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 4)), base),
            Decision::Denegado { .. }
        ));
        // Un segundo después sigue sin hueco (nadie fue expulsado).
        assert!(matches!(
            limite.registrar(
                IpAddr::V4(Ipv4Addr::new(203, 0, 113, 4)),
                base + Duration::from_secs(1)
            ),
            Decision::Denegado { .. }
        ));
        // Pasada la ventana, la poda libera y la cuarta dirección entra.
        assert_eq!(
            limite.registrar(
                IpAddr::V4(Ipv4Addr::new(203, 0, 113, 4)),
                base + VENTANA + Duration::from_secs(1)
            ),
            Decision::Permitido
        );
    }

    #[test]
    fn r9_tabla_llena_expulsa_primero_las_no_bloqueadas() {
        // Máximo 2: con una visita cada clave no está bloqueada y la más
        // antigua sale para dar hueco a la nueva.
        let limite = LimitePublico::con_parametros(vec![], 2, VENTANA, 3);
        let base = Instant::now();
        for n in 1..=3u8 {
            assert_eq!(
                limite.registrar(IpAddr::V4(Ipv4Addr::new(203, 0, 113, n)), base),
                Decision::Permitido
            );
        }
        assert_eq!(
            limite.registrar(IpAddr::V4(Ipv4Addr::new(203, 0, 113, 4)), base),
            Decision::Permitido
        );
        let guardadas = limite.estado.lock().unwrap().visitas.len();
        assert!(guardadas <= 3, "mapa con {guardadas} claves");
    }

    #[test]
    fn r9_medicion_tabla_llena_mil_altas() {
        let limite = LimitePublico::con_parametros(vec![], 2, VENTANA, MAX_DIRECCIONES);
        let base = Instant::now();
        for n in 0..MAX_DIRECCIONES {
            let ip = Ipv4Addr::from(0xCB00_7100u32 + n as u32);
            assert_eq!(limite.registrar(IpAddr::V4(ip), base), Decision::Permitido);
        }
        let inicio = Instant::now();
        for n in 0..1_000u32 {
            let ip = Ipv4Addr::from(0xCB01_7100u32 + n);
            assert_eq!(
                limite.registrar(IpAddr::V4(ip), base + Duration::from_millis(1)),
                Decision::Permitido
            );
        }
        let duracion = inicio.elapsed();
        eprintln!("1000 altas con la tabla llena (10 000): {duracion:?}");
        assert!(duracion < Duration::from_secs(5), "tardó {duracion:?}");
        assert!(limite.estado.lock().unwrap().visitas.len() <= MAX_DIRECCIONES);
    }
}
