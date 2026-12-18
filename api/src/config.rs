//! INFRASTRUCTURE: configuración tipada desde variables de entorno.
//!
//! Se lee una sola vez al arrancar. Si falta una variable obligatoria o su
//! valor no sirve, la API no arranca y el error nombra la variable (R11).
//! Las variables están documentadas en docs/conventions.md.

use std::fmt;
use std::net::{Ipv4Addr, SocketAddr};
use std::str::FromStr;

use sqlx::ConnectOptions;
use sqlx::mysql::{MySqlConnectOptions, MySqlSslMode};
use sqlx::postgres::PgConnectOptions;

/// Sin `API_ADDR`, la API escucha solo en local. En un contenedor se usa
/// `API_ADDR=0.0.0.0:8080`.
const DIRECCION_POR_DEFECTO: SocketAddr =
    SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 8080);

pub struct Config {
    /// Conexión a PostgreSQL, de `DATABASE_URL` (obligatoria).
    pub base: PgConnectOptions,
    /// Dónde escucha el servidor HTTP, de `API_ADDR` (opcional).
    pub direccion: SocketAddr,
    /// La instancia de Clerk que emite los tokens (migracion-auth-roles, R5).
    pub clerk: ConfigClerk,
    /// El receptor de GPS: proveedor y secreto compartido (mapa-en-vivo, R2).
    pub gps: ConfigGps,
}

/// De dónde vienen las posiciones GPS (mapa-en-vivo, R2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModoProveedorGps {
    /// Sin receptor: la ingesta responde 401 siempre. Por omisión.
    #[default]
    Apagado,
    /// Receptor HTTP listo para el proveedor real (webhook).
    Http,
    /// Proveedor falso para pruebas. No arranca en el servidor.
    Falso,
}

/// La configuración del receptor de GPS: de `GPS_PROVEEDOR` y
/// `GPS_INGESTA_SECRETO` (secreta, nunca a un log).
#[derive(Clone, PartialEq, Eq)]
pub struct ConfigGps {
    pub modo: ModoProveedorGps,
    pub secreto: Option<String>,
}

impl fmt::Debug for ConfigGps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigGps")
            .field("modo", &self.modo)
            .field("secreto", &self.secreto.as_ref().map(|_| "[secreto]"))
            .finish()
    }
}

impl ConfigGps {
    pub fn desde(leer: impl Fn(&str) -> Option<String>) -> Result<Self, ErrorConfig> {
        let modo = match valor(&leer, "GPS_PROVEEDOR").as_deref() {
            None | Some("apagado") => ModoProveedorGps::Apagado,
            Some("http") => ModoProveedorGps::Http,
            Some("falso") => ModoProveedorGps::Falso,
            Some(_) => {
                return Err(ErrorConfig::Invalida {
                    variable: "GPS_PROVEEDOR",
                    motivo: "debe ser apagado, http o falso".to_owned(),
                });
            }
        };
        Ok(Self {
            modo,
            secreto: {
                let secreto = valor(&leer, "GPS_INGESTA_SECRETO");
                // Un secreto corto se adivina por fuerza bruta: con el
                // receptor encendido exigimos 32 caracteres. Nunca se repite.
                if modo == ModoProveedorGps::Http
                    && secreto.as_deref().is_some_and(|s| s.chars().count() < 32)
                {
                    return Err(ErrorConfig::Invalida {
                        variable: "GPS_INGESTA_SECRETO",
                        motivo: "con GPS_PROVEEDOR=http debe tener al menos 32 caracteres"
                            .to_owned(),
                    });
                }
                secreto
            },
        })
    }
}

// A mano para que la contraseña de DATABASE_URL nunca llegue a un log.
impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("direccion", &self.direccion)
            .field("clerk", &self.clerk)
            .field("gps", &self.gps)
            .finish_non_exhaustive()
    }
}

/// Lo que el servidor necesita de Clerk para verificar tokens: solo datos
/// públicos. El servidor no lee `CLERK_SECRET_KEY` (R5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigClerk {
    /// `CLERK_ISSUER` sin la `/` final: el `iss` esperado y la base del JWKS.
    pub emisor: String,
    /// `CLERK_AUTHORIZED_PARTIES`: los orígenes aceptados en `azp`.
    pub partes_autorizadas: Vec<String>,
}

