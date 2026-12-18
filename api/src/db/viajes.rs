//! INFRASTRUCTURE: lectura de viajes, tramos e incidencias
//! (specs/migracion-lectura-viajes, R5–R13 y R15).
//!
//! La visibilidad, la regla del retraso y el orden de salida se escriben una
//! sola vez, como fragmentos SQL de este archivo, y los usan el listado, el
//! detalle y los KPI (las reglas, en `domain/viajes.rs`). Toda consulta de
//! viajes empieza con `WITH reloj AS (SELECT to_timestamp($1::float8) AS
//! ahora)` y lo cruza como `r`: «ahora» es el reloj de la API, nunca
//! `now()`. Los parámetros siempre van con `push_bind`; lo que se concatena
//! son fragmentos fijos de este archivo.

use sqlx::{FromRow, Postgres, QueryBuilder};

use crate::db::formato::{fecha, instante, patron_que_contiene};
use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::viajes::{ConsultaDeViajes, FiltroDeCliente, FiltrosDeViajes, OrdenViajes};

/// Como mucho estas filas en las facetas de unidades (R11).
const MAXIMO_DE_FACETAS: i64 = 2_000;

/// Un viaje con sus agregados (R5).
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct FilaViaje {
    pub id: i64,
    pub folio: String,
    pub cliente_id: i64,
    pub cliente_nombre: String,
    pub unidad_id: i64,
    pub economico: String,
    pub placas: Option<String>,
    pub operador: Option<String>,
    pub telefonos: Option<String>,
    pub equipos: Option<String>,
    pub fecha_inicio: String,
    pub fecha_fin: Option<String>,
    pub es_multi_dia: bool,
    pub estado: String,
    pub notas: Option<String>,
    pub total_tramos: i64,
    pub tramos_completados: i64,
    pub primera_salida: Option<String>,
    pub ultima_descarga: Option<String>,
    pub con_retraso: bool,
    pub con_incidencias: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Un tramo con su despacho y su uso en el catálogo de tramos (R12).
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct FilaTramo {
    pub id: i64,
    pub viaje_id: i64,
    pub tramo_numero: i64,
    pub despacho_id: Option<i64>,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
    pub ruta: Option<String>,
    pub instrucciones: Option<String>,
    pub operador_monitoreo: Option<String>,
    pub gps_estado: Option<String>,
    pub gps_timestamp: Option<String>,
    pub salida_patio: Option<String>,
    pub salida_patio_real: Option<String>,
    pub cita_carga: Option<String>,
    pub cita_carga_real: Option<String>,
    pub salida_carga: Option<String>,
    pub salida_carga_real: Option<String>,
    pub descarga_programada: Option<String>,
    pub descarga_real: Option<String>,
    pub vacio_real: Option<String>,
    pub requiere_regreso_origen: bool,
    pub regreso_origen_programado: Option<String>,
    pub regreso_origen_real: Option<String>,
    pub estado: String,
    pub con_retraso: bool,
    pub veces_usada: i64,
    pub es_favorito: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Una incidencia de un tramo (R12).
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct FilaIncidencia {
    pub estado: String,
    pub importada: bool,
    pub version: String,
    pub id: i64,
    pub tramo_id: i64,
    pub tipo: String,
    pub severidad: String,
    pub fecha: String,
    pub direccion: Option<String>,
    pub notas: Option<String>,
    pub created_at: String,
}

/// Conteos de R11 sobre todos los viajes que cumplen los filtros.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, FromRow)]
pub struct Resumen {
    pub total: i64,
    pub planificados: i64,
    pub en_curso: i64,
    pub completados: i64,
    pub cancelados: i64,
    pub activos: i64,
    pub en_curso_con_retraso: i64,
    pub completados_con_retraso: i64,
    pub activos_con_incidencias: i64,
}

/// Una fila de `facetas.unidades` (R11).
#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct FacetaUnidad {
    pub unidad_id: i64,
    pub economico: String,
    pub cliente_nombre: String,
    pub viajes: i64,
}

/// Lo que los KPI suman al resumen (R15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, FromRow)]
pub struct ConteosDelDia {
    pub tramos_en_curso: i64,
    pub incidencias: i64,
    pub alta: i64,
    pub media: i64,
    pub baja: i64,
}

// ── Fragmentos ──────────────────────────────────────────────────────────

/// Tramo `t` visible del viaje `v` (Términos, «Tramo visible»).
pub(crate) fn tramo_visible(t: &str, con_cancelados: bool) -> String {
    let estado = if con_cancelados {
        String::new()
    } else {
        format!(" AND {t}.estado <> 'cancelado'")
    };
    format!("{t}.viaje_id = v.id AND {t}.eliminado_at IS NULL{estado}")
}

/// Tramo `t` con retraso (R10): no `cancelado` y con un programado cuyo real
/// (o «ahora», `r.ahora`, si falta) es posterior. Nunca NULL.
fn tramo_con_retraso(t: &str) -> String {
    format!(
        "({t}.estado <> 'cancelado' AND ( \
            ({t}.estado IN ('pendiente', 'en_curso') AND {t}.salida_patio IS NOT NULL \
              AND COALESCE({t}.salida_patio_real, r.ahora) > {t}.salida_patio) \
         OR ({t}.estado = 'en_curso' AND {t}.cita_carga IS NOT NULL \
              AND COALESCE({t}.cita_carga_real, r.ahora) > {t}.cita_carga) \
         OR ({t}.descarga_programada IS NOT NULL \
              AND COALESCE({t}.descarga_real, r.ahora) > {t}.descarga_programada) \
         OR ({t}.requiere_regreso_origen AND {t}.regreso_origen_programado IS NOT NULL \
              AND COALESCE({t}.regreso_origen_real, r.ahora) > {t}.regreso_origen_programado)))"
    )
}

/// Viaje `v` con retraso (R10).
pub(crate) fn viaje_con_retraso(con_cancelados: bool) -> String {
    format!(
        "(v.estado <> 'cancelado' AND EXISTS (SELECT 1 FROM viaje_tramos tr WHERE {} AND {}))",
        tramo_visible("tr", con_cancelados),
        tramo_con_retraso("tr")
    )
}

/// Incidencias de `v` en sus tramos visibles: `FROM … WHERE …` sin el SELECT.
fn de_incidencias_visibles(con_cancelados: bool) -> String {
    format!(
        "FROM viaje_incidencias vi JOIN viaje_tramos ti ON ti.id = vi.tramo_id \
         LEFT JOIN estados_incidencia e ON e.origen = 'viaje' AND e.incidencia_id = vi.id \
         WHERE vi.viaje_id = v.id AND e.anulada IS NOT TRUE AND {}",
        tramo_visible("ti", con_cancelados)
    )
}

/// Viaje `v` con incidencias (R10).
fn viaje_con_incidencias(con_cancelados: bool) -> String {
    format!(
        "EXISTS (SELECT 1 {})",
        de_incidencias_visibles(con_cancelados)
    )
}

/// Cuántas incidencias tiene `v` en sus tramos visibles (orden de R8).
fn incidencias_del_viaje(con_cancelados: bool) -> String {
    format!(
        "(SELECT count(*) {})",
        de_incidencias_visibles(con_cancelados)
    )
}

/// Orden de salida de `v` (R8).
fn orden_de_salida(con_cancelados: bool) -> String {
    format!(
        "COALESCE((SELECT min(ts.salida_patio) FROM viaje_tramos ts WHERE {}), v.created_at)",
        tramo_visible("ts", con_cancelados)
    )
}

/// Parte de la firma del catálogo de tramos (R12): como `mb_strtolower(trim(x))`
/// del PHP. `lower` con ICU baja también las letras no ASCII.
fn parte_de_firma(columna: &str) -> String {
    format!(r#"lower(btrim(COALESCE({columna}, ''), E' \t\n\r\x0B') COLLATE "und-x-icu")"#)
}

/// Firma `origen|lugar_carga|destino` del tramo `t`, o NULL sin ninguno.
pub(super) fn firma(t: &str) -> String {
    format!(
        "NULLIF({} || '|' || {} || '|' || {}, '||')",
        parte_de_firma(&format!("{t}.origen")),
        parte_de_firma(&format!("{t}.lugar_carga")),
        parte_de_firma(&format!("{t}.destino"))
    )
}

/// Una consulta que empieza con el reloj: `$1` es «ahora».
pub(super) fn con_reloj(ahora: f64) -> QueryBuilder<Postgres> {
    let mut consulta = QueryBuilder::new("WITH reloj AS (SELECT to_timestamp(");
    consulta.push_bind(ahora);
    consulta.push("::float8) AS ahora) ");
    consulta
}

/// La unidad solo se asocia si es del mismo cliente que el viaje (E2): un
/// viaje con una unidad de otro cliente no tiene unidad, así que no es
/// visible (R6).
pub(super) const DESDE_VIAJES: &str = " FROM viajes v CROSS JOIN reloj r \
    JOIN clientes c ON c.id = v.cliente_id \
    JOIN unidades u ON u.id = v.unidad_id AND u.cliente_id = v.cliente_id ";

/// `WHERE` de los viajes visibles (R6) que cumplen los filtros (R7) y son de
/// los clientes de `clientes` (R19). Las facetas lo piden `sin_unidad`.
pub(super) fn filtrar(
    consulta: &mut QueryBuilder<Postgres>,
    filtros: &FiltrosDeViajes,
    clientes: &FiltroDeCliente,
    sin_unidad: bool,
) {
    let cancelados = filtros.con_tramos_cancelados();
    consulta.push(format!(
        " WHERE v.eliminado_at IS NULL AND c.activo AND u.activo \
          AND (EXISTS (SELECT 1 FROM viaje_tramos tv WHERE {})",
        tramo_visible("tv", cancelados)
    ));
    if filtros.incluir_cancelados {
        consulta.push(" OR v.estado = 'cancelado'");
    }
    consulta.push(")");
    de_los_clientes(consulta, clientes);
    if let (Some(unidad), false) = (filtros.unidad, sin_unidad) {
        consulta.push(" AND v.unidad_id = ");
        consulta.push_bind(unidad);
    }
    if let Some(desde) = filtros.desde {
        consulta.push(" AND (v.fecha_fin >= ");
        consulta.push_bind(desde.to_string());
        consulta.push("::date OR (v.fecha_fin IS NULL AND v.fecha_inicio >= ");
        consulta.push_bind(desde.to_string());
        consulta.push("::date))");
    }
    if let Some(hasta) = filtros.hasta {
        consulta.push(" AND v.fecha_inicio <= ");
        consulta.push_bind(hasta.to_string());
        consulta.push("::date");
    }
    if let Some(estado) = filtros.estado {
        consulta.push(" AND v.estado = ");
        consulta.push_bind(estado.como_texto());
        consulta.push("::viajes_estado");
    }
    if let Some(texto) = &filtros.q {
        let patron = patron_que_contiene(texto);
        let como = |consulta: &mut QueryBuilder<Postgres>, columnas: &[&str]| {
            for (posicion, columna) in columnas.iter().enumerate() {
                if posicion > 0 {
                    consulta.push(" OR ");
                }
                consulta.push(format!("{columna} COLLATE ci_ai LIKE "));
                consulta.push_bind(patron.clone());
                consulta.push(r" ESCAPE '\'");
            }
        };
        consulta.push(" AND (");
        como(
            consulta,
            &[
                "v.folio",
                "u.economico",
                "u.placas",
                "u.operador",
                "c.nombre",
            ],
        );
        consulta.push(format!(
            " OR EXISTS (SELECT 1 FROM viaje_tramos tq WHERE {} AND (",
            tramo_visible("tq", cancelados)
        ));
        como(
            consulta,
            &[
                "tq.ruta",
                "tq.origen",
                "tq.lugar_carga",
                "tq.destino",
                "tq.instrucciones",
            ],
        );
        consulta.push(")))");
    }
    if let Some(monitorista) = &filtros.monitorista {
        consulta.push(format!(
            " AND EXISTS (SELECT 1 FROM viaje_tramos tm WHERE {} \
              AND lower(btrim(tm.operador_monitoreo)) = lower(",
            tramo_visible("tm", cancelados)
        ));
        consulta.push_bind(monitorista.clone());
        consulta.push("))");
    }
    if filtros.solo_activos {
        consulta.push(" AND v.estado IN ('planificado', 'en_curso')");
    }
    if filtros.con_incidencias {
        consulta.push(" AND ");
        consulta.push(viaje_con_incidencias(cancelados));
    }
    if filtros.con_retraso {
        consulta.push(" AND ");
        consulta.push(viaje_con_retraso(cancelados));
    }
    // Motor de reglas (R16): en riesgo = no cancelado, con alerta activa y
    // sin retraso ya producido (el retraso ocurrido gana a la predicción).
    if let Some(en_riesgo) = filtros.en_riesgo {
        let activas = "EXISTS (SELECT 1 FROM alertas a \
                        WHERE a.viaje_id = v.id AND a.estado = 'activa')";
        if en_riesgo {
            consulta.push(format!(
                " AND v.estado <> 'cancelado' AND {activas} AND NOT {}",
                viaje_con_retraso(cancelados)
            ));
        } else {
            consulta.push(format!(
                " AND NOT (v.estado <> 'cancelado' AND {activas} AND NOT {})",
                viaje_con_retraso(cancelados)
            ));
        }
    }
}

/// ` AND v.cliente_id = ANY(…)` con `Clientes`: la barrera explícita de cada
/// consulta (R19), también en las cargas por id.
fn de_los_clientes(consulta: &mut QueryBuilder<Postgres>, clientes: &FiltroDeCliente) {
    de_los_clientes_en(consulta, "v", clientes);
}

/// Como [`de_los_clientes`], sobre la tabla `alias`.
pub(super) fn de_los_clientes_en(
    consulta: &mut QueryBuilder<Postgres>,
    alias: &str,
    clientes: &FiltroDeCliente,
) {
    if let FiltroDeCliente::Clientes(ids) = clientes {
        consulta.push(format!(" AND {alias}.cliente_id = ANY("));
        consulta.push_bind(ids.clone());
        consulta.push(")");
    }
}

// ── Listado ─────────────────────────────────────────────────────────────

/// Fase 1: los ids de la página, en el orden de R8 (R9).
pub async fn ids_de_pagina(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    consulta: &ConsultaDeViajes,
    clientes: &FiltroDeCliente,
) -> Result<Vec<i64>, sqlx::Error> {
    let cancelados = consulta.filtros.con_tramos_cancelados();
    let mut sql = con_reloj(ahora);
    sql.push("SELECT v.id");
    if consulta.orden != OrdenViajes::Reciente {
        sql.push(format!(
            ", {} AS orden_salida, {} AS orden_retraso, {} AS orden_incidencias",
            orden_de_salida(cancelados),
            viaje_con_retraso(cancelados),
            incidencias_del_viaje(cancelados)
        ));
    }
    sql.push(DESDE_VIAJES);
    filtrar(&mut sql, &consulta.filtros, clientes, false);
    sql.push(" ORDER BY ");
    sql.push(match consulta.orden {
        OrdenViajes::Reciente => "v.fecha_inicio DESC, v.created_at DESC, v.id DESC",
        OrdenViajes::SalidaAsc => {
            "orden_salida ASC, orden_retraso DESC, orden_incidencias DESC, \
             v.created_at ASC, v.id ASC"
        }
        OrdenViajes::SalidaDesc => {
            "orden_salida DESC, orden_retraso DESC, orden_incidencias DESC, v.id DESC"
        }
        OrdenViajes::Estado => {
            "CASE v.estado WHEN 'en_curso' THEN 0 WHEN 'planificado' THEN 1 \
             WHEN 'completado' THEN 2 ELSE 3 END, orden_salida DESC, v.id DESC"
        }
        OrdenViajes::Incidencias => {
            "orden_incidencias DESC, orden_retraso DESC, orden_salida DESC, v.id DESC"
        }
    });
    sql.push(" LIMIT ");
    sql.push_bind(consulta.paginacion.limite);
    sql.push(" OFFSET ");
    sql.push_bind(consulta.paginacion.desplazamiento());
    sql.build_query_scalar::<i64>()
        .fetch_all(tx.conexion())
        .await
}

/// Cuántos viajes cumplen los filtros, en todas las páginas (R9).
pub async fn total(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    filtros: &FiltrosDeViajes,
    clientes: &FiltroDeCliente,
) -> Result<i64, sqlx::Error> {
    let mut sql = con_reloj(ahora);
    sql.push("SELECT count(*)");
    sql.push(DESDE_VIAJES);
    filtrar(&mut sql, filtros, clientes, false);
    sql.build_query_scalar::<i64>()
        .fetch_one(tx.conexion())
        .await
}

/// El resumen de R11 (y de los KPI, R15).
pub async fn resumen(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    filtros: &FiltrosDeViajes,
    clientes: &FiltroDeCliente,
) -> Result<Resumen, sqlx::Error> {
    let cancelados = filtros.con_tramos_cancelados();
    let retraso = viaje_con_retraso(cancelados);
    let mut sql = con_reloj(ahora);
    sql.push(format!(
        "SELECT count(*) AS total, \
           count(*) FILTER (WHERE v.estado = 'planificado') AS planificados, \
           count(*) FILTER (WHERE v.estado = 'en_curso') AS en_curso, \
           count(*) FILTER (WHERE v.estado = 'completado') AS completados, \
           count(*) FILTER (WHERE v.estado = 'cancelado') AS cancelados, \
           count(*) FILTER (WHERE v.estado IN ('planificado', 'en_curso')) AS activos, \
           count(*) FILTER (WHERE v.estado = 'en_curso' AND {retraso}) AS en_curso_con_retraso, \
           count(*) FILTER (WHERE v.estado = 'completado' AND {retraso}) \
             AS completados_con_retraso, \
           count(*) FILTER (WHERE v.estado IN ('planificado', 'en_curso') AND {}) \
             AS activos_con_incidencias",
        viaje_con_incidencias(cancelados)
    ));
    sql.push(DESDE_VIAJES);
    filtrar(&mut sql, filtros, clientes, false);
    sql.build_query_as::<Resumen>()
        .fetch_one(tx.conexion())
        .await
}

/// `facetas.unidades` de R11: con todos los filtros menos `unidad`.
pub async fn facetas_de_unidades(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    filtros: &FiltrosDeViajes,
    clientes: &FiltroDeCliente,
) -> Result<Vec<FacetaUnidad>, sqlx::Error> {
    let mut sql = con_reloj(ahora);
    sql.push(
        "SELECT u.id AS unidad_id, u.economico, c.nombre AS cliente_nombre, \
         count(*) AS viajes",
    );
    sql.push(DESDE_VIAJES);
    filtrar(&mut sql, filtros, clientes, true);
    sql.push(" GROUP BY u.id, u.economico, c.nombre ORDER BY u.economico, c.nombre, u.id LIMIT ");
    sql.push_bind(MAXIMO_DE_FACETAS);
    sql.build_query_as::<FacetaUnidad>()
        .fetch_all(tx.conexion())
        .await
}

/// Fase 2: los viajes de `ids` con sus agregados, sin orden. Los agregados
/// (`total_tramos`, `tramos_completados`, `primera_salida`,
/// `ultima_descarga`) cuentan los tramos `cancelado` solo con
/// `agregados_con_cancelados`; `con_retraso` y `con_incidencias`, con
/// `con_cancelados`.
pub async fn viajes_por_id(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    ids: &[i64],
    agregados_con_cancelados: bool,
    con_cancelados: bool,
    clientes: &FiltroDeCliente,
) -> Result<Vec<FilaViaje>, sqlx::Error> {
    let mut sql = con_reloj(ahora);
    sql.push(format!(
        "SELECT v.id, v.folio, v.cliente_id, c.nombre AS cliente_nombre, v.unidad_id, \
           u.economico, u.placas, u.operador, u.telefonos, u.equipos, \
           {} AS fecha_inicio, {} AS fecha_fin, \
           (v.fecha_fin IS NOT NULL AND v.fecha_fin <> v.fecha_inicio) AS es_multi_dia, \
           v.estado::text AS estado, v.notas, \
           t.total_tramos, t.tramos_completados, \
           {} AS primera_salida, {} AS ultima_descarga, \
           {} AS con_retraso, {} AS con_incidencias, \
           {} AS created_at, {} AS updated_at",
        fecha("v.fecha_inicio"),
        fecha("v.fecha_fin"),
        instante("t.primera_salida"),
        instante("t.ultima_descarga"),
        viaje_con_retraso(con_cancelados),
        viaje_con_incidencias(con_cancelados),
        instante("v.created_at"),
        instante("v.updated_at"),
    ));
    sql.push(DESDE_VIAJES);
    sql.push(format!(
        "CROSS JOIN LATERAL (SELECT count(*) AS total_tramos, \
           count(*) FILTER (WHERE vt.estado = 'completado') AS tramos_completados, \
           min(vt.salida_patio) AS primera_salida, \
           max(vt.descarga_programada) AS ultima_descarga \
           FROM viaje_tramos vt WHERE {}) t ",
        tramo_visible("vt", agregados_con_cancelados)
    ));
    // El detalle no pasa por ids_de_pagina. Resolver la visibilidad y los
    // datos en la misma consulta evita una ida adicional a PostgreSQL.
    let filtros = FiltrosDeViajes {
        incluir_cancelados: con_cancelados,
        ..FiltrosDeViajes::default()
    };
    filtrar(&mut sql, &filtros, clientes, false);
    sql.push(" AND v.id = ANY(");
    sql.push_bind(ids.to_vec());
    sql.push(")");
    sql.build_query_as::<FilaViaje>()
        .fetch_all(tx.conexion())
        .await
}

/// Fase 3: los tramos visibles de los viajes de `viajes`, por viaje y
/// `tramo_numero`, con `despacho_id` y el catálogo de tramos (R12).
pub async fn tramos_de(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    viajes: &[i64],
    con_cancelados: bool,
    clientes: &FiltroDeCliente,
) -> Result<Vec<FilaTramo>, sqlx::Error> {
    let mut sql = con_reloj(ahora);
    sql.push(format!(
        "SELECT vt.id, vt.viaje_id, vt.tramo_numero, d.id AS despacho_id, \
           vt.origen, vt.lugar_carga, vt.destino, vt.ruta, vt.instrucciones, \
           vt.operador_monitoreo, vt.gps_estado, {} AS gps_timestamp, \
           {} AS salida_patio, {} AS salida_patio_real, \
           {} AS cita_carga, {} AS cita_carga_real, \
           {} AS salida_carga, {} AS salida_carga_real, \
           {} AS descarga_programada, {} AS descarga_real, {} AS vacio_real, \
           vt.requiere_regreso_origen, \
           {} AS regreso_origen_programado, {} AS regreso_origen_real, \
           vt.estado::text AS estado, {} AS con_retraso, \
           COALESCE(tc.veces_usada, 0) AS veces_usada, \
           COALESCE(tc.es_favorito, false) AS es_favorito, \
           {} AS created_at, {} AS updated_at \
         FROM viaje_tramos vt CROSS JOIN reloj r \
         JOIN viajes v ON v.id = vt.viaje_id \
         LEFT JOIN despachos d ON d.cliente_id = v.cliente_id \
           AND d.unidad_id = v.unidad_id AND d.folio = v.folio \
           AND d.tramo_numero = vt.tramo_numero \
           AND d.fecha_programada = COALESCE( \
             (vt.salida_patio AT TIME ZONE 'America/Mexico_City')::date, v.fecha_inicio) \
         LEFT JOIN LATERAL (SELECT tc.veces_usada, tc.es_favorito FROM tramos_catalogo tc \
           WHERE tc.cliente_id = v.cliente_id AND tc.activo AND tc.firma_ruta = {} \
           ORDER BY tc.id LIMIT 1) tc ON true \
         WHERE {} AND vt.viaje_id = ANY(",
        instante("vt.gps_timestamp"),
        instante("vt.salida_patio"),
        instante("vt.salida_patio_real"),
        instante("vt.cita_carga"),
        instante("vt.cita_carga_real"),
        instante("vt.salida_carga"),
        instante("vt.salida_carga_real"),
        instante("vt.descarga_programada"),
        instante("vt.descarga_real"),
        instante("vt.vacio_real"),
        instante("vt.regreso_origen_programado"),
        instante("vt.regreso_origen_real"),
        tramo_con_retraso("vt"),
        instante("vt.created_at"),
        instante("vt.updated_at"),
        firma("vt"),
        tramo_visible("vt", con_cancelados),
    ));
    sql.push_bind(viajes.to_vec());
    sql.push(")");
    de_los_clientes(&mut sql, clientes);
    sql.push(" ORDER BY vt.viaje_id, vt.tramo_numero, vt.id");
    sql.build_query_as::<FilaTramo>()
        .fetch_all(tx.conexion())
        .await
}

/// El despacho vinculado de un tramo, según el resolvedor de escritura de la
/// 13 (`tracker_destino_edicion`): único en los dos sentidos y fuera de la
/// papelera.
#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct Vinculado {
    pub tramo_id: i64,
    pub despacho_id: i64,
    /// El día de captura del tramo, `AAAA-MM-DD` (migracion-portal-cliente,
    /// Términos).
    pub dia_captura: String,
    /// `planificador_campos_editados`: un arreglo JSON, como lo deja el PHP.
    pub campos_editados: Option<String>,
}

/// Los tramos del viaje fuera de la papelera que tienen despacho vinculado.
pub async fn vinculados(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    clientes: &FiltroDeCliente,
) -> Result<Vec<Vinculado>, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new(format!(
        "SELECT t.id AS tramo_id, d.id AS despacho_id, \
           d.planificador_campos_editados AS campos_editados, {} AS dia_captura \
         FROM viajes v JOIN viaje_tramos t ON t.viaje_id = v.id AND t.eliminado_at IS NULL \
         JOIN despachos d ON d.cliente_id = v.cliente_id \
           AND d.unidad_id = v.unidad_id AND d.folio = v.folio \
           AND d.tramo_numero = t.tramo_numero AND d.eliminado_at IS NULL \
           AND d.fecha_programada = COALESCE( \
             (t.salida_patio AT TIME ZONE 'America/Mexico_City')::date, v.fecha_inicio) \
         CROSS JOIN LATERAL tracker_destino_edicion(d) x \
         WHERE x.tramo = t.id AND v.id = ",
        fecha(
            "COALESCE((d.planificador_creado_at AT TIME ZONE 'America/Mexico_City')::date, \
               d.fecha_programada)"
        ),
    ));
    sql.push_bind(viaje);
    de_los_clientes(&mut sql, clientes);
    sql.build_query_as::<Vinculado>()
        .fetch_all(tx.conexion())
        .await
}

