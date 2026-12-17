//! Bitácora general de monitoreo (pantalla-bitacora, R1–R4).
use super::{
    AppState,
    auth::usuario_de_la_sesion,
    parametros::{self, Formato},
    respuestas::{ErrorDeLaApi, ErroresDeLectura},
};
use crate::casos::bitacora::listar_bitacora::listar_bitacora;
use crate::clerk::verificador::SesionClerk;
use crate::db::eventos::{Facetas, FilaBitacora, FiltrosBitacora};
use crate::error::AppError;

use axum::{
    Json,
    extract::{RawQuery, State},
};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct EventoBitacora {
    pub id: i64,
    #[schema(format = DateTime)]
    pub instante: String,
    #[schema(required)]
    pub actor_id: Option<i64>,
    pub actor_nombre: String,
    pub accion: String,
    pub entidad: String,
    pub entidad_id: i64,
    #[schema(required)]
    pub cliente_id: Option<i64>,
    #[schema(required)]
    pub cliente_nombre: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entidad_nombre: Option<String>,
    #[schema(required)]
    pub viaje_id: Option<i64>,
    #[schema(required)]
    pub folio: Option<String>,
    #[schema(required)]
    pub tramo_numero: Option<i32>,
    #[schema(required, value_type = Option<std::collections::HashMap<String, serde_json::Value>>)]
    pub antes: Option<serde_json::Value>,
    #[schema(required, value_type = Option<std::collections::HashMap<String, serde_json::Value>>)]
    pub despues: Option<serde_json::Value>,
    #[schema(required)]
    pub motivo: Option<String>,
    #[schema(required)]
    pub regla_proponente: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct FacetaBitacora {
    pub id: i64,
    pub nombre: String,
}

/// Opciones globales, independientes de la página y los filtros actuales.
#[derive(Serialize, ToSchema)]
pub struct FacetasBitacora {
    #[schema(max_items = 500)]
    pub clientes: Vec<FacetaBitacora>,
    #[schema(max_items = 500)]
    pub usuarios: Vec<FacetaBitacora>,
    #[schema(max_items = 500)]
    pub tipos: Vec<String>,
}

#[derive(Serialize, ToSchema)]
pub struct PaginaBitacora {
    pub eventos: Vec<EventoBitacora>,
    pub total: i64,
    pub pagina: i64,
    pub limite: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = FacetasBitacora)]
    pub facetas: Option<FacetasBitacora>,
}

/// Eventos de viajes y de administración. Solo admin y monitorista con segundo factor.
#[utoipa::path(
    get, path = "/api/v2/bitacora", operation_id = "listar_bitacora", tag = "monitoreo",
    params(
        ("desde" = Option<String>, Query, format = Date, description = "Primer día incluido en Ciudad de México."),
        ("hasta" = Option<String>, Query, format = Date, description = "Último día incluido en Ciudad de México."),
        ("folio" = Option<String>, Query, min_length = 1, max_length = 100, description = "Fragmento literal sin distinguir mayúsculas ni acentos."),
        ("cliente" = Option<i64>, Query, minimum = 1),
        ("usuario" = Option<i64>, Query, minimum = 1, description = "Id del actor."),
        ("tipo" = Option<String>, Query, min_length = 1, max_length = 80, description = "Acción exacta."),
        ("incluir_facetas" = Option<bool>, Query, description = "Por omisión false."),
        ("limite" = Option<i64>, Query, minimum = 1, maximum = 500, description = "Por omisión 50."),
        ("pagina" = Option<i64>, Query, minimum = 1, maximum = 10000, description = "Por omisión 1."),
    ),
    responses(
        (status = 200, description = "Eventos por instante e id descendentes", body = PaginaBitacora),
        ErroresDeLectura,
        (status = 403, description = "sin_permiso, sin_acceso o doble_factor_requerido", body = ErrorDeLaApi),
        (status = 405, description = "Solo se permite GET", body = ErrorDeLaApi),
    )
)]
pub async fn listar(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<PaginaBitacora>, AppError> {
    // Como en /viajes, validar la URL entre el token y la consulta del rol
    // permite rechazarla incluso si la base no responde (R2).
    let p = parametros::leer(
        cruda.as_deref(),
        &[
            parametros::DESDE,
            parametros::HASTA,
            ("folio", parametros::TEXTO),
            ("cliente", Formato::Id),
            ("usuario", Formato::Id),
            (
                "tipo",
                Formato::Texto {
                    maximo: 80,
                    regla: "debe tener de 1 a 80 caracteres sin contar los espacios de los lados",
                },
            ),
            ("incluir_facetas", Formato::Bandera),
            parametros::LIMITE,
            parametros::PAGINA,
        ],
    )?;
    let filtros = FiltrosBitacora {
        desde: p.fecha("desde"),
        hasta: p.fecha("hasta"),
        folio: p.texto("folio"),
        cliente: p.id("cliente"),
        usuario: p.id("usuario"),
        tipo: p.texto("tipo"),
    };
    let pagina = p.paginacion();
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let lista = listar_bitacora(
        &estado.pool,
        &usuario,
        &filtros,
        pagina,
        p.bandera("incluir_facetas").unwrap_or(false),
    )
    .await?;
    Ok(Json(PaginaBitacora {
        eventos: lista.eventos.into_iter().map(Into::into).collect(),
        total: lista.total,
        pagina: pagina.pagina,
        limite: pagina.limite,
        facetas: lista.facetas.map(Into::into),
    }))
}

impl From<FilaBitacora> for EventoBitacora {
    fn from(fila: FilaBitacora) -> Self {
        let e = fila.evento;
        Self {
            id: e.id,
            instante: e.instante,
            actor_id: fila.actor_id,
            actor_nombre: e.actor_nombre,
            accion: e.accion,
            entidad: e.entidad,
            entidad_id: fila.entidad_id,
            cliente_id: fila.cliente_id,
            cliente_nombre: fila.cliente_nombre,
            entidad_nombre: fila.entidad_nombre,
            viaje_id: fila.viaje_id,
            folio: fila.folio,
            tramo_numero: e.tramo_numero,
            antes: e.antes,
            despues: e.despues,
            motivo: e.motivo,
            regla_proponente: e.regla_proponente,
        }
    }
}

impl From<Facetas> for FacetasBitacora {
    fn from(f: Facetas) -> Self {
        let opcion = |(id, nombre)| FacetaBitacora { id, nombre };
        Self {
            clientes: f.clientes.into_iter().map(opcion).collect(),
            usuarios: f.usuarios.into_iter().map(opcion).collect(),
            tipos: f.tipos,
        }
    }
}
