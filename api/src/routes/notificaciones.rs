//! Planificaciones registradas. Las guardas de monitoreo solo cubren estas
//! rutas, para que las demás familias de notificaciones decidan sus roles.
use super::{
    AppState,
    auth::UsuarioMonitoreo,
    escritura::EscrituraDeNotificaciones,
    respuestas::{ErrorDeLaApi, sin_cache, solo_get},
};
use crate::{
    casos::notificaciones::{self, Marca},
    db::notificaciones::Fila,
    domain::{
        notificaciones::{calcular_viajes_nuevos, creador},
        roles::Usuario,
    },
    error::AppError,
};
use axum::{
    Json, Router,
    body::{Bytes, to_bytes},
    extract::{RawQuery, Request, State},
    http::header,
    middleware,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoResponses, ToSchema};

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/notificaciones/planificaciones",
            get(planificaciones).layer(middleware::from_fn(solo_get)),
        )
        .route(
            "/api/v2/notificaciones/planificaciones/marcar-leida",
            post(marcar_leida),
        )
        .route(
            "/api/v2/notificaciones/planificaciones/marcar-leidas",
            post(marcar_leidas),
        )
        .route(
            "/api/v2/notificaciones/planificaciones/marcar-todas",
            post(marcar_todas),
        )
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

#[derive(Serialize, ToSchema)]
pub struct ListaPlanificaciones {
    pub notificaciones: Vec<LotePlanificacion>,
    /// Lotes sin leer en los últimos 14 días, incluidos los que exceden el límite de 30.
    pub no_leidas: i64,
    pub solo_lectura: bool,
}

