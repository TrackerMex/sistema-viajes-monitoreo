//! Caso de uso: decidir el rol nuevo de un usuario (R10).
//!
//! La decisión guarda el rol legacy del momento: si el PHP lo cambia, deja de
//! valer y el usuario vuelve a revisión (R8). Mientras no exista
//! `bitacora_eventos`, quién y cuándo quedan en `decisiones_rol`.

use sqlx::PgPool;

use crate::db;
use crate::db::accesos::EstadoDeAcceso;
use crate::domain::roles::Rol;

/// Lo que pidió el operador, ya validado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asignacion {
    pub usuario_id: i64,
    pub rol: Rol,
    pub por: String,
    pub nota: Option<String>,
}

/// El acceso de antes y el de después.
#[derive(Debug, Clone)]
pub struct Cambio {
    pub nombre: String,
    pub antes: EstadoDeAcceso,
    pub despues: EstadoDeAcceso,
}

#[derive(Debug)]
pub enum ErrorAsignar {
    NoExiste,
    Inactivo,
    /// Rol de cliente para un usuario sin clientes activos.
    SinClientes,
    Base(sqlx::Error),
}

impl From<sqlx::Error> for ErrorAsignar {
    fn from(error: sqlx::Error) -> Self {
        Self::Base(error)
    }
}

/// Guarda la decisión en una transacción, con la fila del usuario bloqueada.
/// Si el usuario no puede recibir ese rol, no cambia nada.
pub async fn asignar_rol(pool: &PgPool, asignacion: &Asignacion) -> Result<Cambio, ErrorAsignar> {
    let mut tx = pool.begin().await?;
    let antes = db::accesos::estado_para_decidir(&mut tx, asignacion.usuario_id)
        .await?
        .ok_or(ErrorAsignar::NoExiste)?;
    if !antes.activo {
        return Err(ErrorAsignar::Inactivo);
    }
    if asignacion.rol.es_cliente() && !antes.tiene_clientes {
        return Err(ErrorAsignar::SinClientes);
    }
    db::accesos::guardar_decision(
        &mut tx,
        asignacion.usuario_id,
        asignacion.rol,
        &asignacion.por,
        asignacion.nota.as_deref(),
    )
    .await?;
    let despues = db::accesos::estado(&mut tx, asignacion.usuario_id)
        .await?
        .ok_or(ErrorAsignar::NoExiste)?;
    tx.commit().await?;
    Ok(Cambio {
        nombre: antes.nombre.clone(),
        antes,
        despues,
    })
}
