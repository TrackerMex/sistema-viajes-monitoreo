//! `GET /api/v2/seguimiento-vivo` y `GET /api/v2/viajes/{id}/mapa`
//! (specs/mapa-en-vivo, R4 y R5).

use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, RawQuery, State};
use serde::Serialize;
use utoipa::ToSchema;

use crate::casos::mapa::seguimiento_vivo::{self, Unidad};
use crate::casos::mapa::viaje_mapa::{self, Mapa};
use crate::clerk::verificador::SesionClerk;
use crate::domain::mapa::{Parada, Recorrido, TipoDeParada};
use crate::domain::viajes::EstadoViaje;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::usuario_de_la_sesion;
use crate::routes::parametros;
use crate::routes::respuestas::{ErrorDeLaApi, ErroresDeLectura};
use crate::routes::viajes::{EstadoDeViaje, id_de_la_ruta};

/// El último reporte de una unidad, por viejo que sea: con más de 30 minutos
/// la pantalla lo muestra como «Sin GPS».
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct PosicionGps {
    pub lat: f64,
    pub lng: f64,
    /// Kilómetros por hora.
    pub velocidad: f64,
    /// Grados desde el norte, de 0 a 360.
    pub rumbo: f64,
    /// 2 km/h o menos en un reporte de 30 minutos o menos.
    pub detenido: bool,
    #[schema(format = DateTime)]
    pub ts: String,
}

impl PosicionGps {
    fn de(recorrido: Recorrido) -> Option<Self> {
        let detenido = recorrido.detenido;
        recorrido.posicion.map(|posicion| Self {
            lat: posicion.lat,
            lng: posicion.lng,
            velocidad: posicion.velocidad,
            rumbo: posicion.rumbo,
            detenido,
            ts: posicion.ts,
        })
    }
}

/// Una unidad activa. Los campos del viaje son del que tiene en curso.
#[derive(Debug, Serialize, ToSchema)]
pub struct UnidadEnVivo {
    pub unidad_id: i64,
    pub economico: String,
    pub viaje_id: Option<i64>,
    pub folio: Option<String>,
    pub cliente_id: i64,
    pub cliente: String,
    pub operador: Option<String>,
    #[schema(value_type = Option<EstadoDeViaje>)]
    pub estado_viaje: Option<&'static str>,
    pub con_retraso: bool,
    /// `null` si la unidad nunca ha reportado.
    pub gps: Option<PosicionGps>,
    /// Llegada estimada al destino del tramo en curso.
    #[schema(format = DateTime)]
    pub eta: Option<String>,
    pub km_restantes: Option<f64>,
    /// De 0 a 100.
    #[schema(maximum = 100)]
    pub avance_pct: Option<u8>,
}

