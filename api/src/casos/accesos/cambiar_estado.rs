//! Caso de uso: dar de baja o reactivar una cuenta `admin`
//! (migracion-administracion, R9, R12 y R14). La web no toca el acceso de un
//! admin; el de las demás cuentas se cambia en Administración, no aquí. Vale en
//! Tracker desde que se guarda: el baneo en Clerk lo lleva después
//! `tracker-api clerk reconciliar`.

use serde_json::json;
use sqlx::postgres::PgConnectOptions;
use sqlx::{Connection, PgConnection};

use crate::db;
use crate::db::accesos::EstadoDeAcceso;
use crate::db::operador::{self, EventoDeOperador, SinTramite};

/// Lo que pidió el operador, ya validado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CambioDeEstado {
    pub usuario_id: i64,
    pub activo: bool,
    pub por: String,
    pub nota: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Hecho {
    pub nombre: String,
    /// El acceso de antes y el de después.
    pub antes: EstadoDeAcceso,
    pub despues: EstadoDeAcceso,
    /// Si la cuenta tiene una identidad de Clerk que reconciliar.
    pub vinculado: bool,
}

#[derive(Debug)]
pub enum ErrorEstado {
    /// La escritura nativa está apagada o la fase está cambiando (R17).
    Fase(SinTramite),
    NoExiste,
    NoEsAdmin,
    UltimoAdmin,
    Base(sqlx::Error),
}

impl From<sqlx::Error> for ErrorEstado {
    fn from(error: sqlx::Error) -> Self {
        Self::Base(error)
    }
}

/// Cambia el estado en una transacción, bajo el bloqueo administrativo que
/// comparte con la web. Conserva decisión, asignaciones y vínculo. Sin cambio
/// no hay evento.
pub async fn cambiar_estado(
    opciones: &PgConnectOptions,
    cambio: &CambioDeEstado,
) -> Result<Hecho, ErrorEstado> {
    let mut conn = operador::tomar_para_tramite(opciones)
        .await
        .map_err(ErrorEstado::Fase)?
        .conexion;
    let hecho = guardar(&mut conn, cambio).await;
    let _ = conn.close().await;
    hecho
}

async fn guardar(conn: &mut PgConnection, cambio: &CambioDeEstado) -> Result<Hecho, ErrorEstado> {
    let id = cambio.usuario_id;
    let mut tx = conn.begin().await?;
    operador::bloquear_administracion(&mut tx).await?;
    let ficha = operador::ficha(&mut tx, id)
        .await?
        .ok_or(ErrorEstado::NoExiste)?;
    if !ficha.es_admin {
        return Err(ErrorEstado::NoEsAdmin);
    }
    if !cambio.activo && operador::es_ultimo_admin(&mut tx, id).await? {
        return Err(ErrorEstado::UltimoAdmin);
    }
    let antes = db::accesos::estado_para_decidir(&mut tx, id)
        .await?
        .ok_or(ErrorEstado::NoExiste)?;
    let mut despues = antes.clone();
    if antes.activo != cambio.activo {
        operador::guardar_estado(&mut tx, id, cambio.activo).await?;
        let operacion = operador::nueva_operacion(&mut tx).await?;
        operador::registrar_evento(
            &mut tx,
            &EventoDeOperador {
                operacion: &operacion,
                operador: &cambio.por,
                accion: if cambio.activo {
                    "usuario_reactivado"
                } else {
                    "usuario_desactivado"
                },
                usuario_id: id,
                antes: Some(json!({ "activo": antes.activo })),
                despues: Some(json!({ "activo": cambio.activo })),
                motivo: cambio.nota.as_deref(),
            },
        )
        .await?;
        despues = db::accesos::estado(&mut tx, id)
            .await?
            .ok_or(ErrorEstado::NoExiste)?;
    }
    tx.commit().await?;
    Ok(Hecho {
        nombre: antes.nombre.clone(),
        antes,
        despues,
        vinculado: ficha.clerk_user_id.is_some(),
    })
}
