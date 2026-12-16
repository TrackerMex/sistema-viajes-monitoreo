//! Caso de uso: decidir el rol nuevo de un usuario (R10).
//!
//! La decisión guarda el rol legacy del momento: si el PHP lo cambia, deja de
//! valer y el usuario vuelve a revisión (R8). Corre con la escritura nativa
//! encendida o apagada, porque el primer admin se decide antes del corte
//! (migracion-administracion, R14).

use serde_json::json;
use sqlx::PgPool;

use crate::db;
use crate::db::accesos::EstadoDeAcceso;
use crate::db::operador::{self, EventoDeOperador};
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
    /// Dejaría Tracker sin un admin con acceso.
    UltimoAdmin,
    Base(sqlx::Error),
}

impl From<sqlx::Error> for ErrorAsignar {
    fn from(error: sqlx::Error) -> Self {
        Self::Base(error)
    }
}

/// Guarda la decisión en una transacción, bajo el bloqueo administrativo que
/// comparte con la web y con la fila del usuario bloqueada. Si el usuario no
/// puede recibir ese rol, no cambia nada. Un cambio de rol deja su evento con
/// la identidad que declara el operador; volver a decidir lo mismo renueva
/// quién, cuándo y la nota de la decisión, sin otro evento (R16).
pub async fn asignar_rol(pool: &PgPool, asignacion: &Asignacion) -> Result<Cambio, ErrorAsignar> {
    let mut tx = pool.begin().await?;
    operador::bloquear_administracion(&mut tx).await?;
    let antes = db::accesos::estado_para_decidir(&mut tx, asignacion.usuario_id)
        .await?
        .ok_or(ErrorAsignar::NoExiste)?;
    if !antes.activo {
        return Err(ErrorAsignar::Inactivo);
    }
    if asignacion.rol.es_cliente() && !antes.tiene_clientes {
        return Err(ErrorAsignar::SinClientes);
    }
    if asignacion.rol != Rol::Admin
        && operador::es_ultimo_admin(&mut tx, asignacion.usuario_id).await?
    {
        return Err(ErrorAsignar::UltimoAdmin);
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
    if (&antes.rol_efectivo, &antes.origen) != (&despues.rol_efectivo, &despues.origen) {
        let operacion = operador::nueva_operacion(&mut tx).await?;
        let valores = |estado: &EstadoDeAcceso| json!({ "rol": estado.rol_efectivo, "origen": estado.origen });
        operador::registrar_evento(
            &mut tx,
            &EventoDeOperador {
                operacion: &operacion,
                operador: &asignacion.por,
                accion: "rol_cambiado",
                usuario_id: asignacion.usuario_id,
                antes: Some(valores(&antes)),
                despues: Some(valores(&despues)),
                motivo: asignacion.nota.as_deref(),
            },
        )
        .await?;
    }
    tx.commit().await?;
    Ok(Cambio {
        nombre: antes.nombre.clone(),
        antes,
        despues,
    })
}
