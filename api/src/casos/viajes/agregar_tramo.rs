//! Caso de uso: agregar un tramo al final de un viaje activo
//! (specs/migracion-portal-cliente, R23 y R24).

use sqlx::PgPool;

use super::obtener_viaje::DetalleLeido;
use super::programacion::{
    Eventos, INTENTOS, detalle, detalle_con_nuevos, exigir_libre, fecha, hoy, unidad_del_viaje,
    viaje_visible,
};
use crate::casos::catalogos::{self, Envio};
use crate::clerk::verificador::Reloj;
use crate::db;
use crate::db::programacion::bloquear_para_solicitud;
use crate::domain::estados::EstadoTramo;
use crate::domain::horarios::{TramoProgramado, fechas_del_viaje, ocupacion_estimada};
use crate::domain::programacion::{DatosDeTramo, MAXIMO_DE_TRAMOS, limite_anterior, revisar_tramo};
use crate::domain::roles::Usuario;
use crate::error::AppError;

/// También la dice la ruta al contar los tramos del cuerpo.
pub const DEMASIADOS_TRAMOS: &str = "un viaje no puede tener más de 20 tramos";

pub async fn agregar_tramo(
    pool: &PgPool,
    usuario: &Usuario,
    reloj: &dyn Reloj,
    viaje: i64,
    envio: &Envio,
    tramo: &DatosDeTramo,
) -> Result<DetalleLeido, AppError> {
    for _ in 0..INTENTOS {
        match intentar(pool, usuario, reloj, viaje, envio, tramo).await {
            Err(AppError::Conflicto) => {}
            resultado => return resultado,
        }
    }
    Err(AppError::ConflictoDelPortal)
}

async fn intentar(
    pool: &PgPool,
    usuario: &Usuario,
    reloj: &dyn Reloj,
    id: i64,
    envio: &Envio,
    tramo: &DatosDeTramo,
) -> Result<DetalleLeido, AppError> {
    let mut tx = catalogos::abrir(pool, usuario).await?;
    let previo = viaje_visible(&mut tx, usuario, id, reloj.ahora()).await?;
    let operacion = format!("POST /viajes/{id}/tramos");
    let (recibo, anterior) = catalogos::reservar(
        &mut tx,
        usuario,
        envio.clone(),
        &operacion,
        previo.cliente_id,
    )
    .await?;
    if anterior.is_some() {
        return detalle(&mut tx, usuario, id, reloj.ahora()).await;
    }
    bloquear_para_solicitud(&mut tx, id, None).await?;
    let ahora = reloj.ahora();
    let viaje = viaje_visible(&mut tx, usuario, id, ahora).await?;
    let version = db::version::viaje(&mut tx, id).await?;
    catalogos::comprobar_version(&envio.version, version.as_deref().unwrap_or_default())?;

    let guardados = db::viajes_del_portal::tramos_guardados(&mut tx, id).await?;
    let ultimo = guardados
        .iter()
        .rfind(|tramo| tramo.estado != EstadoTramo::Cancelado);
    let (true, Some(ultimo)) = (
        matches!(viaje.estado.as_str(), "planificado" | "en_curso"),
        ultimo,
    ) else {
        return Err(AppError::ViajeCerrado);
    };
    if guardados.len() >= MAXIMO_DE_TRAMOS {
        return Err(AppError::datos("tramos", DEMASIADOS_TRAMOS));
    }
    let inicio = fecha(&viaje.fecha_inicio)?;
    let fin = viaje.fecha_fin.as_deref().map(fecha).transpose()?;
    let limite = limite_anterior(ultimo.datos.descarga, fin.unwrap_or(inicio));
    // Sin prefijo: el cuerpo es el tramo suelto.
    revisar_tramo(tramo, None, Some(limite), hoy(ahora)?)
        .map_err(|falla| AppError::datos(falla.campo, falla.regla))?;

    let numero = db::viajes_del_portal::ultimo_numero(&mut tx, id).await? + 1;
    let programados: Vec<TramoProgramado> = guardados
        .iter()
        .map(|t| {
            t.datos
                .programado(t.numero, t.estado == EstadoTramo::Cancelado)
        })
        .chain([tramo.programado(numero, false)])
        .collect();
    let ocupacion = ocupacion_estimada(&programados, inicio, fin).ok_or(AppError::Interno)?;
    let unidad = unidad_del_viaje(&mut tx, usuario, viaje.unidad_id).await?;
    exigir_libre(
        &mut tx,
        unidad.id,
        unidad.operador_asignado,
        &ocupacion,
        Some(id),
    )
    .await?;

    let operacion = catalogos::nueva_operacion(&mut tx).await?;
    let eventos = Eventos {
        operacion: &operacion,
        viaje: id,
        cliente: viaje.cliente_id,
    };
    eventos
        .tramo_nuevo(&mut tx, numero, tramo, &viaje.folio, ahora)
        .await?;
    eventos
        .fechas(&mut tx, (inicio, fin), fechas_del_viaje(&programados))
        .await?;
    let detalle = detalle_con_nuevos(&mut tx, usuario, id, ahora, numero).await?;
    catalogos::confirmar(tx, &recibo, 201, id).await?;
    Ok(detalle)
}
