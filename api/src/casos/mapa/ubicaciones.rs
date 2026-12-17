//! APPLICATION: listar y actualizar ubicaciones fijas (mapa-en-vivo, R6).
//! Funciona también durante la convivencia: no usa `EscrituraNativa`.

use serde_json::{Map, Value};
use sqlx::PgPool;

use crate::db::sesion::{
    TransaccionDeUsuario, rol_vigente, transaccion_de_lectura, transaccion_de_usuario,
};
use crate::db::ubicaciones::{self as db, Ubicacion};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub struct CambioDeUbicacion {
    pub lat: f64,
    pub lng: f64,
    pub etiqueta: String,
    pub verificado: bool,
}

pub async fn listar(pool: &PgPool, usuario: &Usuario) -> Result<Vec<Ubicacion>, AppError> {
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    exigir_monitoreo(&mut tx).await?;
    let lista = db::listar(&mut tx).await?;
    tx.commit().await?;
    Ok(lista)
}

pub async fn actualizar(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    cambio: CambioDeUbicacion,
) -> Result<Ubicacion, AppError> {
    validar_cambio(&cambio)?;

    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    exigir_monitoreo(&mut tx).await?;
    let Some(antes) = db::obtener(&mut tx, id).await? else {
        return Err(motivo_de_la_ausencia(&mut tx).await);
    };
    let Some(actualizada) = db::actualizar(
        &mut tx,
        id,
        cambio.lat,
        cambio.lng,
        cambio.etiqueta.trim(),
        cambio.verificado,
    )
    .await?
    else {
        return Err(motivo_de_la_ausencia(&mut tx).await);
    };

    if let Some((antes, despues)) = diferencia(antes.para_evento(), actualizada.para_evento()) {
        db::registrar_evento(&mut tx, id, &antes, &despues).await?;
    }

    tx.commit().await?;
    Ok(actualizada)
}

/// El rol se vuelve a mirar dentro de la transacción: si se perdió a media
/// petición es un 403, no una lista vacía ni un 404.
async fn exigir_monitoreo(tx: &mut TransaccionDeUsuario) -> Result<(), AppError> {
    match rol_vigente(tx).await? {
        Some(rol) if rol.es_monitoreo() => Ok(()),
        Some(_) => Err(AppError::SinPermiso),
        None => Err(AppError::SinAcceso),
    }
}

/// La fila no está porque no existe o porque la RLS dejó de mostrarla.
async fn motivo_de_la_ausencia(tx: &mut TransaccionDeUsuario) -> AppError {
    match exigir_monitoreo(tx).await {
        Ok(()) => AppError::NoEncontrado,
        Err(error) => error,
    }
}

fn validar_cambio(cambio: &CambioDeUbicacion) -> Result<(), AppError> {
    if !cambio.lat.is_finite() || !(-90.0..=90.0).contains(&cambio.lat) {
        return Err(AppError::datos(
            "lat",
            "la latitud debe estar entre -90 y 90",
        ));
    }
    if !cambio.lng.is_finite() || !(-180.0..=180.0).contains(&cambio.lng) {
        return Err(AppError::datos(
            "lng",
            "la longitud debe estar entre -180 y 180",
        ));
    }
    let etiqueta = cambio.etiqueta.trim();
    if etiqueta.is_empty() || etiqueta.chars().count() > 150 {
        return Err(AppError::datos(
            "etiqueta",
            "la etiqueta es obligatoria y debe medir hasta 150 caracteres",
        ));
    }
    Ok(())
}

fn diferencia(antes: Value, despues: Value) -> Option<(Value, Value)> {
    let (Value::Object(mut antes), Value::Object(despues)) = (antes, despues) else {
        return None;
    };
    let mut antes_filtrado = Map::new();
    let mut despues_filtrado = Map::new();
    for (clave, valor_despues) in despues {
        let valor_antes = antes.remove(&clave).unwrap_or(Value::Null);
        if valor_antes != valor_despues {
            antes_filtrado.insert(clave.clone(), valor_antes);
            despues_filtrado.insert(clave, valor_despues);
        }
    }
    if despues_filtrado.is_empty() {
        None
    } else {
        Some((
            Value::Object(antes_filtrado),
            Value::Object(despues_filtrado),
        ))
    }
}
