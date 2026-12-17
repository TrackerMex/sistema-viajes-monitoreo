//! Caso de uso: programar un viaje con sus tramos (specs/migracion-portal-cliente,
//! R11–R22).

use serde_json::json;
use sqlx::PgPool;

use super::obtener_viaje::DetalleLeido;
use super::programacion::{
    Eventos, INTENTOS, detalle, detalle_con_nuevos, error_de_tramo, exigir_libre, hoy,
};
use crate::casos::catalogos::{self, Envio};
use crate::clerk::verificador::Reloj;
use crate::db;
use crate::db::eventos::{EventoDeCatalogo, registrar_en_catalogo};
use crate::db::programacion::{bloquear_texto, comprobar_operador_de_unidad};
use crate::db::sesion::TransaccionDeUsuario;
use crate::db::unidades::{DatosDeUnidad, FilaUnidad};
use crate::domain::horarios::{TramoProgramado, fechas_del_viaje, ocupacion};
use crate::domain::programacion::{DatosDeTramo, revisar_tramo};
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::{AppError, Recurso};

pub struct ViajePorProgramar {
    pub cliente_id: i64,
    pub folio: String,
    pub unidad_id: i64,
    pub operador_id: i64,
    /// De 1 a 20, en orden.
    pub tramos: Vec<DatosDeTramo>,
}

pub async fn programar_viaje(
    pool: &PgPool,
    usuario: &Usuario,
    reloj: &dyn Reloj,
    envio: &Envio,
    datos: &ViajePorProgramar,
) -> Result<DetalleLeido, AppError> {
    for _ in 0..INTENTOS {
        match intentar(pool, usuario, reloj, envio, datos).await {
            Err(AppError::Conflicto) => {}
            resultado => return resultado,
        }
    }
    Err(AppError::ConflictoDelPortal)
}

async fn unidad_activa(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    datos: &ViajePorProgramar,
) -> Result<FilaUnidad, AppError> {
    db::unidades::leer(tx, datos.unidad_id, &FiltroDeCliente::para(usuario, None))
        .await?
        .filter(|unidad| unidad.activo && unidad.cliente_id == datos.cliente_id)
        .ok_or(AppError::NoEncontradoDe(Recurso::Unidad))
}

/// El nombre del operador, si está activo y es del cliente.
async fn nombre_del_operador(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    datos: &ViajePorProgramar,
) -> Result<String, AppError> {
    db::operadores::leer(tx, datos.operador_id, &FiltroDeCliente::para(usuario, None))
        .await?
        .filter(|operador| operador.activo && operador.cliente_id == datos.cliente_id)
        .map(|operador| operador.nombre)
        .ok_or(AppError::NoEncontradoDe(Recurso::Operador))
}

