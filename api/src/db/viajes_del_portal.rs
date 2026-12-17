//! INFRASTRUCTURE: lo que el cliente programa (specs/migracion-portal-cliente,
//! R11, R18–R27).
//!
//! `tracker_app` no escribe viajes, tramos, despachos ni rutas: cada cambio
//! pasa por una función `tracker_prog_*` de la 0015, que comprueba otra vez el
//! rol, el cliente, la fase y el estado, y no tiene por dónde recibir un dato
//! de monitoreo. Quien llama ya validó y tiene los bloqueos de
//! `db/programacion.rs`.

use std::time::SystemTime;

use sqlx::postgres::PgRow;
use sqlx::{FromRow, Row};

use crate::db::formato::segundos;
use crate::db::rutas::CambioDeRuta;
use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::estados::EstadoTramo;
use crate::domain::fechas::Fecha;
use crate::domain::programacion::DatosDeTramo;

/// Un tramo guardado, fuera de la papelera.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TramoGuardado {
    pub id: i64,
    pub numero: i64,
    pub estado: EstadoTramo,
    pub datos: DatosDeTramo,
}

impl FromRow<'_, PgRow> for TramoGuardado {
    fn from_row(fila: &PgRow) -> Result<Self, sqlx::Error> {
        let estado: String = fila.try_get("estado")?;
        Ok(Self {
            id: fila.try_get("id")?,
            numero: fila.try_get("tramo_numero")?,
            estado: EstadoTramo::leer(&estado)
                .ok_or_else(|| sqlx::Error::Decode("estado de tramo desconocido".into()))?,
            datos: DatosDeTramo {
                requiere_regreso: fila.try_get("requiere_regreso_origen")?,
                regreso: fila.try_get("regreso")?,
                ..datos_comunes(fila)?
            },
        })
    }
}

/// Lo que un tramo y su despacho tienen en común: todo menos el regreso.
fn datos_comunes(fila: &PgRow) -> Result<DatosDeTramo, sqlx::Error> {
    Ok(DatosDeTramo {
        ruta: fila.try_get("ruta")?,
        origen: fila.try_get("origen")?,
        lugar_carga: fila.try_get("lugar_carga")?,
        destino: fila.try_get("destino")?,
        instrucciones: fila.try_get("instrucciones")?,
        salida_patio: fila.try_get("salida_patio")?,
        cita_carga: fila.try_get("cita_carga")?,
        salida_carga: fila.try_get("salida_carga")?,
        descarga: fila.try_get("descarga")?,
        requiere_regreso: false,
        regreso: None,
    })
}

/// El despacho vinculado de un tramo. Puede diferir de él: monitoreo y el PHP
/// también lo cambian (R25).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DespachoGuardado {
    pub folio: String,
    /// `AAAA-MM-DD`.
    pub fecha_programada: String,
    /// Sin regreso a origen, que el despacho no tiene.
    pub datos: DatosDeTramo,
}

impl FromRow<'_, PgRow> for DespachoGuardado {
    fn from_row(fila: &PgRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            folio: fila.try_get("folio")?,
            fecha_programada: fila.try_get("fecha_programada")?,
            datos: datos_comunes(fila)?,
        })
    }
}

/// `None` si el despacho no existe, está en la papelera o no es de un cliente
/// del usuario.
pub async fn despacho_guardado(
    tx: &mut TransaccionDeUsuario,
    despacho: i64,
) -> Result<Option<DespachoGuardado>, sqlx::Error> {
    sqlx::query_as(
        "SELECT d.folio, d.fecha_programada::text AS fecha_programada, d.ruta, d.origen, \
                d.lugar_carga, d.destino, d.instrucciones, \
                extract(epoch from d.salida_patio_programada)::bigint AS salida_patio, \
                extract(epoch from d.cita_carga)::bigint AS cita_carga, \
                extract(epoch from d.salida_carga_programada)::bigint AS salida_carga, \
                extract(epoch from d.descarga_programada)::bigint AS descarga \
         FROM despachos d \
         WHERE d.id = $1 AND d.eliminado_at IS NULL \
           AND (tracker_es_monitoreo() OR d.cliente_id = ANY(tracker_clientes_del_usuario()))",
    )
    .bind(despacho)
    .fetch_optional(tx.conexion())
    .await
}

