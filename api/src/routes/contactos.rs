//! Directorio de monitoreo del cliente (specs/migracion-portal-cliente,
//! R38–R40).

use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, RawQuery, State};
use axum::http::StatusCode;
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::casos::catalogos::contactos::{self, correo_valido, partes, telefono_valido};
use crate::casos::catalogos::{self, del_editor};
use crate::clerk::verificador::SesionClerk;
use crate::db::contactos::FilaContacto;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::{UsuarioEditor, usuario_de_la_sesion};
use crate::routes::captura::{
    self, HASTA_150, HASTA_190, HASTA_255, HASTA_500, HASTA_2000, Objeto,
};
use crate::routes::envio::{Envio, EnvioDeAlta, EnvioDeBaja};
use crate::routes::escritura::EscrituraNativa;
use crate::routes::parametros::{self, Formato, Parametro};
use crate::routes::respuestas::{ErrorDeLaApi, ErroresDeLectura, ErroresDelPortal};

/// Un contacto activo del directorio.
#[derive(Debug, Serialize, ToSchema)]
pub struct Contacto {
    pub id: i64,
    pub cliente_id: i64,
    pub cliente: String,
    pub nombre: String,
    pub cargo: Option<String>,
    pub area: Option<String>,
    /// «Normal» si está vacía.
    pub prioridad: String,
    pub telefonos: Vec<String>,
    pub correos: Vec<String>,
    pub acciones: Option<String>,
    pub observaciones: Option<String>,
    /// Versión opaca para `If-Match`.
    pub version: String,
}

