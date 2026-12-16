//! Consultas de `/api/v2/admin` (migracion-administracion). Las lecturas
//! exigen el rol en la consulta además de RLS. Las escrituras llaman a las
//! funciones cerradas de `0012_administracion.sql`: `tracker_app` no puede
//! escribir estas tablas por su cuenta (R18).

use serde::Deserialize;
use sqlx::FromRow;

use super::formato::instante;
use super::sesion::TransaccionDeUsuario as Tx;
use crate::domain::administracion::CuentaNueva;
use crate::domain::roles::Rol;
use crate::error::AppError;

#[derive(Debug, FromRow)]
pub struct Cliente {
    pub id: i64,
    pub nombre: String,
    pub slug: String,
    pub activo: bool,
    pub created_at: String,
    pub unidades_activas: i64,
    pub usuarios_asignados: i64,
    pub version: String,
}

#[derive(Debug, Deserialize)]
pub struct ClienteAsignado {
    pub id: i64,
    pub nombre: String,
    pub activo: bool,
}

#[derive(Debug)]
pub struct Cuenta {
    pub id: i64,
    pub nombre: String,
    pub correo: String,
    pub activo: bool,
    pub created_at: String,
    pub rol: Option<String>,
    pub origen: Option<String>,
    pub motivo: Option<String>,
    pub vinculado: bool,
    pub clientes: Vec<ClienteAsignado>,
    pub version: String,
}

#[derive(Debug, FromRow)]
pub struct Totales {
    pub clientes_activos: i64,
    pub usuarios_activos: i64,
    pub unidades_activas: i64,
    pub despachos_hoy: i64,
}

#[derive(Debug, FromRow)]
pub struct ClienteReciente {
    pub id: i64,
    pub nombre: String,
    pub activo: bool,
    pub created_at: String,
}

#[derive(Debug, FromRow)]
pub struct CuentaReciente {
    pub id: i64,
    pub nombre: String,
    pub correo: String,
    pub rol: Option<String>,
    pub activo: bool,
    pub created_at: String,
}

/// El catálogo, o un solo cliente, por nombre e id. Cada conteo va en su
/// subconsulta: unidas, las dos relaciones se multiplicarían.
pub async fn clientes(tx: &mut Tx, id: Option<i64>) -> Result<Vec<Cliente>, sqlx::Error> {
    let consulta = format!(
        "SELECT c.id, c.nombre::text AS nombre, c.slug::text AS slug, c.activo, \
                {created_at} AS created_at, \
                (SELECT count(*) FROM unidades u \
                  WHERE u.cliente_id = c.id AND u.activo) AS unidades_activas, \
                (SELECT count(*) FROM usuario_clientes uc \
                  WHERE uc.cliente_id = c.id) AS usuarios_asignados, \
                tracker_version_cliente(c) AS version \
           FROM clientes c \
          WHERE (SELECT tracker_rol_actual()) = 'admin' AND ($1::bigint IS NULL OR c.id = $1) \
          ORDER BY c.nombre, c.id",
        created_at = instante("c.created_at"),
    );
    sqlx::query_as(sqlx::AssertSqlSafe(consulta))
        .bind(id)
        .fetch_all(tx.conexion())
        .await
}

#[derive(FromRow)]
struct FilaCuenta {
    id: i64,
    nombre: String,
    correo: String,
    activo: bool,
    created_at: String,
    rol: Option<String>,
    origen: Option<String>,
    motivo: Option<String>,
    vinculado: bool,
    clientes: String,
    version: String,
}

