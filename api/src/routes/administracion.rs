//! `/api/v2/admin` (migracion-administracion): catálogos y cambios de clientes
//! y usuarios, solo para `admin` con segundo factor. El orden de los
//! extractores es el de R1 y R17: sesión y rol, fase, ruta, cabeceras y cuerpo.

mod esquemas;

use axum::{
    Json, Router,
    extract::{Path, RawQuery, State, rejection::PathRejection},
    http::StatusCode,
    middleware,
    routing::{get, patch, post, put},
};

use self::esquemas::{
    AltaClienteUsuario, AsignacionDeClientes, CambioDeCliente, CambioDeCuenta, ClienteAdmin,
    ClienteNuevo, ClienteYUsuarioNuevos, CuentaAdmin, CuentaNueva, ListaClientesAdmin,
    ListaCuentasAdmin, ResumenAdmin,
};
use super::{
    AppState,
    auth::UsuarioAdmin,
    escritura::EscrituraNativa,
    respuestas::{ErrorDeLaApi, ErroresDeLectura, sin_cache},
};
use crate::error::AppError;

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route("/api/v2/admin/resumen", get(resumen))
        .route("/api/v2/admin/clientes", get(clientes).post(crear_cliente))
        .route("/api/v2/admin/clientes/{id}", patch(editar_cliente))
        .route("/api/v2/admin/usuarios", get(usuarios).post(crear_usuario))
        .route("/api/v2/admin/usuarios/{id}", patch(editar_usuario))
        .route(
            "/api/v2/admin/usuarios/{id}/clientes",
            put(asignar_clientes),
        )
        .route("/api/v2/admin/cliente-usuario", post(crear_cliente_usuario))
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

type Id = Result<Path<i64>, PathRejection>;

/// Totales y altas recientes de clientes y usuarios.
#[utoipa::path(get, path = "/api/v2/admin/resumen", operation_id = "admin_resumen",
    tag = "administracion",
    responses((status = 200, description = "Totales y recientes", body = ResumenAdmin),
        ErroresDeLectura))]
pub async fn resumen(
    State(_estado): State<AppState>,
    UsuarioAdmin(_usuario): UsuarioAdmin,
    RawQuery(_cruda): RawQuery,
) -> Result<Json<ResumenAdmin>, AppError> {
    Err(AppError::Interno)
}

/// Catálogo completo de clientes, también los inactivos, por nombre.
#[utoipa::path(get, path = "/api/v2/admin/clientes", operation_id = "admin_clientes",
    tag = "administracion",
    responses((status = 200, description = "Clientes", body = ListaClientesAdmin),
        ErroresDeLectura))]
pub async fn clientes(
    State(_estado): State<AppState>,
    UsuarioAdmin(_usuario): UsuarioAdmin,
    RawQuery(_cruda): RawQuery,
) -> Result<Json<ListaClientesAdmin>, AppError> {
    Err(AppError::Interno)
}

/// Catálogo completo de cuentas, también las inactivas, con la más nueva primero.
#[utoipa::path(get, path = "/api/v2/admin/usuarios", operation_id = "admin_usuarios",
    tag = "administracion",
    responses((status = 200, description = "Cuentas", body = ListaCuentasAdmin),
        ErroresDeLectura))]
pub async fn usuarios(
    State(_estado): State<AppState>,
    UsuarioAdmin(_usuario): UsuarioAdmin,
    RawQuery(_cruda): RawQuery,
) -> Result<Json<ListaCuentasAdmin>, AppError> {
    Err(AppError::Interno)
}

/// Da de alta un cliente activo con un slug único.
#[utoipa::path(post, path = "/api/v2/admin/clientes", operation_id = "admin_crear_cliente",
    tag = "administracion",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = ClienteNuevo,
    responses((status = 201, description = "Cliente creado", body = ClienteAdmin),
        ErroresDeLectura,
        (status = 409, description = "`cliente_ya_existe` o `conflicto`", body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi)))]
pub async fn crear_cliente(
    State(_estado): State<AppState>,
    UsuarioAdmin(_usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
) -> Result<(StatusCode, Json<ClienteAdmin>), AppError> {
    Err(AppError::Interno)
}

/// Cambia el nombre o el estado de un cliente. El slug no cambia.
#[utoipa::path(patch, path = "/api/v2/admin/clientes/{id}",
    operation_id = "admin_editar_cliente", tag = "administracion",
    params(("id" = i64, Path, minimum = 1),
        ("If-Match" = String, Header, description = "Versión de la ficha entre comillas dobles")),
    request_body = CambioDeCliente,
    responses((status = 200, description = "Cliente vigente", body = ClienteAdmin),
        ErroresDeLectura,
        (status = 404, description = "Sin cliente con ese id", body = ErrorDeLaApi),
        (status = 409, description = "`cliente_ya_existe`", body = ErrorDeLaApi),
        (status = 412, description = "`ficha_actualizada`", body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi),
        (status = 428, description = "`version_requerida`", body = ErrorDeLaApi)))]
