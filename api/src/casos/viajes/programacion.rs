//! Lo que comparten las tres escrituras de programación del portal
//! (specs/migracion-portal-cliente, R10, R11, R20–R23 y R25): la repetición de
//! la adquisición, los 400 de horarios, el despacho, la ruta y los eventos de
//! cada tramo.

use std::time::SystemTime;

use serde_json::{Map, Value, json};

use super::ViajeLeido;
use super::obtener_viaje::{DetalleLeido, leer_detalle};
use crate::db;
use crate::db::eventos::{Evento, EventoDeCatalogo, registrar_del_editor, registrar_en_catalogo};
use crate::db::sesion::TransaccionDeUsuario;
use crate::db::unidades::FilaUnidad;
use crate::db::viajes::FilaViaje;
use crate::domain::fechas::Fecha;
use crate::domain::horarios::{Instante, Ocupacion, fecha_local_cdmx, texto_cdmx};
use crate::domain::paginacion::Paginacion;
use crate::domain::programacion::{DatosDeTramo, Falla};
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::AppError;

/// Veces que se toman los bloqueos, cada una con su transacción. Un
/// `Conflicto` aquí dentro no llega al usuario: dice que, entre leer qué
/// bloquear y tener los bloqueos, otra petición cambió el conjunto, y que hay
/// que repetir la adquisición completa (design §4).
pub(in crate::casos) const INTENTOS: usize = 5;

/// «Hoy» en Ciudad de México.
pub(in crate::casos) fn hoy(ahora: SystemTime) -> Result<Fecha, AppError> {
    // Solo los segundos enteros: una fracción no cambia de día.
    fecha_local_cdmx(db::formato::segundos(ahora).floor() as Instante).ok_or(AppError::Interno)
}

pub(super) fn fecha(texto: &str) -> Result<Fecha, AppError> {
    Fecha::desde_texto(texto).ok_or(AppError::Interno)
}

/// El viaje que ve `GET /viajes/{id}`, o el mismo 404 (R3).
pub(super) async fn viaje_visible(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    id: i64,
    ahora: SystemTime,
) -> Result<FilaViaje, AppError> {
    db::viajes::viajes_por_id(
        tx,
        db::formato::segundos(ahora),
        &[id],
        true,
        true,
        &FiltroDeCliente::para(usuario, None),
    )
    .await?
    .pop()
    .ok_or(AppError::NoEncontrado)
}

pub(super) async fn unidad_del_viaje(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    unidad: i64,
) -> Result<FilaUnidad, AppError> {
    db::unidades::leer(tx, unidad, &FiltroDeCliente::para(usuario, None))
        .await?
        .ok_or(AppError::NoEncontrado)
}

/// La respuesta de las tres escrituras y la de sus repeticiones (R8): el
/// detalle vigente, con la autorización vigente.
pub(super) async fn detalle(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    id: i64,
    ahora: SystemTime,
) -> Result<DetalleLeido, AppError> {
    leer_detalle(tx, usuario, id, ahora, Paginacion::default())
        .await?
        .ok_or(AppError::NoEncontrado)
}

/// El detalle con los tramos recién guardados, de `desde` en adelante. Si uno
/// no quedó vinculado a su despacho (R20), en la papelera hay otro viaje con
/// su misma unidad, folio, fecha y tramo: es un 409 `folio_repetido`.
pub(super) async fn detalle_con_nuevos(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    id: i64,
    ahora: SystemTime,
    desde: i64,
) -> Result<DetalleLeido, AppError> {
    let detalle = detalle(tx, usuario, id, ahora).await?;
    let ViajeLeido { viaje, tramos } = &detalle.viaje;
    let sin_vinculo = tramos
        .iter()
        .flatten()
        .any(|leido| leido.tramo.tramo_numero >= desde && leido.dia_captura == Some(None));
    if sin_vinculo {
        return Err(AppError::FolioRepetido(viaje.folio.clone()));
    }
    Ok(detalle)
}

/// 400 que nombra el tramo por su número en el viaje.
pub(super) fn error_de_tramo(numero: i64, falla: Falla) -> AppError {
    AppError::datos(&format!("tramos[{numero}].{}", falla.campo), falla.regla)
}

/// 409 si el intervalo se empalma con otro viaje activo (R17). `operador` es
/// el que queda asignado a la unidad.
pub(super) async fn exigir_libre(
    tx: &mut TransaccionDeUsuario,
    unidad: i64,
    operador: Option<i64>,
    ocupacion: &Ocupacion,
    viaje: Option<i64>,
) -> Result<(), AppError> {
    let empalmes = db::programacion::empalmes(tx, Some(unidad), operador, ocupacion, viaje).await?;
    match empalmes.into_iter().next() {
        Some(empalme) => Err(empalme.error()),
        None => Ok(()),
    }
}

/// La única de despachos es la clave del folio: 409 `folio_repetido` (R20).
pub(super) fn clave_repetida(error: sqlx::Error, folio: &str) -> AppError {
    if error
        .as_database_error()
        .is_some_and(|error| error.is_unique_violation())
    {
        AppError::FolioRepetido(folio.to_owned())
    } else {
        error.into()
    }
}

