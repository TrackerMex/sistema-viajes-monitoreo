//! Sesión de las rutas (migracion-auth-roles): extractores de Axum y
//! `GET /api/v2/auth/yo`.
//!
//! - `SesionClerk`: solo el token de Clerk verificado: 401 `sin_sesion` (R2)
//!   o 503 `autenticacion_no_disponible` (R4).
//! - `Usuario`: además, el vínculo y el rol efectivo (403 `sin_acceso`, R6) y
//!   el segundo factor para monitoreo (403 `doble_factor_requerido`, R11).
//!   Las lecturas verifican primero el token y los parámetros de URL y luego
//!   resuelven el mismo usuario con `usuario_de_la_sesion` (R7).
//! - Las guardas `UsuarioMonitoreo`, `UsuarioAdmin`, `UsuarioCliente` y
//!   `UsuarioEditor` envuelven a `Usuario` y responden 403 `sin_permiso` a
//!   los demás roles (R12). Una ruta de monitoreo pide su guarda en la firma.

use axum::Json;
use axum::extract::{FromRequestParts, State};
use axum::http::header;
use axum::http::request::Parts;
use axum::response::IntoResponse;
use serde::Serialize;
use utoipa::ToSchema;

use crate::casos::auth::sesion_actual::sesion_actual;
use crate::clerk::verificador::{ErrorDeVerificacion, SesionClerk};
use crate::db::sesion::acceso_por_clerk;
use crate::domain::roles::{Rol, Usuario};
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::respuestas::ErroresConSesion;

impl FromRequestParts<AppState> for SesionClerk {
    type Rejection = AppError;

    async fn from_request_parts(partes: &mut Parts, estado: &AppState) -> Result<Self, AppError> {
        estado
            .verificador
            .verificar(&partes.headers)
            .await
            .map_err(|error| match error {
                ErrorDeVerificacion::Invalido(_) => AppError::SinSesion,
                ErrorDeVerificacion::NoDisponible => AppError::AutenticacionNoDisponible,
            })
    }
}

impl FromRequestParts<AppState> for Usuario {
    type Rejection = AppError;

    async fn from_request_parts(partes: &mut Parts, estado: &AppState) -> Result<Self, AppError> {
        let sesion = SesionClerk::from_request_parts(partes, estado).await?;
        usuario_de_la_sesion(estado, sesion).await
    }
}

/// El usuario de una sesión de Clerk ya verificada: su vínculo y su rol
/// efectivo en PostgreSQL (403 `sin_acceso`, R6) y el segundo factor para
/// monitoreo (403 `doble_factor_requerido`, R11). Lo usa el extractor
/// `Usuario`, y las rutas de lectura entre la validación de la URL y la
/// consulta (migracion-lectura-viajes, R2).
pub async fn usuario_de_la_sesion(
    estado: &AppState,
    sesion: SesionClerk,
) -> Result<Usuario, AppError> {
    let acceso = acceso_por_clerk(&estado.pool, &sesion.usuario_clerk)
        .await
        .map_err(|error| AppError::de_la_base(&error))?;
    let Some((usuario_id, Some(rol), clientes)) =
        acceso.map(|acceso| (acceso.usuario_id, acceso.rol, acceso.clientes))
    else {
        tracing::info!(sid = %sesion.sesion, "sesión sin acceso a Tracker");
        return Err(AppError::SinAcceso);
    };
    if rol.requiere_doble_factor() && !sesion.segundo_factor {
        tracing::info!(
            usuario_id,
            sid = %sesion.sesion,
            "sesión de monitoreo sin segundo factor"
        );
        return Err(AppError::DobleFactorRequerido);
    }
    Ok(Usuario {
        id: usuario_id,
        rol,
        clientes,
    })
}

/// Pasa `admin` y `monitorista`.
#[derive(Debug, Clone)]
pub struct UsuarioMonitoreo(pub Usuario);

/// Pasa solo `admin`.
#[derive(Debug, Clone)]
pub struct UsuarioAdmin(pub Usuario);

