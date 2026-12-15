//! Cliente de la Backend API de Clerk para `tracker-api clerk`
//! (migracion-auth-roles, R19–R24).
//!
//! Solo envía lo de R19 y R20: `external_id`, el correo y el hash. De una
//! respuesta lee solo los campos que usa; de un error, solo el estado y el
//! `code` del primero. Con 429 espera `Retry-After` (a lo más 30 s) y
//! reintenta hasta 3 veces. 10 s por petición, sin redirecciones.

use std::time::Duration;

use axum::body::Bytes;
use axum::http::{Method, Request, StatusCode, header};
use http_body_util::Full;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::clerk::http::{ClienteHttp, ErrorHttp};

const LIMITE: Duration = Duration::from_secs(10);
const MAXIMO_RESPUESTA: usize = 1024 * 1024;
const REINTENTOS_429: usize = 3;
const ESPERA_MAXIMA_429: u64 = 30;

/// Cuánto esperar ante un 429: `Retry-After` en segundos, a lo más 30; 1 s
/// si no viene o no se entiende.
pub fn espera_de_retry_after(valor: Option<&str>) -> Duration {
    let segundos = valor
        .and_then(|valor| valor.trim().parse::<u64>().ok())
        .unwrap_or(1)
        .min(ESPERA_MAXIMA_429);
    Duration::from_secs(segundos)
}

/// Un usuario de Clerk: solo lo que se usa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsuarioClerk {
    pub id: String,
    pub baneado: bool,
    /// La dirección principal, si la hay.
    pub correo_principal: Option<String>,
    /// Ids de todas sus direcciones.
    pub correos: Vec<(String, String)>,
}

/// Por qué una llamada no salió bien.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorClerk {
    /// Clerk respondió con un error: su estado y el `code` del primero.
    Respuesta { estado: u16, code: String },
    /// Clerk no respondió (conexión rechazada o 10 s sin respuesta).
    NoResponde(String),
}

impl ErrorClerk {
    pub fn es_404(&self) -> bool {
        matches!(self, Self::Respuesta { estado: 404, .. })
    }
}

#[derive(Deserialize)]
struct UsuarioJson {
    id: String,
    #[serde(default)]
    banned: bool,
    primary_email_address_id: Option<String>,
    #[serde(default)]
    email_addresses: Vec<CorreoJson>,
}

#[derive(Deserialize)]
struct CorreoJson {
    id: String,
    email_address: String,
}

impl From<UsuarioJson> for UsuarioClerk {
    fn from(json: UsuarioJson) -> Self {
        let correo_principal = json.primary_email_address_id.and_then(|principal| {
            json.email_addresses
                .iter()
                .find(|correo| correo.id == principal)
                .map(|correo| correo.email_address.clone())
        });
        Self {
            id: json.id,
            baneado: json.banned,
            correo_principal,
            correos: json
                .email_addresses
                .into_iter()
                .map(|correo| (correo.id, correo.email_address))
                .collect(),
        }
    }
}

pub struct ClienteClerk {
    base: String,
    clave: String,
    http: ClienteHttp,
}

impl ClienteClerk {
    /// `base`: `CLERK_API_URL` ya validada; `clave`: `CLERK_SECRET_KEY`.
    pub fn nuevo(base: String, clave: String, http: ClienteHttp) -> Self {
        Self { base, clave, http }
    }

    /// El usuario con `external_id`, si existe.
    pub async fn buscar_por_external_id(
        &self,
        external_id: i64,
    ) -> Result<Option<UsuarioClerk>, ErrorClerk> {
        let ruta = format!("/v1/users?external_id={external_id}");
        let usuarios: Vec<UsuarioJson> = self.json(Method::GET, &ruta, None).await?;
        Ok(usuarios.into_iter().next().map(UsuarioClerk::from))
    }

    pub async fn obtener(&self, clerk_id: &str) -> Result<UsuarioClerk, ErrorClerk> {
        let usuario: UsuarioJson = self
            .json(Method::GET, &format!("/v1/users/{clerk_id}"), None)
            .await?;
        Ok(usuario.into())
    }

    /// Crea el usuario con solo su `external_id`, su correo y su hash (R19).
    pub async fn crear(
        &self,
        external_id: i64,
        correo: &str,
        digest: &str,
    ) -> Result<UsuarioClerk, ErrorClerk> {
        let cuerpo = json!({
            "external_id": external_id.to_string(),
            "email_address": [correo],
            "password_digest": digest,
            "password_hasher": "bcrypt",
        });
        let usuario: UsuarioJson = self.json(Method::POST, "/v1/users", Some(cuerpo)).await?;
        Ok(usuario.into())
    }

    /// Agrega `correo` como dirección principal y verificada; devuelve su id.
    pub async fn agregar_correo(&self, clerk_id: &str, correo: &str) -> Result<String, ErrorClerk> {
        #[derive(Deserialize)]
        struct Creado {
            id: String,
        }
        let cuerpo = json!({
            "user_id": clerk_id,
            "email_address": correo,
            "verified": true,
            "primary": true,
        });
        let creado: Creado = self
            .json(Method::POST, "/v1/email_addresses", Some(cuerpo))
            .await?;
        Ok(creado.id)
    }

