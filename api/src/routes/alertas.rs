//! Alertas del motor y resumen por viaje (motor-reglas, R10, R11, R16).
use super::{
    AppState,
    auth::UsuarioMonitoreo,
    parametros::{Formato, Parametro, TEXTO},
    respuestas::{ErrorDeLaApi, sin_cache, solo_get},
};
use crate::{
    casos::reglas::{FiltrosDeAlertas, listar_alertas, resumen_alertas},
    db::alertas::AlertaFila,
    error::AppError,
};
use axum::{
    Json, Router,
    extract::{RawQuery, State},
    middleware,
    routing::get,
};
use serde::Serialize;
use std::collections::BTreeMap;
use utoipa::{IntoResponses, ToSchema};

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/alertas",
            get(listar).layer(middleware::from_fn(solo_get)),
        )
        .route(
            "/api/v2/alertas/resumen",
            get(resumen).layer(middleware::from_fn(solo_get)),
        )
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

#[derive(Serialize, ToSchema)]
pub struct Alerta {
    pub id: i64,
    pub regla: String,
    pub alcance: String,
    #[schema(required)]
    pub viaje_id: Option<i64>,
    #[schema(required)]
    pub folio: Option<String>,
    #[schema(required)]
    pub tramo_id: Option<i64>,
    pub datos: serde_json::Value,
    pub estado: String,
    #[schema(required)]
    pub resuelta_por: Option<String>,
    #[schema(format = DateTime)]
    pub creada_en: String,
    #[schema(required, format = DateTime)]
    pub resuelta_en: Option<String>,
}

impl From<AlertaFila> for Alerta {
    fn from(fila: AlertaFila) -> Self {
        Self {
            id: fila.id,
            regla: fila.regla,
            alcance: fila.alcance,
            viaje_id: fila.viaje_id,
            folio: fila.folio,
            tramo_id: fila.tramo_id,
            datos: fila.datos,
            estado: fila.estado,
            resuelta_por: fila.resuelta_por,
            creada_en: fila.creada_en,
            resuelta_en: fila.resuelta_en,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ListaAlertas {
    pub alertas: Vec<Alerta>,
    pub total: i64,
}

#[derive(Serialize, ToSchema)]
pub struct ResumenPorViaje {
    pub activas: i64,
    pub en_riesgo: bool,
}

#[derive(Serialize, ToSchema)]
pub struct ResumenAlertas {
    #[serde(flatten)]
    pub por_viaje: BTreeMap<String, ResumenPorViaje>,
}

const LIMITE: Parametro = (
    "limite",
    Formato::Entero {
        minimo: 1,
        maximo: 500,
        regla: "debe ser un número del 1 al 500",
    },
);
const PAGINA: Parametro = (
    "pagina",
    Formato::Entero {
        minimo: 1,
        maximo: 10_000,
        regla: "debe ser un número del 1 al 10000",
    },
);

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasAlertas {
    /// Las alertas paginadas.
    #[response(status = 200)]
    Listado(ListaAlertas),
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
}

#[utoipa::path(
    get, path = "/api/v2/alertas", operation_id = "listar_alertas", tag = "alertas",
    params(
        ("estado" = Option<String>, Query, description = "activa (por omisión) o resuelta"),
        ("regla" = Option<String>, Query, description = "Clave de la regla"),
        ("viaje" = Option<i64>, Query, description = "Id del viaje"),
        ("limite" = Option<i64>, Query),
        ("pagina" = Option<i64>, Query),
    ),
    responses(RespuestasAlertas)
)]
pub async fn listar(
    monitoreo: UsuarioMonitoreo,
    State(estado): State<AppState>,
    RawQuery(consulta): RawQuery,
) -> Result<Json<ListaAlertas>, AppError> {
    let p = super::parametros::leer(
        consulta.as_deref(),
        &[
            (
                "estado",
                Formato::UnoDe {
                    opciones: &["activa", "resuelta"],
                    regla: "debe ser activa o resuelta",
                },
            ),
            ("regla", TEXTO),
            ("viaje", Formato::Id),
            LIMITE,
            PAGINA,
        ],
    )?;
    let paginacion = p.paginacion();
    let filtros = FiltrosDeAlertas {
        estado: p.texto("estado").unwrap_or("activa").to_owned(),
        regla: p.texto("regla").map(str::to_owned),
        viaje: p.id("viaje"),
        limite: paginacion.limite,
        pagina: paginacion.pagina,
    };
    let (filas, total) = listar_alertas(&estado.pool, &monitoreo.0, &filtros).await?;
    Ok(Json(ListaAlertas {
        alertas: filas.into_iter().map(Alerta::from).collect(),
        total,
    }))
}

#[derive(IntoResponses)]
#[allow(dead_code)]
enum RespuestasResumen {
    /// Alertas activas y riesgo por viaje.
    #[response(status = 200)]
    Resumen(ResumenAlertas),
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
}

#[utoipa::path(
    get, path = "/api/v2/alertas/resumen", operation_id = "resumen_alertas", tag = "alertas",
    params(
        ("viajes" = String, Query, description = "Ids de viaje separados por coma (1–100)"),
    ),
    responses(RespuestasResumen)
)]
pub async fn resumen(
    monitoreo: UsuarioMonitoreo,
    State(estado): State<AppState>,
    RawQuery(consulta): RawQuery,
) -> Result<Json<ResumenAlertas>, AppError> {
    let p = super::parametros::leer(consulta.as_deref(), &[("viajes", TEXTO)])?;
    let texto = p.texto("viajes").ok_or_else(|| {
        AppError::datos("viajes", "indica entre 1 y 100 viajes separados por coma")
    })?;
    let mut ids = Vec::new();
    for parte in texto.split(',') {
        let parte = parte.trim();
        let id: i64 = parte
            .parse()
            .map_err(|_| AppError::datos("viajes", "cada viaje debe ser un id válido"))?;
        if id < 1 {
            return Err(AppError::datos(
                "viajes",
                "cada viaje debe ser un id válido",
            ));
        }
        ids.push(id);
    }
    let filas = resumen_alertas(&estado.pool, &monitoreo.0, &ids, estado.reloj.ahora()).await?;
    Ok(Json(ResumenAlertas {
        por_viaje: filas
            .into_iter()
            .map(|r| {
                (
                    r.viaje_id.to_string(),
                    ResumenPorViaje {
                        activas: r.activas,
                        en_riesgo: r.en_riesgo,
                    },
                )
            })
            .collect(),
    }))
}
