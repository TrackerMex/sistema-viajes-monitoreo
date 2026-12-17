//! INFRASTRUCTURE: lo que la base sabe de las filas de un libro y las vistas
//! previas guardadas (specs/migracion-importar-informes, R11–R15).
//!
//! Los folios, económicos y nombres se comparan con un hash de `ci_ai`, la
//! intercalación de sus únicas: sin distinguir mayúsculas, acentos ni espacios
//! a los lados.

use std::collections::{BTreeSet, HashMap};

use serde_json::Value;
use sqlx::{FromRow, QueryBuilder, Row};

use crate::db::formato::version;
use crate::db::programacion::{
    bloquear_asesores, bloquear_textos, clave_operador, clave_unidad, ocupados,
};
use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::fechas::Fecha;
use crate::domain::horarios::TramoProgramado;
use crate::domain::importaciones::celdas::Fila;
use crate::domain::importaciones::revision::{
    Clave, ClaveDeDespacho, Contexto, Ocupado, OperadorConocido, TramoConocido, UnidadConocida,
    ViajeConocido,
};
use crate::error::AppError;

fn clave(columna: &str) -> String {
    format!("hashtextextended(btrim({columna}) COLLATE ci_ai, 0)")
}

type Dato = fn(&Fila) -> Option<&String>;

const FOLIO: Dato = |fila| fila.folio.as_ref();
const ECONOMICO: Dato = |fila| fila.economico.as_ref();
const OPERADOR: Dato = |fila| fila.operador.as_ref();

/// Los textos distintos de una columna del libro.
fn textos(filas: &[Fila], dato: Dato) -> Vec<&str> {
    let distintos: BTreeSet<&str> = filas.iter().filter_map(dato).map(String::as_str).collect();
    distintos.into_iter().collect()
}

async fn claves(
    tx: &mut TransaccionDeUsuario,
    textos: &[&str],
) -> Result<HashMap<String, Clave>, sqlx::Error> {
    let mut sql = QueryBuilder::new(format!("SELECT texto, {} FROM unnest(", clave("texto")));
    sql.push_bind(textos);
    sql.push("::text[]) AS texto");
    let pares: Vec<(String, Clave)> = sql.build_query_as().fetch_all(tx.conexion()).await?;
    Ok(pares.into_iter().collect())
}

fn fecha(texto: &str) -> Result<Fecha, AppError> {
    Fecha::desde_texto(texto).ok_or(AppError::Interno)
}

async fn unidades(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    economicos: &[Clave],
) -> Result<Vec<UnidadConocida>, sqlx::Error> {
    let economico = clave("u.economico");
    let mut sql = QueryBuilder::new(format!(
        "SELECT u.id, {economico} AS economico, u.activo, u.placas, u.equipos, u.telefonos, \
                u.operador_id, {} AS version \
         FROM unidades u WHERE u.cliente_id = ",
        version("u")
    ));
    sql.push_bind(cliente);
    sql.push(format!(" AND {economico} = ANY("));
    sql.push_bind(economicos);
    sql.push(") ORDER BY u.activo DESC, u.id");
    sql.build()
        .fetch_all(tx.conexion())
        .await?
        .iter()
        .map(|fila| {
            Ok(UnidadConocida {
                id: fila.try_get("id")?,
                economico: fila.try_get("economico")?,
                activo: fila.try_get("activo")?,
                placas: fila.try_get("placas")?,
                equipos: fila.try_get("equipos")?,
                telefonos: fila.try_get("telefonos")?,
                operador_id: fila.try_get("operador_id")?,
                version: fila.try_get("version")?,
            })
        })
        .collect()
}

