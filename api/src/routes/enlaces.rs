//! `/api/v2/viajes/{id}/enlaces` (enlace-publico-seguimiento, R1–R6): el enlace
//! público de un viaje, para monitoreo y `cliente_editor`. La guarda de rol va
//! antes que la fase y la fase antes que el cuerpo. La respuesta lleva la URL
//! con el token: ninguna se guarda en caché.

use axum::{
    Json, Router,
    extract::{FromRequestParts, Path, RawQuery, State, rejection::PathRejection},
    http::{StatusCode, header, request::Parts},
    middleware,
    response::IntoResponse,
    routing::get,
};
use serde::Serialize;
use serde_json::{Map, Value};
use utoipa::ToSchema;

use super::{
    AppState,
    envio::EnvioDeAlta,
    escritura::EscrituraNativa,
    parametros,
    respuestas::{ErrorDeLaApi, ErroresDeLectura, sin_cache},
};
use crate::casos::enlaces::{
    actualizar_enlace::actualizar_enlace, crear_enlace::crear_enlace,
    revocar_enlace::revocar_enlace, ver_enlace::ver_enlace,
};
use crate::db::enlaces::Enlace;
use crate::domain::enlaces::{self as dominio, Vigencia};
use crate::domain::roles::{Rol, Usuario};
use crate::error::AppError;

const METODOS: &str = "GET,POST,PATCH,DELETE";

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/viajes/{id}/enlaces",
            get(ver)
                .post(crear)
                .patch(actualizar)
                .delete(revocar)
                .fallback(metodo_no_permitido)
                .head(metodo_no_permitido),
        )
        .layer(middleware::map_response(sin_cache))
}

async fn metodo_no_permitido() -> impl IntoResponse {
    ([(header::ALLOW, METODOS)], AppError::MetodoNoPermitido)
}

/// Pasan monitoreo y `cliente_editor`; un `cliente_lector` recibe 403 (R6).
pub struct QuienComparte(Usuario);

impl FromRequestParts<AppState> for QuienComparte {
    type Rejection = AppError;

    async fn from_request_parts(partes: &mut Parts, estado: &AppState) -> Result<Self, AppError> {
        let usuario = Usuario::from_request_parts(partes, estado).await?;
        if usuario.rol.es_monitoreo() || usuario.rol == Rol::ClienteEditor {
            Ok(Self(usuario))
        } else {
            Err(AppError::SinPermiso)
        }
    }
}

/// Cuánto vale el enlace desde que se creó.
#[derive(Serialize, ToSchema)]
#[allow(dead_code)]
pub enum VigenciaDeEnlace {
    #[serde(rename = "24h")]
    UnDia,
    #[serde(rename = "7d")]
    SieteDias,
    #[serde(rename = "30d")]
    TreintaDias,
}

/// Un enlace nuevo. Lo omitido toma su valor por defecto; `{}` es válido.
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EnlaceNuevo {
    /// Por defecto, `true`.
    #[schema(nullable = false)]
    pub mostrar_mapa: Option<bool>,
    /// Por defecto, `true`.
    #[schema(nullable = false)]
    pub mostrar_horarios: Option<bool>,
    /// Por defecto, `false`.
    #[schema(nullable = false)]
    pub mostrar_operador: Option<bool>,
    /// Por defecto, `24h`.
    #[schema(nullable = false)]
    pub vigencia: Option<VigenciaDeEnlace>,
}

/// Lo que cambia en el enlace activo, al menos un campo. Lo omitido conserva su
/// valor. `vigencia` cuenta desde la creación del enlace, no desde el cambio:
/// envíala solo si la persona la cambió.
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CambioDeEnlace {
    #[schema(nullable = false)]
    pub mostrar_mapa: Option<bool>,
    #[schema(nullable = false)]
    pub mostrar_horarios: Option<bool>,
    #[schema(nullable = false)]
    pub mostrar_operador: Option<bool>,
    #[schema(nullable = false)]
    pub vigencia: Option<VigenciaDeEnlace>,
}

