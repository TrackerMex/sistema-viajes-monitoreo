//! Verificador del token de sesión de Clerk (migracion-auth-roles, R2–R4).
//!
//! El token llega solo en `Authorization: Bearer` (la cookie `__session` se
//! ignora). Se acepta solo RS256 con una llave del JWKS de la instancia
//! (`<CLERK_ISSUER>/.well-known/jwks.json`), y después se revisan tiempos,
//! emisor, `azp`, `sub`, `sid` y `sts`. El motivo de un rechazo va a la
//! traza, nunca el token.
//!
//! Las llaves se guardan en memoria y se piden de nuevo solo si tienen más
//! de 1 h o si llega un `kid` desconocido (a lo más una vez por minuto), con
//! una sola petición en curso. Si el JWKS falla, se siguen usando las llaves
//! de menos de 24 h; sin ellas, toda ruta con sesión responde 503 (R4), y no
//! se vuelve a intentar hasta 30 s después.

use std::collections::HashMap;
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::http::{HeaderMap, Request, header};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use http_body_util::Full;
use jsonwebtoken::errors::ErrorKind;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::Mutex;

use crate::clerk::http::{ClienteHttp, ErrorHttp};
use crate::config::ConfigClerk;

/// Tolerancia de `exp` y `nbf`, en segundos.
const TOLERANCIA: i64 = 5;
/// Edad a partir de la cual las llaves se piden de nuevo.
const VIGENCIA: Duration = Duration::from_secs(60 * 60);
/// Edad máxima de las llaves si el JWKS no responde.
const VIDA_MAXIMA: Duration = Duration::from_secs(24 * 60 * 60);
/// Mínimo entre dos peticiones por un `kid` desconocido.
const ENTRE_KID_DESCONOCIDOS: Duration = Duration::from_secs(60);
/// Espera tras una petición fallida antes de intentar otra.
const ESPERA_TRAS_FALLA: Duration = Duration::from_secs(30);
/// Límites de la petición al JWKS.
const LIMITE_JWKS: Duration = Duration::from_secs(3);
const MAXIMO_JWKS: usize = 64 * 1024;

/// La hora de ahora. Se inyecta para probar los tiempos sin esperar
/// (`docs/architecture.md`: hay traits para el reloj).
pub trait Reloj: Send + Sync {
    fn ahora(&self) -> SystemTime;
}

/// El reloj del sistema.
pub struct RelojDelSistema;

impl Reloj for RelojDelSistema {
    fn ahora(&self) -> SystemTime {
        SystemTime::now()
    }
}

/// Por qué se rechazó un token. Va a la traza; la respuesta es siempre la
/// misma (R2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    SinCabecera,
    Formato,
    Algoritmo,
    KidDesconocido,
    Firma,
    Vencido,
    AunNoValido,
    Emisor,
    Azp,
    SinSub,
    SesionPendiente,
}