/// Los que se llaman como en el libro y los asignados a sus unidades.
async fn operadores(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    nombres: &[Clave],
    asignados: &[i64],
) -> Result<Vec<OperadorConocido>, sqlx::Error> {
    let nombre = clave("o.nombre");
    let mut sql = QueryBuilder::new(format!(
        "SELECT o.id, {nombre} AS nombre, o.activo, o.telefonos, {} AS version \
         FROM operadores o WHERE o.cliente_id = ",
        version("o")
    ));
    sql.push_bind(cliente);
    sql.push(format!(" AND ({nombre} = ANY("));
    sql.push_bind(nombres);
    sql.push(") OR o.id = ANY(");
    sql.push_bind(asignados);
    sql.push(")) ORDER BY o.id");
    sql.build()
        .fetch_all(tx.conexion())
        .await?
        .iter()
        .map(|fila| {
            Ok(OperadorConocido {
                id: fila.try_get("id")?,
                nombre: fila.try_get("nombre")?,
                activo: fila.try_get("activo")?,
                telefonos: fila.try_get("telefonos")?,
                version: fila.try_get("version")?,
            })
        })
        .collect()
}

/// Los viajes del cliente con esos folios, también los de la papelera.
async fn viajes(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    folios: &[Clave],
) -> Result<Vec<ViajeConocido>, AppError> {
    let folio = clave("v.folio");
    let mut sql = QueryBuilder::new(format!(
        "SELECT v.id, {folio} AS folio, v.unidad_id, v.fecha_inicio::text AS inicio, \
                v.fecha_fin::text AS fin, v.estado = 'planificado' AS planificado, \
                v.eliminado_at IS NOT NULL AS en_papelera, {} AS version \
         FROM viajes v WHERE v.cliente_id = ",
        version("v")
    ));
    sql.push_bind(cliente);
    sql.push(format!(" AND {folio} = ANY("));
    sql.push_bind(folios);
    sql.push(") ORDER BY v.id");
    let mut viajes = Vec::new();
    for fila in sql.build().fetch_all(tx.conexion()).await? {
        let fin: Option<String> = fila.try_get("fin")?;
        viajes.push(ViajeConocido {
            id: fila.try_get("id")?,
            folio: fila.try_get("folio")?,
            unidad_id: fila.try_get("unidad_id")?,
            fecha_inicio: fecha(fila.try_get("inicio")?)?,
            fecha_fin: fin.as_deref().map(fecha).transpose()?,
            planificado: fila.try_get("planificado")?,
            en_papelera: fila.try_get("en_papelera")?,
            version: fila.try_get("version")?,
            tramos: Vec::new(),
        });
    }
    let ids: Vec<i64> = viajes.iter().map(|viaje| viaje.id).collect();
    let tramos = sqlx::query(
        "SELECT t.id, t.viaje_id, t.tramo_numero, t.eliminado_at IS NOT NULL AS en_papelera, \
                t.estado = 'cancelado' AS cancelado, \
                extract(epoch from t.salida_patio)::bigint AS salida_patio, \
                extract(epoch from t.cita_carga)::bigint AS cita_carga, \
                extract(epoch from t.salida_carga)::bigint AS salida_carga, \
                extract(epoch from t.descarga_programada)::bigint AS descarga, \
                extract(epoch from t.regreso_origen_programado)::bigint AS regreso \
         FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id \
         WHERE t.viaje_id = ANY($1) AND v.cliente_id = $2 \
         ORDER BY t.viaje_id, t.tramo_numero, t.id",
    )
    .bind(&ids)
    .bind(cliente)
    .fetch_all(tx.conexion())
    .await?;
    for fila in tramos {
        let de: i64 = fila.try_get("viaje_id")?;
        let Ok(posicion) = ids.binary_search(&de) else {
            continue;
        };
        viajes[posicion].tramos.push(TramoConocido {
            id: fila.try_get("id")?,
            en_papelera: fila.try_get("en_papelera")?,
            programado: TramoProgramado {
                numero: fila.try_get("tramo_numero")?,
                cancelado: fila.try_get("cancelado")?,
                salida_patio: fila.try_get("salida_patio")?,
                cita_carga: fila.try_get("cita_carga")?,
                salida_carga: fila.try_get("salida_carga")?,
                descarga: fila.try_get("descarga")?,
                regreso: fila.try_get("regreso")?,
            },
        });
    }
    Ok(viajes)
}