/// Fase 4: las incidencias de los tramos de `tramos`, por tramo, `fecha` e
/// `id` (R12). Solo las del mismo viaje que su tramo, de un viaje de
/// `clientes`.
pub async fn incidencias_de(
    tx: &mut TransaccionDeUsuario,
    tramos: &[i64],
    clientes: &FiltroDeCliente,
) -> Result<Vec<FilaIncidencia>, sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new(format!(
        "SELECT COALESCE(e.estado, 'abierta') AS estado, COALESCE(e.importada, true) AS importada, \
           {} AS version, vi.id, vi.tramo_id, vi.tipo, vi.severidad::text AS severidad, \
           {} AS fecha, vi.direccion, vi.notas, {} AS created_at \
         FROM viaje_incidencias vi \
         JOIN viaje_tramos vt ON vt.id = vi.tramo_id AND vt.viaje_id = vi.viaje_id \
         JOIN viajes v ON v.id = vt.viaje_id \
         LEFT JOIN estados_incidencia e ON e.origen = 'viaje' AND e.incidencia_id = vi.id \
         WHERE e.anulada IS NOT TRUE AND vi.tramo_id = ANY(",
        super::version::incidencia("viaje", "vi"),
        instante("vi.fecha"),
        instante("vi.created_at"),
    ));
    sql.push_bind(tramos.to_vec());
    sql.push(")");
    de_los_clientes(&mut sql, clientes);
    sql.push(" ORDER BY vi.tramo_id, vi.fecha, vi.id");
    sql.build_query_as::<FilaIncidencia>()
        .fetch_all(tx.conexion())
        .await
}