impl Motivo {
    pub fn como_texto(self) -> &'static str {
        match self {
            Self::SinCabecera => "sin_cabecera",
            Self::Formato => "formato",
            Self::Algoritmo => "algoritmo",
            Self::KidDesconocido => "kid_desconocido",
            Self::Firma => "firma",
            Self::Vencido => "vencido",
            Self::AunNoValido => "aun_no_valido",
            Self::Emisor => "emisor",
            Self::Azp => "azp",
            Self::SinSub => "sin_sub",
            Self::SesionPendiente => "sesion_pendiente",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorDeVerificacion {
    /// El token no sirve: 401 `sin_sesion`.
    Invalido(Motivo),
    /// No hay llaves de menos de 24 h: 503 `autenticacion_no_disponible`.
    NoDisponible,
}

/// Lo que dice un token válido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SesionClerk {
    /// `sub`: el usuario de Clerk (`user_…`).
    pub usuario_clerk: String,
    /// `sid`: la sesión.
    pub sesion: String,
    /// Si el segundo valor de `fva` es 0 o más: el segundo factor se
    /// verificó en esta sesión (R11).
    pub segundo_factor: bool,
}

/// Las llaves en memoria y cuándo se pidieron.
#[derive(Default)]
struct Llaves {
    por_kid: HashMap<String, DecodingKey>,
    /// Cuándo se obtuvieron las llaves de `por_kid`.
    obtenidas: Option<SystemTime>,
    /// Cuándo se intentó la última petición, bien o mal.
    ultimo_intento: Option<SystemTime>,
    /// Cuándo falló la última petición, si la última falló.
    ultima_falla: Option<SystemTime>,
    /// Sube con cada petición terminada: quien esperaba su turno sabe que
    /// otro ya pidió.
    generacion: u64,
}

pub struct Verificador {
    emisor: String,
    url_jwks: String,
    partes_autorizadas: Vec<String>,
    http: ClienteHttp,
    reloj: Arc<dyn Reloj>,
    llaves: RwLock<Llaves>,
    /// Una sola petición al JWKS en curso.
    turno: Mutex<()>,
}

#[derive(Deserialize)]
struct CabeceraJws {
    alg: Option<String>,
    kid: Option<String>,
}

#[derive(Deserialize)]
struct Reclamos {
    exp: Option<i64>,
    nbf: Option<i64>,
    iss: Option<String>,
    azp: Option<String>,
    sub: Option<String>,
    sid: Option<String>,
    sts: Option<String>,
    fva: Option<Vec<i64>>,
}

impl Verificador {
    /// No pide el JWKS: la primera petición con sesión lo hace. Así la API
    /// arranca aunque Clerk no responda.
    pub fn nuevo(config: ConfigClerk, http: ClienteHttp, reloj: Arc<dyn Reloj>) -> Self {
        let url_jwks = format!("{}/.well-known/jwks.json", config.emisor);
        Self {
            emisor: config.emisor,
            url_jwks,
            partes_autorizadas: config.partes_autorizadas,
            http,
            reloj,
            llaves: RwLock::new(Llaves::default()),
            turno: Mutex::new(()),
        }
    }

    /// Verifica el token de `Authorization`. Sin llaves utilizables responde
    /// `NoDisponible` a todo, también a una petición sin token (R4).
    pub async fn verificar(
        &self,
        cabeceras: &HeaderMap,
    ) -> Result<SesionClerk, ErrorDeVerificacion> {
        self.llave(None).await?;
        match self.verificar_token(cabeceras).await {
            Ok(sesion) => Ok(sesion),
            Err(Rechazo::NoDisponible) => Err(ErrorDeVerificacion::NoDisponible),
            Err(Rechazo::Invalido { motivo, sid }) => {
                tracing::info!(
                    motivo = motivo.como_texto(),
                    sid = ?sid,
                    "token de Clerk rechazado"
                );
                Err(ErrorDeVerificacion::Invalido(motivo))
            }
        }
    }

    async fn verificar_token(&self, cabeceras: &HeaderMap) -> Result<SesionClerk, Rechazo> {
        let token = token_de(cabeceras)?;
        let mut partes = token.split('.');
        let (Some(cabecera), Some(_), Some(_), None) =
            (partes.next(), partes.next(), partes.next(), partes.next())
        else {
            return Err(Motivo::Formato.into());
        };
        let cabecera: CabeceraJws = URL_SAFE_NO_PAD
            .decode(cabecera)
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .ok_or(Motivo::Formato)?;
        if cabecera.alg.as_deref() != Some("RS256") {
            return Err(Motivo::Algoritmo.into());
        }
        let kid = cabecera.kid.ok_or(Motivo::KidDesconocido)?;
        let llave = self
            .llave(Some(&kid))
            .await
            .map_err(|_| Rechazo::NoDisponible)?
            .ok_or(Motivo::KidDesconocido)?;

        // Solo la firma con jsonwebtoken; tiempos y reclamos, abajo, con el
        // reloj inyectado.
        let mut validacion = Validation::new(Algorithm::RS256);
        validacion.validate_exp = false;
        validacion.validate_nbf = false;
        validacion.validate_aud = false;
        validacion.required_spec_claims.clear();
        validacion.leeway = 0;
        let reclamos = jsonwebtoken::decode::<Reclamos>(token, &llave, &validacion)
            .map_err(|error| match error.kind() {
                ErrorKind::InvalidSignature => Motivo::Firma,
                ErrorKind::InvalidAlgorithm | ErrorKind::InvalidAlgorithmName => Motivo::Algoritmo,
                _ => Motivo::Formato,
            })?
            .claims;
        self.revisar(reclamos)
    }