/// El enlace activo de un viaje.
#[derive(Serialize, ToSchema)]
pub struct EnlaceDelViaje {
    /// Ruta relativa `/s/<token>`; la web la completa con su origen.
    #[schema(example = "/s/<token>")]
    pub url: String,
    pub mostrar_mapa: bool,
    pub mostrar_horarios: bool,
    pub mostrar_operador: bool,
    #[schema(format = DateTime)]
    pub vence_el: String,
}

#[derive(Serialize, ToSchema)]
pub struct RespuestaDeEnlace {
    pub enlace: EnlaceDelViaje,
}

impl From<Enlace> for RespuestaDeEnlace {
    fn from(e: Enlace) -> Self {
        Self {
            enlace: EnlaceDelViaje {
                url: e.url(),
                mostrar_mapa: e.mostrar_mapa,
                mostrar_horarios: e.mostrar_horarios,
                mostrar_operador: e.mostrar_operador,
                vence_el: e.vence_el,
            },
        }
    }
}

// ── Entrada (R5) ────────────────────────────────────────────────────────

type Id = Result<Path<i64>, PathRejection>;

fn id_de_ruta(ruta: Id) -> Result<i64, AppError> {
    ruta.ok()
        .map(|Path(id)| id)
        .filter(|id| *id > 0)
        .ok_or_else(|| AppError::datos("id", "debe ser un entero positivo"))
}

/// Los campos de un enlace, con solo los que llegaron. Uno desconocido, nulo o
/// de otro tipo es un 400 que nombra el campo y su regla, nunca lo que llegó.
fn leer_cambio(cuerpo: Value) -> Result<dominio::CambioDeEnlace, AppError> {
    const CAMPOS: [&str; 4] = [
        "mostrar_mapa",
        "mostrar_horarios",
        "mostrar_operador",
        "vigencia",
    ];
    let campos = match cuerpo {
        Value::Object(campos) if campos.keys().all(|k| CAMPOS.contains(&k.as_str())) => campos,
        _ => {
            return Err(AppError::datos(
                "cuerpo",
                "hay un campo que no corresponde a esta operación",
            ));
        }
    };
    Ok(dominio::CambioDeEnlace {
        mostrar_mapa: permiso(&campos, "mostrar_mapa")?,
        mostrar_horarios: permiso(&campos, "mostrar_horarios")?,
        mostrar_operador: permiso(&campos, "mostrar_operador")?,
        vigencia: campos
            .get("vigencia")
            .map(|valor| {
                valor
                    .as_str()
                    .and_then(Vigencia::leer)
                    .ok_or_else(|| AppError::datos("vigencia", "usa 24h, 7d o 30d"))
            })
            .transpose()?,
    })
}

fn permiso(campos: &Map<String, Value>, campo: &str) -> Result<Option<bool>, AppError> {
    campos
        .get(campo)
        .map(|valor| {
            valor
                .as_bool()
                .ok_or_else(|| AppError::datos(campo, "indica true o false"))
        })
        .transpose()
}

fn leer_nuevo(cuerpo: Value) -> Result<dominio::EnlaceNuevo, AppError> {
    let pedido = leer_cambio(cuerpo)?;
    let defecto = dominio::EnlaceNuevo::default();
    Ok(dominio::EnlaceNuevo {
        mostrar_mapa: pedido.mostrar_mapa.unwrap_or(defecto.mostrar_mapa),
        mostrar_horarios: pedido.mostrar_horarios.unwrap_or(defecto.mostrar_horarios),
        mostrar_operador: pedido.mostrar_operador.unwrap_or(defecto.mostrar_operador),
        vigencia: pedido.vigencia.unwrap_or(defecto.vigencia),
    })
}

// ── Rutas ───────────────────────────────────────────────────────────────

/// Crea el enlace del viaje. Si ya había uno activo, lo reemplaza: el anterior
/// deja de funcionar. Repetir la misma clave devuelve el mismo enlace; si ese
/// enlace ya se revocó o venció, 409.
#[utoipa::path(post, path = "/api/v2/viajes/{id}/enlaces", operation_id = "crear_enlace",
    tag = "enlaces",
    params(("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = EnlaceNuevo,
    responses((status = 201, description = "Enlace creado", body = RespuestaDeEnlace),
        ErroresDeLectura,
        (status = 404, description = "El viaje no existe, está en la papelera o es de otro cliente",
            body = ErrorDeLaApi),
        (status = 409, description = "`conflicto`: la clave ya se usó con otros datos o su enlace \
            dejó de estar activo", body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi)))]
