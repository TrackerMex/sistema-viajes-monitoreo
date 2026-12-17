//! Caso de uso: corregir la programación de un viaje el día de captura
//! (specs/migracion-portal-cliente, R25–R27).

use std::collections::HashMap;
use std::time::SystemTime;

use serde_json::{Map, Value, json};
use sqlx::PgPool;

use super::obtener_viaje::DetalleLeido;
use super::programacion::{
    Eventos, INTENTOS, campos, clave_repetida, detalle, error_de_tramo, exigir_libre, fecha, hoy,
    unidad_del_viaje, viaje_visible,
};
use crate::casos::catalogos::{self, Cambio, Envio};
use crate::clerk::verificador::Reloj;
use crate::db;
use crate::db::programacion::bloquear_para_solicitud;
use crate::db::sesion::TransaccionDeUsuario;
use crate::db::viajes::{FilaViaje, Vinculado};
use crate::db::viajes_del_portal::{CambioDeDespacho, TramoGuardado};
use crate::domain::estados::EstadoTramo;
use crate::domain::fechas::Fecha;
use crate::domain::horarios::{
    Instante, TramoProgramado, fecha_local_cdmx, fechas_del_viaje, ocupacion_estimada,
};
use crate::domain::programacion::{
    self as reglas, Correccion as Causa, DatosDeTramo, limite_anterior, revisar_enlace,
    revisar_tramo,
};
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::{AppError, Recurso};

/// Lo que cambia de un tramo. Nulo o vacío quita el dato.
#[derive(Debug, Default)]
pub struct CambioDeTramo {
    pub id: i64,
    pub ruta: Cambio<String>,
    pub origen: Cambio<String>,
    pub lugar_carga: Cambio<String>,
    pub destino: Cambio<String>,
    pub instrucciones: Cambio<String>,
    pub salida_patio: Cambio<Instante>,
    pub cita_carga: Cambio<Instante>,
    pub salida_carga: Cambio<Instante>,
    pub descarga: Cambio<Instante>,
    pub requiere_regreso: Option<bool>,
    pub regreso: Cambio<Instante>,
}

#[derive(Debug, Default)]
pub struct Correccion {
    pub folio: Option<String>,
    pub tramos: Vec<CambioDeTramo>,
}

impl CambioDeTramo {
    fn sobre(&self, guardado: &DatosDeTramo) -> DatosDeTramo {
        fn con<T: Clone>(cambio: &Cambio<T>, guardado: &Option<T>) -> Option<T> {
            cambio.as_ref().unwrap_or(guardado).clone()
        }
        let requiere_regreso = self.requiere_regreso.unwrap_or(guardado.requiere_regreso);
        DatosDeTramo {
            ruta: con(&self.ruta, &guardado.ruta),
            origen: con(&self.origen, &guardado.origen),
            lugar_carga: con(&self.lugar_carga, &guardado.lugar_carga),
            destino: con(&self.destino, &guardado.destino),
            instrucciones: con(&self.instrucciones, &guardado.instrucciones),
            salida_patio: con(&self.salida_patio, &guardado.salida_patio),
            cita_carga: con(&self.cita_carga, &guardado.cita_carga),
            salida_carga: con(&self.salida_carga, &guardado.salida_carga),
            descarga: con(&self.descarga, &guardado.descarga),
            requiere_regreso,
            // Al quitar el regreso, su hora se va con él aunque no venga (R15).
            regreso: match self.regreso {
                None if self.requiere_regreso == Some(false) => None,
                _ => con(&self.regreso, &guardado.regreso),
            },
        }
    }
}

/// Un tramo guardado con lo que se propone para él.
struct Propuesto {
    tramo: TramoGuardado,
    datos: DatosDeTramo,
    /// Su despacho vinculado, si tiene uno.
    vinculado: Option<Vinculado>,
    /// Viene en el cuerpo.
    pedido: bool,
}

impl Propuesto {
    fn cambia(&self) -> bool {
        self.datos != self.tramo.datos
    }

    fn cancelado(&self) -> bool {
        self.tramo.estado == EstadoTramo::Cancelado
    }
}

/// Los números de los tramos del viaje por id, para que un 400 de formato
/// nombre el tramo como lo ve el usuario y no su lugar en la lista enviada.
/// Vacío si el viaje no es visible.
pub async fn numeros_de_tramos(
    pool: &PgPool,
    usuario: &Usuario,
    viaje: i64,
) -> Result<HashMap<i64, usize>, AppError> {
    let mut tx = db::sesion::transaccion_de_lectura(pool, usuario).await?;
    let tramos = db::viajes_del_portal::tramos_guardados(&mut tx, viaje).await?;
    tx.commit().await?;
    Ok(tramos
        .into_iter()
        .filter_map(|t| Some((t.id, usize::try_from(t.numero).ok()?)))
        .collect())
}

