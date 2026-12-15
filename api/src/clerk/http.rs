//! Cliente HTTPS hacia Clerk: rustls con el proveedor ring y los
//! certificados del sistema (la imagen necesita `ca-certificates`). No sigue
//! redirecciones, y cada petición lleva su límite de tiempo y de tamaño de
//! respuesta. Acepta `http://` porque la configuración solo lo permite hacia
//! la máquina local (las pruebas).

use std::time::Duration;

use axum::body::Bytes;
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::{BodyExt, Full, LengthLimitError, Limited};
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::{TokioExecutor, TokioTimer};

/// Cuerpo de las peticiones: bytes en memoria.
pub type Cuerpo = Full<Bytes>;

#[derive(Clone)]
pub struct ClienteHttp {
    cliente: Client<HttpsConnector<HttpConnector>, Cuerpo>,
}

/// Una respuesta leída entera.
#[derive(Debug)]
pub struct RespuestaHttp {
    pub estado: StatusCode,
    pub cabeceras: HeaderMap,
    pub cuerpo: Bytes,
}

/// Por qué no hubo respuesta. Los textos no llevan cabeceras ni cuerpos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorHttp {
    /// No respondió dentro del límite.
    Tiempo,
    /// La respuesta pasaba del tamaño máximo.
    Demasiado,
    /// No se pudo conectar o la conexión se cortó.
    Transporte(String),
}

impl ErrorHttp {
    pub fn como_texto(&self) -> String {
        match self {
            Self::Tiempo => "no respondió a tiempo".to_owned(),
            Self::Demasiado => "la respuesta es demasiado grande".to_owned(),
            Self::Transporte(detalle) => format!("falló la conexión: {detalle}"),
        }
    }
}

impl ClienteHttp {
    /// Carga los certificados del sistema. Falla si no hay ninguno.
    ///
    /// rustls 0.23.48 marca obsoleto el proveedor ring porque no trae
    /// intercambio de llaves poscuántico; el que lo trae (aws-lc-rs) compila C
    /// y suma la licencia OpenSSL. ring es la decisión del diseño
    /// (specs/migracion-auth-roles/design.md); queda como pregunta en
    /// progress/impl_migracion-auth-roles.md.
    #[allow(deprecated)]
    pub fn nuevo() -> Result<Self, String> {
        let conector = hyper_rustls::HttpsConnectorBuilder::new()
            .with_provider_and_native_roots(rustls::crypto::ring::default_provider())
            .map_err(|error| {
                format!("no se pudieron cargar los certificados del sistema: {error}")
            })?
            .https_or_http()
            .enable_http1()
            .build();
        let cliente = Client::builder(TokioExecutor::new())
            .pool_timer(TokioTimer::new())
            .pool_idle_timeout(Duration::from_secs(30))
            .build(conector);
        Ok(Self { cliente })
    }

    /// Hace la petición y lee la respuesta entera, con `limite` para todo y
    /// a lo más `maximo` bytes de cuerpo.
    pub async fn pedir(
        &self,
        peticion: Request<Cuerpo>,
        limite: Duration,
        maximo: usize,
    ) -> Result<RespuestaHttp, ErrorHttp> {
        let trabajo = async {
            let respuesta = self
                .cliente
                .request(peticion)
                .await
                .map_err(|error| ErrorHttp::Transporte(error_con_causas(&error)))?;
            let (partes, cuerpo) = respuesta.into_parts();
            let cuerpo = Limited::new(cuerpo, maximo)
                .collect()
                .await
                .map_err(|error| {
                    if error.downcast_ref::<LengthLimitError>().is_some() {
                        ErrorHttp::Demasiado
                    } else {
                        ErrorHttp::Transporte(error.to_string())
                    }
                })?
                .to_bytes();
            Ok(RespuestaHttp {
                estado: partes.status,
                cabeceras: partes.headers,
                cuerpo,
            })
        };
        tokio::time::timeout(limite, trabajo)
            .await
            .map_err(|_| ErrorHttp::Tiempo)?
    }
}

/// El error y sus causas en una línea ("client error (Connect): tcp connect
/// error: Connection refused").
fn error_con_causas(error: &(dyn std::error::Error + 'static)) -> String {
    let mut texto = error.to_string();
    let mut causa = error.source();
    while let Some(siguiente) = causa {
        texto.push_str(": ");
        texto.push_str(&siguiente.to_string());
        causa = siguiente.source();
    }
    texto
}