    pub async fn borrar_correo(&self, correo_id: &str) -> Result<(), ErrorClerk> {
        self.pedir(
            Method::DELETE,
            &format!("/v1/email_addresses/{correo_id}"),
            None,
        )
        .await
        .map(|_| ())
    }

    /// Envía el hash nuevo (R20, `clave_actualizada`).
    pub async fn cambiar_clave(&self, clerk_id: &str, digest: &str) -> Result<(), ErrorClerk> {
        let cuerpo = json!({ "password_digest": digest, "password_hasher": "bcrypt" });
        self.pedir(
            Method::PATCH,
            &format!("/v1/users/{clerk_id}"),
            Some(cuerpo),
        )
        .await
        .map(|_| ())
    }

    pub async fn banear(&self, clerk_id: &str) -> Result<(), ErrorClerk> {
        self.pedir(Method::POST, &format!("/v1/users/{clerk_id}/ban"), None)
            .await
            .map(|_| ())
    }

    pub async fn quitar_baneo(&self, clerk_id: &str) -> Result<(), ErrorClerk> {
        self.pedir(Method::POST, &format!("/v1/users/{clerk_id}/unban"), None)
            .await
            .map(|_| ())
    }

    async fn json<T: serde::de::DeserializeOwned>(
        &self,
        metodo: Method,
        ruta: &str,
        cuerpo: Option<Value>,
    ) -> Result<T, ErrorClerk> {
        let bytes = self.pedir(metodo, ruta, cuerpo).await?;
        // Nunca se repite el cuerpo: puede traer correos.
        serde_json::from_slice(&bytes).map_err(|_| ErrorClerk::Respuesta {
            estado: 200,
            code: "respuesta_ilegible".to_owned(),
        })
    }

    /// La petición, con sus reintentos por 429. Devuelve el cuerpo de una
    /// respuesta 2xx.
    async fn pedir(
        &self,
        metodo: Method,
        ruta: &str,
        cuerpo: Option<Value>,
    ) -> Result<Bytes, ErrorClerk> {
        let mut intentos = 0;
        loop {
            let respuesta = self
                .http
                .pedir(
                    self.peticion(&metodo, ruta, cuerpo.as_ref())?,
                    LIMITE,
                    MAXIMO_RESPUESTA,
                )
                .await
                .map_err(|error| match error {
                    ErrorHttp::Demasiado => ErrorClerk::Respuesta {
                        estado: 200,
                        code: "respuesta_demasiado_grande".to_owned(),
                    },
                    otro => ErrorClerk::NoResponde(otro.como_texto()),
                })?;
            if respuesta.estado.is_success() {
                return Ok(respuesta.cuerpo);
            }
            if respuesta.estado == StatusCode::TOO_MANY_REQUESTS && intentos < REINTENTOS_429 {
                intentos += 1;
                let espera = espera_de_retry_after(
                    respuesta
                        .cabeceras
                        .get(header::RETRY_AFTER)
                        .and_then(|valor| valor.to_str().ok()),
                );
                tracing::info!(
                    intento = intentos,
                    espera_s = espera.as_secs(),
                    "Clerk pidió esperar (429)"
                );
                tokio::time::sleep(espera).await;
                continue;
            }
            return Err(ErrorClerk::Respuesta {
                estado: respuesta.estado.as_u16(),
                code: codigo_de_error(&respuesta.cuerpo),
            });
        }
    }

    fn peticion(
        &self,
        metodo: &Method,
        ruta: &str,
        cuerpo: Option<&Value>,
    ) -> Result<Request<Full<Bytes>>, ErrorClerk> {
        let mut peticion = Request::builder()
            .method(metodo.clone())
            .uri(format!("{}{ruta}", self.base))
            .header(header::AUTHORIZATION, format!("Bearer {}", self.clave))
            .header(header::ACCEPT, "application/json");
        if cuerpo.is_some() {
            peticion = peticion.header(header::CONTENT_TYPE, "application/json");
        }
        let bytes = cuerpo.map(Value::to_string).unwrap_or_default();
        // El error de http no lleva la URL ni las cabeceras.
        peticion
            .body(Full::from(bytes))
            .map_err(|_| ErrorClerk::NoResponde("petición inválida".to_owned()))
    }
}

/// El `code` del primer error de Clerk, si es una palabra; si no, `sin_codigo`.
/// No se repite nada más del cuerpo.
fn codigo_de_error(cuerpo: &[u8]) -> String {
    serde_json::from_slice::<Value>(cuerpo)
        .ok()
        .and_then(|json| {
            json.get("errors")?
                .get(0)?
                .get("code")?
                .as_str()
                .map(str::to_owned)
        })
        .filter(|code| {
            !code.is_empty()
                && code.len() <= 80
                && code
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        })
        .unwrap_or_else(|| "sin_codigo".to_owned())
}
