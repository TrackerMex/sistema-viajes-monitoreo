//! Clerk sin Clerk (migracion-auth-roles, «Pruebas sin Clerk real»): llaves
//! RSA generadas al empezar cada binario de prueba (ninguna llave privada se
//! versiona), un JWKS local que cuenta sus peticiones y puede fallar, tardar
//! o cambiar de llaves, un firmador de tokens, un reloj de prueba y la
//! captura de las trazas.

use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use rsa::pkcs1::EncodeRsaPrivateKey;
use rsa::traits::PublicKeyParts;
use rsa::{Generate, PrivateKey};
use serde_json::{Value, json};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use tracker_api::clerk::http::ClienteHttp;
use tracker_api::clerk::verificador::{Reloj, Verificador};
use tracker_api::config::ConfigClerk;
use tracker_api::routes::AppState;

/// Origen de la web de las pruebas, el único en `azp`.
pub const ORIGEN_WEB: &str = "http://localhost:5173";
/// `sub` de los tokens por omisión.
pub const USUARIO_CLERK: &str = "user_2pruebaLector";
/// `sid` de los tokens por omisión.
pub const SESION_CLERK: &str = "sess_2pruebaSesion";

/// Una llave RSA de prueba y su `kid`.
pub struct Llave {
    pub kid: &'static str,
    privada: PrivateKey,
}

fn generar(kid: &'static str) -> Llave {
    Llave {
        kid,
        privada: PrivateKey::generate(),
    }
}

/// La llave con la que firma «Clerk».
pub fn llave_principal() -> &'static Llave {
    static LLAVE: OnceLock<Llave> = OnceLock::new();
    LLAVE.get_or_init(|| generar("ins_prueba_1"))
}

/// Otra llave: la de un atacante, o la que Clerk publica al rotar.
pub fn llave_ajena() -> &'static Llave {
    static LLAVE: OnceLock<Llave> = OnceLock::new();
    LLAVE.get_or_init(|| generar("ins_prueba_2"))
}

impl Llave {
    /// La llave pública en formato JWK, como la publica Clerk.
    pub fn jwk(&self) -> Value {
        self.jwk_con_kid(self.kid)
    }

    pub fn jwk_con_kid(&self, kid: &str) -> Value {
        let publica = self.privada.to_public_key();
        json!({
            "use": "sig",
            "kty": "RSA",
            "kid": kid,
            "alg": "RS256",
            "n": URL_SAFE_NO_PAD.encode(publica.n_bytes()),
            "e": URL_SAFE_NO_PAD.encode(publica.e_bytes()),
        })
    }

    /// Firma `reclamos` con RS256 y el `kid` de la llave.
    pub fn firmar(&self, reclamos: &Value) -> String {
        self.firmar_con_kid(self.kid, reclamos)
    }

    /// Firma con esta llave, pero diciendo que es la de `kid`.
    pub fn firmar_con_kid(&self, kid: &str, reclamos: &Value) -> String {
        let mut cabecera = Header::new(Algorithm::RS256);
        cabecera.kid = Some(kid.to_owned());
        let der = self.privada.to_pkcs1_der().unwrap();
        let llave = EncodingKey::from_rsa_der(der.as_bytes());
        jsonwebtoken::encode(&cabecera, reclamos, &llave).unwrap()
    }

    /// HS256 con la llave pública como secreto: el ataque de confusión de
    /// algoritmo.
    pub fn firmar_hs256_con_la_publica(&self, reclamos: &Value) -> String {
        let mut cabecera = Header::new(Algorithm::HS256);
        cabecera.kid = Some(self.kid.to_owned());
        let publica = self.privada.to_public_key();
        let llave = EncodingKey::from_secret(&publica.n_bytes()).unwrap();
        jsonwebtoken::encode(&cabecera, reclamos, &llave).unwrap()
    }
}

/// Un token sin firma (`alg: none`).
pub fn token_sin_firma(kid: &str, reclamos: &Value) -> String {
    let cabecera = json!({"alg": "none", "typ": "JWT", "kid": kid});
    format!(
        "{}.{}.",
        URL_SAFE_NO_PAD.encode(cabecera.to_string()),
        URL_SAFE_NO_PAD.encode(reclamos.to_string())
    )
}

/// El JWKS con las llaves dadas.
pub fn jwks(llaves: &[Value]) -> Value {
    json!({ "keys": llaves })
}

// ── Reloj de prueba ─────────────────────────────────────────────────────

/// Un reloj que solo avanza a pedido.
pub struct RelojDePrueba {
    ahora: Mutex<SystemTime>,
}

impl RelojDePrueba {
    /// Empieza en la hora real, sin fracciones de segundo.
    pub fn nuevo() -> Arc<Self> {
        let segundos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        Arc::new(Self {
            ahora: Mutex::new(UNIX_EPOCH + Duration::from_secs(segundos)),
        })
    }

    pub fn avanzar(&self, cuanto: Duration) {
        *self.ahora.lock().unwrap() += cuanto;
    }

    /// Segundos Unix de ahora.
    pub fn segundos(&self) -> i64 {
        let ahora = *self.ahora.lock().unwrap();
        i64::try_from(ahora.duration_since(UNIX_EPOCH).unwrap().as_secs()).unwrap()
    }
}

impl Reloj for RelojDePrueba {
    fn ahora(&self) -> SystemTime {
        *self.ahora.lock().unwrap()
    }
}

