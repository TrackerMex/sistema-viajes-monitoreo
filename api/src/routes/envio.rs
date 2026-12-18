//! Validaciones comunes a las escrituras con versión e idempotencia.

use crate::{
    casos::catalogos,
    error::AppError,
    routes::{AppState, captura::trae_campos_reservados},
};
use axum::{
    body::{Bytes, to_bytes},
    extract::{FromRequest, Request},
    http::{HeaderMap, Method, header},
};
use serde::{
    Deserialize, Deserializer,
    de::{self, MapAccess, SeqAccess, Visitor},
};
use serde_json::Value;
use std::{fmt, sync::Arc};

pub struct Envio {
    pub clave: String,
    pub version: String,
    pub cuerpo: Value,
}

/// Un alta que no parte de nada leído: solo lleva la clave del intento
/// (migracion-administracion, R5, R7 y R10).
pub struct EnvioDeAlta {
    pub clave: String,
    pub cuerpo: Value,
}

/// Una baja con `DELETE` (migracion-portal-cliente, R8, R9, R34 y R40): la
/// versión leída y la clave del intento, sin cuerpo ni `Content-Type`.
pub struct EnvioDeBaja {
    pub clave: String,
    pub version: String,
}

/// Un cambio a una ficha leída, sin recibo: la versión ya evita repetirlo
/// (migracion-administracion, «Contrato HTTP»).
pub struct EnvioDeCambio {
    pub version: String,
    pub cuerpo: Value,
}

impl FromRequest<AppState> for EnvioDeAlta {
    type Rejection = AppError;
    async fn from_request(req: Request, _: &AppState) -> Result<Self, AppError> {
        exigir_json(&req)?;
        let clave = clave(req.headers())?;
        // Un enlace puede crearse con todos sus valores por defecto
        // (enlace-publico-seguimiento, R5).
        let admite_vacio = req.method() == Method::POST
            && req
                .extensions()
                .get::<axum::extract::MatchedPath>()
                .is_some_and(|p| p.as_str() == "/api/v2/viajes/{id}/enlaces");
        let cuerpo = cuerpo(req, admite_vacio).await?;
        Ok(Self { clave, cuerpo })
    }
}

impl FromRequest<AppState> for EnvioDeBaja {
    type Rejection = AppError;
    async fn from_request(req: Request, _: &AppState) -> Result<Self, AppError> {
        if req.uri().query().is_some() {
            return Err(AppError::datos("URL", "no admite parámetros"));
        }
        let (clave, version) = cabeceras(req.headers())?;
        if !contenido(req).await?.is_empty() {
            return Err(AppError::datos("cuerpo", "no se admite en esta ruta"));
        }
        Ok(Self { clave, version })
    }
}

impl From<Envio> for catalogos::Envio {
    fn from(envio: Envio) -> Self {
        Self {
            clave: envio.clave,
            version: envio.version,
            cuerpo: envio.cuerpo,
            cliente: Arc::default(),
        }
    }
}

impl From<EnvioDeAlta> for catalogos::Envio {
    fn from(envio: EnvioDeAlta) -> Self {
        Self {
            clave: envio.clave,
            version: String::new(),
            cuerpo: envio.cuerpo,
            cliente: Arc::default(),
        }
    }
}

impl From<EnvioDeBaja> for catalogos::Envio {
    fn from(envio: EnvioDeBaja) -> Self {
        Self {
            clave: envio.clave,
            version: envio.version,
            cuerpo: Value::Null,
            cliente: Arc::default(),
        }
    }
}

impl FromRequest<AppState> for EnvioDeCambio {
    type Rejection = AppError;
    async fn from_request(req: Request, _: &AppState) -> Result<Self, AppError> {
        exigir_json(&req)?;
        if !req.headers().contains_key(header::IF_MATCH) {
            return Err(AppError::VersionRequerida);
        }
        let version = version(req.headers())?;
        let cuerpo = cuerpo(req, false).await?;
        Ok(Self { version, cuerpo })
    }
}