async fn despachos(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    unidades: &[i64],
    folios: &[Clave],
) -> Result<HashMap<ClaveDeDespacho, bool>, AppError> {
    let folio = clave("d.folio");
    let mut sql = QueryBuilder::new(format!(
        "SELECT d.unidad_id, {folio}, d.fecha_programada::text, d.tramo_numero, \
                d.eliminado_at IS NOT NULL \
         FROM despachos d WHERE d.cliente_id = "
    ));
    sql.push_bind(cliente);
    sql.push(" AND d.unidad_id = ANY(");
    sql.push_bind(unidades);
    sql.push(format!(") AND {folio} = ANY("));
    sql.push_bind(folios);
    sql.push(")");
    let filas: Vec<(i64, Clave, String, i64, bool)> =
        sql.build_query_as().fetch_all(tx.conexion()).await?;
    filas
        .into_iter()
        .map(|(unidad_id, folio, dia, tramo, en_papelera)| {
            let clave = ClaveDeDespacho {
                unidad_id,
                folio,
                fecha: fecha(&dia)?,
                tramo,
            };
            Ok((clave, en_papelera))
        })
        .collect()
}

/// Lo que hace falta para revisar las filas, leído en bloque. Todo lleva el
/// cliente elegido, además de la RLS del admin.
pub async fn contexto(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    filas: &[Fila],
    hoy: Fecha,
) -> Result<Contexto, AppError> {
    let por_columna = [FOLIO, ECONOMICO, OPERADOR].map(|dato| textos(filas, dato));
    let claves = claves(tx, &por_columna.concat()).await?;
    let [folios, economicos, nombres] = por_columna.map(|textos| -> Vec<Clave> {
        textos
            .iter()
            .filter_map(|t| claves.get(*t))
            .copied()
            .collect()
    });
    let unidades = unidades(tx, cliente, &economicos).await?;
    let asignados: Vec<i64> = unidades.iter().filter_map(|u| u.operador_id).collect();
    let operadores = operadores(tx, cliente, &nombres, &asignados).await?;
    let viajes = viajes(tx, cliente, &folios).await?;
    let ids_de_unidades: Vec<i64> = unidades.iter().map(|u| u.id).collect();
    let ids_de_operadores: Vec<i64> = operadores.iter().map(|o| o.id).collect();
    let despachos = despachos(tx, cliente, &ids_de_unidades, &folios).await?;
    let ocupados = ocupados(tx, &ids_de_unidades, &ids_de_operadores, None)
        .await?
        .into_iter()
        .map(|viaje| Ocupado {
            viaje_id: viaje.viaje_id,
            unidad_id: viaje.unidad_id,
            operador_id: viaje.operador_id,
            ocupacion: viaje.ocupacion,
        })
        .collect();
    Ok(Contexto {
        hoy,
        claves,
        unidades,
        operadores,
        viajes,
        despachos,
        ocupados,
    })
}

/// Los ids que se bloquean, en el orden de `db/programacion.rs`.
fn recursos(contexto: &Contexto) -> [Vec<String>; 4] {
    let ordenados = |ids: BTreeSet<i64>, clave: fn(i64) -> String| -> Vec<String> {
        ids.into_iter().map(clave).collect()
    };
    let tramos = contexto.viajes.iter().flat_map(|v| &v.tramos);
    [
        ordenados(
            contexto.unidades.iter().map(|u| u.id).collect(),
            clave_unidad,
        ),
        ordenados(
            contexto.operadores.iter().map(|o| o.id).collect(),
            clave_operador,
        ),
        ordenados(contexto.viajes.iter().map(|v| v.id).collect(), |id| {
            format!("viaje:{id}")
        }),
        ordenados(tramos.map(|t| t.id).collect(), |id| format!("tramo:{id}")),
    ]
}