/// Los reclamos de un token válido de `emisor` a la hora del reloj, como los
/// emite Clerk (v2), con el segundo factor verificado.
pub fn reclamos(emisor: &str, reloj: &RelojDePrueba) -> Value {
    let ahora = reloj.segundos();
    json!({
        "azp": ORIGEN_WEB,
        "exp": ahora + 60,
        "fva": [3, 3],
        "iat": ahora - 1,
        "iss": emisor,
        "jti": "6b2d8e1f0a4c3e5d7f90",
        "nbf": ahora - 11,
        "sid": SESION_CLERK,
        "sts": "active",
        "sub": USUARIO_CLERK,
        "v": 2,
    })
}

// ── JWKS local ──────────────────────────────────────────────────────────

/// Lo que responde el JWKS local.
#[derive(Clone)]
pub enum RespuestaJwks {
    Llaves(Value),
    /// Solo el estado, sin cuerpo.
    Estado(u16),
    /// Las llaves, después de esperar.
    Tarda(Duration, Value),
    /// Un cuerpo cualquiera con estado 200 (JSON inválido o enorme).
    Texto(String),
    /// 302 hacia otra URL que sí tiene llaves.
    Redirige(String),
}

#[derive(Clone)]
struct EstadoJwks {
    respuesta: Arc<Mutex<RespuestaJwks>>,
    peticiones: Arc<AtomicUsize>,
}

/// Un servidor en `127.0.0.1:0` que hace de Frontend API de Clerk: su URL es
/// el emisor y sirve `/.well-known/jwks.json`.
pub struct JwksLocal {
    pub emisor: String,
    estado: EstadoJwks,
}

impl JwksLocal {
    pub async fn iniciar(respuesta: RespuestaJwks) -> Self {
        let escucha = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let emisor = format!("http://127.0.0.1:{}", escucha.local_addr().unwrap().port());
        let estado = EstadoJwks {
            respuesta: Arc::new(Mutex::new(respuesta)),
            peticiones: Arc::new(AtomicUsize::new(0)),
        };
        let app = Router::new()
            .route("/.well-known/jwks.json", get(servir_jwks))
            .with_state(estado.clone());
        tokio::spawn(async move { axum::serve(escucha, app).await });
        Self { emisor, estado }
    }

    /// Con las llaves de `llave_principal()`.
    pub async fn con_la_principal() -> Self {
        Self::iniciar(RespuestaJwks::Llaves(jwks(&[llave_principal().jwk()]))).await
    }

    pub fn responder(&self, respuesta: RespuestaJwks) {
        *self.estado.respuesta.lock().unwrap() = respuesta;
    }

    /// Cuántas veces se pidió el JWKS.
    pub fn peticiones(&self) -> usize {
        self.estado.peticiones.load(Ordering::SeqCst)
    }

    pub fn config(&self) -> ConfigClerk {
        ConfigClerk {
            emisor: self.emisor.clone(),
            partes_autorizadas: vec![ORIGEN_WEB.to_owned()],
        }
    }

    pub fn verificador(&self, reloj: Arc<RelojDePrueba>) -> Arc<Verificador> {
        Arc::new(Verificador::nuevo(
            self.config(),
            ClienteHttp::nuevo().unwrap(),
            reloj,
        ))
    }
}

async fn servir_jwks(State(estado): State<EstadoJwks>) -> Response {
    estado.peticiones.fetch_add(1, Ordering::SeqCst);
    let respuesta = estado.respuesta.lock().unwrap().clone();
    match respuesta {
        RespuestaJwks::Llaves(llaves) => axum::Json(llaves).into_response(),
        RespuestaJwks::Estado(codigo) => StatusCode::from_u16(codigo).unwrap().into_response(),
        RespuestaJwks::Tarda(espera, llaves) => {
            tokio::time::sleep(espera).await;
            axum::Json(llaves).into_response()
        }
        RespuestaJwks::Texto(texto) => {
            ([(header::CONTENT_TYPE, "application/json")], texto).into_response()
        }
        RespuestaJwks::Redirige(destino) => {
            (StatusCode::FOUND, [(header::LOCATION, destino)]).into_response()
        }
    }
}

/// Un pool que nunca se conecta: para el `AppState` de pruebas que no tocan
/// la base.
pub fn pool_sin_base() -> PgPool {
    PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(200))
        .connect_lazy("postgres://nadie@127.0.0.1:9/ninguna")
        .unwrap()
}

pub fn estado(pool: PgPool, verificador: Arc<Verificador>) -> AppState {
    AppState { pool, verificador }
}

// ── Trazas ──────────────────────────────────────────────────────────────

/// Lo que se escribió en las trazas mientras vive su guarda.
#[derive(Clone, Default)]
pub struct Trazas(Arc<Mutex<Vec<u8>>>);

impl Trazas {
    pub fn texto(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }

    pub fn vaciar(&self) {
        self.0.lock().unwrap().clear();
    }
}

impl Write for Trazas {
    fn write(&mut self, datos: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(datos);
        Ok(datos.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Trazas {
    type Writer = Trazas;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

/// Captura las trazas de este hilo (las pruebas `#[tokio::test]` corren en
/// uno solo) hasta que se suelta la guarda.
pub fn capturar_trazas() -> (Trazas, tracing::subscriber::DefaultGuard) {
    let trazas = Trazas::default();
    let suscriptor = tracing_subscriber::fmt()
        .with_writer(trazas.clone())
        .with_ansi(false)
        .with_max_level(tracing::Level::DEBUG)
        .finish();
    (trazas, tracing::subscriber::set_default(suscriptor))
}
