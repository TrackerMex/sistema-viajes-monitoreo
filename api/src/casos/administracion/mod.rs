//! Administración (migracion-administracion): catálogos, resumen y cambios de
//! clientes y cuentas. Un caso de uso por archivo. Las reglas que dependen
//! del estado guardado viven en las funciones de `0012_administracion.sql`,
//! bajo el bloqueo administrativo que comparten con el operador (R14).

pub mod asignar_clientes;
pub mod crear_cliente;
pub mod crear_cliente_usuario;
pub mod crear_usuario;
pub mod editar_cliente;
pub mod editar_usuario;
pub mod listar_clientes;
pub mod listar_usuarios;
pub mod resumen;

use serde_json::Value;
use sqlx::PgPool;

use crate::db::administracion::{self as db, Cliente, Cuenta};
use crate::db::fase;
use crate::db::recibos::Recibo;
use crate::db::sesion::{TransaccionDeUsuario, transaccion_de_usuario};
use crate::domain::roles::Usuario;
use crate::error::AppError;

/// Abre la transacción de un cambio: bloqueo de fase, bloqueo administrativo
/// y actor comprobado otra vez, en ese orden (R14, R17, R18).
async fn abrir(pool: &PgPool, usuario: &Usuario) -> Result<TransaccionDeUsuario, AppError> {
    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    db::exigir_admin(&mut tx).await?;
    Ok(tx)
}

/// Lo que guardó un intento anterior con la misma clave: solo ids, porque la
/// ficha se vuelve a leer. Con otros datos, la clave ya no sirve.
async fn intento_previo(
    tx: &mut TransaccionDeUsuario,
    recibo: &Recibo,
) -> Result<Option<Value>, AppError> {
    recibo.reservar(tx).await?;
    let anterior = recibo.anterior(tx).await.map_err(|error| match error {
        AppError::Conflicto => AppError::EnvioConOtrosDatos,
        otro => otro,
    })?;
    anterior
        .map(|(_, resultado)| serde_json::from_str(&resultado).map_err(|_| AppError::Interno))
        .transpose()
}

/// Un id guardado en el recibo.
fn id_de(resultado: &Value, campo: &str) -> Result<i64, AppError> {
    resultado[campo].as_i64().ok_or(AppError::Interno)
}

async fn cliente(tx: &mut TransaccionDeUsuario, id: i64) -> Result<Cliente, AppError> {
    let mut filas = db::clientes(tx, Some(id)).await?;
    filas.pop().ok_or(AppError::FichaNoEncontrada)
}

async fn cuenta(tx: &mut TransaccionDeUsuario, id: i64) -> Result<Cuenta, AppError> {
    let mut filas = db::cuentas(tx, Some(id)).await?;
    filas.pop().ok_or(AppError::FichaNoEncontrada)
}