impl ConfigClerk {
    /// Lee `CLERK_ISSUER` y `CLERK_AUTHORIZED_PARTIES`.
    pub fn desde(leer: impl Fn(&str) -> Option<String>) -> Result<Self, ErrorConfig> {
        let emisor = valor(&leer, "CLERK_ISSUER").ok_or(ErrorConfig::Falta("CLERK_ISSUER"))?;
        let emisor = url_de_clerk(&emisor).ok_or(ErrorConfig::Invalida {
            variable: "CLERK_ISSUER",
            motivo: MOTIVO_URL_DE_CLERK.to_owned(),
        })?;
        let partes = valor(&leer, "CLERK_AUTHORIZED_PARTIES")
            .ok_or(ErrorConfig::Falta("CLERK_AUTHORIZED_PARTIES"))?;
        let partes_autorizadas = partes
            .split(',')
            .map(|parte| origen(parte.trim()))
            .collect::<Option<Vec<_>>>()
            .ok_or(ErrorConfig::Invalida {
                variable: "CLERK_AUTHORIZED_PARTIES",
                motivo: "deben ser uno o más orígenes separados por comas, cada uno \
                         esquema://servidor[:puerto] (http o https) sin ruta ni / final"
                    .to_owned(),
            })?;
        Ok(Self {
            emisor,
            partes_autorizadas,
        })
    }
}

/// Por qué no sirve una URL de Clerk (`CLERK_ISSUER`, `CLERK_API_URL`). No
/// repite el valor.
pub const MOTIVO_URL_DE_CLERK: &str = "debe ser una URL https:// sin ruta, consulta ni \
     fragmento (http:// solo con 127.0.0.1, [::1] o localhost)";

/// Una URL `https://servidor[:puerto]` sin ruta, consulta, fragmento ni
/// usuario, con o sin `/` final; `http://` solo hacia la máquina local (las
/// pruebas). Devuelve el origen, sin `/` final.
pub fn url_de_clerk(texto: &str) -> Option<String> {
    let url = url::Url::parse(texto).ok()?;
    let local = matches!(
        url.host(),
        Some(url::Host::Domain("localhost"))
            | Some(url::Host::Ipv4(Ipv4Addr::LOCALHOST))
            | Some(url::Host::Ipv6(std::net::Ipv6Addr::LOCALHOST))
    );
    let esquema_valido = url.scheme() == "https" || (url.scheme() == "http" && local);
    (esquema_valido && sin_ruta_ni_extras(&url)).then(|| url.origin().ascii_serialization())
}

/// `esquema://servidor[:puerto]`, http o https, sin ruta ni `/` final.
fn origen(texto: &str) -> Option<String> {
    if texto.ends_with('/') {
        return None;
    }
    let url = url::Url::parse(texto).ok()?;
    (matches!(url.scheme(), "http" | "https") && sin_ruta_ni_extras(&url))
        .then(|| url.origin().ascii_serialization())
}

fn sin_ruta_ni_extras(url: &url::Url) -> bool {
    url.has_host()
        && url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none()
        && url.username().is_empty()
        && url.password().is_none()
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErrorConfig {
    TlsMaria,
    /// Falta una variable obligatoria o está vacía.
    Falta(&'static str),
    /// La variable existe, pero su valor no sirve.
    Invalida {
        variable: &'static str,
        motivo: String,
    },
}

impl fmt::Display for ErrorConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TlsMaria=>f.write_str("LEGACY_DATABASE_URL: fuera del equipo local, la conexión a MariaDB va con TLS (ssl-mode=verify_identity)."),
            Self::Falta(variable) => {
                write!(f, "falta la variable de entorno obligatoria {variable}")
            }
            Self::Invalida { variable, motivo } => {
                write!(
                    f,
                    "la variable de entorno {variable} no es válida: {motivo}"
                )
            }
        }
    }
}

impl std::error::Error for ErrorConfig {}

impl Config {
    /// Lee la configuración de las variables de entorno del proceso.
    pub fn desde_entorno() -> Result<Self, ErrorConfig> {
        Self::desde(|variable| std::env::var(variable).ok())
    }