impl From<Unidad> for UnidadEnVivo {
    fn from(unidad: Unidad) -> Self {
        let recorrido = unidad.recorrido;
        let viaje = unidad.viaje;
        Self {
            unidad_id: unidad.id,
            economico: unidad.economico,
            cliente_id: unidad.cliente_id,
            cliente: unidad.cliente,
            operador: unidad.operador,
            estado_viaje: viaje.as_ref().map(|_| EstadoViaje::EnCurso.como_texto()),
            con_retraso: viaje.as_ref().is_some_and(|viaje| viaje.con_retraso),
            viaje_id: viaje.as_ref().map(|viaje| viaje.id),
            folio: viaje.map(|viaje| viaje.folio),
            eta: unidad.eta,
            km_restantes: recorrido.km_restantes,
            avance_pct: recorrido.avance_pct,
            gps: PosicionGps::de(recorrido),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SeguimientoEnVivo {
    /// Por económico.
    pub unidades: Vec<UnidadEnVivo>,
    /// El «ahora» con el que se calculó la respuesta.
    #[schema(format = DateTime)]
    pub actualizado_at: String,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TipoDeParadaDelMapa {
    Origen,
    Parada,
    Destino,
}

impl From<TipoDeParada> for TipoDeParadaDelMapa {
    fn from(tipo: TipoDeParada) -> Self {
        match tipo {
            TipoDeParada::Origen => Self::Origen,
            TipoDeParada::Parada => Self::Parada,
            TipoDeParada::Destino => Self::Destino,
        }
    }
}

/// Un lugar del tramo en curso con coordenadas.
#[derive(Debug, Serialize, ToSchema)]
pub struct ParadaDelMapa {
    pub tipo: TipoDeParadaDelMapa,
    /// El texto que tiene el viaje.
    pub etiqueta: String,
    pub lat: f64,
    pub lng: f64,
}

impl From<Parada> for ParadaDelMapa {
    fn from(parada: Parada) -> Self {
        Self {
            tipo: parada.tipo.into(),
            etiqueta: parada.etiqueta,
            lat: parada.lat,
            lng: parada.lng,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MapaDelViaje {
    pub viaje_id: i64,
    pub folio: String,
    pub economico: String,
    #[schema(value_type = EstadoDeViaje)]
    pub estado_viaje: String,
    pub con_retraso: bool,
    /// El origen y el destino del tramo en curso tienen coordenadas.
    pub geocodificado: bool,
    /// El texto para mostrar cuando `geocodificado` es `false`.
    pub aviso_ruta: Option<String>,
    /// Solo con el viaje en curso.
    pub gps: Option<PosicionGps>,
    #[schema(format = DateTime)]
    pub eta: Option<String>,
    pub km_restantes: Option<f64>,
    /// De 0 a 100.
    #[schema(maximum = 100)]
    pub avance_pct: Option<u8>,
    pub paradas: Vec<ParadaDelMapa>,
    /// `[lng, lat]` del recorrido real, en orden: 500 puntos como mucho.
    pub traza_real: Vec<[f64; 2]>,
    /// `[lng, lat]` de lo que falta: de la posición (o el origen) al destino.
    pub tramo_programado: Vec<[f64; 2]>,
}

impl From<Mapa> for MapaDelViaje {
    fn from(mapa: Mapa) -> Self {
        Self {
            viaje_id: mapa.viaje_id,
            folio: mapa.folio,
            economico: mapa.economico,
            estado_viaje: mapa.estado,
            con_retraso: mapa.con_retraso,
            geocodificado: mapa.lugares.geocodificado(),
            aviso_ruta: mapa.lugares.aviso().map(str::to_owned),
            eta: mapa.eta,
            km_restantes: mapa.recorrido.km_restantes,
            avance_pct: mapa.recorrido.avance_pct,
            gps: PosicionGps::de(mapa.recorrido),
            paradas: mapa.lugares.paradas().into_iter().map(Into::into).collect(),
            traza_real: mapa.traza_real,
            tramo_programado: mapa.tramo_programado,
        }
    }
}

/// `GET /api/v2/seguimiento-vivo`: las unidades activas que puede ver el
/// usuario, con su última posición (R4, R5).
#[utoipa::path(
    get,
    path = "/api/v2/seguimiento-vivo",
    operation_id = "seguimiento_vivo",
    tag = "mapa",
    responses(
        (status = 200, description = "Las unidades visibles y su última posición", body = SeguimientoEnVivo),
        ErroresDeLectura,
    ),
)]
pub async fn en_vivo(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<SeguimientoEnVivo>, AppError> {
    parametros::leer(cruda.as_deref(), &[])?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let leido = seguimiento_vivo::leer(&estado.pool, &usuario, estado.reloj.ahora()).await?;
    Ok(Json(SeguimientoEnVivo {
        unidades: leido.unidades.into_iter().map(UnidadEnVivo::from).collect(),
        actualizado_at: leido.actualizado_at,
    }))
}

/// `GET /api/v2/viajes/{id}/mapa`: el mapa de un viaje (R4, R5).
#[utoipa::path(
    get,
    path = "/api/v2/viajes/{id}/mapa",
    operation_id = "mapa_del_viaje",
    tag = "mapa",
    params(("id" = String, Path, description = "Id del viaje")),
    responses(
        (status = 200, description = "Posición, recorrido y ruta del viaje", body = MapaDelViaje),
        (status = 404, description = "`no_encontrado`: no existe, está en la papelera o es de otro \
            cliente", body = ErrorDeLaApi),
        ErroresDeLectura,
    ),
)]
pub async fn del_viaje(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
    ruta: Result<Path<String>, PathRejection>,
) -> Result<Json<MapaDelViaje>, AppError> {
    parametros::leer(cruda.as_deref(), &[])?;
    let id = ruta
        .ok()
        .and_then(|Path(id)| id_de_la_ruta(&id))
        .ok_or(AppError::NoEncontrado)?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let mapa = viaje_mapa::leer(&estado.pool, &usuario, id, estado.reloj.ahora()).await?;
    Ok(Json(mapa.into()))
}