// ── Detalle y KPI ───────────────────────────────────────────────────────

/// «Hoy» en `America/Mexico_City` según el reloj de la API (R15).
pub async fn hoy(tx: &mut TransaccionDeUsuario, ahora: f64) -> Result<String, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT to_char((to_timestamp($1::float8) AT TIME ZONE 'America/Mexico_City')::date, \
         'YYYY-MM-DD')",
    )
    .bind(ahora)
    .fetch_one(tx.conexion())
    .await
}

/// Tramos visibles `en_curso` e incidencias por severidad de los viajes que
/// cumplen los filtros (R15).
pub async fn conteos_del_dia(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    filtros: &FiltrosDeViajes,
    clientes: &FiltroDeCliente,
) -> Result<ConteosDelDia, sqlx::Error> {
    let cancelados = filtros.con_tramos_cancelados();
    let mut sql = con_reloj(ahora);
    sql.push(
        "SELECT COALESCE(sum(t.en_curso), 0)::bigint AS tramos_en_curso, \
           COALESCE(sum(i.total), 0)::bigint AS incidencias, \
           COALESCE(sum(i.alta), 0)::bigint AS alta, \
           COALESCE(sum(i.media), 0)::bigint AS media, \
           COALESCE(sum(i.baja), 0)::bigint AS baja",
    );
    sql.push(DESDE_VIAJES);
    sql.push(format!(
        "CROSS JOIN LATERAL (SELECT count(*) AS en_curso FROM viaje_tramos te \
           WHERE {} AND te.estado = 'en_curso') t \
         CROSS JOIN LATERAL (SELECT count(*) AS total, \
           count(*) FILTER (WHERE vi.severidad = 'alta') AS alta, \
           count(*) FILTER (WHERE vi.severidad = 'media') AS media, \
           count(*) FILTER (WHERE vi.severidad = 'baja') AS baja {}) i",
        tramo_visible("te", cancelados),
        de_incidencias_visibles(cancelados),
    ));
    filtrar(&mut sql, filtros, clientes, false);
    sql.build_query_as::<ConteosDelDia>()
        .fetch_one(tx.conexion())
        .await
}

