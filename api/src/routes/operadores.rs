//! Catálogo de operadores del cliente (specs/migracion-portal-cliente,
//! R31–R34).

use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, RawQuery, State};
use axum::http::StatusCode;
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::casos::catalogos::{self, del_editor, operadores};
use crate::clerk::verificador::SesionClerk;
use crate::db::operadores::FilaOperador;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::{UsuarioEditor, usuario_de_la_sesion};
use crate::routes::captura::{HASTA_150, HASTA_255, Objeto};
use crate::routes::envio::{Envio, EnvioDeAlta, EnvioDeBaja};
use crate::routes::escritura::EscrituraNativa;
use crate::routes::parametros::{self, Formato, Parametro};
use crate::routes::respuestas::{ErrorDeLaApi, ErroresDeLectura, ErroresDelPortal};

/// Un operador activo.
#[derive(Debug, Serialize, ToSchema)]
pub struct Operador {
    pub id: i64,
    pub nombre: String,
    pub telefonos: Option<String>,
    /// Versión opaca para `If-Match`.
    pub version: String,
    #[schema(format = DateTime)]
    pub created_at: String,
    #[schema(format = DateTime)]
    pub updated_at: String,
}

impl From<FilaOperador> for Operador {
    fn from(fila: FilaOperador) -> Self {
        Self {
            id: fila.id,
            nombre: fila.nombre,
            telefonos: fila.telefonos,
            version: fila.version,
            created_at: fila.created_at,
            updated_at: fila.updated_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeOperadores {
    /// Por nombre e id.
    pub operadores: Vec<Operador>,
    pub total: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct OperadorGuardado {
    pub operador: Operador,
}

/// Cuerpo de `POST /api/v2/operadores`.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct OperadorNuevo {
    #[schema(minimum = 1)]
    cliente_id: i64,
    #[schema(min_length = 1, max_length = 150)]
    nombre: String,
    #[schema(max_length = 255)]
    telefonos: Option<String>,
}

/// Cuerpo de `PATCH /api/v2/operadores/{id}`: solo lo que cambia.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct CambioDeOperador {
    #[schema(nullable = false, min_length = 1, max_length = 150)]
    nombre: Option<String>,
    #[schema(max_length = 255)]
    telefonos: Option<String>,
}

const PARAMETROS: &[Parametro] = &[("cliente", Formato::Id)];

/// Parámetros de `GET /api/v2/operadores`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeOperadores {
    #[param(minimum = 1)]
    cliente: i64,
}

/// `GET /api/v2/operadores`: los operadores activos de un cliente (R31).
#[utoipa::path(
    get,
    path = "/api/v2/operadores",
    operation_id = "listar_operadores",
    tag = "catalogos",
    params(ParametrosDeOperadores),
    responses(
        (status = 200, description = "Los operadores; vacío si el cliente no es visible",
            body = ListadoDeOperadores),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListadoDeOperadores>, AppError> {
    let p = parametros::leer(cruda.as_deref(), PARAMETROS)?;
    let cliente = p.id_obligatorio("cliente")?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let operadores: Vec<Operador> = operadores::listar(&estado.pool, &usuario, cliente)
        .await?
        .into_iter()
        .map(Operador::from)
        .collect();
    Ok(Json(ListadoDeOperadores {
        total: i64::try_from(operadores.len()).unwrap_or(i64::MAX),
        operadores,
    }))
}

/// `POST /api/v2/operadores` (R32). Solo `cliente_editor`.
#[utoipa::path(
    post,
    path = "/api/v2/operadores",
    operation_id = "crear_operador",
    tag = "catalogos",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = OperadorNuevo,
    responses(
        (status = 201, description = "El operador", body = OperadorGuardado),
        (status = 409, description = "`operador_repetido` o `conflicto` (la clave ya se usó con \
            otro envío)", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn crear(
    State(estado): State<AppState>,
    UsuarioEditor(usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    envio: EnvioDeAlta,
) -> Result<(StatusCode, Json<OperadorGuardado>), AppError> {
    let cuerpo = Objeto::raiz(&envio.cuerpo, &["cliente_id", "nombre", "telefonos"])?;
    let datos = operadores::AltaDeOperador {
        cliente_id: cuerpo.requerido("cliente_id", cuerpo.id("cliente_id")?)?,
        nombre: cuerpo.requerido("nombre", cuerpo.texto("nombre", HASTA_150)?)?,
        telefonos: cuerpo.texto("telefonos", HASTA_255)?.flatten(),
    };
    let envio = catalogos::Envio::from(envio);
    let operador = del_editor(
        &estado.pool,
        &usuario,
        &envio,
        operadores::crear(&estado.pool, &usuario, envio.clone(), datos),
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(OperadorGuardado {
            operador: operador.into(),
        }),
    ))
}

/// `PATCH /api/v2/operadores/{id}` (R33). Solo `cliente_editor`.
#[utoipa::path(
    patch,
    path = "/api/v2/operadores/{id}",
    operation_id = "cambiar_operador",
    tag = "catalogos",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión del operador entre comillas dobles"),
    ),
    request_body = CambioDeOperador,
    responses(
        (status = 200, description = "El operador", body = OperadorGuardado),
        (status = 409, description = "`conflicto` u `operador_repetido`", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn cambiar(
    State(estado): State<AppState>,
    UsuarioEditor(usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    ruta: Result<Path<String>, PathRejection>,
    envio: Envio,
) -> Result<Json<OperadorGuardado>, AppError> {
    let cuerpo = Objeto::raiz(&envio.cuerpo, &["nombre", "telefonos"])?;
    let cambio = operadores::CambioDeOperador {
        nombre: cuerpo
            .texto("nombre", HASTA_150)?
            .map(|nombre| cuerpo.requerido("nombre", Some(nombre)))
            .transpose()?,
        telefonos: cuerpo.texto("telefonos", HASTA_255)?,
    };
    let id = parametros::id_de_la_ruta(ruta).ok_or(operadores::NO_ENCONTRADO)?;
    let envio = catalogos::Envio::from(envio);
    let operador = del_editor(
        &estado.pool,
        &usuario,
        &envio,
        operadores::cambiar(&estado.pool, &usuario, id, envio.clone(), cambio),
    )
    .await?;
    Ok(Json(OperadorGuardado {
        operador: operador.into(),
    }))
}

/// `DELETE /api/v2/operadores/{id}`: lo da de baja (R34). Sin cuerpo. Solo
/// `cliente_editor`.
#[utoipa::path(
    delete,
    path = "/api/v2/operadores/{id}",
    operation_id = "dar_de_baja_operador",
    tag = "catalogos",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión del operador entre comillas dobles"),
    ),
    responses(
        (status = 204, description = "Quedó dado de baja"),
        (status = 409, description = "`conflicto` u `operador_asignado`", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn dar_de_baja(
    State(estado): State<AppState>,
    UsuarioEditor(usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    ruta: Result<Path<String>, PathRejection>,
    envio: EnvioDeBaja,
) -> Result<StatusCode, AppError> {
    let id = parametros::id_de_la_ruta(ruta).ok_or(operadores::NO_ENCONTRADO)?;
    let envio = catalogos::Envio::from(envio);
    del_editor(
        &estado.pool,
        &usuario,
        &envio,
        operadores::dar_de_baja(&estado.pool, &usuario, id, envio.clone()),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
