//! Recibir un libro de Excel (specs/migracion-importar-informes, R6 y R8;
//! design §4). Corre después de la sesión, el rol y la fase: un archivo que no
//! se va a procesar tampoco se lee.

use axum::body::Bytes;
use axum::extract::multipart::{Field, Multipart, MultipartError};
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use serde_json::Value;

use super::AppState;
use super::envio;
use crate::domain::importaciones::MAXIMO_DE_BYTES;
use crate::error::AppError;
use crate::excel::Tope;

/// Todo el envío: el libro, las opciones y los separadores.
pub const MAXIMO_DEL_ENVIO: usize = 26 * 1024 * 1024;
const MAXIMO_DE_OPCIONES: usize = 64 * 1024;
const TIPOS_DE_LIBRO: [&str; 2] = [
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "application/octet-stream",
];

/// Un libro con sus opciones, sin clave: no guarda nada.
pub struct Archivo {
    pub libro: Bytes,
    pub opciones: Value,
}

/// Un libro con la clave del intento.
pub struct EnvioArchivo {
    pub clave: String,
    pub archivo: Archivo,
}

/// Un libro con la clave del intento y la versión leída.
pub struct EnvioArchivoConVersion {
    pub clave: String,
    pub version: String,
    pub archivo: Archivo,
}

impl FromRequest<AppState> for EnvioArchivo {
    type Rejection = AppError;
    async fn from_request(peticion: Request, estado: &AppState) -> Result<Self, AppError> {
        let clave = envio::clave(peticion.headers())?;
        let archivo = Archivo::from_request(peticion, estado).await?;
        Ok(Self { clave, archivo })
    }
}

impl FromRequest<AppState> for EnvioArchivoConVersion {
    type Rejection = AppError;
    async fn from_request(peticion: Request, estado: &AppState) -> Result<Self, AppError> {
        let clave = envio::clave(peticion.headers())?;
        let version = envio::version(peticion.headers())?;
        let archivo = Archivo::from_request(peticion, estado).await?;
        Ok(Self {
            clave,
            version,
            archivo,
        })
    }
}

impl FromRequest<AppState> for Archivo {
    type Rejection = AppError;
    async fn from_request(peticion: Request, estado: &AppState) -> Result<Self, AppError> {
        if peticion.uri().query().is_some() {
            return Err(AppError::datos("URL", "no admite parámetros"));
        }
        let mut partes = Multipart::from_request(peticion, estado)
            .await
            .map_err(|_| AppError::ArchivoNoAdmitido)?;
        let (mut libro, mut opciones) = (None, None);
        while let Some(parte) = partes.next_field().await.map_err(cortado)? {
            match parte.name() {
                Some("archivo") if libro.is_none() => {
                    if !es_libro(&parte) {
                        return Err(AppError::ArchivoNoAdmitido);
                    }
                    let limite = AppError::LimiteExcedido(Tope::Bytes.mensaje());
                    libro = Some(leer(parte, MAXIMO_DE_BYTES, limite).await?);
                }
                Some("opciones") if opciones.is_none() => {
                    opciones = Some(leer(parte, MAXIMO_DE_OPCIONES, AppError::CuerpoGrande).await?);
                }
                Some("archivo" | "opciones") => {
                    return Err(AppError::datos("cuerpo", "cada parte va una sola vez"));
                }
                _ => {
                    return Err(AppError::datos(
                        "cuerpo",
                        "solo admite las partes «archivo» y «opciones»",
                    ));
                }
            }
        }
        let libro = libro.ok_or_else(|| AppError::datos("archivo", "es obligatorio"))?;
        let opciones = opciones.ok_or_else(|| AppError::datos("opciones", "es obligatorio"))?;
        Ok(Self {
            libro: libro.into(),
            opciones: envio::leer_json(&opciones, false)?,
        })
    }
}

fn es_libro(parte: &Field<'_>) -> bool {
    let con_extension = parte
        .file_name()
        .is_some_and(|nombre| nombre.to_lowercase().ends_with(".xlsx"));
    let con_tipo = parte.content_type().is_none_or(|tipo| {
        let tipo = tipo.split(';').next().unwrap_or_default().trim();
        TIPOS_DE_LIBRO.iter().any(|t| tipo.eq_ignore_ascii_case(t))
    });
    con_extension && con_tipo
}

/// Cuenta los bytes mientras llegan, aunque la petición no anuncie su tamaño.
async fn leer(mut parte: Field<'_>, maximo: usize, de_mas: AppError) -> Result<Vec<u8>, AppError> {
    let mut contenido = Vec::new();
    while let Some(trozo) = parte.chunk().await.map_err(cortado)? {
        if contenido.len() + trozo.len() > maximo {
            return Err(de_mas);
        }
        contenido.extend_from_slice(&trozo);
    }
    Ok(contenido)
}

fn cortado(error: MultipartError) -> AppError {
    if error.status() == StatusCode::PAYLOAD_TOO_LARGE {
        AppError::LimiteExcedido(Tope::Bytes.mensaje())
    } else {
        AppError::datos("cuerpo", "el envío llegó incompleto o mal formado")
    }
}