/// Sin parámetros de URL y con un solo `Content-Type` de JSON.
fn exigir_json(req: &Request) -> Result<(), AppError> {
    if req.uri().query().is_some() {
        return Err(AppError::datos("URL", "no admite parámetros"));
    }
    let h = req.headers();
    if h.get_all(header::CONTENT_TYPE).iter().count() != 1
        || !h
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split(';').next())
            .is_some_and(|v| v.trim().eq_ignore_ascii_case("application/json"))
    {
        return Err(AppError::TipoNoAdmitido);
    }
    Ok(())
}

/// Bytes que admite el cuerpo de una ruta. La que no lo declara con
/// `Extension` admite [`LimiteDelCuerpo::COMUN`].
#[derive(Clone, Copy)]
pub struct LimiteDelCuerpo(usize);

impl LimiteDelCuerpo {
    const COMUN: Self = Self(64 * 1024);

    /// Un viaje con sus 20 tramos y todos los textos al tope no puede ser un
    /// 413. Escrito con escapes `\uXXXX`, un carácter llega a 12 bytes y el
    /// cuerpo entero a unos 700 000; la potencia de 2 que sigue es 1 MiB.
    pub const VIAJE_COMPLETO: Self = Self(1024 * 1024);
}

async fn contenido(req: Request) -> Result<Bytes, AppError> {
    let LimiteDelCuerpo(limite) = req
        .extensions()
        .get()
        .copied()
        .unwrap_or(LimiteDelCuerpo::COMUN);
    to_bytes(req.into_body(), limite)
        .await
        .map_err(|_| AppError::CuerpoGrande)
}

/// Marca, con `Extension`, las rutas donde un campo reservado a monitoreo es
/// 403 `sin_permiso` antes que cualquier 400 (migracion-portal-cliente, R4).
/// Monitoreo usa los mismos extractores, y en sus rutas esos campos son los
/// que escribe.
#[derive(Clone, Copy)]
pub struct SinCamposDeMonitoreo;

async fn cuerpo(req: Request, admite_vacio: bool) -> Result<Value, AppError> {
    let sin_reservados = req.extensions().get::<SinCamposDeMonitoreo>().is_some();
    let datos = contenido(req).await?;
    if sin_reservados && trae_campos_reservados(&datos) {
        return Err(AppError::SinPermiso);
    }
    leer_json(&datos, admite_vacio)
}

impl FromRequest<AppState> for Envio {
    type Rejection = AppError;
    async fn from_request(req: Request, _: &AppState) -> Result<Self, AppError> {
        exigir_json(&req)?;
        let es_propuesta = req
            .extensions()
            .get::<axum::extract::MatchedPath>()
            .is_some_and(|p| p.as_str() == "/api/v2/despachos/{id}/solicitudes-edicion");
        let campos = cabeceras(req.headers());
        // La aplicación puede aceptar la propuesta sin comentario. El destino
        // se decide con la ruta registrada en Axum, no con un sufijo de la URL.
        let admite_vacio = req
            .extensions()
            .get::<axum::extract::MatchedPath>()
            .is_some_and(|p| p.as_str() == "/api/v2/solicitudes-edicion/{id}/aplicaciones");
        let cuerpo = cuerpo(req, admite_vacio).await?;
        if es_propuesta && crate::casos::solicitudes::incluye_monitoreo(&cuerpo) {
            return Err(AppError::SinPermiso);
        }
        let (clave, version) = campos?;
        Ok(Self {
            clave,
            version,
            cuerpo,
        })
    }
}

fn cabeceras(h: &HeaderMap) -> Result<(String, String), AppError> {
    Ok((clave(h)?, version(h)?))
}