pub async fn crear(
    State(estado): State<AppState>,
    QuienComparte(usuario): QuienComparte,
    _fase: EscrituraNativa,
    ruta: Id,
    envio: EnvioDeAlta,
) -> Result<(StatusCode, Json<RespuestaDeEnlace>), AppError> {
    let viaje = id_de_ruta(ruta)?;
    let nuevo = leer_nuevo(envio.cuerpo)?;
    let enlace = crear_enlace(&estado.pool, &usuario, viaje, envio.clave, nuevo).await?;
    Ok((StatusCode::CREATED, Json(enlace.into())))
}

/// El enlace activo del viaje. Funciona también en modo de solo lectura.
#[utoipa::path(get, path = "/api/v2/viajes/{id}/enlaces", operation_id = "ver_enlace",
    tag = "enlaces",
    params(("id" = i64, Path, minimum = 1)),
    responses((status = 200, description = "Enlace activo", body = RespuestaDeEnlace),
        ErroresDeLectura,
        (status = 404, description = "Sin enlace activo, o un viaje que no se puede ver",
            body = ErrorDeLaApi)))]
pub async fn ver(
    State(estado): State<AppState>,
    QuienComparte(usuario): QuienComparte,
    ruta: Id,
    RawQuery(consulta): RawQuery,
) -> Result<Json<RespuestaDeEnlace>, AppError> {
    let viaje = id_de_ruta(ruta)?;
    parametros::leer(consulta.as_deref(), &[])?;
    let enlace = ver_enlace(&estado.pool, &usuario, viaje).await?;
    Ok(Json(enlace.into()))
}

/// Cambia los permisos o la vigencia del enlace activo. La URL no cambia.
#[utoipa::path(patch, path = "/api/v2/viajes/{id}/enlaces", operation_id = "actualizar_enlace",
    tag = "enlaces",
    params(("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = CambioDeEnlace,
    responses((status = 200, description = "Enlace vigente", body = RespuestaDeEnlace),
        ErroresDeLectura,
        (status = 404, description = "Sin enlace activo, o un viaje que no se puede ver",
            body = ErrorDeLaApi),
        (status = 409, description = "`conflicto`: la clave ya se usó con otros datos o su enlace \
            dejó de estar activo", body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi)))]
pub async fn actualizar(
    State(estado): State<AppState>,
    QuienComparte(usuario): QuienComparte,
    _fase: EscrituraNativa,
    ruta: Id,
    envio: EnvioDeAlta,
) -> Result<Json<RespuestaDeEnlace>, AppError> {
    let viaje = id_de_ruta(ruta)?;
    let cambio = leer_cambio(envio.cuerpo)?;
    let enlace = actualizar_enlace(&estado.pool, &usuario, viaje, envio.clave, cambio).await?;
    Ok(Json(enlace.into()))
}

/// Desactiva el enlace activo: la URL deja de funcionar al momento. Sin cuerpo.
#[utoipa::path(delete, path = "/api/v2/viajes/{id}/enlaces", operation_id = "revocar_enlace",
    tag = "enlaces",
    params(("id" = i64, Path, minimum = 1)),
    responses((status = 204, description = "Enlace desactivado"),
        ErroresDeLectura,
        (status = 404, description = "Sin enlace activo, o un viaje que no se puede ver",
            body = ErrorDeLaApi)))]
pub async fn revocar(
    State(estado): State<AppState>,
    QuienComparte(usuario): QuienComparte,
    _fase: EscrituraNativa,
    ruta: Id,
    RawQuery(consulta): RawQuery,
) -> Result<StatusCode, AppError> {
    let viaje = id_de_ruta(ruta)?;
    parametros::leer(consulta.as_deref(), &[])?;
    revocar_enlace(&estado.pool, &usuario, viaje).await?;
    Ok(StatusCode::NO_CONTENT)
}
