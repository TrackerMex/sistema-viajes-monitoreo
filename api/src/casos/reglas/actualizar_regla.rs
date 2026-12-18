//! Editar una regla (motor-reglas, R2): solo `admin` efectivo (la RLS lo
//! exige igual), umbral dentro del rango de su regla, evento sin regla
//! proponente. En convivencia la ruta ni llega: `EscrituraNativa` antes del
//! cuerpo responde 503 (R3/R25) y aquí se reconfirma dentro de la tx.

use serde_json::json;
use sqlx::PgPool;

use crate::db::{
    eventos::{self, EventoConRegla},
    fase, reglas,
    sesion::transaccion_de_usuario,
};
use crate::domain::reglas::{ErrorDeUmbral, validar_umbral};
use crate::domain::roles::{Rol, Usuario};
use crate::error::AppError;

#[derive(Debug, Clone, Copy)]
pub struct EdicionRegla {
    pub umbral: Option<i64>,
    pub activa: Option<bool>,
}

pub async fn actualizar_regla(
    pool: &PgPool,
    usuario: &Usuario,
    clave: &str,
    edicion: EdicionRegla,
) -> Result<reglas::ReglaFila, AppError> {
    if usuario.rol != Rol::Admin {
        return Err(AppError::SinPermiso);
    }
    if edicion.umbral.is_none() && edicion.activa.is_none() {
        return Err(AppError::datos(
            "cuerpo",
            "indica el umbral o la activa de la regla",
        ));
    }
    if let Some(umbral) = edicion.umbral {
        validar_umbral(clave, umbral).map_err(|error| match error {
            ErrorDeUmbral::ClaveDesconocida => AppError::NoEncontrado,
            ErrorDeUmbral::FueraDeRango { .. } => {
                AppError::datos("umbral", "debe estar dentro del rango de la regla")
            }
        })?;
    }

    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    let antes = reglas::por_clave(&mut *tx.conexion(), clave)
        .await?
        .ok_or(AppError::NoEncontrado)?;
    let despues = reglas::actualizar(&mut tx, clave, edicion.umbral, edicion.activa)
        .await?
        .ok_or(AppError::NoEncontrado)?;
    let operacion = crate::db::recibos::nueva_operacion(&mut tx).await?;
    eventos::registrar_con_regla(
        &mut tx,
        &operacion,
        &EventoConRegla {
            accion: "regla_actualizada".to_owned(),
            entidad: "regla".to_owned(),
            entidad_id: antes.id,
            viaje_id: None,
            tramo_numero: None,
            antes: Some(json!({"umbral": antes.umbral, "activa": antes.activa})),
            despues: Some(json!({"umbral": despues.umbral, "activa": despues.activa})),
            motivo: None,
            regla: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(despues)
}
