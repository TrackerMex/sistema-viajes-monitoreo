//! R11–R13. El corte toma el lado exclusivo del bloqueo. Las escrituras
//! comparten el otro lado hasta terminar la transacción y los comandos
//! heredados lo conservan durante toda su sesión.

use sqlx::{PgConnection, PgExecutor, PgPool, Postgres, Transaction};

use crate::db::sesion::TransaccionDeUsuario;
use crate::error::AppError;

/// «trackfas». Misma clave en tracker_cambiar_fase (0006_convivencia.sql)
/// y en db::comando. No es la clave que serializa las importaciones.
pub const CLAVE_FASE: i64 = 0x7472_6163_6b66_6173;

fn desconocida(_: sqlx::Error) -> AppError {
    tracing::warn!("no se pudo leer la fase de escritura");
    AppError::SoloLectura
}

async fn exigir_encendida(ejecutor: impl PgExecutor<'_>) -> Result<(), AppError> {
    let encendida: bool =
        sqlx::query_scalar("SELECT encendida FROM capacidad_escritura WHERE unica")
            .fetch_one(ejecutor)
            .await
            .map_err(desconocida)?;
    if encendida {
        Ok(())
    } else {
        Err(AppError::SoloLectura)
    }
}

/// Primera comprobación, sin abrir una transacción ni leer el cuerpo.
pub(crate) async fn comprobar_escritura(pool: &PgPool) -> Result<(), AppError> {
    exigir_encendida(pool).await
}

/// Tanto las rutas con usuario como las tareas de servicio deben entregar
/// una transacción, nunca una conexión que soltaría el bloqueo al instante.
pub trait TransaccionDeEscritura {
    fn conexion_de_escritura(&mut self) -> &mut PgConnection;
}

impl TransaccionDeEscritura for TransaccionDeUsuario {
    fn conexion_de_escritura(&mut self) -> &mut PgConnection {
        self.conexion()
    }
}

impl TransaccionDeEscritura for Transaction<'_, Postgres> {
    fn conexion_de_escritura(&mut self) -> &mut PgConnection {
        self
    }
}

/// Al principio de cada transacción de escritura, antes de modificar filas.
/// Ante un error se descarta la transacción. El bloqueo dura hasta el final,
/// incluido el tiempo entre la última consulta y el COMMIT.
pub async fn confirmar_escritura(tx: &mut impl TransaccionDeEscritura) -> Result<(), AppError> {
    let conexion = tx.conexion_de_escritura();
    // Dos sentencias en READ COMMITTED: la segunda toma su foto *después*
    // de esperar al corte. Con una foto fija se podría ver la fase anterior.
    let foto_nueva: bool = sqlx::query_scalar(
        "SELECT current_setting('transaction_isolation') = 'read committed'
           FROM pg_advisory_xact_lock_shared($1)",
    )
    .bind(CLAVE_FASE)
    .fetch_one(&mut *conexion)
    .await
    .map_err(desconocida)?;
    if !foto_nueva {
        tracing::warn!("no se puede confirmar la fase de escritura con una foto fija");
        return Err(AppError::SoloLectura);
    }
    exigir_encendida(conexion).await
}