/// Los campos de un tramo como los nombra el contrato, para sus eventos.
pub(in crate::casos) fn campos(datos: &DatosDeTramo) -> [(&'static str, Value); 11] {
    let horario = |instante: Option<Instante>| json!(instante.map(texto_cdmx));
    [
        ("ruta", json!(datos.ruta)),
        ("origen", json!(datos.origen)),
        ("lugar_carga", json!(datos.lugar_carga)),
        ("destino", json!(datos.destino)),
        ("instrucciones", json!(datos.instrucciones)),
        ("salida_patio", horario(datos.salida_patio)),
        ("cita_carga", horario(datos.cita_carga)),
        ("salida_carga", horario(datos.salida_carga)),
        ("descarga_programada", horario(datos.descarga)),
        ("requiere_regreso_origen", json!(datos.requiere_regreso)),
        ("regreso_origen_programado", horario(datos.regreso)),
    ]
}

/// Los eventos de un viaje en una petición (R7): comparten operación.
pub(super) struct Eventos<'a> {
    pub operacion: &'a str,
    pub viaje: i64,
    pub cliente: i64,
}

impl Eventos<'_> {
    pub async fn del_viaje(
        &self,
        tx: &mut TransaccionDeUsuario,
        accion: &str,
        antes: Option<Value>,
        despues: Value,
    ) -> Result<(), AppError> {
        self.registrar(tx, accion, "viaje", self.viaje, None, antes, despues)
            .await
    }

    /// De un tramo o de su despacho, con el número del tramo.
    #[allow(clippy::too_many_arguments)]
    pub async fn registrar(
        &self,
        tx: &mut TransaccionDeUsuario,
        accion: &str,
        entidad: &str,
        entidad_id: i64,
        tramo: Option<i64>,
        antes: Option<Value>,
        despues: Value,
    ) -> Result<(), AppError> {
        let evento = Evento {
            accion: accion.to_owned(),
            entidad: entidad.to_owned(),
            entidad_id,
            viaje_id: self.viaje,
            tramo_numero: tramo
                .map(i32::try_from)
                .transpose()
                .map_err(|_| AppError::Interno)?,
            antes,
            despues: Some(despues),
            motivo: None,
        };
        registrar_del_editor(tx, self.operacion, &evento).await?;
        Ok(())
    }

    /// R22: las fechas que dan los tramos, si cambian. `nuevas` siempre
    /// existe: el tramo nuevo o cambiado ya pasó `revisar_tramo`, así que
    /// tiene sus horarios y están en el calendario. Si faltara, se revierte
    /// todo en vez de conservar fechas que no son las de sus tramos.
    pub async fn fechas(
        &self,
        tx: &mut TransaccionDeUsuario,
        (inicio, fin): (Fecha, Option<Fecha>),
        nuevas: Option<(Fecha, Fecha)>,
    ) -> Result<(), AppError> {
        let nuevas = nuevas.ok_or(AppError::Interno)?;
        if nuevas == (inicio, fin.unwrap_or(inicio)) {
            return Ok(());
        }
        if !db::viajes_del_portal::actualizar_fechas(tx, self.viaje, nuevas).await? {
            return Err(AppError::ConflictoDelPortal);
        }
        let texto = |inicio: Fecha, fin: Option<Fecha>| {
            json!({
                "fecha_inicio": inicio.to_string(),
                "fecha_fin": fin.map(|fin| fin.to_string()),
            })
        };
        self.del_viaje(
            tx,
            "viaje_corregido",
            Some(texto(inicio, fin)),
            texto(nuevas.0, Some(nuevas.1)),
        )
        .await
    }

    /// R21: la ruta del tramo en el catálogo, con su evento si cambió.
    pub async fn ruta(
        &self,
        tx: &mut TransaccionDeUsuario,
        datos: &DatosDeTramo,
    ) -> Result<(), AppError> {
        let cambio = db::viajes_del_portal::registrar_ruta(tx, self.cliente, datos).await?;
        if let Some(cambio) = cambio {
            let evento = EventoDeCatalogo {
                accion: &cambio.accion,
                entidad: "ruta",
                entidad_id: cambio.id,
                cliente_id: self.cliente,
                antes: cambio.antes,
                despues: cambio.despues,
            };
            registrar_en_catalogo(tx, self.operacion, &evento).await?;
        }
        Ok(())
    }

    /// Un tramo nuevo con su despacho, su ruta y sus eventos (R11, R20, R21).
    pub async fn tramo_nuevo(
        &self,
        tx: &mut TransaccionDeUsuario,
        numero: i64,
        datos: &DatosDeTramo,
        folio: &str,
        ahora: SystemTime,
    ) -> Result<(), AppError> {
        let tramo = db::viajes_del_portal::insertar_tramo(tx, self.viaje, numero, datos).await?;
        let guardado: Map<String, Value> = campos(datos)
            .into_iter()
            .filter(|(_, valor)| !valor.is_null())
            .map(|(campo, valor)| (campo.to_owned(), valor))
            .collect();
        self.registrar(
            tx,
            "tramo_creado",
            "tramo",
            tramo,
            Some(numero),
            None,
            Value::Object(guardado),
        )
        .await?;
        let despacho = db::viajes_del_portal::insertar_despacho(tx, tramo, ahora)
            .await
            .map_err(|error| clave_repetida(error, folio))?;
        let fecha = datos.salida_patio.and_then(fecha_local_cdmx);
        self.registrar(
            tx,
            "despacho_creado",
            "despacho",
            despacho,
            Some(numero),
            None,
            json!({ "fecha_programada": fecha.map(|fecha| fecha.to_string()) }),
        )
        .await?;
        self.ruta(tx, datos).await
    }
}