fn unica<'a>(h: &'a HeaderMap, nombre: &str) -> Result<&'a str, AppError> {
    let mut valores = h.get_all(nombre).iter();
    let valor = valores.next().and_then(|v| v.to_str().ok());
    valor
        .filter(|_| valores.next().is_none())
        .ok_or_else(|| AppError::datos(nombre, "se requiere una sola cabecera"))
}

pub(super) fn clave(h: &HeaderMap) -> Result<String, AppError> {
    let clave = unica(h, "idempotency-key")?;
    if clave.len() != 36
        || !clave.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
    {
        return Err(AppError::datos("Idempotency-Key", "debe ser un UUID"));
    }
    Ok(clave.to_ascii_lowercase())
}

pub(super) fn version(h: &HeaderMap) -> Result<String, AppError> {
    unica(h, "if-match")?
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .filter(|s| {
            !s.is_empty()
                && s.len() <= 128
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        })
        .map(str::to_owned)
        .ok_or_else(|| AppError::datos("If-Match", "se requiere una versión entre comillas"))
}

// Un Value estándar descartaría en silencio las claves repetidas, incluso
// dentro de gps_estado. Normalizar desde el borde también estabiliza la huella.
// Los decimales solo entran donde la ruta los pide (`DECIMALES`).
struct Campo<const DECIMALES: bool>(Value);
struct Lector<const DECIMALES: bool>;
impl<'de, const DECIMALES: bool> Deserialize<'de> for Campo<DECIMALES> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(Lector::<DECIMALES>)
    }
}
impl<'de, const DECIMALES: bool> Visitor<'de> for Lector<DECIMALES> {
    type Value = Campo<DECIMALES>;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("un campo de escritura")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Self::Value, A::Error> {
        let mut m = serde_json::Map::new();
        while let Some(k) = a.next_key::<String>()? {
            if m.contains_key(&k) {
                return Err(de::Error::custom("clave repetida"));
            }
            m.insert(k, a.next_value::<Self::Value>()?.0);
        }
        Ok(Campo(Value::Object(m)))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Self::Value, A::Error> {
        let mut elementos = Vec::new();
        while let Some(c) = a.next_element::<Self::Value>()? {
            elementos.push(c.0);
        }
        Ok(Campo(Value::Array(elementos)))
    }
    fn visit_str<E: de::Error>(self, s: &str) -> Result<Self::Value, E> {
        if s.contains('\0') {
            return Err(E::custom("texto inválido"));
        }
        Ok(Campo(s.trim().into()))
    }
    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(Campo(Value::Null))
    }
    fn visit_bool<E>(self, b: bool) -> Result<Self::Value, E> {
        Ok(Campo(b.into()))
    }
    fn visit_i64<E>(self, n: i64) -> Result<Self::Value, E> {
        Ok(Campo(n.into()))
    }
    fn visit_u64<E>(self, n: u64) -> Result<Self::Value, E> {
        Ok(Campo(n.into()))
    }
    fn visit_f64<E: de::Error>(self, n: f64) -> Result<Self::Value, E> {
        if DECIMALES {
            Ok(Campo(n.into()))
        } else {
            Err(E::custom("número decimal"))
        }
    }
}

pub(super) fn leer_json(datos: &[u8], admite_vacio: bool) -> Result<Value, AppError> {
    objeto::<false>(datos, admite_vacio)
        .ok_or_else(|| decimal(datos).unwrap_or_else(cuerpo_invalido))
}

/// Como [`leer_json`], con decimales: las coordenadas del receptor de GPS
/// (mapa-en-vivo, R2).
pub(super) fn leer_json_con_decimales(datos: &[u8]) -> Result<Value, AppError> {
    objeto::<true>(datos, false).ok_or_else(cuerpo_invalido)
}

fn objeto<const DECIMALES: bool>(datos: &[u8], admite_vacio: bool) -> Option<Value> {
    match serde_json::from_slice::<Campo<DECIMALES>>(datos) {
        Ok(Campo(Value::Object(m))) if admite_vacio || !m.is_empty() => Some(Value::Object(m)),
        _ => None,
    }
}