    /// Lee la configuración con `leer`, que devuelve el valor de una variable.
    pub fn desde(leer: impl Fn(&str) -> Option<String>) -> Result<Self, ErrorConfig> {
        let database_url =
            valor(&leer, "DATABASE_URL").ok_or(ErrorConfig::Falta("DATABASE_URL"))?;
        let base = conexion_postgres(&database_url)?;

        let direccion = match valor(&leer, "API_ADDR") {
            None => DIRECCION_POR_DEFECTO,
            Some(texto) => texto.parse().map_err(|_| ErrorConfig::Invalida {
                variable: "API_ADDR",
                motivo: format!(
                    "«{texto}» no es una dirección IP:puerto (por ejemplo, 0.0.0.0:8080)"
                ),
            })?,
        };

        let clerk = ConfigClerk::desde(&leer)?;
        let gps = ConfigGps::desde(&leer)?;

        Ok(Self {
            base,
            direccion,
            clerk,
            gps,
        })
    }
}

/// Configuración de `tracker-api importar` (migracion-importador, R2): las
/// dos bases. El servidor no la pide; solo el subcomando.
pub struct ConfigImportador {
    /// PostgreSQL de destino, de `DATABASE_URL`.
    pub destino: PgConnectOptions,
    /// MariaDB legacy de origen, de `LEGACY_DATABASE_URL` (solo lectura).
    pub origen: MySqlConnectOptions,
    /// Contraseñas de las dos URL: solo para tacharlas de un mensaje de
    /// error, por si una biblioteca llegara a repetirlas (R3).
    pub secretos: Vec<String>,
}

// A mano para que ninguna de las dos URL llegue a un log.
impl fmt::Debug for ConfigImportador {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigImportador").finish_non_exhaustive()
    }
}

impl ConfigImportador {
    /// Lee la configuración de las variables de entorno del proceso.
    pub fn desde_entorno() -> Result<Self, ErrorConfig> {
        Self::desde(|variable| std::env::var(variable).ok())
    }

    /// Lee la configuración con `leer`. No se conecta a ninguna base.
    pub fn desde(leer: impl Fn(&str) -> Option<String>) -> Result<Self, ErrorConfig> {
        let database_url =
            valor(&leer, "DATABASE_URL").ok_or(ErrorConfig::Falta("DATABASE_URL"))?;
        let destino = conexion_postgres(&database_url)?.disable_statement_logging();
        let legacy_url =
            valor(&leer, "LEGACY_DATABASE_URL").ok_or(ErrorConfig::Falta("LEGACY_DATABASE_URL"))?;
        let origen = conexion_mariadb(&legacy_url)?.disable_statement_logging();
        let secretos = [&database_url, &legacy_url]
            .into_iter()
            .filter_map(|url| clave_de_url(url))
            .flat_map(|clave| {
                // Las bibliotecas usan la clave ya decodificada (`%40` → `@`).
                let decodificada = decodificar_porcentajes(&clave);
                [
                    Some(clave.clone()),
                    (decodificada != clave).then_some(decodificada),
                ]
            })
            .flatten()
            .collect();
        Ok(Self {
            destino,
            origen,
            secretos,
        })
    }
}

/// Configuración de `tracker-api clerk` (migracion-auth-roles, R25). El
/// servidor no la lee.
pub struct ConfigClerkCli {
    /// PostgreSQL, de `DATABASE_URL`, sin registrar sentencias.
    pub base: PgConnectOptions,
    /// `CLERK_SECRET_KEY`: secreta, nunca va a un log ni a un mensaje.
    pub clave_secreta: String,
    /// `CLERK_API_URL` sin `/` final; por omisión, `https://api.clerk.com`.
    pub url_api: String,
}

// A mano: ni la clave ni la URL de la base llegan a un log.
impl fmt::Debug for ConfigClerkCli {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConfigClerkCli")
            .field("url_api", &self.url_api)
            .finish_non_exhaustive()
    }
}

/// Backend API de Clerk por omisión.
pub const URL_API_DE_CLERK: &str = "https://api.clerk.com";

