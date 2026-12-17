//! `POST /api/v2/gps/ingesta` (specs/mapa-en-vivo, R2): donde el proveedor de
//! GPS deja sus reportes. Sin sesión de Clerk: lo protege un secreto
//! compartido comparado en tiempo constante. Funciona también durante la
//! convivencia. Ni el secreto ni el identificador completo van al registro.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use axum::body::to_bytes;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::header;
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

use crate::domain::gps::{ReporteGps, ReporteGpsCrudo};
use crate::error::AppError;
use crate::gps::ingesta;
use crate::limite::Decision;
use crate::routes::AppState;
use crate::routes::respuestas::ErrorDeLaApi;

pub const CABECERA_DEL_SECRETO: &str = "X-Tracker-Gps-Token";

/// El cuerpo del reporte no pasa de 64 KiB.
const MAX_BYTES_CUERPO: usize = 64 * 1024;

/// Un reporte de posición.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReporteDePosicion {
    /// El económico de la unidad o uno de sus equipos.
    pub economico_o_equipo: String,
    #[schema(minimum = -90, maximum = 90)]
    pub lat: f64,
    #[schema(minimum = -180, maximum = 180)]
    pub lng: f64,
    /// Kilómetros por hora.
    #[schema(minimum = 0)]
    pub velocidad: f64,
    /// Grados desde el norte.
    #[schema(minimum = 0, maximum = 360)]
    pub rumbo: f64,
    /// RFC 3339 con desfase: de hace 30 días a 5 minutos en el futuro.
    #[schema(format = DateTime)]
    pub ts: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReporteAceptado {
    /// Siempre `true`, también si el reporte ya se había recibido.
    pub aceptado: bool,
}

