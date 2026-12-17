//! APPLICATION: aplicar el lote validado (migracion-importar-informes, R16):
//! crea las unidades auxiliares, los viajes y tramos nuevos con sus
//! despachos, registra la firma de ruta y cierra el lote — todo dentro de
//! la transacción que pasa la confirmación: no la abre ni la confirma.

use serde_json::{Map, Value, json};
use sha1::{Digest, Sha1};

use crate::casos::viajes::programacion::campos;
use crate::db::eventos::{self, Evento, EventoDeCatalogo};
use crate::db::fase::confirmar_escritura;
use crate::db::importaciones_alta as db;
use crate::db::recibos;
use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::fechas::Fecha;
use crate::domain::horarios::fecha_local_cdmx;
use crate::domain::importaciones::revision::{Revision, UnidadDelViaje};
use crate::domain::programacion::DatosDeTramo;
use crate::domain::roles::{Rol, Usuario};
use crate::error::{AppError, Recurso};

/// Lo que quedó aplicado; los nombres son los de `ImportacionConfirmada`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TotalesDeAplicacion {
    pub viajes_creados: i64,
    pub viajes_afectados: i64,
    pub tramos_creados: i64,
    /// El lote importado que creó `tracker_imp_cerrar_lote`.
    pub lote_importado: i64,
    /// Primera y última fecha de los viajes afectados.
    pub desde: Fecha,
    pub hasta: Fecha,
}