    /// Tiempos, emisor, `azp`, `sub`, `sid` y `sts` de un token ya firmado.
    fn revisar(&self, reclamos: Reclamos) -> Result<SesionClerk, Rechazo> {
        let sid = reclamos.sid.clone().filter(|sid| !sid.is_empty());
        let rechazo = |motivo| Rechazo::Invalido {
            motivo,
            sid: sid.clone(),
        };
        let ahora = segundos_unix(self.reloj.ahora());
        let (Some(exp), Some(nbf)) = (reclamos.exp, reclamos.nbf) else {
            return Err(rechazo(Motivo::Formato));
        };
        if ahora >= exp.saturating_add(TOLERANCIA) {
            return Err(rechazo(Motivo::Vencido));
        }
        if nbf > ahora.saturating_add(TOLERANCIA) {
            return Err(rechazo(Motivo::AunNoValido));
        }
        if reclamos.iss.as_deref() != Some(self.emisor.as_str()) {
            return Err(rechazo(Motivo::Emisor));
        }
        if let Some(azp) = &reclamos.azp
            && !self.partes_autorizadas.contains(azp)
        {
            return Err(rechazo(Motivo::Azp));
        }
        let sub = reclamos.sub.filter(|sub| !sub.is_empty());
        let (Some(usuario_clerk), Some(sesion)) = (sub, sid.clone()) else {
            return Err(rechazo(Motivo::SinSub));
        };
        if reclamos.sts.as_deref().is_some_and(|sts| sts != "active") {
            return Err(rechazo(Motivo::SesionPendiente));
        }
        let segundo_factor = reclamos
            .fva
            .as_ref()
            .and_then(|fva| fva.get(1))
            .is_some_and(|minutos| *minutos >= 0);
        Ok(SesionClerk {
            usuario_clerk,
            sesion,
            segundo_factor,
        })
    }

    /// La llave de `kid`, pidiendo el JWKS si hace falta. `Ok(None)` si no
    /// está; `NoDisponible` si no hay llaves de menos de 24 h. Con `None`,
    /// solo se asegura de tener llaves.
    async fn llave(&self, kid: Option<&str>) -> Result<Option<DecodingKey>, ErrorDeVerificacion> {
        let (pedir, generacion) = {
            let llaves = self.leer();
            (self.hay_que_pedir(&llaves, kid), llaves.generacion)
        };
        if pedir {
            let _turno = self.turno.lock().await;
            // Si mientras esperaba otro pidió, se usa lo que trajo.
            let sigue = {
                let llaves = self.leer();
                llaves.generacion == generacion && self.hay_que_pedir(&llaves, kid)
            };
            if sigue {
                self.pedir_jwks().await;
            }
        }
        let llaves = self.leer();
        let ahora = self.reloj.ahora();
        if !llaves
            .obtenidas
            .is_some_and(|cuando| edad(cuando, ahora) < VIDA_MAXIMA)
        {
            return Err(ErrorDeVerificacion::NoDisponible);
        }
        Ok(kid.and_then(|kid| llaves.por_kid.get(kid).cloned()))
    }

    fn hay_que_pedir(&self, llaves: &Llaves, kid: Option<&str>) -> bool {
        let ahora = self.reloj.ahora();
        let reciente = |cuando: Option<SystemTime>, lapso| {
            cuando.is_some_and(|cuando| edad(cuando, ahora) < lapso)
        };
        if reciente(llaves.ultima_falla, ESPERA_TRAS_FALLA) {
            return false;
        }
        if !reciente(llaves.obtenidas, VIGENCIA) {
            return true;
        }
        kid.is_some_and(|kid| !llaves.por_kid.contains_key(kid))
            && !reciente(llaves.ultimo_intento, ENTRE_KID_DESCONOCIDOS)
    }

    /// Pide el JWKS y guarda el resultado. Una falla deja las llaves que
    /// había y una traza de aviso.
    async fn pedir_jwks(&self) {
        let inicio = self.reloj.ahora();
        let resultado = self.descargar_jwks().await;
        let mut llaves = self.llaves.write().unwrap_or_else(PoisonError::into_inner);
        llaves.ultimo_intento = Some(inicio);
        llaves.generacion = llaves.generacion.wrapping_add(1);
        match resultado {
            Ok(por_kid) => {
                tracing::debug!(llaves = por_kid.len(), "JWKS de Clerk actualizado");
                llaves.por_kid = por_kid;
                llaves.obtenidas = Some(inicio);
                llaves.ultima_falla = None;
            }
            Err(motivo) => {
                llaves.ultima_falla = Some(inicio);
                let edad_horas = llaves
                    .obtenidas
                    .map(|cuando| edad(cuando, inicio).as_secs() / 3600);
                tracing::warn!(
                    %motivo,
                    edad_de_las_llaves_horas = ?edad_horas,
                    "no se pudo pedir el JWKS de Clerk; se siguen usando las llaves de \
                     menos de 24 h, si las hay"
                );
            }
        }
    }

