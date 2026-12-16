//! `/api/v2/admin` (migracion-administracion): catálogos y cambios de clientes
//! y usuarios, solo para `admin` con segundo factor. El orden de los
//! extractores es el de R1 y R17: sesión y rol, fase, ruta, cabeceras y cuerpo.

mod entrada;
mod esquemas;

use axum::{
    Json, Router,
    extract::{Path, RawQuery, State, rejection::PathRejection},
    http::{StatusCode, header},
    middleware,
    response::IntoResponse,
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
    envio::{EnvioDeAlta, EnvioDeCambio},
    escritura::EscrituraNativa,
    parametros,
    respuestas::{ErrorDeLaApi, ErroresDeLectura, sin_cache, solo_get},
};
use crate::casos::administracion as casos;
use crate::error::AppError;

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/admin/resumen",
            get(resumen).layer(middleware::from_fn(solo_get)),
        )
        .route(
            "/api/v2/admin/clientes",
            get(clientes).post(crear_cliente).head(sin_head),
        )
        .route("/api/v2/admin/clientes/{id}", patch(editar_cliente))
        .route(
            "/api/v2/admin/usuarios",
            get(usuarios).post(crear_usuario).head(sin_head),
        )
        .route("/api/v2/admin/usuarios/{id}", patch(editar_usuario))
        .route(
            "/api/v2/admin/usuarios/{id}/clientes",
            put(asignar_clientes),
        )
        .route("/api/v2/admin/cliente-usuario", post(crear_cliente_usuario))
        .method_not_allowed_fallback(|| async { AppError::MetodoNoPermitido })
        .layer(middleware::map_response(sin_cache))
}

/// Axum contestaría HEAD con el GET. Las rutas que además aceptan POST no
/// pueden usar `solo_get`.
async fn sin_head() -> impl IntoResponse {
    ([(header::ALLOW, "GET,POST")], AppError::MetodoNoPermitido)
}

type Id = Result<Path<i64>, PathRejection>;

/// Totales y altas recientes de clientes y usuarios.
#[utoipa::path(get, path = "/api/v2/admin/resumen", operation_id = "admin_resumen",
    tag = "administracion",
    responses((status = 200, description = "Totales y recientes", body = ResumenAdmin),
        ErroresDeLectura))]
pub async fn resumen(
    State(estado): State<AppState>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ResumenAdmin>, AppError> {
    parametros::leer(cruda.as_deref(), &[])?;
    let resumen = casos::resumen::resumen(&estado.pool, &usuario, estado.reloj.ahora()).await?;
    Ok(Json(resumen.into()))
}

/// Catálogo completo de clientes, también los inactivos, por nombre.
#[utoipa::path(get, path = "/api/v2/admin/clientes", operation_id = "admin_clientes",
    tag = "administracion",
    responses((status = 200, description = "Clientes", body = ListaClientesAdmin),
        ErroresDeLectura))]
pub async fn clientes(
    State(estado): State<AppState>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListaClientesAdmin>, AppError> {
    parametros::leer(cruda.as_deref(), &[])?;
    let (clientes, escritura_nativa) =
        casos::listar_clientes::listar_clientes(&estado.pool, &usuario).await?;
    Ok(Json(ListaClientesAdmin {
        clientes: clientes.into_iter().map(ClienteAdmin::from).collect(),
        escritura_nativa,
    }))
}

/// Catálogo completo de cuentas, también las inactivas, con la más nueva primero.
#[utoipa::path(get, path = "/api/v2/admin/usuarios", operation_id = "admin_usuarios",
    tag = "administracion",
    responses((status = 200, description = "Cuentas", body = ListaCuentasAdmin),
        ErroresDeLectura))]
pub async fn usuarios(
    State(estado): State<AppState>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListaCuentasAdmin>, AppError> {
    parametros::leer(cruda.as_deref(), &[])?;
    let (cuentas, escritura_nativa) =
        casos::listar_usuarios::listar_usuarios(&estado.pool, &usuario).await?;
    Ok(Json(ListaCuentasAdmin {
        usuarios: cuentas.into_iter().map(CuentaAdmin::from).collect(),
        escritura_nativa,
    }))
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
    State(estado): State<AppState>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    envio: EnvioDeAlta,
) -> Result<(StatusCode, Json<ClienteAdmin>), AppError> {
    let nombre = entrada::cliente_nuevo(envio.cuerpo)?;
    let ficha =
        casos::crear_cliente::crear_cliente(&estado.pool, &usuario, envio.clave, &nombre).await?;
    Ok((StatusCode::CREATED, Json(ficha.into())))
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
    State(estado): State<AppState>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    ruta: Id,
    envio: EnvioDeCambio,
) -> Result<Json<ClienteAdmin>, AppError> {
    let id = entrada::id_de_ruta(ruta)?;
    let cambio = entrada::cambio_de_cliente(envio.cuerpo)?;
    let ficha =
        casos::editar_cliente::editar_cliente(&estado.pool, &usuario, id, &envio.version, &cambio)
            .await?;
    Ok(Json(ficha.into()))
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
    State(estado): State<AppState>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    envio: EnvioDeAlta,
) -> Result<(StatusCode, Json<CuentaAdmin>), AppError> {
    let nueva = entrada::cuenta_nueva(envio.cuerpo)?;
    let ficha =
        casos::crear_usuario::crear_usuario(&estado.pool, &usuario, envio.clave, &nueva).await?;
    Ok((StatusCode::CREATED, Json(ficha.into())))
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
    State(estado): State<AppState>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    ruta: Id,
    envio: EnvioDeCambio,
) -> Result<Json<CuentaAdmin>, AppError> {
    let id = entrada::id_de_ruta(ruta)?;
    let cambio = entrada::cambio_de_cuenta(envio.cuerpo)?;
    let ficha =
        casos::editar_usuario::editar_usuario(&estado.pool, &usuario, id, &envio.version, &cambio)
            .await?;
    Ok(Json(ficha.into()))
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
    State(estado): State<AppState>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    ruta: Id,
    envio: EnvioDeCambio,
) -> Result<Json<CuentaAdmin>, AppError> {
    let id = entrada::id_de_ruta(ruta)?;
    let clientes = entrada::asignacion(envio.cuerpo)?;
    let ficha = casos::asignar_clientes::asignar_clientes(
        &estado.pool,
        &usuario,
        id,
        &envio.version,
        &clientes,
    )
    .await?;
    Ok(Json(ficha.into()))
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
    State(estado): State<AppState>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    envio: EnvioDeAlta,
) -> Result<(StatusCode, Json<AltaClienteUsuario>), AppError> {
    let (cliente, cuenta) = entrada::cliente_y_usuario(envio.cuerpo)?;
    let alta = casos::crear_cliente_usuario::crear_cliente_usuario(
        &estado.pool,
        &usuario,
        envio.clave,
        &cliente,
        cuenta,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(alta.into())))
}
