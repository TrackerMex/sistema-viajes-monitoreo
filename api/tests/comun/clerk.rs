//! Clerk sin Clerk (migracion-auth-roles, «Pruebas sin Clerk real»): llaves
//! RSA generadas al empezar cada binario de prueba (ninguna llave privada se
//! versiona), un JWKS local que cuenta sus peticiones y puede fallar, tardar
//! o cambiar de llaves, un firmador de tokens, un reloj de prueba y la
//! captura de las trazas.

use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};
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
use tokio::sync::Notify;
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

    pub fn poner(&self, ahora: SystemTime) {
        *self.ahora.lock().unwrap() = ahora;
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

/// Un reloj que no avanza.
pub struct RelojFijo(pub SystemTime);

impl Reloj for RelojFijo {
    fn ahora(&self) -> SystemTime {
        self.0
    }
}

/// El reloj de la API en la fecha ancla de las fotografías: 2026-12-11
/// 12:00:00 -06:00 (`FECHA_ANCLA`; migracion-lectura-viajes).
pub fn reloj_en_fecha_ancla() -> Arc<RelojFijo> {
    Arc::new(RelojFijo(
        UNIX_EPOCH + Duration::from_secs(super::FECHA_ANCLA.unsigned_abs()),
    ))
}

/// El estado de la API de las pruebas: el reloj de la API, el que da «ahora»
/// a las rutas de lectura, queda en la fecha ancla. El verificador lleva su
/// propio reloj (el de los tokens).
pub fn estado(pool: PgPool, verificador: Arc<Verificador>) -> AppState {
    AppState {
        pool,
        verificador,
        reloj: reloj_en_fecha_ancla(),
        gps: Arc::new(tracker_api::gps::ConfigGpsRuntime::apagado()),
        // Canal del motor vacío en las pruebas (motor-reglas, R17).
        eventos: tokio::sync::broadcast::channel(16).0,
    }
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
///
/// `tracing` guarda el interés de cada evento por proceso, no por hilo: con un
/// único suscriptor vivo, si otra prueba emite primero el evento desde un hilo
/// sin suscriptor, queda apagado también aquí. El suscriptor global, que
/// descarta su salida, lo mantiene encendido en todos los hilos.
pub fn capturar_trazas() -> (Trazas, tracing::subscriber::DefaultGuard) {
    static GLOBAL: Once = Once::new();
    GLOBAL.call_once(|| {
        let descarta = tracing_subscriber::fmt()
            .with_writer(std::io::sink)
            .with_max_level(tracing::Level::DEBUG)
            .finish();
        tracing::subscriber::set_global_default(descarta)
            .expect("ninguna prueba instala otro suscriptor global");
    });
    let trazas = Trazas::default();
    let suscriptor = tracing_subscriber::fmt()
        .with_writer(trazas.clone())
        .with_ansi(false)
        .with_max_level(tracing::Level::DEBUG)
        .finish();
    (trazas, tracing::subscriber::set_default(suscriptor))
}

// ── Clerk falso de la Backend API ───────────────────────────────────────

/// Texto que llevan todas las respuestas del Clerk falso: nunca debe salir
/// en la salida ni en las trazas de `tracker-api clerk` (R23).
pub const MARCADOR_CLERK: &str = "MARCADOR-RESPUESTA-CLERK";

/// La clave de la Backend API de las pruebas: no es una clave.
pub fn clave_secreta_de_prueba() -> String {
    ["sk", "test", "no", "es", "una", "clave", "real"].join("_")
}

/// Una petición que recibió el Clerk falso.
#[derive(Debug, Clone)]
pub struct PeticionClerk {
    pub metodo: String,
    /// Ruta con la consulta (`/v1/users?external_id=4`).
    pub ruta: String,
    pub cuerpo: Option<Value>,
}

impl PeticionClerk {
    /// Si cambia algo en Clerk (todo lo que no es GET).
    pub fn cambia(&self) -> bool {
        self.metodo != "GET"
    }

    /// Las claves del cuerpo JSON, ordenadas.
    pub fn campos(&self) -> Vec<String> {
        let mut campos: Vec<String> = self
            .cuerpo
            .as_ref()
            .and_then(Value::as_object)
            .map(|objeto| objeto.keys().cloned().collect())
            .unwrap_or_default();
        campos.sort();
        campos
    }
}

/// Un usuario del Clerk falso.
#[derive(Debug, Clone)]
pub struct UsuarioFalso {
    pub id: String,
    pub external_id: Option<String>,
    /// (id, dirección)
    pub correos: Vec<(String, String)>,
    pub correo_principal: Option<String>,
    /// `verification.status` de sus direcciones; `None` es `null`.
    pub verificacion: Option<&'static str>,
    pub baneado: bool,
    pub digest: Option<String>,
}

/// Una invitación del Clerk falso: dirección y estado (`pending`,
/// `accepted`, `revoked` o `expired`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvitacionFalsa {
    pub correo: String,
    pub estado: &'static str,
}

/// Una petición que Clerk ya recibió y que no contesta hasta que la prueba la
/// suelta: lo que debe pasar «mientras Clerk responde» no depende de cuánto
/// tarde la máquina. El producto sigue esperando a Clerk 10 s como máximo.
#[derive(Debug, Clone, Default)]
pub struct Retenida {
    llego: Arc<Notify>,
    suelta: Arc<Notify>,
}

impl Retenida {
    pub async fn llego(&self) {
        tokio::time::timeout(Duration::from_secs(60), self.llego.notified())
            .await
            .expect("Clerk no recibió la petición");
    }

    pub fn soltar(&self) {
        self.suelta.notify_one();
    }
}

/// Una respuesta forzada para las peticiones cuyo `METODO ruta` contiene
/// `patron`, las siguientes `veces`.
#[derive(Debug, Clone)]
struct Falla {
    patron: String,
    estado: u16,
    code: String,
    retry_after: Option<u64>,
    espera: Option<Duration>,
    retenida: Option<Retenida>,
    veces: usize,
}

#[derive(Default)]
struct DatosClerk {
    usuarios: Vec<UsuarioFalso>,
    invitaciones: Vec<InvitacionFalsa>,
    peticiones: Vec<PeticionClerk>,
    fallas: Vec<Falla>,
    siguiente: usize,
}

/// Un Clerk falso en `127.0.0.1:0`, con sus usuarios en memoria.
#[derive(Clone)]
pub struct ClerkFalso {
    pub url: String,
    datos: Arc<Mutex<DatosClerk>>,
}

impl ClerkFalso {
    pub async fn iniciar() -> Self {
        let escucha = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://127.0.0.1:{}", escucha.local_addr().unwrap().port());
        let falso = Self {
            url,
            datos: Arc::new(Mutex::new(DatosClerk::default())),
        };
        let app = Router::new().fallback(atender).with_state(falso.clone());
        tokio::spawn(async move { axum::serve(escucha, app).await });
        falso
    }

    /// Un usuario que ya existe en Clerk (creado por otra corrida).
    pub fn con_usuario(&self, external_id: &str, correo: &str) -> String {
        self.agregar_usuario(Some(external_id), correo)
    }

    /// Una identidad que se registró desde una invitación: sin `external_id`.
    pub fn con_identidad(&self, correo: &str) -> String {
        self.agregar_usuario(None, correo)
    }

    fn agregar_usuario(&self, external_id: Option<&str>, correo: &str) -> String {
        let mut datos = self.datos.lock().unwrap();
        datos.siguiente += 1;
        let id = format!("user_existente{}", datos.siguiente);
        let correo_id = format!("idn_existente{}", datos.siguiente);
        datos.usuarios.push(UsuarioFalso {
            id: id.clone(),
            external_id: external_id.map(str::to_owned),
            correos: vec![(correo_id.clone(), correo.to_owned())],
            correo_principal: Some(correo_id),
            verificacion: Some("verified"),
            baneado: false,
            digest: None,
        });
        id
    }

    /// Cambia a un usuario del Clerk falso, como si lo hiciera otro.
    pub fn cambiar(&self, id: &str, cambio: impl FnOnce(&mut UsuarioFalso)) {
        let mut datos = self.datos.lock().unwrap();
        let usuario = datos.usuarios.iter_mut().find(|u| u.id == id);
        cambio(usuario.expect("no existe en el Clerk falso"));
    }

    /// La persona pone `correo` como su única dirección, ya verificada.
    pub fn cambiar_correo(&self, id: &str, correo: &str) {
        self.cambiar(id, |usuario| {
            usuario.correos = vec![("idn_cambiado".to_owned(), correo.to_owned())];
            usuario.correo_principal = Some("idn_cambiado".to_owned());
        });
    }

    /// Una invitación que ya existía.
    pub fn con_invitacion(&self, correo: &str, estado: &'static str) {
        self.datos
            .lock()
            .unwrap()
            .invitaciones
            .push(InvitacionFalsa {
                correo: correo.to_owned(),
                estado,
            });
    }

    pub fn invitaciones(&self) -> Vec<InvitacionFalsa> {
        self.datos.lock().unwrap().invitaciones.clone()
    }

    /// Marca baneado a un usuario del Clerk falso.
    pub fn marcar_baneado(&self, id: &str) {
        let mut datos = self.datos.lock().unwrap();
        if let Some(usuario) = datos.usuarios.iter_mut().find(|u| u.id == id) {
            usuario.baneado = true;
        }
    }

    /// Las siguientes `veces` peticiones que contienen `patron` (`"POST
    /// /v1/users"`, `"/ban"`…) responden `estado` con `code`.
    pub fn fallar(&self, patron: &str, estado: u16, code: &str, veces: usize) {
        self.agregar_falla(patron, estado, code, None, None, veces);
    }

    /// Como `fallar`, con 429 y `Retry-After`.
    pub fn limitar(&self, patron: &str, retry_after: u64, veces: usize) {
        self.agregar_falla(
            patron,
            429,
            "too_many_requests",
            Some(retry_after),
            None,
            veces,
        );
    }

    /// Las siguientes `veces` peticiones con `patron` tardan `espera`.
    pub fn demorar(&self, patron: &str, espera: Duration, veces: usize) {
        self.agregar_falla(patron, 200, "", None, Some(espera), veces);
    }

    /// La siguiente petición con `patron` no se contesta hasta `soltar`.
    pub fn retener(&self, patron: &str) -> Retenida {
        self.demorar(patron, Duration::ZERO, 1);
        let retenida = Retenida::default();
        let mut datos = self.datos.lock().unwrap();
        datos.fallas.last_mut().unwrap().retenida = Some(retenida.clone());
        retenida
    }

    fn agregar_falla(
        &self,
        patron: &str,
        estado: u16,
        code: &str,
        retry_after: Option<u64>,
        espera: Option<Duration>,
        veces: usize,
    ) {
        self.datos.lock().unwrap().fallas.push(Falla {
            patron: patron.to_owned(),
            estado,
            code: code.to_owned(),
            retry_after,
            espera,
            retenida: None,
            veces,
        });
    }

    pub fn peticiones(&self) -> Vec<PeticionClerk> {
        self.datos.lock().unwrap().peticiones.clone()
    }

    pub fn usuarios(&self) -> Vec<UsuarioFalso> {
        self.datos.lock().unwrap().usuarios.clone()
    }

    pub fn usuario(&self, id: &str) -> Option<UsuarioFalso> {
        self.usuarios().into_iter().find(|usuario| usuario.id == id)
    }

    pub fn olvidar_peticiones(&self) {
        self.datos.lock().unwrap().peticiones.clear();
    }

    /// Variables de `tracker-api clerk` hacia este Clerk.
    pub fn variables(&self, database_url: &str) -> Vec<(String, String)> {
        vec![
            ("DATABASE_URL".to_owned(), database_url.to_owned()),
            ("CLERK_SECRET_KEY".to_owned(), clave_secreta_de_prueba()),
            ("CLERK_API_URL".to_owned(), self.url.clone()),
        ]
    }
}

fn json_de_usuario(usuario: &UsuarioFalso) -> Value {
    json!({
        "object": "user",
        "id": usuario.id,
        "external_id": usuario.external_id,
        "banned": usuario.baneado,
        "primary_email_address_id": usuario.correo_principal,
        "email_addresses": usuario.correos.iter().map(|(id, correo)| json!({
            "object": "email_address",
            "id": id,
            "email_address": correo,
            "verification": usuario.verificacion
                .map(|estado| json!({"status": estado, "strategy": "admin"})),
        })).collect::<Vec<_>>(),
        "first_name": MARCADOR_CLERK,
        "private_metadata": {"nota": MARCADOR_CLERK},
    })
}

/// Una invitación como la devuelve Clerk, con su enlace: lleva el marcador,
/// así que si la salida lo repitiera se vería (R15 de migracion-administracion).
fn json_de_invitacion(invitacion: &InvitacionFalsa) -> Value {
    json!({
        "object": "invitation",
        "id": "inv_falsa",
        "email_address": invitacion.correo,
        "status": invitacion.estado,
        "revoked": invitacion.estado == "revoked",
        "url": format!("https://clerk.invalid/v1/tickets/accept?ticket={MARCADOR_CLERK}"),
        "public_metadata": {"nota": MARCADOR_CLERK},
    })
}

fn error_clerk(estado: u16, code: &str) -> Response {
    let cuerpo = json!({
        "errors": [{"code": code, "message": MARCADOR_CLERK, "long_message": MARCADOR_CLERK}],
        "clerk_trace_id": MARCADOR_CLERK,
    });
    (StatusCode::from_u16(estado).unwrap(), axum::Json(cuerpo)).into_response()
}

async fn atender(State(falso): State<ClerkFalso>, peticion: axum::extract::Request) -> Response {
    let metodo = peticion.method().to_string();
    let ruta = peticion
        .uri()
        .path_and_query()
        .map(|ruta| ruta.to_string())
        .unwrap_or_default();
    let autorizado = peticion
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|valor| valor.to_str().ok())
        == Some(format!("Bearer {}", clave_secreta_de_prueba()).as_str());
    let bytes = axum::body::to_bytes(peticion.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let cuerpo: Option<Value> = serde_json::from_slice(&bytes).ok();
    let firma = format!("{metodo} {ruta}");

    let falla = {
        let mut datos = falso.datos.lock().unwrap();
        datos.peticiones.push(PeticionClerk {
            metodo: metodo.clone(),
            ruta: ruta.clone(),
            cuerpo: cuerpo.clone(),
        });
        let indice = datos
            .fallas
            .iter()
            .position(|falla| falla.veces > 0 && firma.contains(&falla.patron));
        indice.map(|indice| {
            datos.fallas[indice].veces -= 1;
            datos.fallas[indice].clone()
        })
    };
    if !autorizado {
        return error_clerk(401, "authentication_invalid");
    }
    if let Some(falla) = falla {
        if let Some(retenida) = falla.retenida {
            retenida.llego.notify_one();
            retenida.suelta.notified().await;
        } else if let Some(espera) = falla.espera {
            tokio::time::sleep(espera).await;
        } else {
            let mut respuesta = error_clerk(falla.estado, &falla.code);
            if let Some(segundos) = falla.retry_after {
                respuesta
                    .headers_mut()
                    .insert(header::RETRY_AFTER, segundos.to_string().parse().unwrap());
            }
            return respuesta;
        }
    }

    let mut datos = falso.datos.lock().unwrap();
    let partes: Vec<&str> = ruta.split('?').next().unwrap().split('/').collect();
    match (metodo.as_str(), partes.as_slice()) {
        ("GET", ["", "v1", "users"]) => {
            let external_id = ruta.split("external_id=").nth(1).map(|id| id.to_owned());
            let lista: Vec<Value> = datos
                .usuarios
                .iter()
                .filter(|usuario| usuario.external_id == external_id)
                .map(json_de_usuario)
                .collect();
            axum::Json(Value::Array(lista)).into_response()
        }
        ("POST", ["", "v1", "users"]) => {
            let cuerpo = cuerpo.unwrap_or_default();
            datos.siguiente += 1;
            let n = datos.siguiente;
            let correo = cuerpo["email_address"][0]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            let usuario = UsuarioFalso {
                id: format!("user_falso{n}"),
                external_id: cuerpo["external_id"].as_str().map(str::to_owned),
                correos: vec![(format!("idn_falso{n}"), correo)],
                correo_principal: Some(format!("idn_falso{n}")),
                verificacion: Some("verified"),
                baneado: false,
                digest: cuerpo["password_digest"].as_str().map(str::to_owned),
            };
            let json = json_de_usuario(&usuario);
            datos.usuarios.push(usuario);
            axum::Json(json).into_response()
        }
        ("GET" | "PATCH", ["", "v1", "users", id]) => {
            let Some(usuario) = datos.usuarios.iter_mut().find(|u| u.id == *id) else {
                return error_clerk(404, "resource_not_found");
            };
            if metodo == "PATCH" {
                let cuerpo = cuerpo.unwrap_or_default();
                if let Some(digest) = cuerpo["password_digest"].as_str() {
                    usuario.digest = Some(digest.to_owned());
                }
            }
            axum::Json(json_de_usuario(usuario)).into_response()
        }
        ("POST", ["", "v1", "users", id, accion @ ("ban" | "unban")]) => {
            let Some(usuario) = datos.usuarios.iter_mut().find(|u| u.id == *id) else {
                return error_clerk(404, "resource_not_found");
            };
            usuario.baneado = *accion == "ban";
            axum::Json(json_de_usuario(usuario)).into_response()
        }
        // Busca por parecido, como Clerk: devuelve todas las que contienen
        // lo buscado (aquí, todas las del estado pedido).
        ("GET", ["", "v1", "invitations"]) => {
            let estado = ruta
                .split("status=")
                .nth(1)
                .and_then(|resto| resto.split('&').next())
                .unwrap_or_default();
            let lista: Vec<Value> = datos
                .invitaciones
                .iter()
                .filter(|invitacion| invitacion.estado == estado)
                .map(json_de_invitacion)
                .collect();
            axum::Json(Value::Array(lista)).into_response()
        }
        ("POST", ["", "v1", "invitations"]) => {
            let correo = cuerpo.unwrap_or_default()["email_address"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            if datos
                .usuarios
                .iter()
                .any(|u| u.correos.iter().any(|(_, suyo)| *suyo == correo))
            {
                return error_clerk(422, "form_identifier_exists");
            }
            if datos
                .invitaciones
                .iter()
                .any(|i| i.correo == correo && i.estado == "pending")
            {
                return error_clerk(400, "duplicate_record");
            }
            let invitacion = InvitacionFalsa {
                correo,
                estado: "pending",
            };
            let json = json_de_invitacion(&invitacion);
            datos.invitaciones.push(invitacion);
            axum::Json(json).into_response()
        }
        ("POST", ["", "v1", "email_addresses"]) => {
            let cuerpo = cuerpo.unwrap_or_default();
            let usuario_id = cuerpo["user_id"].as_str().unwrap_or_default().to_owned();
            datos.siguiente += 1;
            let correo_id = format!("idn_falso{}", datos.siguiente);
            let Some(usuario) = datos.usuarios.iter_mut().find(|u| u.id == usuario_id) else {
                return error_clerk(404, "resource_not_found");
            };
            let correo = cuerpo["email_address"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            usuario.correos.push((correo_id.clone(), correo.clone()));
            if cuerpo["primary"] == json!(true) {
                usuario.correo_principal = Some(correo_id.clone());
            }
            axum::Json(json!({
                "object": "email_address",
                "id": correo_id,
                "email_address": correo,
                "nota": MARCADOR_CLERK,
            }))
            .into_response()
        }
        ("DELETE", ["", "v1", "email_addresses", id]) => {
            let Some(usuario) = datos
                .usuarios
                .iter_mut()
                .find(|u| u.correos.iter().any(|(correo_id, _)| correo_id == id))
            else {
                return error_clerk(404, "resource_not_found");
            };
            usuario.correos.retain(|(correo_id, _)| correo_id != id);
            axum::Json(json!({"object": "email_address", "id": id, "deleted": true}))
                .into_response()
        }
        _ => error_clerk(404, "resource_not_found"),
    }
}