impl From<FilaContacto> for Contacto {
    fn from(fila: FilaContacto) -> Self {
        Self {
            id: fila.id,
            cliente_id: fila.cliente_id,
            cliente: fila.cliente,
            nombre: fila.nombre,
            cargo: fila.cargo,
            area: fila.area,
            prioridad: fila
                .prioridad
                .filter(|prioridad| !prioridad.trim().is_empty())
                .unwrap_or_else(|| "Normal".to_owned()),
            telefonos: partes(fila.telefonos.as_deref()),
            correos: partes(fila.correos.as_deref()),
            acciones: fila.acciones,
            observaciones: fila.observaciones,
            version: fila.version,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeContactos {
    /// Por nombre e id.
    pub contactos: Vec<Contacto>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ContactoGuardado {
    pub contacto: Contacto,
}

/// Cuerpo de `POST /api/v2/contactos`. Al menos un teléfono o un correo.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct ContactoNuevo {
    #[schema(minimum = 1)]
    cliente_id: i64,
    #[schema(min_length = 1, max_length = 150)]
    nombre: String,
    #[schema(max_length = 150)]
    cargo: Option<String>,
    #[schema(max_length = 150)]
    area: Option<String>,
    #[schema(max_length = 190)]
    prioridad: Option<String>,
    /// Cada uno de 7 a 20 caracteres (dígitos, espacios, `+`, `-`, `(` y
    /// `)`), con al menos 7 dígitos.
    #[schema(nullable = false, max_items = 10)]
    telefonos: Option<Vec<String>>,
    /// Cada uno de hasta 254 caracteres.
    #[schema(nullable = false, max_items = 10)]
    correos: Option<Vec<String>>,
    #[schema(max_length = 500)]
    acciones: Option<String>,
    #[schema(max_length = 2000)]
    observaciones: Option<String>,
}

/// Cuerpo de `PATCH /api/v2/contactos/{id}`: solo lo que cambia. Una lista
/// sustituye a la guardada.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct CambioDeContacto {
    #[schema(nullable = false, min_length = 1, max_length = 150)]
    nombre: Option<String>,
    #[schema(max_length = 150)]
    cargo: Option<String>,
    #[schema(max_length = 150)]
    area: Option<String>,
    #[schema(max_length = 190)]
    prioridad: Option<String>,
    #[schema(nullable = false, max_items = 10)]
    telefonos: Option<Vec<String>>,
    #[schema(nullable = false, max_items = 10)]
    correos: Option<Vec<String>>,
    #[schema(max_length = 500)]
    acciones: Option<String>,
    #[schema(max_length = 2000)]
    observaciones: Option<String>,
}

const PARAMETROS: &[Parametro] = &[("cliente", Formato::Id)];

/// Parámetros de `GET /api/v2/contactos`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeContactos {
    /// Por omisión, todos los clientes que el usuario puede ver.
    #[param(minimum = 1)]
    cliente: Option<i64>,
}

/// `GET /api/v2/contactos`: los contactos activos del directorio (R38).
#[utoipa::path(
    get,
    path = "/api/v2/contactos",
    operation_id = "listar_contactos",
    tag = "catalogos",
    params(ParametrosDeContactos),
    responses(
        (status = 200, description = "Los contactos; vacío si el cliente no es visible",
            body = ListadoDeContactos),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListadoDeContactos>, AppError> {
    let p = parametros::leer(cruda.as_deref(), PARAMETROS)?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let contactos = contactos::listar(&estado.pool, &usuario, p.id("cliente")).await?;
    Ok(Json(ListadoDeContactos {
        contactos: contactos.into_iter().map(Contacto::from).collect(),
    }))
}

const CAMPOS: [&str; 8] = [
    "nombre",
    "cargo",
    "area",
    "prioridad",
    "telefonos",
    "correos",
    "acciones",
    "observaciones",
];

/// Hasta 10 teléfonos o correos, cada uno con su formato.
fn lista(
    cuerpo: &Objeto,
    campo: &str,
    valido: fn(&str) -> bool,
    regla: &'static str,
) -> Result<Option<Vec<String>>, AppError> {
    let Some(valor) = cuerpo.valor(campo) else {
        return Ok(None);
    };
    let valores = valor
        .as_array()
        .ok_or_else(|| cuerpo.error(campo, "debe ser una lista"))?;
    if valores.len() > 10 {
        return Err(cuerpo.error(campo, "admite como máximo 10"));
    }
    valores
        .iter()
        .enumerate()
        .map(|(i, valor)| {
            let nombre = format!("{campo}[{}]", i + 1);
            captura::texto(valor, HASTA_255)
                .map_err(|regla| cuerpo.error(&nombre, regla))?
                .filter(|texto| valido(texto))
                .ok_or_else(|| cuerpo.error(&nombre, regla))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

fn cambio(cuerpo: &Objeto) -> Result<contactos::CambioDeContacto, AppError> {
    Ok(contactos::CambioDeContacto {
        nombre: cuerpo
            .texto("nombre", HASTA_150)?
            .map(|nombre| cuerpo.requerido("nombre", Some(nombre)))
            .transpose()?,
        cargo: cuerpo.texto("cargo", HASTA_150)?,
        area: cuerpo.texto("area", HASTA_150)?,
        prioridad: cuerpo.texto("prioridad", HASTA_190)?,
        telefonos: lista(
            cuerpo,
            "telefonos",
            telefono_valido,
            "debe tener de 7 a 20 caracteres entre dígitos, espacios, +, -, ( y ), con al menos \
             7 dígitos",
        )?,
        // Como los guarda el PHP: en minúsculas.
        correos: lista(
            cuerpo,
            "correos",
            correo_valido,
            "debe ser un correo de hasta 254 caracteres",
        )?
        .map(|correos| correos.iter().map(|correo| correo.to_lowercase()).collect()),
        acciones: cuerpo.texto("acciones", HASTA_500.con_lineas())?,
        observaciones: cuerpo.texto("observaciones", HASTA_2000.con_lineas())?,
    })
}

/// `POST /api/v2/contactos` (R39). Solo `cliente_editor`.
#[utoipa::path(
    post,
    path = "/api/v2/contactos",
    operation_id = "crear_contacto",
    tag = "catalogos",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = ContactoNuevo,
    responses(
        (status = 201, description = "El contacto", body = ContactoGuardado),
        (status = 409, description = "`conflicto`: la clave ya se usó con otro envío",
            body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn crear(
    State(estado): State<AppState>,
    UsuarioEditor(usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    envio: EnvioDeAlta,
) -> Result<(StatusCode, Json<ContactoGuardado>), AppError> {
    let mut campos = vec!["cliente_id"];
    campos.extend(CAMPOS);
    let cuerpo = Objeto::raiz(&envio.cuerpo, &campos)?;
    let cliente = cuerpo.requerido("cliente_id", cuerpo.id("cliente_id")?)?;
    let cambio = cambio(&cuerpo)?;
    let envio = catalogos::Envio::from(envio);
    let contacto = del_editor(
        &estado.pool,
        &usuario,
        &envio,
        contactos::crear(&estado.pool, &usuario, envio.clone(), cliente, cambio),
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(ContactoGuardado {
            contacto: contacto.into(),
        }),
    ))
}

/// `PATCH /api/v2/contactos/{id}` (R39). Solo `cliente_editor`.
#[utoipa::path(
    patch,
    path = "/api/v2/contactos/{id}",
    operation_id = "cambiar_contacto",
    tag = "catalogos",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión del contacto entre comillas dobles"),
    ),
    request_body = CambioDeContacto,
    responses(
        (status = 200, description = "El contacto", body = ContactoGuardado),
        (status = 409, description = "`conflicto`", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn cambiar(
    State(estado): State<AppState>,
    UsuarioEditor(usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    ruta: Result<Path<String>, PathRejection>,
    envio: Envio,
) -> Result<Json<ContactoGuardado>, AppError> {
    let cambio = cambio(&Objeto::raiz(&envio.cuerpo, &CAMPOS)?)?;
    let id = parametros::id_de_la_ruta(ruta).ok_or(contactos::NO_ENCONTRADO)?;
    let envio = catalogos::Envio::from(envio);
    let contacto = del_editor(
        &estado.pool,
        &usuario,
        &envio,
        contactos::cambiar(&estado.pool, &usuario, id, envio.clone(), cambio),
    )
    .await?;
    Ok(Json(ContactoGuardado {
        contacto: contacto.into(),
    }))
}

/// `DELETE /api/v2/contactos/{id}`: lo da de baja (R40). Sin cuerpo. Solo
/// `cliente_editor`.
#[utoipa::path(
    delete,
    path = "/api/v2/contactos/{id}",
    operation_id = "dar_de_baja_contacto",
    tag = "catalogos",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión del contacto entre comillas dobles"),
    ),
    responses(
        (status = 204, description = "Quedó dado de baja"),
        (status = 409, description = "`conflicto`", body = ErrorDeLaApi),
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
    let id = parametros::id_de_la_ruta(ruta).ok_or(contactos::NO_ENCONTRADO)?;
    let envio = catalogos::Envio::from(envio);
    del_editor(
        &estado.pool,
        &usuario,
        &envio,
        contactos::dar_de_baja(&estado.pool, &usuario, id, envio.clone()),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
