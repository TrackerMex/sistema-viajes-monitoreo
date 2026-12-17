//! Caso de uso: revisar un libro sin crear viajes (R14). Guarda el lote
//! `preview` con sus huellas y diagnósticos, para que la confirmación sepa si
//! algo cambió.

use axum::body::Bytes;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgPool;

use super::analisis::{Importacion, analizar, comprobar, huella, revisar};
use super::resultado::{
    DiagnosticoDeFila, GravedadDeDiagnostico, TotalesDeVistaPrevia, VistaPreviaDeImportacion,
    armar, diagnosticos_de,
};
use super::{exigir_admin, mapear};
use crate::casos::catalogos;
use crate::clerk::verificador::Reloj;
use crate::db::importaciones::{VistaNueva, guardar_vista};
use crate::db::importaciones_alta::diagnosticos_del_lote;
use crate::db::recibos::Recibo;
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::importaciones::revision::Estado;
use crate::domain::roles::Usuario;
use crate::error::AppError;

/// Lo que el recibo recuerda: los valores de las filas no se guardan, y una
/// repetición los vuelve a leer del archivo que trae.
#[derive(Serialize, Deserialize)]
struct Guardada {
    lote_id: i64,
    version: String,
    totales: TotalesDeVistaPrevia,
}

pub async fn validar(
    pool: &PgPool,
    usuario: &Usuario,
    reloj: &dyn Reloj,
    clave: String,
    importacion: Importacion,
    libro: Bytes,
) -> Result<VistaPreviaDeImportacion, AppError> {
    let archivo = huella(&libro);
    let recibo = Recibo::nuevo(
        usuario.id,
        clave,
        "POST /importaciones/vistas-previas",
        "",
        &importacion.cuerpo(&archivo),
    )
    .solo_admin();

    // Antes de leer el libro; la conexión no espera a que se lea.
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    exigir_admin(&mut tx).await?;
    if recibo
        .anterior(&mut tx)
        .await
        .map_err(AppError::para_portal)?
        .is_none()
    {
        comprobar(&mut tx, &importacion).await?;
    }
    tx.commit().await?;
    let analisis = analizar(&importacion, archivo, &libro).await?;

    let mut tx = catalogos::abrir(pool, usuario).await?;
    exigir_admin(&mut tx).await?;
    recibo.reservar(&mut tx).await?;
    let anterior = recibo
        .anterior(&mut tx)
        .await
        .map_err(AppError::para_portal)?;
    if anterior.is_none() {
        comprobar(&mut tx, &importacion).await?;
    }
    let cliente = importacion.cliente_id;
    let revisado = revisar(&mut tx, cliente, &analisis.filas, reloj.ahora()).await?;

    if let Some((_, texto)) = anterior {
        // La respuesta de entonces, aunque la base haya cambiado.
        let guardada: Guardada = serde_json::from_str(&texto).map_err(|_| AppError::Interno)?;
        let diagnosticos: Vec<DiagnosticoDeFila> = diagnosticos_del_lote(&mut tx, guardada.lote_id)
            .await?
            .ok_or(AppError::Interno)?
            .into_iter()
            .map(DiagnosticoDeFila::try_from)
            .collect::<Result<_, _>>()?;
        tx.commit().await?;
        return Ok(armar(
            guardada.lote_id,
            guardada.version,
            &analisis,
            &revisado.revision,
            diagnosticos,
            guardada.totales,
        ));
    }

    let revision = &revisado.revision;
    let diagnosticos = diagnosticos_de(&analisis, revision);
    let cuantas = |estado: Estado| revision.contar(estado) as i64;
    let totales = TotalesDeVistaPrevia {
        seleccionadas: revision.filas.len() as i64,
        nuevas: cuantas(Estado::Nueva),
        omitidas: cuantas(Estado::Omitida),
        con_errores: cuantas(Estado::ConErrores),
        avisos: diagnosticos
            .iter()
            .filter(|d| d.gravedad == GravedadDeDiagnostico::Aviso)
            .count() as i64,
        fuera_de_fecha: analisis.fuera_de_fecha.into(),
        viajes: revision.viajes.len() as i64,
    };
    let version = huella(
        format!(
            "{}\n{}\n{}",
            analisis.huella_archivo, analisis.huella_seleccion, revisado.huella_resultado
        )
        .as_bytes(),
    );
    let lote_id = guardar_vista(
        &mut tx,
        &VistaNueva {
            cliente_id: cliente,
            plantilla: importacion
                .plantilla
                .as_ref()
                .map(|p| (p.id, p.version.as_str())),
            hoja: &analisis.hoja,
            seleccionadas: totales.seleccionadas,
            nuevas: totales.nuevas,
            omitidas: totales.omitidas,
            con_errores: totales.con_errores,
            avisos: totales.avisos,
            huella_archivo: &analisis.huella_archivo,
            huella_seleccion: &analisis.huella_seleccion,
            huella_resultado: &revisado.huella_resultado,
            version: &version,
            diagnosticos: &json!(diagnosticos),
        },
    )
    .await
    .map_err(mapear)?;
    let guardada = Guardada {
        lote_id,
        version: version.clone(),
        totales,
    };
    recibo
        .confirmar(&mut tx, 200, &json!(guardada).to_string())
        .await
        .map_err(AppError::para_portal)?;
    tx.commit().await?;
    Ok(armar(
        lote_id,
        version,
        &analisis,
        revision,
        diagnosticos,
        totales,
    ))
}