    async fn descargar_jwks(&self) -> Result<HashMap<String, DecodingKey>, String> {
        let peticion = Request::get(&self.url_jwks)
            .header(header::ACCEPT, "application/json")
            .body(Full::default())
            .map_err(|error| format!("URL del JWKS inválida: {error}"))?;
        let respuesta = self
            .http
            .pedir(peticion, LIMITE_JWKS, MAXIMO_JWKS)
            .await
            .map_err(|error: ErrorHttp| error.como_texto())?;
        if respuesta.estado != axum::http::StatusCode::OK {
            return Err(format!("respondió {}", respuesta.estado.as_u16()));
        }
        let llaves = llaves_del_jwks(&respuesta.cuerpo)?;
        if llaves.is_empty() {
            return Err("no trae ninguna llave RSA de firma".to_owned());
        }
        Ok(llaves)
    }

    fn leer(&self) -> RwLockReadGuard<'_, Llaves> {
        self.llaves.read().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Las llaves RSA con `kid`, y con `use` `sig` y `alg` `RS256` si los traen.
fn llaves_del_jwks(cuerpo: &[u8]) -> Result<HashMap<String, DecodingKey>, String> {
    let jwks: Value =
        serde_json::from_slice(cuerpo).map_err(|_| "no es un JWKS legible".to_owned())?;
    let lista = jwks
        .get("keys")
        .and_then(Value::as_array)
        .ok_or("no es un JWKS legible")?;
    let texto =
        |llave: &Value, campo: &str| llave.get(campo).and_then(Value::as_str).map(str::to_owned);
    let mut llaves = HashMap::new();
    for llave in lista {
        let util = texto(llave, "kty").as_deref() == Some("RSA")
            && texto(llave, "use")
                .as_deref()
                .is_none_or(|uso| uso == "sig")
            && texto(llave, "alg")
                .as_deref()
                .is_none_or(|alg| alg == "RS256");
        let (Some(kid), Some(n), Some(e)) = (
            texto(llave, "kid").filter(|kid| !kid.is_empty()),
            texto(llave, "n"),
            texto(llave, "e"),
        ) else {
            continue;
        };
        if !util {
            continue;
        }
        if let Ok(decodificadora) = DecodingKey::from_rsa_components(&n, &e) {
            llaves.insert(kid, decodificadora);
        }
    }
    Ok(llaves)
}

/// El token de la única cabecera `Authorization` con esquema `Bearer`.
fn token_de(cabeceras: &HeaderMap) -> Result<&str, Rechazo> {
    let mut valores = cabeceras.get_all(header::AUTHORIZATION).iter();
    let (Some(valor), None) = (valores.next(), valores.next()) else {
        return Err(if cabeceras.contains_key(header::AUTHORIZATION) {
            Motivo::Formato
        } else {
            Motivo::SinCabecera
        }
        .into());
    };
    let texto = valor.to_str().map_err(|_| Motivo::Formato)?;
    let (esquema, token) = texto.trim().split_once(' ').unwrap_or((texto.trim(), ""));
    if !esquema.eq_ignore_ascii_case("bearer") {
        return Err(Motivo::SinCabecera.into());
    }
    let token = token.trim();
    if token.is_empty() || token.contains(char::is_whitespace) {
        return Err(Motivo::Formato.into());
    }
    Ok(token)
}

fn edad(cuando: SystemTime, ahora: SystemTime) -> Duration {
    ahora.duration_since(cuando).unwrap_or_default()
}

fn segundos_unix(cuando: SystemTime) -> i64 {
    cuando
        .duration_since(UNIX_EPOCH)
        .map(|lapso| i64::try_from(lapso.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// Un rechazo interno, con el `sid` si el token ya estaba firmado.
enum Rechazo {
    Invalido { motivo: Motivo, sid: Option<String> },
    NoDisponible,
}

impl From<Motivo> for Rechazo {
    fn from(motivo: Motivo) -> Self {
        Self::Invalido { motivo, sid: None }
    }
}
