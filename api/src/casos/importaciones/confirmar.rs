//! APPLICATION: confirmar una vista previa propia y aplicar su lote (R15).
//! El archivo se vuelve a recibir y a analizar fuera de la transacción; la
//! revalidación contra la base y el alta ocurren en una misma transacción,
//! con el recibo de la confirmación dentro de ella.

use axum::body::Bytes;
use sqlx::PgPool;

use super::analisis::{Importacion, analizar, comprobar, huella, revalidar};
use super::aplicar;
use super::exigir_admin;
use super::resultado::ImportacionConfirmada;
use crate::casos::catalogos;
use crate::casos::viajes::programacion::INTENTOS;
use crate::clerk::verificador::Reloj;
use crate::db::importaciones::{VistaGuardada, vista};
use crate::db::programacion::bloquear_asesor;
use crate::db::recibos::Recibo;
use crate::db::sesion::{TransaccionDeUsuario, transaccion_de_lectura};
use crate::domain::roles::Usuario;
use crate::error::{AppError, Recurso};

/// Lo que el recibo recuerda de una confirmación ya aplicada.
type Guardada = ImportacionConfirmada;

/// La petición de confirmación ya leída: qué vista, con qué clave y versión.
pub struct Confirmacion {
    pub lote_id: i64,
    pub clave: String,
    pub version: String,
}

pub async fn confirmar(
    pool: &PgPool,
    usuario: &Usuario,
    reloj: &dyn Reloj,
    pedida: Confirmacion,
    importacion: Importacion,
    libro: Bytes,
) -> Result<ImportacionConfirmada, AppError> {
    let Confirmacion {
        lote_id,
        clave,
        version,
    } = pedida;
    let huella_archivo = huella(&libro);
    let recibo = Recibo::nuevo(
        usuario.id,
        clave,
        &format!("POST /importaciones/vistas-previas/{lote_id}/confirmaciones"),
        &version,
        &importacion.cuerpo(&huella_archivo),
    )
    .solo_admin();

    // Primera pasada, en lectura: reintento ya aplicado, vista ajena o
    // inexistente (404 para ambas), y los rechazos que no necesitan releer
    // el libro. La conexión no espera a que se lea.
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    exigir_admin(&mut tx).await?;
    if let Some((_, texto)) = recibo
        .anterior(&mut tx)
        .await
        .map_err(AppError::para_portal)?
    {
        tx.commit().await?;
        return serde_json::from_str(&texto).map_err(|_| AppError::Interno);
    }
    let guardada = vista_de(&mut tx, lote_id, &version, &huella_archivo, &importacion).await?;
    comprobar(&mut tx, &importacion).await?;
    tx.commit().await?;

    // El libro se analiza sin transacción abierta: ya lo hizo la vista
    // previa y lo que cambia entre medias se detecta al comparar huellas.
    let analisis = analizar(&importacion, huella_archivo, &libro).await?;
    if analisis.huella_seleccion != guardada.huella_seleccion {
        return Err(AppError::ConflictoDelPortal);
    }

    // Escritura: el recibo y el bloqueo del lote serializan los reintentos y
    // las confirmaciones concurrentes; dentro, `revalidar` toma los demás
    // bloqueos en el orden de la 13 y puede pedir repetir con otra
    // transacción si el conjunto cambió mientras esperaba.
    for _ in 0..INTENTOS {
        let mut tx = catalogos::abrir(pool, usuario).await?;
        recibo.reservar(&mut tx).await?;
        bloquear_asesor(&mut tx, &format!("lote:{lote_id}")).await?;
        // Después de esperar: el rol se pudo perder entre tanto.
        exigir_admin(&mut tx).await?;
        if let Some((_, texto)) = recibo
            .anterior(&mut tx)
            .await
            .map_err(AppError::para_portal)?
        {
            tx.commit().await?;
            return serde_json::from_str(&texto).map_err(|_| AppError::Interno);
        }
        let guardada = vista_de(
            &mut tx,
            lote_id,
            &version,
            &analisis.huella_archivo,
            &importacion,
        )
        .await?;
        if analisis.huella_seleccion != guardada.huella_seleccion {
            return Err(AppError::ConflictoDelPortal);
        }
        comprobar(&mut tx, &importacion).await?;
        let revisado = match revalidar(
            &mut tx,
            importacion.cliente_id,
            &analisis.filas,
            reloj.ahora(),
        )
        .await
        {
            Ok(revisado) => revisado,
            Err(AppError::Conflicto) => continue,
            Err(otro) => return Err(otro),
        };
        if revisado.huella_resultado != guardada.huella_resultado {
            return Err(AppError::ConflictoDelPortal);
        }
        let totales = aplicar::aplicar(&mut tx, usuario, lote_id, &revisado.revision).await?;
        let resultado: Guardada = ImportacionConfirmada {
            lote_id: totales.lote_importado,
            viajes_creados: totales.viajes_creados,
            viajes_afectados: totales.viajes_afectados,
            tramos_creados: totales.tramos_creados,
            desde: totales.desde.to_string(),
            hasta: totales.hasta.to_string(),
        };
        recibo
            .confirmar(
                &mut tx,
                201,
                &serde_json::to_string(&resultado).map_err(|_| AppError::Interno)?,
            )
            .await
            .map_err(AppError::para_portal)?;
        tx.commit().await?;
        return Ok(resultado);
    }
    Err(AppError::ConflictoDelPortal)
}

/// La vista propia con los controles que no necesitan releer el libro:
/// 404 si no existe o es de otra persona; 409 si ya se consumió, si la
/// versión o el archivo no son los de ella, o si el cliente tampoco; 400
/// si trae errores o no tiene filas nuevas.
async fn vista_de(
    tx: &mut TransaccionDeUsuario,
    lote_id: i64,
    version: &str,
    huella_archivo: &str,
    importacion: &Importacion,
) -> Result<VistaGuardada, AppError> {
    let vista = vista(tx, lote_id)
        .await?
        .ok_or(AppError::NoEncontradoDe(Recurso::VistaPrevia))?;
    // `confirmada` es una segunda barrera: lo importado ya cambia la huella del
    // resultado, y la base tampoco deja aplicar dos veces el mismo lote.
    if vista.confirmada || vista.version != version || vista.huella_archivo != huella_archivo {
        return Err(AppError::ConflictoDelPortal);
    }
    if vista.cliente_id != importacion.cliente_id {
        return Err(AppError::ConflictoDelPortal);
    }
    if vista.con_errores > 0 || vista.nuevas == 0 {
        return Err(AppError::datos(
            "vista_previa",
            "tiene errores o no tiene filas nuevas; valida el libro otra vez",
        ));
    }
    Ok(vista)
}