async fn intentar(
    pool: &PgPool,
    usuario: &Usuario,
    reloj: &dyn Reloj,
    envio: &Envio,
    datos: &ViajePorProgramar,
) -> Result<DetalleLeido, AppError> {
    let cliente = datos.cliente_id;
    let mut tx = catalogos::abrir(pool, usuario).await?;
    catalogos::exigir_cliente(&mut tx, usuario, cliente).await?;
    let (recibo, anterior) =
        catalogos::reservar(&mut tx, usuario, envio.clone(), "POST /viajes", cliente).await?;
    if let Some(id) = anterior {
        return detalle(&mut tx, usuario, id, reloj.ahora()).await;
    }

    // Los recursos anteriores y nuevos, en el orden de la 13; después se relee.
    let previa = unidad_activa(&mut tx, usuario, datos).await?;
    bloquear_texto(&mut tx, "economico", cliente, &previa.economico, None).await?;
    db::unidades::bloquear(&mut tx, &[previa.id]).await?;
    let operadores: Vec<i64> = previa
        .operador_asignado
        .into_iter()
        .chain([datos.operador_id])
        .collect();
    db::operadores::bloquear(&mut tx, &operadores).await?;
    bloquear_texto(&mut tx, "folio", cliente, &datos.folio, None).await?;
    let unidad = unidad_activa(&mut tx, usuario, datos).await?;
    if unidad.version != previa.version {
        return Err(AppError::Conflicto);
    }
    let operador = nombre_del_operador(&mut tx, usuario, datos).await?;

    // Con el reloj de este momento, no el de antes de esperar (R16).
    let ahora = reloj.ahora();
    let hoy = hoy(ahora)?;
    let mut anterior = None;
    for (numero, tramo) in (1..).zip(&datos.tramos) {
        revisar_tramo(tramo, None, anterior, hoy).map_err(|falla| error_de_tramo(numero, falla))?;
        anterior = tramo.descarga;
    }
    let programados: Vec<TramoProgramado> = (1..)
        .zip(&datos.tramos)
        .map(|(numero, tramo)| tramo.programado(numero, false))
        .collect();
    let ocupacion = ocupacion(&programados).ok_or(AppError::Interno)?;
    let fechas = fechas_del_viaje(&programados).ok_or(AppError::Interno)?;

    if db::viajes_del_portal::folio_en_uso(&mut tx, cliente, &datos.folio, None).await? {
        return Err(AppError::FolioRepetido(datos.folio.clone()));
    }
    exigir_libre(
        &mut tx,
        unidad.id,
        Some(datos.operador_id),
        &ocupacion,
        None,
    )
    .await?;
    let operacion = catalogos::nueva_operacion(&mut tx).await?;
    if unidad.operador_asignado != Some(datos.operador_id) {
        comprobar_operador_de_unidad(&mut tx, unidad.id, datos.operador_id).await?;
        asignar_operador(
            &mut tx,
            usuario,
            &unidad,
            datos.operador_id,
            &operador,
            &operacion,
        )
        .await?;
    }

    let viaje =
        db::viajes_del_portal::insertar_viaje(&mut tx, cliente, unidad.id, &datos.folio, fechas)
            .await?;
    let eventos = Eventos {
        operacion: &operacion,
        viaje,
        cliente,
    };
    eventos
        .del_viaje(
            &mut tx,
            "viaje_creado",
            None,
            json!({
                "unidad_id": unidad.id,
                "operador_id": datos.operador_id,
                "fecha_inicio": fechas.0.to_string(),
                "fecha_fin": fechas.1.to_string(),
            }),
        )
        .await?;
    for (numero, tramo) in (1..).zip(&datos.tramos) {
        eventos
            .tramo_nuevo(&mut tx, numero, tramo, &datos.folio, ahora)
            .await?;
    }
    let detalle = detalle_con_nuevos(&mut tx, usuario, viaje, ahora, 1).await?;
    catalogos::confirmar(tx, &recibo, 201, viaje).await?;
    Ok(detalle)
}

/// R18: el operador va con la unidad.
async fn asignar_operador(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    unidad: &FilaUnidad,
    operador_id: i64,
    nombre: &str,
    operacion: &str,
) -> Result<(), AppError> {
    let nuevos = DatosDeUnidad {
        economico: unidad.economico.clone(),
        placas: unidad.placas.clone(),
        operador_id: Some(operador_id),
        operador: Some(nombre.to_owned()),
        telefonos: unidad.telefonos.clone(),
        equipos: unidad.equipos.clone(),
    };
    let clientes = FiltroDeCliente::para(usuario, None);
    if db::unidades::guardar(tx, unidad.id, &clientes, &nuevos).await? != 1 {
        return Err(AppError::ConflictoDelPortal);
    }
    let evento = EventoDeCatalogo {
        accion: "unidad_cambiada",
        entidad: "unidad",
        entidad_id: unidad.id,
        cliente_id: unidad.cliente_id,
        antes: Some(json!({
            "operador_id": unidad.operador_asignado, "operador": unidad.operador,
        })),
        despues: Some(json!({ "operador_id": operador_id, "operador": nombre })),
    };
    registrar_en_catalogo(tx, operacion, &evento).await?;
    Ok(())
}