/// `POST /api/v2/gps/ingesta`: guarda un reporte del proveedor de GPS (R2).
#[utoipa::path(
    post,
    path = "/api/v2/gps/ingesta",
    operation_id = "recibir_posicion",
    tag = "gps",
    security(("gps" = [])),
    request_body = ReporteDePosicion,
    responses(
        (status = 202, description = "Reporte aceptado; repetirlo no lo duplica", body = ReporteAceptado),
        (status = 400, description = "`datos_invalidos`: un campo fuera de su regla, o una unidad \
            que no se reconoce", body = ErrorDeLaApi),
        (status = 401, description = "`gps_no_autorizado`: secreto ausente o incorrecto, o \
            receptor apagado", body = ErrorDeLaApi),
        (status = 413, description = "`cuerpo_demasiado_grande`: más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "`tipo_no_admitido`: no es JSON", body = ErrorDeLaApi),
        (status = 429, description = "`limite_excedido`, con `Retry-After`", body = ErrorDeLaApi),
        (status = 500, description = "`error_interno`", body = ErrorDeLaApi),
        (status = 503, description = "`base_no_disponible`", body = ErrorDeLaApi),
    ),
)]
pub async fn recibir(
    State(estado): State<AppState>,
    peticion: Request,
) -> Result<(axum::http::StatusCode, Json<ReporteAceptado>), AppError> {
    // 1. Origen real detrás del proxy (la pieza de la 19) y secreto en tiempo
    //    constante. Las dos clases de intento tienen ventanas aparte: un
    //    tercero que agote la suya no deja fuera al proveedor legítimo.
    let conexion = peticion
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|direccion| direccion.0.ip())
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    let xff: Vec<&str> = peticion
        .headers()
        .get_all("x-forwarded-for")
        .iter()
        .filter_map(|valor| valor.to_str().ok())
        .collect();
    let origen = estado.gps.ip_del_cliente(conexion, &xff);
    // 2. Secreto en tiempo constante (cabecera propia o Bearer).
    let recibido = peticion
        .headers()
        .get(CABECERA_DEL_SECRETO)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
        .or_else(|| {
            peticion
                .headers()
                .get(header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "))
                .map(str::to_owned)
        });
    if !estado.gps.autorizado(recibido.as_deref()) {
        if let Decision::Denegado {
            reintentar_en_segundos,
        } = estado.gps.registrar_fallido(origen)
        {
            return Err(AppError::LimiteDeGps {
                reintentar_en_segundos: reintentar_en_segundos.min(u64::from(u32::MAX)) as u32,
            });
        }
        // Sin el secreto ni el identificador en la traza.
        tracing::warn!(
            codigo = "gps_no_autorizado",
            "reporte GPS sin secreto válido"
        );
        return Err(AppError::GpsNoAutorizado);
    }
    if let Decision::Denegado {
        reintentar_en_segundos,
    } = estado.gps.registrar_autenticado(origen)
    {
        return Err(AppError::LimiteDeGps {
            reintentar_en_segundos: reintentar_en_segundos.min(u64::from(u32::MAX)) as u32,
        });
    }
    // 3. JSON estricto (rechaza claves repetidas, como el lector de la 14) y
    //    cuerpo acotado.
    exigir_json(&peticion)?;
    let bytes = to_bytes(peticion.into_body(), MAX_BYTES_CUERPO)
        .await
        .map_err(|_| AppError::CuerpoGrande)?;
    let valor: Campo = serde_json::from_slice(&bytes).map_err(|_| cuerpo_invalido())?;
    let cuerpo: ReporteDePosicion =
        serde_json::from_value(valor.0).map_err(|_| cuerpo_invalido())?;
    // 4. Validación de dominio contra el reloj del servidor.
    let ahora = estado
        .reloj
        .ahora()
        .duration_since(std::time::SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let reporte = ReporteGps::validar(
        ReporteGpsCrudo {
            economico_o_equipo: cuerpo.economico_o_equipo,
            lat: cuerpo.lat,
            lng: cuerpo.lng,
            velocidad: cuerpo.velocidad,
            rumbo: cuerpo.rumbo,
            ts: cuerpo.ts,
        },
        ahora,
    )
    .map_err(|error| {
        let (parametro, regla) = error.parametro_y_regla();
        AppError::invalido(parametro, regla)
    })?;
    // 5. Registro idempotente como servicio. Reutilizar: 202 también si ya
    //    existía (la función devuelve repetida y aquí también es aceptado).
    ingesta::registrar(&estado.pool, &reporte).await?;
    Ok((
        axum::http::StatusCode::ACCEPTED,
        Json(ReporteAceptado { aceptado: true }),
    ))
}

fn exigir_json(peticion: &Request) -> Result<(), AppError> {
    let h = peticion.headers();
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

fn cuerpo_invalido() -> AppError {
    AppError::datos(
        "cuerpo",
        "el cuerpo debe ser JSON válido con economico_o_equipo, lat, lng, velocidad, rumbo y ts",
    )
}

// Un Value estándar descartaría en silencio las claves repetidas (la última
// gana). Este es el mismo lector estricto que usa la escritura de la 14 en
// `routes/envio.rs`, que hoy no es público desde su módulo; si se comparte,
// esta copia se retira.
struct Campo(Value);
struct Lector;
impl<'de> Deserialize<'de> for Campo {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(Lector)
    }
}
impl<'de> serde::de::Visitor<'de> for Lector {
    type Value = Campo;
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("un objeto JSON")
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut a: A) -> Result<Campo, A::Error> {
        let mut m = serde_json::Map::new();
        while let Some(k) = a.next_key::<String>()? {
            if m.contains_key(&k) {
                return Err(serde::de::Error::custom("clave repetida"));
            }
            m.insert(k, a.next_value::<Campo>()?.0);
        }
        Ok(Campo(Value::Object(m)))
    }
    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut a: A) -> Result<Campo, A::Error> {
        let mut elementos = Vec::new();
        while let Some(c) = a.next_element::<Campo>()? {
            elementos.push(c.0);
        }
        Ok(Campo(Value::Array(elementos)))
    }
    fn visit_str<E: serde::de::Error>(self, s: &str) -> Result<Campo, E> {
        if s.contains('\0') {
            return Err(E::custom("texto inválido"));
        }
        Ok(Campo(s.trim().into()))
    }
    fn visit_unit<E: serde::de::Error>(self) -> Result<Campo, E> {
        Ok(Campo(Value::Null))
    }
    fn visit_bool<E: serde::de::Error>(self, b: bool) -> Result<Campo, E> {
        Ok(Campo(b.into()))
    }
    fn visit_i64<E: serde::de::Error>(self, n: i64) -> Result<Campo, E> {
        Ok(Campo(n.into()))
    }
    fn visit_u64<E: serde::de::Error>(self, n: u64) -> Result<Campo, E> {
        Ok(Campo(n.into()))
    }
    fn visit_f64<E: serde::de::Error>(self, n: f64) -> Result<Campo, E> {
        Ok(Campo(n.into()))
    }
}

pub fn rutas() -> Router<AppState> {
    Router::new().route("/api/v2/gps/ingesta", post(recibir))
}