pub async fn editar_cliente(
    State(_estado): State<AppState>,
    UsuarioAdmin(_usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    _ruta: Id,
) -> Result<Json<ClienteAdmin>, AppError> {
    Err(AppError::Interno)
}

/// Da de alta una cuenta pendiente de vincularse a Clerk.
#[utoipa::path(post, path = "/api/v2/admin/usuarios", operation_id = "admin_crear_usuario",
    tag = "administracion",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = CuentaNueva,
    responses((status = 201, description = "Cuenta creada, sin acceso hasta vincularse",
            body = CuentaAdmin),
        ErroresDeLectura,
        (status = 409, description = "`correo_ya_registrado`, `cliente_inactivo`, \
            `sin_cliente_activo`, `reservado_al_operador` o `conflicto`", body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi)))]
pub async fn crear_usuario(
    State(_estado): State<AppState>,
    UsuarioAdmin(_usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
) -> Result<(StatusCode, Json<CuentaAdmin>), AppError> {
    Err(AppError::Interno)
}

/// Cambia el nombre y/o el rol de una cuenta, o la activa y desactiva.
#[utoipa::path(patch, path = "/api/v2/admin/usuarios/{id}",
    operation_id = "admin_editar_usuario", tag = "administracion",
    params(("id" = i64, Path, minimum = 1),
        ("If-Match" = String, Header, description = "Versión de la ficha entre comillas dobles")),
    request_body = CambioDeCuenta,
    responses((status = 200, description = "Cuenta vigente", body = CuentaAdmin),
        ErroresDeLectura,
        (status = 404, description = "Sin cuenta con ese id", body = ErrorDeLaApi),
        (status = 409, description = "`reservado_al_operador`, `ultimo_admin`, \
            `sin_cliente_activo` o `conflicto`", body = ErrorDeLaApi),
        (status = 412, description = "`ficha_actualizada`", body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi),
        (status = 428, description = "`version_requerida`", body = ErrorDeLaApi)))]
pub async fn editar_usuario(
    State(_estado): State<AppState>,
    UsuarioAdmin(_usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    _ruta: Id,
) -> Result<Json<CuentaAdmin>, AppError> {
    Err(AppError::Interno)
}

/// Reemplaza el conjunto de clientes asignados de una cuenta.
#[utoipa::path(put, path = "/api/v2/admin/usuarios/{id}/clientes",
    operation_id = "admin_asignar_clientes", tag = "administracion",
    params(("id" = i64, Path, minimum = 1),
        ("If-Match" = String, Header, description = "Versión de la ficha entre comillas dobles")),
    request_body = AsignacionDeClientes,
    responses((status = 200, description = "Cuenta con sus clientes vigentes", body = CuentaAdmin),
        ErroresDeLectura,
        (status = 404, description = "Sin cuenta con ese id", body = ErrorDeLaApi),
        (status = 409, description = "`cliente_inactivo`, `sin_cliente_activo` o \
            `reservado_al_operador`", body = ErrorDeLaApi),
        (status = 412, description = "`ficha_actualizada`", body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi),
        (status = 428, description = "`version_requerida`", body = ErrorDeLaApi)))]
pub async fn asignar_clientes(
    State(_estado): State<AppState>,
    UsuarioAdmin(_usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    _ruta: Id,
) -> Result<Json<CuentaAdmin>, AppError> {
    Err(AppError::Interno)
}

/// Da de alta juntos un cliente (nuevo o elegido) y una cuenta con rol cliente.
#[utoipa::path(post, path = "/api/v2/admin/cliente-usuario",
    operation_id = "admin_crear_cliente_usuario", tag = "administracion",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = ClienteYUsuarioNuevos,
    responses((status = 201, description = "Los dos ids", body = AltaClienteUsuario),
        ErroresDeLectura,
        (status = 409, description = "`cliente_ya_existe`, `cliente_inactivo`, \
            `correo_ya_registrado`, `reservado_al_operador` o `conflicto`", body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi)))]
pub async fn crear_cliente_usuario(
    State(_estado): State<AppState>,
    UsuarioAdmin(_usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
) -> Result<(StatusCode, Json<AltaClienteUsuario>), AppError> {
    Err(AppError::Interno)
}
