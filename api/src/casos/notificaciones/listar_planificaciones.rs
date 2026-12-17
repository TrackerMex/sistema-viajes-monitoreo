use crate::{
    db::{
        estado_copia,
        notificaciones::{self, Fila},
        sesion::transaccion_de_lectura,
    },
    domain::roles::Usuario,
    error::AppError,
};
use sqlx::PgPool;
use std::time::SystemTime;

pub struct Listado {
    pub lotes: Vec<Fila>,
    pub solo_lectura: bool,
}

pub async fn listar_planificaciones(
    pool: &PgPool,
    usuario: &Usuario,
    ahora: SystemTime,
) -> Result<Listado, AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let lotes = notificaciones::listar(&mut tx, ahora).await?;
    // Misma consulta y foto que la fase. Si falla la última sentencia,
    // PostgreSQL puede abortar la transacción, pero la lista ya está en memoria.
    let solo_lectura = match estado_copia::para_usuario(&mut tx).await {
        Ok((encendida, _, _)) => {
            tx.commit().await?;
            !encendida
        }
        Err(_) => {
            tracing::warn!("no se pudo leer la fase de escritura al listar planificaciones");
            true
        }
    };
    Ok(Listado {
        lotes,
        solo_lectura,
    })
}