/// Toma los bloqueos de los demás escritores (13, design §5): económicos,
/// unidades, operadores, folios, viajes y tramos; y relee. Los despachos que ya
/// existen no se tocan: un alta con su misma clave choca con la única.
///
/// `Conflicto` si, mientras esperaba, cambió lo que había que bloquear: quien
/// llama revierte y repite con otra transacción.
pub async fn contexto_bloqueado(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    filas: &[Fila],
    hoy: Fecha,
) -> Result<Contexto, AppError> {
    let previo = recursos(&contexto(tx, cliente, filas, hoy).await?);
    let [unidades, operadores, viajes, tramos] = &previo;
    bloquear_textos(tx, "economico", cliente, &textos(filas, ECONOMICO)).await?;
    bloquear_asesores(tx, unidades).await?;
    bloquear_asesores(tx, operadores).await?;
    bloquear_textos(tx, "folio", cliente, &textos(filas, FOLIO)).await?;
    bloquear_asesores(tx, viajes).await?;
    bloquear_asesores(tx, tramos).await?;
    let vigente = contexto(tx, cliente, filas, hoy).await?;
    if recursos(&vigente) == previo {
        Ok(vigente)
    } else {
        Err(AppError::Conflicto)
    }
}

/// La versión vigente de una plantilla activa del cliente.
pub async fn version_de_plantilla(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    plantilla: i64,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT encode(sha256(record_send(p)), 'hex') FROM import_plantillas_excel p \
         WHERE p.id = $1 AND p.cliente_id = $2 AND p.activo",
    )
    .bind(plantilla)
    .bind(cliente)
    .fetch_optional(tx.conexion())
    .await
}

/// Lo que se guarda de una vista previa: conteos, huellas y diagnósticos,
/// nunca el nombre del archivo ni sus valores (R14).
pub struct VistaNueva<'a> {
    pub cliente_id: i64,
    pub plantilla: Option<(i64, &'a str)>,
    pub hoja: &'a str,
    pub seleccionadas: i64,
    pub nuevas: i64,
    pub omitidas: i64,
    pub con_errores: i64,
    pub avisos: i64,
    pub huella_archivo: &'a str,
    pub huella_seleccion: &'a str,
    pub huella_resultado: &'a str,
    pub version: &'a str,
    /// En el orden en que se muestran.
    pub diagnosticos: &'a Value,
}

pub async fn guardar_vista(
    tx: &mut TransaccionDeUsuario,
    vista: &VistaNueva<'_>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT tracker_imp_guardar_vista($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, \
            $14::text::jsonb)",
    )
    .bind(vista.cliente_id)
    .bind(vista.plantilla.map(|(id, _)| id))
    .bind(vista.plantilla.map(|(_, version)| version))
    .bind(vista.hoja)
    .bind(vista.seleccionadas)
    .bind(vista.nuevas)
    .bind(vista.omitidas)
    .bind(vista.con_errores)
    .bind(vista.avisos)
    .bind(vista.huella_archivo)
    .bind(vista.huella_seleccion)
    .bind(vista.huella_resultado)
    .bind(vista.version)
    .bind(vista.diagnosticos.to_string())
    .fetch_one(tx.conexion())
    .await
}

#[derive(Debug, Clone, FromRow)]
pub struct VistaGuardada {
    pub cliente_id: i64,
    pub version: String,
    pub huella_archivo: String,
    pub huella_seleccion: String,
    pub huella_resultado: String,
    pub nuevas: i64,
    pub con_errores: i64,
    /// Ya se importó: una vista previa se confirma una sola vez.
    pub confirmada: bool,
}

/// Una vista previa propia. `None` si no existe, es de otra persona (la deja
/// fuera la RLS) o es un lote ya importado.
pub async fn vista(
    tx: &mut TransaccionDeUsuario,
    lote: i64,
) -> Result<Option<VistaGuardada>, sqlx::Error> {
    sqlx::query_as(
        "SELECT l.cliente_id, l.version, l.huella_archivo, l.huella_seleccion, \
                l.huella_resultado, p.filas_validas - p.filas_duplicadas AS nuevas, \
                p.filas_error AS con_errores, \
                EXISTS (SELECT FROM importacion_lotes c WHERE c.vista_id = l.lote_id) AS confirmada \
         FROM importacion_lotes l JOIN import_lotes p ON p.id = l.lote_id \
         WHERE l.lote_id = $1 AND l.vista_id IS NULL",
    )
    .bind(lote)
    .fetch_optional(tx.conexion())
    .await
}