/// El catálogo, o una sola cuenta, con la más nueva primero.
pub async fn cuentas(tx: &mut Tx, id: Option<i64>) -> Result<Vec<Cuenta>, sqlx::Error> {
    let consulta = format!(
        "SELECT u.id, u.nombre, u.correo, u.activo, {created_at} AS created_at, \
                u.rol::text AS rol, u.origen, u.motivo, u.vinculado, \
                u.clientes::text AS clientes, u.version \
           FROM tracker_admin_usuarios($1) u ORDER BY u.created_at DESC, u.id DESC",
        created_at = instante("u.created_at"),
    );
    let filas: Vec<FilaCuenta> = sqlx::query_as(sqlx::AssertSqlSafe(consulta))
        .bind(id)
        .fetch_all(tx.conexion())
        .await?;
    filas
        .into_iter()
        .map(|fila| {
            Ok(Cuenta {
                clientes: serde_json::from_str(&fila.clientes)
                    .map_err(|error| sqlx::Error::Decode(Box::new(error)))?,
                id: fila.id,
                nombre: fila.nombre,
                correo: fila.correo,
                activo: fila.activo,
                created_at: fila.created_at,
                rol: fila.rol,
                origen: fila.origen,
                motivo: fila.motivo,
                vinculado: fila.vinculado,
                version: fila.version,
            })
        })
        .collect()
}

/// Los conteos del PHP, con «hoy» del reloj de la API en la zona de la
/// transacción. Los despachos cuentan también los de la papelera.
pub async fn totales(tx: &mut Tx, ahora: f64) -> Result<Totales, sqlx::Error> {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM clientes WHERE activo) AS clientes_activos, \
                (SELECT count(*) FROM usuarios WHERE activo) AS usuarios_activos, \
                (SELECT count(*) FROM unidades WHERE activo) AS unidades_activas, \
                (SELECT count(*) FROM despachos \
                  WHERE fecha_programada = to_timestamp($1)::date) AS despachos_hoy \
          WHERE (SELECT tracker_rol_actual()) = 'admin'",
    )
    .bind(ahora)
    .fetch_one(tx.conexion())
    .await
}

pub async fn clientes_recientes(tx: &mut Tx) -> Result<Vec<ClienteReciente>, sqlx::Error> {
    let consulta = format!(
        "SELECT c.id, c.nombre::text AS nombre, c.activo, {created_at} AS created_at \
           FROM clientes c WHERE (SELECT tracker_rol_actual()) = 'admin' \
          ORDER BY c.created_at DESC, c.id DESC LIMIT 5",
        created_at = instante("c.created_at"),
    );
    sqlx::query_as(sqlx::AssertSqlSafe(consulta))
        .fetch_all(tx.conexion())
        .await
}

pub async fn cuentas_recientes(tx: &mut Tx) -> Result<Vec<CuentaReciente>, sqlx::Error> {
    let consulta = format!(
        "SELECT u.id, u.nombre, u.correo, u.rol::text AS rol, u.activo, {created_at} AS created_at \
           FROM tracker_admin_usuarios() u ORDER BY u.created_at DESC, u.id DESC LIMIT 5",
        created_at = instante("u.created_at"),
    );
    sqlx::query_as(sqlx::AssertSqlSafe(consulta))
        .fetch_all(tx.conexion())
        .await
}

/// El rechazo de una función administrativa (SQLSTATE `TA001`, o `42501` si
/// falta el actor) como error de la API. Cualquier otro es un fallo interno:
/// su texto va a la traza, nunca al cliente.
fn rechazo(error: sqlx::Error) -> AppError {
    let codigo = error.as_database_error().and_then(|db| {
        let estado = db.code()?;
        matches!(estado.as_ref(), "TA001" | "42501").then(|| db.message())
    });
    match codigo {
        Some("sin_acceso") => AppError::SinAcceso,
        Some("sin_permiso") => AppError::SinPermiso,
        Some("solo_lectura") => AppError::SoloLectura,
        Some("datos_invalidos") => AppError::datos("cuerpo", "revisa los datos de la ficha"),
        Some("cliente_inexistente") => {
            AppError::datos("cliente_ids", "elige clientes del catálogo")
        }
        Some("no_encontrado") => AppError::FichaNoEncontrada,
        Some("ficha_actualizada") => AppError::FichaActualizada,
        Some("cliente_ya_existe") => AppError::ClienteYaExiste,
        Some("correo_ya_registrado") => AppError::CorreoYaRegistrado,
        Some("cliente_inactivo") => AppError::ClienteInactivo,
        Some("sin_cliente_activo") => AppError::SinClienteActivo,
        Some("reservado_al_operador") => AppError::ReservadoAlOperador,
        Some("ultimo_admin") => AppError::UltimoAdmin,
        Some("cuenta_inactiva") => AppError::CuentaInactiva,
        _ => error.into(),
    }
}