pub async fn corregir_programacion(
    pool: &PgPool,
    usuario: &Usuario,
    reloj: &dyn Reloj,
    viaje: i64,
    envio: &Envio,
    correccion: &Correccion,
) -> Result<DetalleLeido, AppError> {
    for _ in 0..INTENTOS {
        match intentar(pool, usuario, reloj, viaje, envio, correccion).await {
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
    correccion: &Correccion,
) -> Result<DetalleLeido, AppError> {
    let mut tx = catalogos::abrir(pool, usuario).await?;
    let previo = viaje_visible(&mut tx, usuario, id, reloj.ahora()).await?;
    let operacion = format!("PATCH /viajes/{id}");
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
    bloquear_para_solicitud(&mut tx, id, correccion.folio.as_deref()).await?;
    // Con el reloj de este momento: el día pudo cambiar con el formulario
    // abierto o mientras se esperaba (R26).
    let ahora = reloj.ahora();
    let viaje = viaje_visible(&mut tx, usuario, id, ahora).await?;
    let version = db::version::viaje(&mut tx, id).await?;
    catalogos::comprobar_version(&envio.version, version.as_deref().unwrap_or_default())?;

    let tramos = proponer(&mut tx, usuario, id, correccion).await?;
    let folio = correccion
        .folio
        .as_deref()
        .filter(|folio| *folio != viaje.folio);
    if folio.is_some() || tramos.iter().any(Propuesto::cambia) {
        comprobar_dia(&viaje, &tramos, folio.is_some(), hoy(ahora)?)?;
        comprobar_horarios(&viaje, &tramos, hoy(ahora)?)?;
        comprobar_vecinos(&mut tx, usuario, &viaje, &tramos, folio).await?;
        guardar(&mut tx, usuario, &viaje, &tramos, folio, ahora).await?;
    }
    let detalle = detalle(&mut tx, usuario, id, ahora).await?;
    catalogos::confirmar(tx, &recibo, 200, id).await?;
    Ok(detalle)
}

async fn proponer(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    viaje: i64,
    correccion: &Correccion,
) -> Result<Vec<Propuesto>, AppError> {
    let mut vinculados: HashMap<i64, Vinculado> =
        db::viajes::vinculados(tx, viaje, &FiltroDeCliente::para(usuario, None))
            .await?
            .into_iter()
            .map(|vinculado| (vinculado.tramo_id, vinculado))
            .collect();
    let mut cambios: HashMap<i64, &CambioDeTramo> =
        correccion.tramos.iter().map(|c| (c.id, c)).collect();
    let tramos = db::viajes_del_portal::tramos_guardados(tx, viaje)
        .await?
        .into_iter()
        .map(|tramo| {
            let cambio = cambios.remove(&tramo.id);
            Propuesto {
                datos: cambio.map_or_else(|| tramo.datos.clone(), |c| c.sobre(&tramo.datos)),
                vinculado: vinculados.remove(&tramo.id),
                pedido: cambio.is_some(),
                tramo,
            }
        })
        .collect();
    if cambios.is_empty() {
        Ok(tramos)
    } else {
        Err(AppError::NoEncontradoDe(Recurso::Tramo))
    }
}

/// R26, con la causa del primer tramo que falla. El folio alcanza a todos los
/// que no están cancelados.
fn comprobar_dia(
    viaje: &FilaViaje,
    tramos: &[Propuesto],
    cambia_folio: bool,
    hoy: Fecha,
) -> Result<(), AppError> {
    let viaje_abierto = matches!(viaje.estado.as_str(), "planificado" | "en_curso");
    if cambia_folio && tramos.iter().all(Propuesto::cancelado) {
        return Err(AppError::TramoCerrado);
    }
    for propuesto in tramos
        .iter()
        .filter(|p| p.pedido || (cambia_folio && !p.cancelado()))
    {
        let dia = propuesto
            .vinculado
            .as_ref()
            .map(|vinculado| fecha(&vinculado.dia_captura))
            .transpose()?;
        let abierto = viaje_abierto && propuesto.tramo.estado.abierto();
        match reglas::correccion(abierto, dia, hoy) {
            Causa::Directa => {}
            Causa::Cerrado => return Err(AppError::TramoCerrado),
            Causa::SinDespacho => return Err(AppError::SinDespacho),
            Causa::OtroDia => return Err(AppError::FueraDeVentana),
        }
    }
    Ok(())
}

/// R12–R16 para cada tramo que cambia y R14 también para el que le sigue.
fn comprobar_horarios(viaje: &FilaViaje, tramos: &[Propuesto], hoy: Fecha) -> Result<(), AppError> {
    let ultimo_dia = fecha(viaje.fecha_fin.as_deref().unwrap_or(&viaje.fecha_inicio))?;
    let mut anterior: Option<&Propuesto> = None;
    for propuesto in tramos.iter().filter(|p| !p.cancelado()) {
        let limite = anterior.map(|p| limite_anterior(p.datos.descarga, ultimo_dia));
        let resultado = if propuesto.cambia() {
            revisar_tramo(&propuesto.datos, Some(&propuesto.tramo.datos), limite, hoy)
        } else if anterior.is_some_and(Propuesto::cambia) {
            revisar_enlace(propuesto.datos.salida_patio, limite)
        } else {
            Ok(())
        };
        resultado.map_err(|falla| error_de_tramo(propuesto.tramo.numero, falla))?;
        anterior = Some(propuesto);
    }
    Ok(())
}

fn programados(tramos: &[Propuesto]) -> Vec<TramoProgramado> {
    tramos
        .iter()
        .map(|p| p.datos.programado(p.tramo.numero, p.cancelado()))
        .collect()
}

/// R19 para el folio nuevo y R17 para el viaje como queda.
async fn comprobar_vecinos(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    viaje: &FilaViaje,
    tramos: &[Propuesto],
    folio: Option<&str>,
) -> Result<(), AppError> {
    if let Some(folio) = folio
        && db::viajes_del_portal::folio_en_uso(tx, viaje.cliente_id, folio, Some(viaje.id)).await?
    {
        return Err(AppError::FolioRepetido(folio.to_owned()));
    }
    let inicio = fecha(&viaje.fecha_inicio)?;
    let fin = viaje.fecha_fin.as_deref().map(fecha).transpose()?;
    let ocupacion =
        ocupacion_estimada(&programados(tramos), inicio, fin).ok_or(AppError::Interno)?;
    let unidad = unidad_del_viaje(tx, usuario, viaje.unidad_id).await?;
    exigir_libre(
        tx,
        unidad.id,
        unidad.operador_asignado,
        &ocupacion,
        Some(viaje.id),
    )
    .await
}

/// Un campo que cambia, con su valor antes y después.
type Diferencia = (&'static str, Value, Value);

/// Solo los campos que cambian (R7).
fn diferencias(antes: &DatosDeTramo, despues: &DatosDeTramo) -> Vec<Diferencia> {
    campos(antes)
        .into_iter()
        .zip(campos(despues))
        .filter(|((_, antes), (_, despues))| antes != despues)
        .map(|((campo, antes), (_, despues))| (campo, antes, despues))
        .collect()
}

/// Lo mismo con los nombres de columna del despacho, que son los que el PHP
/// guarda en `planificador_campos_editados`. El regreso a origen no es suyo.
fn del_despacho(diferencias: Vec<Diferencia>) -> Vec<Diferencia> {
    diferencias
        .into_iter()
        .filter_map(|(campo, antes, despues)| {
            let columna = match campo {
                "requiere_regreso_origen" | "regreso_origen_programado" => return None,
                "salida_patio" => "salida_patio_programada",
                "salida_carga" => "salida_carga_programada",
                campo => campo,
            };
            Some((columna, antes, despues))
        })
        .collect()
}

/// `antes` y `despues` de un evento.
fn para_evento(diferencias: Vec<Diferencia>) -> (Value, Value) {
    let mut antes = Map::new();
    let mut despues = Map::new();
    for (campo, viejo, nuevo) in diferencias {
        antes.insert(campo.to_owned(), viejo);
        despues.insert(campo.to_owned(), nuevo);
    }
    (Value::Object(antes), Value::Object(despues))
}

/// Los campos editados hasta ahora más los de esta corrección, sin repetir:
/// un arreglo JSON, como lo guarda el PHP.
fn campos_editados(guardados: Option<&str>, diferencias: &[Diferencia]) -> String {
    let mut campos: Vec<String> = guardados
        .and_then(|texto| serde_json::from_str(texto).ok())
        .unwrap_or_default();
    for (campo, ..) in diferencias {
        if !campos.iter().any(|c| c == campo) {
            campos.push((*campo).to_owned());
        }
    }
    json!(campos).to_string()
}

/// Los despachos van primero, mientras siguen vinculados a su tramo; después
/// los tramos, el folio, las fechas y otra vez el vínculo (R25 y R27).
async fn guardar(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    viaje: &FilaViaje,
    tramos: &[Propuesto],
    folio: Option<&str>,
    ahora: SystemTime,
) -> Result<(), AppError> {
    let operacion = catalogos::nueva_operacion(tx).await?;
    let eventos = Eventos {
        operacion: &operacion,
        viaje: viaje.id,
        cliente: viaje.cliente_id,
    };
    let folio_vigente = folio.unwrap_or(&viaje.folio);

    let mut despachos = Vec::new();
    for p in tramos {
        let Some(vinculado) = &p.vinculado else {
            continue;
        };
        // Se escribe lo que la petición cambia del tramo, pero el antes y el
        // después son los del despacho, que podía diferir de él.
        let cambian: Vec<&'static str> = folio
            .map(|_| "folio")
            .into_iter()
            .chain(
                del_despacho(diferencias(&p.tramo.datos, &p.datos))
                    .into_iter()
                    .map(|(campo, ..)| campo),
            )
            .collect();
        if cambian.is_empty() {
            continue;
        }
        let antes = db::viajes_del_portal::despacho_guardado(tx, vinculado.despacho_id)
            .await?
            .ok_or(AppError::SinDespacho)?;
        let mut cambios: Vec<Diferencia> = folio
            .filter(|folio| *folio != antes.folio)
            .map(|folio| ("folio", json!(antes.folio), json!(folio)))
            .into_iter()
            .collect();
        cambios.extend(
            del_despacho(diferencias(&antes.datos, &p.datos))
                .into_iter()
                .filter(|(campo, ..)| cambian.contains(campo)),
        );
        let campos_editados = campos_editados(vinculado.campos_editados.as_deref(), &cambios);
        // El día va con la salida de patio: no es un campo que se capture.
        if cambian.contains(&"salida_patio_programada")
            && let Some(dia) = p.datos.salida_patio.and_then(fecha_local_cdmx)
            && dia.to_string() != antes.fecha_programada
        {
            cambios.push((
                "fecha_programada",
                json!(antes.fecha_programada),
                json!(dia.to_string()),
            ));
        }
        if cambios.is_empty() {
            continue;
        }
        let cambio = CambioDeDespacho {
            cambian,
            folio: folio_vigente,
            datos: &p.datos,
            campos_editados,
        };
        let vigente = db::viajes_del_portal::actualizar_despacho(
            tx,
            vinculado.despacho_id,
            p.tramo.id,
            &cambio,
            ahora,
        )
        .await
        .map_err(|error| clave_repetida(error, folio_vigente))?;
        if !vigente {
            return Err(AppError::SinDespacho);
        }
        despachos.push((vinculado.despacho_id, p.tramo.numero, cambios));
    }
    for p in tramos.iter().filter(|p| p.cambia()) {
        if !db::viajes_del_portal::actualizar_tramo(tx, p.tramo.id, &p.datos).await? {
            return Err(AppError::ConflictoDelPortal);
        }
    }
    if let Some(folio) = folio {
        if !db::viajes_del_portal::actualizar_folio(tx, viaje.id, folio).await? {
            return Err(AppError::ConflictoDelPortal);
        }
        eventos
            .del_viaje(
                tx,
                "folio_corregido",
                Some(json!({ "folio": viaje.folio })),
                json!({ "folio": folio }),
            )
            .await?;
    }
    for p in tramos.iter().filter(|p| p.cambia()) {
        let (antes, despues) = para_evento(diferencias(&p.tramo.datos, &p.datos));
        eventos
            .registrar(
                tx,
                "tramo_corregido",
                "tramo",
                p.tramo.id,
                Some(p.tramo.numero),
                Some(antes),
                despues,
            )
            .await?;
    }
    for (id, numero, cambios) in despachos {
        let (antes, despues) = para_evento(cambios);
        eventos
            .registrar(
                tx,
                "despacho_corregido",
                "despacho",
                id,
                Some(numero),
                Some(antes),
                despues,
            )
            .await?;
    }
    for p in tramos.iter().filter(|p| p.cambia()) {
        eventos.ruta(tx, &p.datos).await?;
    }
    if tramos.iter().any(Propuesto::cambia) {
        let inicio = fecha(&viaje.fecha_inicio)?;
        let fin = viaje.fecha_fin.as_deref().map(fecha).transpose()?;
        eventos
            .fechas(tx, (inicio, fin), fechas_del_viaje(&programados(tramos)))
            .await?;
    }
    // R27: cada tramo que tenía despacho conserva el suyo. Puede perderlo si
    // en la papelera hay otro viaje con la misma clave, o si un tramo heredado
    // sin salida de patio dependía de la fecha de inicio que cambió.
    let vigentes: HashMap<i64, i64> =
        db::viajes::vinculados(tx, viaje.id, &FiltroDeCliente::para(usuario, None))
            .await?
            .into_iter()
            .map(|vinculado| (vinculado.tramo_id, vinculado.despacho_id))
            .collect();
    for p in tramos.iter().filter(|p| !p.cancelado()) {
        if let Some(vinculado) = &p.vinculado
            && vigentes.get(&p.tramo.id) != Some(&vinculado.despacho_id)
        {
            return Err(AppError::SinDespacho);
        }
    }
    Ok(())
}