fn cuerpo_invalido() -> AppError {
    AppError::datos("cuerpo", "usa un objeto JSON no vacío sin claves repetidas")
}

/// Fuera del receptor de GPS, ningún campo admite decimales. Si eso fue lo que
/// falló, el 400 nombra el campo en vez de culpar al cuerpo
/// (migracion-portal-cliente, R5).
fn decimal(datos: &[u8]) -> Option<AppError> {
    fn buscar(valor: &Value, ruta: &str) -> Option<String> {
        match valor {
            Value::Number(n) if n.is_f64() => Some(ruta.to_owned()),
            Value::Array(lista) => lista
                .iter()
                .enumerate()
                .find_map(|(i, v)| buscar(v, &format!("{ruta}[{}]", i + 1))),
            Value::Object(campos) => campos.iter().find_map(|(nombre, v)| {
                let punto = if ruta.is_empty() { "" } else { "." };
                buscar(v, &format!("{ruta}{punto}{nombre}"))
            }),
            _ => None,
        }
    }
    let valor: Value = serde_json::from_slice(datos).ok()?;
    buscar(&valor, "")
        .filter(|campo| !campo.is_empty())
        .map(|campo| AppError::datos(&campo, "no puede ser un número decimal"))
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod pruebas {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn r5_cuerpo_rechaza_repetidos_a_cualquier_nivel_y_no_expone_el_valor() {
        assert_eq!(leer_json(b"{}", true).ok(), Some(serde_json::json!({})));
        for texto in [
            r#"{"a":null,"a":2}"#,
            r#"{"gps":{"x":"dato","x":false}}"#,
            r#"{"a":[{"x":1,"x":2}]}"#,
            r#"{"x":1}{}"#,
            "[]",
            "{}",
        ] {
            let error = leer_json(texto.as_bytes(), false).expect_err("debe rechazarse");
            assert_eq!(error.codigo(), "datos_invalidos");
            assert!(!error.mensaje().contains("dato privado"));
        }
        assert_eq!(
            leer_json(br#"{"motivo":" bien ","tramos":[1,2]}"#, false).ok(),
            Some(serde_json::json!({"tramos":[1,2],"motivo":"bien"}))
        );
    }

    #[test]
    fn r5_solo_el_receptor_de_gps_admite_decimales() {
        let reporte = br#"{"lat":20.5,"punto":{"lng":-101.25}}"#;
        let error = leer_json(reporte, false).expect_err("debe rechazarse");
        assert!(error.mensaje().contains("lat"), "{}", error.mensaje());
        assert_eq!(
            leer_json_con_decimales(reporte).ok(),
            Some(serde_json::json!({"lat": 20.5, "punto": {"lng": -101.25}}))
        );
        assert!(leer_json_con_decimales(br#"{"lat":20.5,"lat":21.5}"#).is_err());
    }

    #[test]
    fn r7_exige_un_uuid_y_una_sola_version_fuerte() {
        let mut h = HeaderMap::new();
        assert!(cabeceras(&h).is_err());
        h.insert(
            "idempotency-key",
            HeaderValue::from_static("8a0fc228-3118-42f4-b55c-378815005d7f"),
        );
        for mala in ["*", "W/\"previa\"", "sin-comillas", "\"a\", \"b\"", "\"\""] {
            h.insert("if-match", HeaderValue::from_static(mala));
            assert!(cabeceras(&h).is_err());
        }
        h.insert("if-match", HeaderValue::from_static("\"abc123\""));
        assert_eq!(
            cabeceras(&h).ok().map(|(_, v)| v),
            Some("abc123".to_owned())
        );
        h.append("if-match", HeaderValue::from_static("\"abc123\""));
        assert!(cabeceras(&h).is_err());
    }
}