impl ConfigClerkCli {
    /// Lee `DATABASE_URL`, `CLERK_SECRET_KEY` y `CLERK_API_URL` con `leer`.
    /// No se conecta a nada. Los mensajes no repiten valores.
    pub fn desde(leer: impl Fn(&str) -> Option<String>) -> Result<Self, ErrorConfig> {
        let base = base_de_operador(&leer)?;
        let clave_secreta =
            valor(&leer, "CLERK_SECRET_KEY").ok_or(ErrorConfig::Falta("CLERK_SECRET_KEY"))?;
        let con_prefijo = ["sk_test_", "sk_live_"].iter().any(|prefijo| {
            clave_secreta.len() > prefijo.len() && clave_secreta.starts_with(prefijo)
        });
        if !con_prefijo {
            return Err(ErrorConfig::Invalida {
                variable: "CLERK_SECRET_KEY",
                motivo: "debe empezar con sk_test_ o sk_live_ (la Secret key del panel de \
                         Clerk, no la Publishable key)"
                    .to_owned(),
            });
        }
        let url_api = match valor(&leer, "CLERK_API_URL") {
            None => URL_API_DE_CLERK.to_owned(),
            Some(texto) => url_de_clerk(&texto).ok_or(ErrorConfig::Invalida {
                variable: "CLERK_API_URL",
                motivo: MOTIVO_URL_DE_CLERK.to_owned(),
            })?,
        };
        Ok(Self {
            base,
            clave_secreta,
            url_api,
        })
    }
}

/// `DATABASE_URL` de los comandos de operador (`tracker-api accesos` y
/// `tracker-api clerk`), sin registrar sentencias. No se conecta.
pub fn base_de_operador(
    leer: impl Fn(&str) -> Option<String>,
) -> Result<PgConnectOptions, ErrorConfig> {
    let database_url = valor(&leer, "DATABASE_URL").ok_or(ErrorConfig::Falta("DATABASE_URL"))?;
    Ok(conexion_postgres(&database_url)?.disable_statement_logging())
}

/// La contraseña de `esquema://usuario:clave@servidor/…`, si la hay.
fn clave_de_url(url: &str) -> Option<String> {
    let (_, resto) = url.split_once("://")?;
    let autoridad = resto.split('/').next()?;
    let (usuario_y_clave, _) = autoridad.rsplit_once('@')?;
    let (_, clave) = usuario_y_clave.split_once(':')?;
    (!clave.is_empty()).then(|| clave.to_owned())
}

/// `%XX` → el byte que representa (como lo hace el parseo de URL de SQLx).
fn decodificar_porcentajes(texto: &str) -> String {
    let bytes = texto.as_bytes();
    let mut salida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|par| std::str::from_utf8(par).ok())
            .and_then(|par| u8::from_str_radix(par, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                salida.push(byte);
                i += 3;
            }
            (byte, _) => {
                salida.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&salida).into_owned()
}

/// Valor de la variable sin espacios alrededor; vacía cuenta como ausente.
fn valor(leer: &impl Fn(&str) -> Option<String>, variable: &str) -> Option<String> {
    leer(variable)
        .map(|texto| texto.trim().to_owned())
        .filter(|texto| !texto.is_empty())
}

/// El motivo nunca repite la URL: puede llevar la contraseña.
fn conexion_postgres(url: &str) -> Result<PgConnectOptions, ErrorConfig> {
    let invalida = |motivo: &str| ErrorConfig::Invalida {
        variable: "DATABASE_URL",
        motivo: motivo.to_owned(),
    };
    if !(url.starts_with("postgres://") || url.starts_with("postgresql://")) {
        return Err(invalida("debe empezar con postgres:// o postgresql://"));
    }
    PgConnectOptions::from_str(url).map_err(|_| invalida("no es una URL de conexión válida"))
}

/// Como `conexion_postgres`, para la MariaDB legacy. El motivo nunca repite
/// la URL.
fn conexion_mariadb(url: &str) -> Result<MySqlConnectOptions, ErrorConfig> {
    let invalida = |motivo: &str| ErrorConfig::Invalida {
        variable: "LEGACY_DATABASE_URL",
        motivo: motivo.to_owned(),
    };
    if !(url.starts_with("mysql://") || url.starts_with("mariadb://")) {
        return Err(invalida("debe empezar con mysql:// o mariadb://"));
    }
    let opciones = MySqlConnectOptions::from_str(url)
        .map_err(|_| invalida("no es una URL de conexión válida"))?;
    if !matches!(
        opciones.get_host(),
        "127.0.0.1" | "localhost" | "[::1]" | "::1"
    ) {
        match opciones.get_ssl_mode() {
            MySqlSslMode::VerifyCa | MySqlSslMode::VerifyIdentity => {}
            MySqlSslMode::Required => tracing::warn!(
                "MariaDB usa TLS sin verificar el certificado. Usar ssl-mode=verify_identity."
            ),
            _ => return Err(ErrorConfig::TlsMaria),
        }
    }
    Ok(opciones)
}