/// Los tramos del viaje fuera de la papelera, por número.
pub async fn tramos_guardados(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
) -> Result<Vec<TramoGuardado>, sqlx::Error> {
    sqlx::query_as(
        "SELECT t.id, t.tramo_numero, t.estado::text AS estado, t.ruta, t.origen, t.lugar_carga, \
                t.destino, t.instrucciones, t.requiere_regreso_origen, \
                extract(epoch from t.salida_patio)::bigint AS salida_patio, \
                extract(epoch from t.cita_carga)::bigint AS cita_carga, \
                extract(epoch from t.salida_carga)::bigint AS salida_carga, \
                extract(epoch from t.descarga_programada)::bigint AS descarga, \
                extract(epoch from t.regreso_origen_programado)::bigint AS regreso \
         FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id \
         WHERE t.viaje_id = $1 AND t.eliminado_at IS NULL \
           AND (tracker_es_monitoreo() OR v.cliente_id = ANY(tracker_clientes_del_usuario())) \
         ORDER BY t.tramo_numero, t.id",
    )
    .bind(viaje)
    .fetch_all(tx.conexion())
    .await
}

/// El mayor número de tramo del viaje, también contando la papelera: un
/// número no se vuelve a usar (R23).
pub async fn ultimo_numero(tx: &mut TransaccionDeUsuario, viaje: i64) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT coalesce(max(t.tramo_numero), 0) FROM viaje_tramos t \
         JOIN viajes v ON v.id = t.viaje_id \
         WHERE t.viaje_id = $1 \
           AND (tracker_es_monitoreo() OR v.cliente_id = ANY(tracker_clientes_del_usuario()))",
    )
    .bind(viaje)
    .fetch_one(tx.conexion())
    .await
}

/// Otro viaje del cliente fuera de la papelera tiene ese folio, sin distinguir
/// mayúsculas, acentos ni espacios a los lados (R19).
pub async fn folio_en_uso(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    folio: &str,
    excepto: Option<i64>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM viajes v \
         WHERE v.cliente_id = $1 AND v.eliminado_at IS NULL AND v.id IS DISTINCT FROM $3 \
           AND btrim(v.folio) COLLATE ci_ai = btrim($2::text))",
    )
    .bind(cliente)
    .bind(folio)
    .bind(excepto)
    .fetch_one(tx.conexion())
    .await
}

pub async fn insertar_viaje(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    unidad: i64,
    folio: &str,
    (inicio, fin): (Fecha, Fecha),
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_prog_insertar_viaje($1, $2, $3, $4::date, $5::date)")
        .bind(cliente)
        .bind(unidad)
        .bind(folio)
        .bind(inicio.to_string())
        .bind(fin.to_string())
        .fetch_one(tx.conexion())
        .await
}

pub async fn insertar_tramo(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    numero: i64,
    datos: &DatosDeTramo,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT tracker_prog_insertar_tramo($1, $2, $3, $4, $5, $6, $7, to_timestamp($8::bigint), \
            to_timestamp($9::bigint), to_timestamp($10::bigint), to_timestamp($11::bigint), $12, \
            to_timestamp($13::bigint))",
    )
    .bind(viaje)
    .bind(numero)
    .bind(&datos.ruta)
    .bind(&datos.origen)
    .bind(&datos.lugar_carga)
    .bind(&datos.destino)
    .bind(&datos.instrucciones)
    .bind(datos.salida_patio)
    .bind(datos.cita_carga)
    .bind(datos.salida_carga)
    .bind(datos.descarga)
    .bind(datos.requiere_regreso)
    .bind(datos.regreso)
    .fetch_one(tx.conexion())
    .await
}

/// Falso si el tramo ya no se puede corregir.
pub async fn actualizar_tramo(
    tx: &mut TransaccionDeUsuario,
    tramo: i64,
    datos: &DatosDeTramo,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT tracker_prog_actualizar_tramo($1, $2, $3, $4, $5, $6, to_timestamp($7::bigint), \
            to_timestamp($8::bigint), to_timestamp($9::bigint), to_timestamp($10::bigint), $11, \
            to_timestamp($12::bigint))",
    )
    .bind(tramo)
    .bind(&datos.ruta)
    .bind(&datos.origen)
    .bind(&datos.lugar_carga)
    .bind(&datos.destino)
    .bind(&datos.instrucciones)
    .bind(datos.salida_patio)
    .bind(datos.cita_carga)
    .bind(datos.salida_carga)
    .bind(datos.descarga)
    .bind(datos.requiere_regreso)
    .bind(datos.regreso)
    .fetch_one(tx.conexion())
    .await
}