/// La bitácora y la versión del viaje incluyen solo sus operaciones.
/// Se excluyen los eventos administrativos incluso si llevan viaje_id.
pub(super) const ENTIDADES_DEL_VIAJE: &[&str] = &[
    "viaje",
    "tramo",
    "reapertura",
    "tramo_catalogo",
    "incidencia",
    "solicitud",
    "despacho",
];

/// Proyección explícita de la bitácora de un viaje (monitoreo, R9).
#[derive(Debug, serde::Deserialize)]
pub struct FilaEvento {
    pub id: i64,
    pub instante: String,
    pub actor_nombre: String,
    pub accion: String,
    pub entidad: String,
    pub tramo_numero: Option<i32>,
    pub antes: Option<serde_json::Value>,
    pub despues: Option<serde_json::Value>,
    pub motivo: Option<String>,
    pub regla_proponente: Option<String>,
}

/// Solo tras comprobar visibilidad y rol en el detalle. El total se conserva
/// aunque la página quede vacía. Ordenar por el instante original antes de
/// dar formato a los segundos preserva la precisión del desempate.
pub async fn eventos_de(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    cliente_id: i64,
    pagina: crate::domain::paginacion::Paginacion,
) -> Result<(i64, Vec<FilaEvento>), sqlx::Error> {
    let mut sql = QueryBuilder::<Postgres>::new(
        "WITH visibles AS NOT MATERIALIZED (
             SELECT id, instante, actor_nombre, accion, entidad, tramo_numero,
                    antes, despues, motivo, regla_proponente
             FROM bitacora_eventos
             WHERE viaje_id = ",
    );
    sql.push_bind(viaje_id)
        .push(" AND cliente_id = ")
        .push_bind(cliente_id)
        .push(" AND entidad = ANY(")
        .push_bind(ENTIDADES_DEL_VIAJE)
        .push(
            ") AND (SELECT tracker_es_monitoreo())
         ), pagina AS (
             SELECT id, instante AS original, ",
        )
        .push(instante("instante"))
        .push(
            " AS instante, actor_nombre, accion, entidad, tramo_numero,
                    antes, despues, motivo, regla_proponente
             FROM visibles
             ORDER BY original DESC, id DESC LIMIT ",
        )
        .push_bind(pagina.limite)
        .push(" OFFSET ")
        .push_bind(pagina.desplazamiento())
        .push(
            ")
         SELECT (SELECT count(*) FROM visibles),
                COALESCE(jsonb_agg(to_jsonb(pagina) - 'original'
                                   ORDER BY original DESC, id DESC)::text, '[]')
         FROM pagina",
        );
    let (total, json): (i64, String) = sql.build_query_as().fetch_one(tx.conexion()).await?;
    let eventos =
        serde_json::from_str(&json).map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
    Ok((total, eventos))
}
