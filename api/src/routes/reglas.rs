//! Reglas del motor (motor-reglas, R1–R3): solo `admin` las lista y las
//! edita; la edición confirma la fase antes de tocar el cuerpo (R25).
use super::{
    AppState,
    auth::UsuarioAdmin,
    escritura::EscrituraNativa,
    notificaciones::cuerpo,
    respuestas::{ErrorDeLaApi, sin_cache, solo_get},
};
use crate::{
    casos::reglas::{self, EdicionRegla, actualizar_regla},
    db::reglas::ReglaFila,
    error::AppError,
};
use axum::{
    Json, Router,
    extract::{Path, RawQuery, Request, State},
    middleware,
    routing::get,
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoResponses, ToSchema};

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/reglas",
            get(listar).layer(middleware::from_fn(solo_get)),
        )
        .route("/api/v2/reglas/{clave}", axum::routing::put(actualizar))
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

#[derive(Serialize, ToSchema)]
pub struct Regla {
    pub clave: String,
    pub nombre: String,
    pub descripcion: String,
    pub condicion: String,
    pub umbral: i64,
    pub unidad: String,
    pub activa: bool,
    pub severidad: String,
}

impl From<ReglaFila> for Regla {
    fn from(fila: ReglaFila) -> Self {
        Self {
            clave: fila.clave,
            nombre: fila.nombre,
            descripcion: fila.descripcion,
            condicion: fila.condicion,
            umbral: fila.umbral,
            unidad: fila.unidad,
            activa: fila.activa,
            severidad: fila.severidad,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ListaReglas {
    pub reglas: Vec<Regla>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct EditarRegla {
    #[schema(minimum = 1)]
    pub umbral: Option<i64>,
    pub activa: Option<bool>,
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasReglas {
    /// Las reglas con su umbral vigente.
    #[response(status = 200)]
    Listado(ListaReglas),
    /// datos_invalidos
    #[response(status = 400)]
    Invalido(ErrorDeLaApi),
    /// sin_sesion
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// sin_permiso, sin_acceso o doble_factor_requerido
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// no_encontrado (la clave no existe)
    #[response(status = 404)]
    NoEncontrado(ErrorDeLaApi),
    /// error_interno
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// solo_lectura durante la convivencia (al editar)
    #[response(status = 503)]
    SoloLectura(ErrorDeLaApi),
}

#[utoipa::path(
    get,
    path = "/api/v2/reglas",
    operation_id = "listar_reglas",
    tag = "reglas",
    responses(RespuestasReglas)
)]
pub async fn listar(
    admin: UsuarioAdmin,
    State(estado): State<AppState>,
    RawQuery(consulta): RawQuery,
) -> Result<Json<ListaReglas>, AppError> {
    super::parametros::leer(consulta.as_deref(), &[])?;
    let filas = reglas::listar_reglas(&estado.pool, &admin.0).await?;
    Ok(Json(ListaReglas {
        reglas: filas.into_iter().map(Regla::from).collect(),
    }))
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasEdicionRegla {
    /// La regla ya guardada.
    #[response(status = 200)]
    Guardada(Regla),
    /// datos_invalidos
    #[response(status = 400)]
    Invalido(ErrorDeLaApi),
    /// sin_sesion
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// sin_permiso, sin_acceso o doble_factor_requerido
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// no_encontrado (la clave no existe)
    #[response(status = 404)]
    NoEncontrado(ErrorDeLaApi),
    /// error_interno
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// solo_lectura durante la convivencia
    #[response(status = 503)]
    SoloLectura(ErrorDeLaApi),
}

#[utoipa::path(
    put, path = "/api/v2/reglas/{clave}", operation_id = "actualizar_regla", tag = "reglas",
    params(("clave" = String, Path, description = "Clave de la regla")),
    request_body = EditarRegla,
    responses(RespuestasEdicionRegla)
)]
pub async fn actualizar(
    admin: UsuarioAdmin,
    // Fase antes que el cuerpo (R25): apagada responde 503 sin validar nada.
    _escritura: EscrituraNativa,
    State(estado): State<AppState>,
    Path(clave): Path<String>,
    req: Request,
) -> Result<Json<Regla>, AppError> {
    let datos = cuerpo(req).await?;
    if datos.is_empty() {
        return Err(AppError::datos(
            "cuerpo",
            "indica el umbral o la activa de la regla",
        ));
    }
    let edicion: EditarRegla = serde_json::from_slice(&datos).map_err(|_| {
        AppError::datos(
            "cuerpo",
            "se requiere un objeto JSON válido para editar la regla",
        )
    })?;
    let guardada = actualizar_regla(
        &estado.pool,
        &admin.0,
        &clave,
        EdicionRegla {
            umbral: edicion.umbral,
            activa: edicion.activa,
        },
    )
    .await?;
    Ok(Json(guardada.into()))
}