/// Aplica una `Revision` sin errores sobre su lote de vista previa. La
/// transacción llega abierta (con la revalidación de la confirmación) y
/// cualquier error la deja para revertir: no hay aplicación parcial.
pub async fn aplicar(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    lote_id: i64,
    revision: &Revision,
) -> Result<TotalesDeAplicacion, AppError> {
    if usuario.rol != Rol::Admin {
        return Err(AppError::SinPermiso);
    }
    confirmar_escritura(tx).await?;
    if !db::rol_actual_es_admin(tx).await? {
        return Err(AppError::SinPermiso);
    }
    let resumen = db::resumen_del_lote(tx, lote_id)
        .await
        .map_err(mapear)?
        .ok_or(AppError::NoEncontradoDe(Recurso::VistaPrevia))?;
    let cliente = resumen.cliente_id;
    let operacion = recibos::nueva_operacion(tx).await?;

    // Unidades auxiliares: solo se dan de alta, nunca se toca una ficha.
    let mut creadas: Vec<i64> = Vec::with_capacity(revision.unidades.len());
    for unidad in &revision.unidades {
        let id = db::crear_unidad(
            tx,
            lote_id,
            &unidad.economico,
            unidad.placas.as_deref(),
            unidad.equipos.as_deref(),
            unidad.operador_id,
        )
        .await
        .map_err(mapear)?;
        eventos::registrar_en_catalogo(
            tx,
            &operacion,
            &EventoDeCatalogo {
                accion: "unidad_creada",
                entidad: "unidad",
                entidad_id: id,
                cliente_id: cliente,
                antes: None,
                despues: Some(json!({
                    "economico": unidad.economico,
                    "placas": unidad.placas,
                    "equipos": unidad.equipos,
                    "operador_id": unidad.operador_id,
                })),
            },
        )
        .await?;
        creadas.push(id);
    }
    let unidad_de = |unidad: &UnidadDelViaje| match unidad {
        UnidadDelViaje::Existente(id) => *id,
        UnidadDelViaje::PorCrear(indice) => creadas[*indice],
    };

    let mut viajes_creados: i64 = 0;
    let mut tramos_creados: i64 = 0;
    let desde = revision.viajes.iter().map(|viaje| viaje.fechas.0).min();
    let hasta = revision.viajes.iter().map(|viaje| viaje.fechas.1).max();
    // Sin viajes no hay nada que aplicar: quien llama ya respondió 400.
    let (Some(desde), Some(hasta)) = (desde, hasta) else {
        return Err(AppError::Interno);
    };
    for viaje in &revision.viajes {
        let unidad = unidad_de(&viaje.unidad);
        if let UnidadDelViaje::Existente(id) = viaje.unidad {
            // La revisión ya decidió que la ficha coincide; aquí se confirma
            // que el operador del viaje es el de la unidad, nada más.
            let operador = db::operador_de_unidad(tx, id).await?;
            if operador != Some(viaje.operador_id) {
                return Err(AppError::datos(
                    "unidad",
                    "la ficha de la unidad no coincide con el operador del viaje",
                ));
            }
        }
        let (inicio, fin) = (viaje.fechas.0.to_string(), viaje.fechas.1.to_string());
        let viaje_id = match viaje.existente {
            Some((existente, antes_inicio, antes_fin)) => {
                if viaje.fechas != (antes_inicio, antes_fin.unwrap_or(antes_inicio)) {
                    db::actualizar_fechas(tx, lote_id, existente, &inicio, &fin)
                        .await
                        .map_err(mapear)?;
                    let antes = json!({
                        "fecha_inicio": antes_inicio.to_string(),
                        "fecha_fin": antes_fin.map(|fin| fin.to_string()),
                    });
                    registrar_evento(
                        tx,
                        &operacion,
                        "viaje_corregido",
                        "viaje",
                        existente,
                        existente,
                        None,
                        Some(antes),
                        json!({ "fecha_inicio": inicio, "fecha_fin": fin }),
                    )
                    .await?;
                }
                existente
            }
            None => {
                let id = db::insertar_viaje(tx, lote_id, unidad, &viaje.folio, &inicio, &fin)
                    .await
                    .map_err(mapear)?;
                viajes_creados += 1;
                registrar_evento(
                    tx,
                    &operacion,
                    "viaje_creado",
                    "viaje",
                    id,
                    id,
                    None,
                    None,
                    json!({
                        "unidad_id": unidad,
                        "operador_id": viaje.operador_id,
                        "fecha_inicio": inicio,
                        "fecha_fin": fin,
                    }),
                )
                .await?;
                id
            }
        };

        for (numero, datos) in &viaje.tramos {
            let tramo_id = db::insertar_tramo(
                tx,
                lote_id,
                viaje_id,
                *numero,
                datos.ruta.as_deref(),
                datos.origen.as_deref(),
                datos.lugar_carga.as_deref(),
                datos.destino.as_deref(),
                datos.instrucciones.as_deref(),
                datos.salida_patio,
                datos.cita_carga,
                datos.salida_carga,
                datos.descarga,
                datos.requiere_regreso,
                datos.regreso,
            )
            .await
            .map_err(mapear)?;
            let guardado: Map<String, Value> = campos(datos)
                .into_iter()
                .filter(|(_, valor)| !valor.is_null())
                .map(|(campo, valor)| (campo.to_owned(), valor))
                .collect();
            registrar_evento(
                tx,
                &operacion,
                "tramo_creado",
                "tramo",
                tramo_id,
                viaje_id,
                Some(*numero),
                None,
                Value::Object(guardado),
            )
            .await?;

            let dia = datos.salida_patio.and_then(fecha_local_cdmx);
            let despacho_id = db::insertar_despacho(tx, lote_id, tramo_id)
                .await
                .map_err(mapear)?;
            registrar_evento(
                tx,
                &operacion,
                "despacho_creado",
                "despacho",
                despacho_id,
                viaje_id,
                Some(*numero),
                None,
                json!({ "fecha_programada": dia.map(|dia| dia.to_string()) }),
            )
            .await?;

            if let Some(cambio) = db::registrar_ruta(
                tx,
                lote_id,
                &etiqueta_de_ruta(datos),
                datos.ruta.as_deref(),
                datos.origen.as_deref(),
                datos.lugar_carga.as_deref(),
                datos.destino.as_deref(),
                datos.instrucciones.as_deref(),
            )
            .await
            .map_err(mapear)?
            {
                eventos::registrar_en_catalogo(
                    tx,
                    &operacion,
                    &EventoDeCatalogo {
                        accion: &cambio.accion,
                        entidad: "ruta",
                        entidad_id: cambio.id,
                        cliente_id: cliente,
                        antes: cambio.antes,
                        despues: cambio.despues,
                    },
                )
                .await?;
            }
            tramos_creados += 1;
        }
    }

    let afectados = revision.viajes.len() as i64;
    let lote_importado = db::cerrar_lote(tx, lote_id, viajes_creados, afectados, tramos_creados)
        .await
        .map_err(mapear)?;
    eventos::registrar_en_catalogo(
        tx,
        &operacion,
        &EventoDeCatalogo {
            accion: "lote_importado",
            entidad: "lote",
            entidad_id: lote_importado,
            cliente_id: cliente,
            antes: None,
            despues: Some(json!({
                "version": resumen.version,
                "vista_previa": lote_id,
                "filas_seleccionadas": resumen.filas_seleccionadas,
                "filas_nuevas": resumen.filas_nuevas,
                "filas_omitidas": resumen.filas_omitidas,
                "filas_con_errores": resumen.filas_con_errores,
                "avisos": resumen.avisos,
                "viajes_creados": viajes_creados,
                "viajes_afectados": afectados,
                "tramos_creados": tramos_creados,
                "desde": desde.to_string(),
                "hasta": hasta.to_string(),
            })),
        },
    )
    .await?;

    Ok(TotalesDeAplicacion {
        viajes_creados,
        viajes_afectados: afectados,
        tramos_creados,
        lote_importado,
        desde,
        hasta,
    })
}

