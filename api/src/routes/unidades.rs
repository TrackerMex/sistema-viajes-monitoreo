//! `GET /api/v2/unidades?cliente=` (specs/migracion-lectura-viajes, R14) y
//! las escrituras del portal del cliente (specs/migracion-portal-cliente,
//! R35–R37).

use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, RawQuery, State};
use axum::http::StatusCode;
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::casos::catalogos::{self, del_editor, unidades};
use crate::casos::unidades::listar_unidades::listar_unidades;
use crate::clerk::verificador::SesionClerk;
use crate::db::unidades::FilaUnidad;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::{UsuarioEditor, usuario_de_la_sesion};
use crate::routes::captura::{HASTA_100, HASTA_255, Objeto};
use crate::routes::envio::{Envio, EnvioDeAlta};
use crate::routes::escritura::EscrituraNativa;
use crate::routes::parametros::{self, Formato, Parametro};
use crate::routes::respuestas::{ErrorDeLaApi, ErroresDeLectura, ErroresDelPortal};

/// Una unidad activa.
#[derive(Debug, Serialize, ToSchema)]
pub struct Unidad {
    pub id: i64,
    pub economico: String,
    pub placas: Option<String>,
    pub operador: Option<String>,
    pub telefonos: Option<String>,
    pub equipos: Option<String>,
    /// El operador del catálogo asignado; nulo si no tiene o está dado de baja
    /// (R36 de migracion-portal-cliente).
    pub operador_id: Option<i64>,
    /// Versión opaca para `If-Match`. Cambia también al reasignar o renombrar
    /// su operador.
    pub version: String,
}