#[derive(Serialize, ToSchema)]
pub struct LotePlanificacion {
    pub id: i64,
    pub cliente_id: i64,
    pub cliente: String,
    #[schema(required)]
    pub creador: Option<String>,
    #[schema(format = Date)]
    pub lote_fecha: String,
    pub total_viajes: i64,
    pub viajes_nuevos: i64,
    pub leida: bool,
    #[schema(required, format = Date)]
    pub fecha_viaje_desde: Option<String>,
    #[schema(required, format = Date)]
    pub fecha_viaje_hasta: Option<String>,
    #[schema(format = DateTime)]
    pub registrado_at: String,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MarcaPlanificacion {
    #[schema(minimum = 1)]
    pub id: i64,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MarcasPlanificaciones {
    /// Se toman los primeros 100 enteros positivos.
    #[schema(value_type = Vec<i64>, min_items = 1)]
    pub ids: Vec<serde_json::Value>,
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasPlanificaciones {
    /// Hasta 30 lotes ordenados del más reciente al más antiguo.
    #[response(status = 200)]
    Listado(ListaPlanificaciones),
    /// datos_invalidos
    #[response(status = 400)]
    Invalido(ErrorDeLaApi),
    /// sin_sesion
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// sin_permiso, sin_acceso o doble_factor_requerido
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// error_interno
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// Servicio no disponible o, al marcar, solo_lectura durante la convivencia.
    #[response(status = 503)]
    NoDisponible(ErrorDeLaApi),
}

impl From<Fila> for LotePlanificacion {
    fn from(fila: Fila) -> Self {
        let viajes_nuevos = calcular_viajes_nuevos(fila.total_viajes, fila.viajes_leidos);
        Self {
            id: fila.id,
            cliente_id: fila.cliente_id,
            cliente: fila.cliente,
            creador: creador(fila.nombre.as_deref(), fila.email.as_deref()),
            lote_fecha: fila.lote_fecha,
            total_viajes: fila.total_viajes,
            viajes_nuevos,
            leida: viajes_nuevos == 0,
            fecha_viaje_desde: fila.fecha_viaje_desde,
            fecha_viaje_hasta: fila.fecha_viaje_hasta,
            registrado_at: fila.registrado_at,
        }
    }
}

impl From<notificaciones::Listado> for ListaPlanificaciones {
    fn from(lista: notificaciones::Listado) -> Self {
        Self {
            no_leidas: lista.lotes.first().map_or(0, |fila| fila.no_leidas),
            notificaciones: lista.lotes.into_iter().map(Into::into).collect(),
            solo_lectura: lista.solo_lectura,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Todas {}

pub(super) async fn cuerpo(req: Request) -> Result<Bytes, AppError> {
    super::parametros::leer(req.uri().query(), &[])?;
    let (partes, cuerpo) = req.into_parts();
    let datos = to_bytes(cuerpo, 65536)
        .await
        .map_err(|_| AppError::CuerpoGrande)?;
    if !datos.is_empty() {
        let tipos = partes.headers.get_all(header::CONTENT_TYPE);
        if tipos.iter().count() != 1
            || !tipos
                .iter()
                .next()
                .and_then(|tipo| tipo.to_str().ok())
                .and_then(|tipo| tipo.split(';').next())
                .is_some_and(|tipo| tipo.trim().eq_ignore_ascii_case("application/json"))
        {
            return Err(AppError::TipoNoAdmitido);
        }
    }
    Ok(datos)
}

pub(super) fn json<T: serde::de::DeserializeOwned>(datos: &[u8]) -> Result<T, AppError> {
    let invalido = || {
        AppError::datos(
            "cuerpo",
            "se requiere un objeto JSON válido para esta marca",
        )
    };
    // Serde permite representar una estructura por posición en un arreglo.
    if !datos.trim_ascii_start().starts_with(b"{") {
        return Err(invalido());
    }
    serde_json::from_slice(datos).map_err(|_| invalido())
}

type Listado = Result<Json<ListaPlanificaciones>, AppError>;

#[utoipa::path(
    get,
    path = "/api/v2/notificaciones/planificaciones",
    tag = "notificaciones",
    responses(RespuestasPlanificaciones)
)]
pub async fn planificaciones(
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    State(estado): State<AppState>,
    RawQuery(consulta): RawQuery,
) -> Listado {
    super::parametros::leer(consulta.as_deref(), &[])?;
    let lista =
        notificaciones::listar_planificaciones(&estado.pool, &usuario, estado.reloj.ahora())
            .await?;
    Ok(Json(lista.into()))
}

async fn marcar(estado: AppState, usuario: Usuario, marca: Marca) -> Listado {
    let lista =
        notificaciones::marcar_lectura(&estado.pool, &usuario, marca, estado.reloj.ahora()).await?;
    Ok(Json(lista.into()))
}

#[utoipa::path(
    post,
    path = "/api/v2/notificaciones/planificaciones/marcar-leida",
    tag = "notificaciones",
    request_body = MarcaPlanificacion,
    responses(RespuestasPlanificaciones, ErroresDeMarca)
)]
pub async fn marcar_leida(
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _: EscrituraDeNotificaciones,
    State(estado): State<AppState>,
    req: Request,
) -> Listado {
    let entrada: MarcaPlanificacion = json(&cuerpo(req).await?)?;
    marcar(estado, usuario, Marca::Una(entrada.id)).await
}

#[utoipa::path(
    post,
    path = "/api/v2/notificaciones/planificaciones/marcar-leidas",
    tag = "notificaciones",
    request_body = MarcasPlanificaciones,
    responses(RespuestasPlanificaciones, ErroresDeMarca)
)]
pub async fn marcar_leidas(
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _: EscrituraDeNotificaciones,
    State(estado): State<AppState>,
    req: Request,
) -> Listado {
    let entrada: MarcasPlanificaciones = json(&cuerpo(req).await?)?;
    let ids = entrada
        .ids
        .iter()
        .filter_map(serde_json::Value::as_i64)
        .collect();
    marcar(estado, usuario, Marca::Varias(ids)).await
}

#[utoipa::path(
    post,
    path = "/api/v2/notificaciones/planificaciones/marcar-todas",
    tag = "notificaciones",
    responses(RespuestasPlanificaciones, ErroresDeMarca)
)]
pub async fn marcar_todas(
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _: EscrituraDeNotificaciones,
    State(estado): State<AppState>,
    req: Request,
) -> Listado {
    let datos = cuerpo(req).await?;
    if !datos.is_empty() {
        json::<Todas>(&datos)?;
    }
    marcar(estado, usuario, Marca::Todas).await
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum ErroresDeMarca {
    /// cuerpo_demasiado_grande
    #[response(status = 413)]
    Grande(ErrorDeLaApi),
    /// tipo_no_admitido
    #[response(status = 415)]
    Tipo(ErrorDeLaApi),
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r5_r6_r7_cuerpo_estricto_y_marcas_independientes() {
        assert!(json::<MarcaPlanificacion>(br#"{"id":1,"id":2}"#).is_err());
        assert!(json::<MarcaPlanificacion>(br#"[1]"#).is_err());
        assert!(json::<MarcaPlanificacion>(br#"{}"#).is_err());
        assert!(json::<MarcasPlanificaciones>(br#"{"ids":1}"#).is_err());
        assert!(json::<Todas>(br#"{"id":2}"#).is_err());
        assert!(json::<Todas>(br#"{}"#).is_ok());
    }
}