pub async fn actualizar_folio(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    folio: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_prog_actualizar_folio($1, $2)")
        .bind(viaje)
        .bind(folio)
        .fetch_one(tx.conexion())
        .await
}

pub async fn actualizar_fechas(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    (inicio, fin): (Fecha, Fecha),
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_prog_actualizar_fechas($1, $2::date, $3::date)")
        .bind(viaje)
        .bind(inicio.to_string())
        .bind(fin.to_string())
        .fetch_one(tx.conexion())
        .await
}

/// El despacho de un tramo recién guardado (R20). Una fila con la misma clave,
/// aunque esté en la papelera, es una violación de única.
pub async fn insertar_despacho(
    tx: &mut TransaccionDeUsuario,
    tramo: i64,
    ahora: SystemTime,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_prog_insertar_despacho($1, to_timestamp($2::float8))")
        .bind(tramo)
        .bind(segundos(ahora))
        .fetch_one(tx.conexion())
        .await
}

/// Lo que una corrección escribe en el despacho de un tramo (R25).
pub struct CambioDeDespacho<'a> {
    /// Las columnas que cambian. Las demás se quedan como están, aunque
    /// `folio` y `datos` traigan otro valor.
    pub cambian: Vec<&'static str>,
    pub folio: &'a str,
    pub datos: &'a DatosDeTramo,
    pub campos_editados: String,
}

/// Va antes de cambiar el tramo o el folio del viaje, mientras el despacho y
/// el tramo siguen vinculados; falso si ya no lo están (R26).
pub async fn actualizar_despacho(
    tx: &mut TransaccionDeUsuario,
    despacho: i64,
    tramo: i64,
    cambio: &CambioDeDespacho<'_>,
    ahora: SystemTime,
) -> Result<bool, sqlx::Error> {
    let datos = cambio.datos;
    sqlx::query_scalar(
        "SELECT tracker_prog_actualizar_despacho($1, $2, $3, $4, $5, $6, $7, $8, $9, \
            to_timestamp($10::bigint), to_timestamp($11::bigint), to_timestamp($12::bigint), \
            to_timestamp($13::bigint), $14, to_timestamp($15::float8))",
    )
    .bind(despacho)
    .bind(tramo)
    .bind(&cambio.cambian)
    .bind(cambio.folio)
    .bind(&datos.ruta)
    .bind(&datos.origen)
    .bind(&datos.lugar_carga)
    .bind(&datos.destino)
    .bind(&datos.instrucciones)
    .bind(datos.salida_patio)
    .bind(datos.cita_carga)
    .bind(datos.salida_carga)
    .bind(datos.descarga)
    .bind(&cambio.campos_editados)
    .bind(segundos(ahora))
    .fetch_one(tx.conexion())
    .await
}

/// La ruta del tramo en el catálogo del cliente (R21). `None` si no cambió.
pub async fn registrar_ruta(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    datos: &DatosDeTramo,
) -> Result<Option<CambioDeRuta>, sqlx::Error> {
    let fila: Option<(i64, String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT id, accion, antes::text, despues::text \
         FROM tracker_prog_registrar_ruta($1, $2, $3, $4, $5, $6)",
    )
    .bind(cliente)
    .bind(&datos.ruta)
    .bind(&datos.origen)
    .bind(&datos.lugar_carga)
    .bind(&datos.destino)
    .bind(&datos.instrucciones)
    .fetch_optional(tx.conexion())
    .await?;
    let Some((id, accion, antes, despues)) = fila else {
        return Ok(None);
    };
    let json = |texto: Option<String>| {
        texto
            .map(|texto| serde_json::from_str(&texto))
            .transpose()
            .map_err(|error| sqlx::Error::Decode(error.into()))
    };
    Ok(Some(CambioDeRuta {
        id,
        accion,
        antes: json(antes)?,
        despues: json(despues)?,
    }))
}