/// Toma el bloqueo administrativo y vuelve a comprobar al actor (R14, R18).
pub async fn exigir_admin(tx: &mut Tx) -> Result<(), AppError> {
    sqlx::query("SELECT tracker_admin_exigir()")
        .execute(tx.conexion())
        .await
        .map(|_| ())
        .map_err(rechazo)
}

pub async fn crear_cliente(tx: &mut Tx, operacion: &str, nombre: &str) -> Result<i64, AppError> {
    sqlx::query_scalar("SELECT tracker_admin_crear_cliente($1, $2::text::uuid)")
        .bind(nombre)
        .bind(operacion)
        .fetch_one(tx.conexion())
        .await
        .map_err(rechazo)
}

pub async fn editar_cliente(
    tx: &mut Tx,
    operacion: &str,
    id: i64,
    version: &str,
    nombre: Option<&str>,
    activo: Option<bool>,
) -> Result<(), AppError> {
    sqlx::query("SELECT tracker_admin_editar_cliente($1, $2, $3, $4, $5::text::uuid)")
        .bind(id)
        .bind(version)
        .bind(nombre)
        .bind(activo)
        .bind(operacion)
        .execute(tx.conexion())
        .await
        .map(|_| ())
        .map_err(rechazo)
}

pub async fn crear_usuario(
    tx: &mut Tx,
    operacion: &str,
    nueva: &CuentaNueva,
) -> Result<i64, AppError> {
    sqlx::query_scalar(
        "SELECT tracker_admin_crear_usuario($1, $2, $3::text::rol_usuario, $4, $5::text::uuid)",
    )
    .bind(&nueva.nombre)
    .bind(&nueva.correo)
    .bind(nueva.rol.como_texto())
    .bind(&nueva.clientes)
    .bind(operacion)
    .fetch_one(tx.conexion())
    .await
    .map_err(rechazo)
}

pub async fn editar_usuario(
    tx: &mut Tx,
    operacion: &str,
    id: i64,
    version: &str,
    nombre: Option<&str>,
    rol: Option<Rol>,
) -> Result<(), AppError> {
    sqlx::query(
        "SELECT tracker_admin_editar_usuario($1, $2, $3, $4::text::rol_usuario, $5::text::uuid)",
    )
    .bind(id)
    .bind(version)
    .bind(nombre)
    .bind(rol.map(Rol::como_texto))
    .bind(operacion)
    .execute(tx.conexion())
    .await
    .map(|_| ())
    .map_err(rechazo)
}

pub async fn activar_usuario(
    tx: &mut Tx,
    operacion: &str,
    id: i64,
    version: &str,
    activo: bool,
) -> Result<(), AppError> {
    sqlx::query("SELECT tracker_admin_activar_usuario($1, $2, $3, $4::text::uuid)")
        .bind(id)
        .bind(version)
        .bind(activo)
        .bind(operacion)
        .execute(tx.conexion())
        .await
        .map(|_| ())
        .map_err(rechazo)
}

pub async fn asignar_clientes(
    tx: &mut Tx,
    operacion: &str,
    id: i64,
    version: &str,
    clientes: &[i64],
) -> Result<(), AppError> {
    sqlx::query("SELECT tracker_admin_asignar_clientes($1, $2, $3, $4::text::uuid)")
        .bind(id)
        .bind(version)
        .bind(clientes)
        .bind(operacion)
        .execute(tx.conexion())
        .await
        .map(|_| ())
        .map_err(rechazo)
}