/// Pasa `cliente_editor` y `cliente_lector`.
#[derive(Debug, Clone)]
pub struct UsuarioCliente(pub Usuario);

/// Pasa solo `cliente_editor`, el único que escribe en el portal del cliente
/// (migracion-portal-cliente, R1).
#[derive(Debug, Clone)]
pub struct UsuarioEditor(pub Usuario);

/// `Usuario`, si su rol cumple `pasa`; si no, 403 `sin_permiso`.
async fn con_guarda(
    partes: &mut Parts,
    estado: &AppState,
    pasa: fn(Rol) -> bool,
) -> Result<Usuario, AppError> {
    let usuario = Usuario::from_request_parts(partes, estado).await?;
    if pasa(usuario.rol) {
        Ok(usuario)
    } else {
        Err(AppError::SinPermiso)
    }
}

impl FromRequestParts<AppState> for UsuarioMonitoreo {
    type Rejection = AppError;

    async fn from_request_parts(partes: &mut Parts, estado: &AppState) -> Result<Self, AppError> {
        con_guarda(partes, estado, Rol::es_monitoreo)
            .await
            .map(Self)
    }
}

impl FromRequestParts<AppState> for UsuarioAdmin {
    type Rejection = AppError;

    async fn from_request_parts(partes: &mut Parts, estado: &AppState) -> Result<Self, AppError> {
        con_guarda(partes, estado, |rol| rol == Rol::Admin)
            .await
            .map(Self)
    }
}

impl FromRequestParts<AppState> for UsuarioCliente {
    type Rejection = AppError;

    async fn from_request_parts(partes: &mut Parts, estado: &AppState) -> Result<Self, AppError> {
        con_guarda(partes, estado, Rol::es_cliente).await.map(Self)
    }
}

impl FromRequestParts<AppState> for UsuarioEditor {
    type Rejection = AppError;

    async fn from_request_parts(partes: &mut Parts, estado: &AppState) -> Result<Self, AppError> {
        con_guarda(partes, estado, |rol| rol == Rol::ClienteEditor)
            .await
            .map(Self)
    }
}

/// Rol efectivo de un usuario.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum RolEfectivo {
    Admin,
    Monitorista,
    ClienteEditor,
    ClienteLector,
}

#[derive(Serialize, ToSchema)]
pub struct Yo {
    usuario: UsuarioDeSesion,
}

#[derive(Serialize, ToSchema)]
pub struct UsuarioDeSesion {
    nombre: String,
    correo: String,
    #[schema(value_type = RolEfectivo)]
    rol: &'static str,
    /// Sus clientes activos por nombre; vacío para monitoreo.
    clientes: Vec<ClienteDeSesion>,
}

#[derive(Serialize, ToSchema)]
pub struct ClienteDeSesion {
    id: i64,
    nombre: String,
}

/// `GET /api/v2/auth/yo` (R1): sin guarda; cualquier usuario con rol
/// efectivo. No se guarda en caché.
#[utoipa::path(
    get,
    path = "/api/v2/auth/yo",
    tag = "auth",
    responses(
        (status = 200, description = "El usuario de la sesión", body = Yo),
        ErroresConSesion,
    ),
)]
pub async fn yo(
    State(estado): State<AppState>,
    usuario: Usuario,
) -> Result<impl IntoResponse, AppError> {
    let sesion = sesion_actual(&estado.pool, &usuario)
        .await
        .map_err(|error| AppError::de_la_base(&error))?
        .ok_or(AppError::SinAcceso)?;
    let cuerpo = Yo {
        usuario: UsuarioDeSesion {
            nombre: sesion.nombre,
            correo: sesion.correo,
            rol: sesion.rol.como_texto(),
            clientes: sesion
                .clientes
                .into_iter()
                .map(|(id, nombre)| ClienteDeSesion { id, nombre })
                .collect(),
        },
    };
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(cuerpo)))
}