impl From<FilaUnidad> for Unidad {
    fn from(fila: FilaUnidad) -> Self {
        Self {
            id: fila.id,
            economico: fila.economico,
            placas: fila.placas,
            operador: fila.operador,
            telefonos: fila.telefonos,
            equipos: fila.equipos,
            operador_id: fila.operador_id,
            version: fila.version,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeUnidades {
    /// Por `economico` e `id`; vacío si el cliente no existe o el usuario no
    /// puede verlo.
    pub unidades: Vec<Unidad>,
}

const PARAMETROS: &[Parametro] = &[("cliente", Formato::Id)];

/// Parámetros de `GET /api/v2/unidades`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeUnidades {
    /// Obligatorio.
    #[param(minimum = 1)]
    cliente: i64,
}

/// `GET /api/v2/unidades`: las unidades activas de un cliente (R14).
#[utoipa::path(
    get,
    path = "/api/v2/unidades",
    operation_id = "listar_unidades",
    tag = "unidades",
    params(ParametrosDeUnidades),
    responses(
        (status = 200, description = "Las unidades activas del cliente", body = ListadoDeUnidades),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListadoDeUnidades>, AppError> {
    let p = parametros::leer(cruda.as_deref(), PARAMETROS)?;
    let cliente = p.id_obligatorio("cliente")?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let unidades = listar_unidades(&estado.pool, &usuario, cliente)
        .await
        .map_err(|error| AppError::de_la_base(&error))?;
    Ok(Json(ListadoDeUnidades {
        unidades: unidades.into_iter().map(Unidad::from).collect(),
    }))
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UnidadGuardada {
    pub unidad: Unidad,
}

/// Cuerpo de `POST /api/v2/unidades`. Con el económico de una unidad dada de
/// baja, la vuelve a activar con estos datos.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct UnidadNueva {
    #[schema(minimum = 1)]
    cliente_id: i64,
    #[schema(min_length = 1, max_length = 100)]
    economico: String,
    #[schema(max_length = 100)]
    placas: Option<String>,
    #[schema(minimum = 1)]
    operador_id: Option<i64>,
    #[schema(max_length = 255)]
    telefonos: Option<String>,
    #[schema(max_length = 255)]
    equipos: Option<String>,
}

/// Cuerpo de `PATCH /api/v2/unidades/{id}`: solo lo que cambia. Con
/// `operador_id` nulo se le quita el operador.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct CambioDeUnidad {
    #[schema(nullable = false, min_length = 1, max_length = 100)]
    economico: Option<String>,
    #[schema(max_length = 100)]
    placas: Option<String>,
    #[schema(minimum = 1)]
    operador_id: Option<i64>,
    #[schema(max_length = 255)]
    telefonos: Option<String>,
    #[schema(max_length = 255)]
    equipos: Option<String>,
}

/// `POST /api/v2/unidades` (R35). Solo `cliente_editor`.
#[utoipa::path(
    post,
    path = "/api/v2/unidades",
    operation_id = "crear_unidad",
    tag = "unidades",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = UnidadNueva,
    responses(
        (status = 201, description = "La unidad", body = UnidadGuardada),
        (status = 409, description = "`unidad_repetida` o `conflicto` (la clave ya se usó con \
            otro envío)", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn crear(
    State(estado): State<AppState>,
    UsuarioEditor(usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    envio: EnvioDeAlta,
) -> Result<(StatusCode, Json<UnidadGuardada>), AppError> {
    let cuerpo = Objeto::raiz(
        &envio.cuerpo,
        &[
            "cliente_id",
            "economico",
            "placas",
            "operador_id",
            "telefonos",
            "equipos",
        ],
    )?;
    let datos = unidades::AltaDeUnidad {
        cliente_id: cuerpo.requerido("cliente_id", cuerpo.id("cliente_id")?)?,
        economico: cuerpo.requerido("economico", cuerpo.texto("economico", HASTA_100)?)?,
        placas: cuerpo.texto("placas", HASTA_100)?.flatten(),
        operador_id: cuerpo.id("operador_id")?.flatten(),
        telefonos: cuerpo.texto("telefonos", HASTA_255)?.flatten(),
        equipos: cuerpo.texto("equipos", HASTA_255)?.flatten(),
    };
    let envio = catalogos::Envio::from(envio);
    let unidad = del_editor(
        &estado.pool,
        &usuario,
        &envio,
        unidades::crear(&estado.pool, &usuario, envio.clone(), datos),
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(UnidadGuardada {
            unidad: unidad.into(),
        }),
    ))
}

/// `PATCH /api/v2/unidades/{id}` (R37). Solo `cliente_editor`.
#[utoipa::path(
    patch,
    path = "/api/v2/unidades/{id}",
    operation_id = "cambiar_unidad",
    tag = "unidades",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión de la unidad entre comillas dobles"),
    ),
    request_body = CambioDeUnidad,
    responses(
        (status = 200, description = "La unidad", body = UnidadGuardada),
        (status = 409, description = "`conflicto`, `unidad_repetida`, `empalme` u \
            `operador_requerido`", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn cambiar(
    State(estado): State<AppState>,
    UsuarioEditor(usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    ruta: Result<Path<String>, PathRejection>,
    envio: Envio,
) -> Result<Json<UnidadGuardada>, AppError> {
    let cuerpo = Objeto::raiz(
        &envio.cuerpo,
        &["economico", "placas", "operador_id", "telefonos", "equipos"],
    )?;
    let cambio = unidades::CambioDeUnidad {
        economico: cuerpo
            .texto("economico", HASTA_100)?
            .map(|economico| cuerpo.requerido("economico", Some(economico)))
            .transpose()?,
        placas: cuerpo.texto("placas", HASTA_100)?,
        operador_id: cuerpo.id("operador_id")?,
        telefonos: cuerpo.texto("telefonos", HASTA_255)?,
        equipos: cuerpo.texto("equipos", HASTA_255)?,
    };
    let id = parametros::id_de_la_ruta(ruta).ok_or(unidades::NO_ENCONTRADA)?;
    let envio = catalogos::Envio::from(envio);
    let unidad = del_editor(
        &estado.pool,
        &usuario,
        &envio,
        unidades::cambiar(&estado.pool, &usuario, id, envio.clone(), cambio),
    )
    .await?;
    Ok(Json(UnidadGuardada {
        unidad: unidad.into(),
    }))
}