#[allow(clippy::too_many_arguments)]
async fn registrar_evento(
    tx: &mut TransaccionDeUsuario,
    operacion: &str,
    accion: &str,
    entidad: &str,
    entidad_id: i64,
    viaje_id: i64,
    tramo_numero: Option<i64>,
    antes: Option<Value>,
    despues: Value,
) -> Result<(), AppError> {
    eventos::registrar(
        tx,
        operacion,
        &Evento {
            accion: accion.to_owned(),
            entidad: entidad.to_owned(),
            entidad_id,
            viaje_id,
            tramo_numero: tramo_numero
                .map(i32::try_from)
                .transpose()
                .map_err(|_| AppError::Interno)?,
            antes,
            despues: Some(despues),
            motivo: None,
        },
    )
    .await?;
    Ok(())
}

/// Los códigos de la base de las funciones restringidas, sin filtrar SQL:
/// 42501 es rol/fase/cliente (la fase ya se confirmó arriba; queda el rol),
/// 23505 un choque de unicidad al aplicar.
fn mapear(error: sqlx::Error) -> AppError {
    match error.as_database_error().and_then(|e| e.code()).as_deref() {
        Some("42501") => AppError::SinPermiso,
        Some("23505") => AppError::ConflictoDelPortal,
        _ => AppError::from(error),
    }
}

/// La firma del PHP: lugares en minúsculas con un solo espacio, unidos con
/// barras; sin lugares, no hay firma.
fn firma(origen: Option<&str>, lugar_carga: Option<&str>, destino: Option<&str>) -> Option<String> {
    let normalizado = |texto: Option<&str>| -> String {
        texto
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    let firma = format!(
        "{}|{}|{}",
        normalizado(origen),
        normalizado(lugar_carga),
        normalizado(destino)
    );
    (firma != "||").then_some(firma)
}

/// La etiqueta del catálogo como en el PHP: la ruta o la firma con barras,
/// hasta 86 caracteres, más ocho hex de SHA-1 de la firma.
fn etiqueta_de_ruta(datos: &DatosDeTramo) -> String {
    let firma = firma(
        datos.origen.as_deref(),
        datos.lugar_carga.as_deref(),
        datos.destino.as_deref(),
    )
    .unwrap_or_default();
    let base = match datos.ruta.as_deref().map(str::trim) {
        Some(ruta) if !ruta.is_empty() => ruta.to_owned(),
        _ => firma.replace('|', " - "),
    };
    let mut huella = Sha1::new();
    huella.update(firma.as_bytes());
    let resumen = huella.finalize();
    let sufijo: String = resumen[..4].iter().map(|b| format!("{b:02x}")).collect();
    format!("{}-{sufijo}", base.chars().take(86).collect::<String>())
}
