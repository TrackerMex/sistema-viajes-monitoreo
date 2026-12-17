//! APPLICATION: listar y guardar plantillas de importación Excel (R7).

use std::collections::BTreeMap;

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use super::{cliente_activo, exigir_admin};
use crate::db::eventos::{self, EventoDeCatalogo};
use crate::db::fase::confirmar_escritura;
use crate::db::importaciones_plantillas::{self as db, Plantilla};
use crate::db::recibos::{self, Recibo};
use crate::db::sesion::{transaccion_de_lectura, transaccion_de_usuario};
use crate::domain::importaciones::columnas::revisar_correspondencias;
use crate::domain::roles::{Rol, Usuario};
use crate::error::{AppError, Recurso};

pub const NOMBRE_POR_DEFECTO: &str = "Plantilla principal";

pub struct EntradaPlantilla {
    pub cliente_id: i64,
    pub nombre: String,
    pub encabezados: Vec<String>,
    pub mapeo: BTreeMap<String, String>,
}

pub async fn listar(
    pool: &PgPool,
    usuario: &Usuario,
    cliente_id: i64,
) -> Result<(Vec<Plantilla>, bool), AppError> {
    if usuario.rol != Rol::Admin {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    cliente_activo(&mut tx, cliente_id).await?;
    let solo_lectura = db::solo_lectura(&mut tx).await?;
    let plantillas = db::listar_activas(&mut tx, cliente_id).await?;
    tx.commit().await?;
    Ok((plantillas, solo_lectura))
}

pub async fn guardar(
    pool: &PgPool,
    usuario: &Usuario,
    clave: String,
    if_match: Option<String>,
    entrada: EntradaPlantilla,
) -> Result<(StatusCode, Plantilla), AppError> {
    if usuario.rol != Rol::Admin {
        return Err(AppError::SinPermiso);
    }
    let entrada = validar_entrada(entrada)?;

    let huella_cuerpo = json!({
        "cliente_id": entrada.cliente_id,
        "nombre": entrada.nombre,
        "encabezados": entrada.encabezados,
        "mapeo": entrada.mapeo,
    });
    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    confirmar_escritura(&mut tx).await?;

    let recibo = Recibo::nuevo(
        usuario.id,
        clave,
        "PUT /api/v2/importaciones/plantillas",
        if_match.as_deref().unwrap_or(""),
        &huella_cuerpo,
    )
    .solo_admin();
    recibo.reservar(&mut tx).await?;
    exigir_admin(&mut tx).await?;

    if let Some((estado, previo)) = recibo
        .anterior(&mut tx)
        .await
        .map_err(AppError::para_portal)?
    {
        let plantilla: Plantilla = serde_json::from_str(&previo).map_err(|_| AppError::Interno)?;
        let status = StatusCode::from_u16(estado as u16).unwrap_or(StatusCode::OK);
        tx.commit().await?;
        return Ok((status, plantilla));
    }

    cliente_activo(&mut tx, entrada.cliente_id).await?;

    let existente = db::buscar_por_nombre(&mut tx, entrada.cliente_id, &entrada.nombre).await?;
    let (status, plantilla, accion, antes) = match existente {
        Some(prev) if prev.activo => {
            if if_match.as_deref() != Some(prev.version.as_str()) {
                return Err(AppError::ConflictoDelPortal);
            }
            let actualizada = db::actualizar(
                &mut tx,
                prev.id,
                &entrada.encabezados,
                &entrada.mapeo,
                usuario.id,
            )
            .await?
            .ok_or(AppError::NoEncontradoDe(Recurso::Plantilla))?;
            (
                StatusCode::OK,
                actualizada,
                "plantilla_cambiada",
                Some(prev.para_evento()),
            )
        }
        Some(prev) => {
            let reactivada = db::actualizar(
                &mut tx,
                prev.id,
                &entrada.encabezados,
                &entrada.mapeo,
                usuario.id,
            )
            .await?
            .ok_or(AppError::NoEncontradoDe(Recurso::Plantilla))?;
            (
                StatusCode::CREATED,
                reactivada,
                "plantilla_reactivada",
                Some(prev.para_evento()),
            )
        }
        None => {
            if if_match.is_some() {
                return Err(AppError::ConflictoDelPortal);
            }
            let creada = db::crear(
                &mut tx,
                entrada.cliente_id,
                &entrada.nombre,
                &entrada.encabezados,
                &entrada.mapeo,
                usuario.id,
            )
            .await?;
            (StatusCode::CREATED, creada, "plantilla_creada", None)
        }
    };

    let op = recibos::nueva_operacion(&mut tx).await?;
    eventos::registrar_en_catalogo(
        &mut tx,
        &op,
        &EventoDeCatalogo {
            accion,
            entidad: "plantilla",
            entidad_id: plantilla.id,
            cliente_id: plantilla.cliente_id,
            antes,
            despues: Some(plantilla.para_evento()),
        },
    )
    .await?;

    let serializada = serde_json::to_string(&plantilla).map_err(|_| AppError::Interno)?;
    recibo
        .confirmar(&mut tx, status.as_u16() as i16, &serializada)
        .await
        .map_err(AppError::para_portal)?;
    tx.commit().await?;
    Ok((status, plantilla))
}

fn validar_entrada(entrada: EntradaPlantilla) -> Result<EntradaPlantilla, AppError> {
    if entrada.cliente_id <= 0 {
        return Err(AppError::datos(
            "cliente_id",
            "debe ser un cliente válido mayor a cero",
        ));
    }
    let nombre_limpio = entrada.nombre.trim();
    let nombre = if nombre_limpio.is_empty() {
        NOMBRE_POR_DEFECTO.to_owned()
    } else if nombre_limpio.chars().count() > 120 {
        return Err(AppError::datos(
            "nombre",
            "no puede medir más de 120 caracteres",
        ));
    } else {
        nombre_limpio.to_owned()
    };

    if entrada.encabezados.is_empty() || entrada.encabezados.len() > 100 {
        return Err(AppError::datos(
            "encabezados",
            "debe tener entre 1 y 100 encabezados",
        ));
    }
    let mut encabezados = Vec::with_capacity(entrada.encabezados.len());
    for raw in entrada.encabezados {
        let limpio = raw.trim();
        if limpio.is_empty() || limpio.chars().count() > 255 {
            return Err(AppError::datos(
                "encabezados",
                "cada encabezado debe medir entre 1 y 255 caracteres",
            ));
        }
        encabezados.push(limpio.to_owned());
    }

    // Al guardar solo se exigen correspondencias válidas y al menos una: una
    // plantilla puede quedar incompleta y los obligatorios se exigen al
    // usarla en la vista previa (enmienda del 2026-12-17, design §4).
    let revisado =
        revisar_correspondencias(&entrada.mapeo).map_err(|(campo, falla)| AppError::Invalido {
            parametro: campo,
            regla: falla.regla(),
        })?;
    if revisado.is_empty() {
        return Err(AppError::datos(
            "mapeo",
            "debe tener al menos una correspondencia",
        ));
    }

    let mut mapeo_limpio = BTreeMap::new();
    for (destino, enc) in revisado {
        mapeo_limpio.insert(destino.clave().to_owned(), enc);
    }

    Ok(EntradaPlantilla {
        cliente_id: entrada.cliente_id,
        nombre,
        encabezados,
        mapeo: mapeo_limpio,
    })
}
