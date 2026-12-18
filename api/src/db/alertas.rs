//! Acceso del job del motor (motor-reglas, R4–R7): lee las entradas de los
//! viajes vigentes, aplica los disparos del dominio con las funciones
//! acotadas de la 0019 y resuelve las alertas cuya condición se limpió.
//! El módulo se cita siempre `crate::db::alertas` (no confundir con el
//! emisor de Sentry, `crate::alertas`).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{PgExecutor, Postgres, Transaction};

use super::sesion::TransaccionDeUsuario;
use super::viajes::viaje_con_retraso;
use crate::domain::reglas::{Disparo, HitoRetraso, TramoParaEvaluar};

#[derive(sqlx::FromRow)]
struct FilaTramo {
    id: i64,
    viaje_id: i64,
    folio: String,
    viaje_estado: String,
    tramo_estado: String,
    geo: Option<String>,
    lugar_carga: Option<String>,
    dia_cita: Option<String>,
    cita_hora: Option<String>,
    cita_carga: Option<i64>,
    salida_carga: Option<i64>,
    salida_carga_real: Option<i64>,
    salida_patio: Option<i64>,
    salida_patio_real: Option<i64>,
    cita_carga_real: Option<i64>,
    descarga_programada: Option<i64>,
    descarga_real: Option<i64>,
}

/// Los tramos de los viajes no cancelados ni eliminados, con sus horarios en
/// epoch (la zona solo importa para el día y la hora de la cita, que ya
/// vienen en horario de Ciudad de México).
pub async fn entradas<'e>(
    ejecutor: impl PgExecutor<'e>,
) -> Result<Vec<TramoParaEvaluar>, sqlx::Error> {
    let filas = sqlx::query_as::<_, FilaTramo>(
        r#"SELECT t.id, t.viaje_id, v.folio::text AS folio,
                  v.estado::text AS viaje_estado, t.estado::text AS tramo_estado,
                  t.operador_monitoreo AS geo, t.lugar_carga,
                  to_char(t.cita_carga AT TIME ZONE 'America/Mexico_City', 'YYYY-MM-DD') AS dia_cita,
                  to_char(t.cita_carga AT TIME ZONE 'America/Mexico_City', 'HH24:MI') AS cita_hora,
                  extract(epoch FROM t.cita_carga)::bigint AS cita_carga,
                  extract(epoch FROM t.salida_carga)::bigint AS salida_carga,
                  extract(epoch FROM t.salida_carga_real)::bigint AS salida_carga_real,
                  extract(epoch FROM t.salida_patio)::bigint AS salida_patio,
                  extract(epoch FROM t.salida_patio_real)::bigint AS salida_patio_real,
                  extract(epoch FROM t.cita_carga_real)::bigint AS cita_carga_real,
                  extract(epoch FROM t.descarga_programada)::bigint AS descarga_programada,
                  extract(epoch FROM t.descarga_real)::bigint AS descarga_real
             FROM viaje_tramos t
             JOIN viajes v ON v.id = t.viaje_id
            WHERE v.eliminado_at IS NULL AND t.eliminado_at IS NULL
              AND v.estado <> 'cancelado'
            ORDER BY t.viaje_id, t.tramo_numero, t.id"#,
    )
    .fetch_all(ejecutor)
    .await?;

    // Último horario del viaje y descarga pendiente, en memoria.
    let mut ultimo_por_viaje: BTreeMap<i64, Option<i64>> = BTreeMap::new();
    let mut pendiente_por_viaje: BTreeMap<i64, bool> = BTreeMap::new();
    for fila in &filas {
        let ultimo = [
            fila.salida_patio,
            fila.salida_patio_real,
            fila.cita_carga,
            fila.cita_carga_real,
            fila.salida_carga,
            fila.salida_carga_real,
            fila.descarga_programada,
            fila.descarga_real,
        ]
        .into_iter()
        .flatten()
        .max();
        let entrada = ultimo_por_viaje.entry(fila.viaje_id).or_insert(None);
        *entrada = (*entrada).max(ultimo);
        let pendiente = matches!(fila.tramo_estado.as_str(), "pendiente" | "en_curso");
        *pendiente_por_viaje.entry(fila.viaje_id).or_insert(false) |= pendiente;
    }

    Ok(filas
        .into_iter()
        .map(|fila| {
            let mut hitos = Vec::new();
            for (programado, real) in [
                (fila.salida_patio, fila.salida_patio_real),
                (fila.cita_carga, fila.cita_carga_real),
                (fila.salida_carga, fila.salida_carga_real),
                (fila.descarga_programada, fila.descarga_real),
            ] {
                if let (Some(programado), Some(real)) = (programado, real) {
                    hitos.push(HitoRetraso { programado, real });
                }
            }
            TramoParaEvaluar {
                id: fila.id,
                viaje_id: fila.viaje_id,
                folio: fila.folio,
                viaje_estado: fila.viaje_estado,
                tramo_estado: fila.tramo_estado,
                geo: fila.geo,
                lugar_carga: fila.lugar_carga,
                dia_cita: fila.dia_cita,
                cita_hora: fila.cita_hora,
                cita_carga: fila.cita_carga,
                salida_carga: fila.salida_carga,
                salida_carga_real: fila.salida_carga_real,
                hitos,
                ultimo_horario: ultimo_por_viaje.get(&fila.viaje_id).copied().flatten(),
                descarga_pendiente: pendiente_por_viaje
                    .get(&fila.viaje_id)
                    .copied()
                    .unwrap_or(false),
            }
        })
        .collect())
}

/// Aplica cada disparo con la función acotada (R5): la única parcial activa
/// hace el dedupe dentro de la misma pasada. Devuelve las alertas nuevas
/// creadas con su acción, para emitir el evento SSE tras el commit.
pub async fn aplicar_disparos(
    tx: &mut Transaction<'_, Postgres>,
    disparos: &[Disparo],
) -> Result<Vec<(i64, Option<i64>, Disparo)>, sqlx::Error> {
    let mut creadas = Vec::new();
    for disparo in disparos {
        let nueva: Option<i64> =
            sqlx::query_scalar("SELECT tracker_motor_crear_disparo($1, $2, $3, $4, $5, $6, $7)")
                .bind(&disparo.regla)
                .bind(&disparo.alcance)
                .bind(disparo.viaje_id)
                .bind(disparo.tramo_id)
                .bind(&disparo.datos)
                .bind(disparo.tipo_accion.as_deref())
                .bind(disparo.parametros.as_ref())
                .fetch_one(&mut **tx)
                .await?;
        if let Some(alerta_id) = nueva {
            let accion_id: Option<i64> =
                sqlx::query_scalar("SELECT id FROM acciones_propuestas WHERE alerta_id = $1")
                    .bind(alerta_id)
                    .fetch_optional(&mut **tx)
                    .await?;
            creadas.push((alerta_id, accion_id, disparo.clone()));
        }
    }
    Ok(creadas)
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AlertaActiva {
    pub id: i64,
    pub clave: String,
    pub alcance: String,
}

/// Las alertas activas de las reglas activas (las de una regla apagada no se
/// resuelven solas: su condición dejó de evaluarse, no de cumplirse).
pub async fn activas<'e>(ejecutor: impl PgExecutor<'e>) -> Result<Vec<AlertaActiva>, sqlx::Error> {
    sqlx::query_as::<_, AlertaActiva>(
        "SELECT a.id, r.clave, a.alcance FROM alertas a \
           JOIN reglas r ON r.id = a.regla_id \
          WHERE a.estado = 'activa' AND r.activa \
          ORDER BY a.id",
    )
    .fetch_all(ejecutor)
    .await
}

/// R7: resuelve las activas que ya no están entre los disparos de esta pasada.
pub async fn resolver_limpias(
    tx: &mut Transaction<'_, Postgres>,
    activas: &[AlertaActiva],
    disparos: &[Disparo],
) -> Result<Vec<AlertaActiva>, sqlx::Error> {
    let vigentes: BTreeSet<(&str, &str)> = disparos
        .iter()
        .map(|d| (d.regla.as_str(), d.alcance.as_str()))
        .collect();
    let mut resueltas = Vec::new();
    for alerta in activas {
        if vigentes.contains(&(alerta.clave.as_str(), alerta.alcance.as_str())) {
            continue;
        }
        let cerrada: bool = sqlx::query_scalar("SELECT tracker_motor_resolver_alerta($1)")
            .bind(alerta.id)
            .fetch_one(&mut **tx)
            .await?;
        if cerrada {
            resueltas.push(alerta.clone());
        }
    }
    Ok(resueltas)
}

// ── Sesión (listar y decidir; la RLS ya acota a monitoreo) ─────────────

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AlertaFila {
    pub id: i64,
    pub regla: String,
    pub alcance: String,
    pub viaje_id: Option<i64>,
    pub folio: Option<String>,
    pub tramo_id: Option<i64>,
    pub datos: Value,
    pub estado: String,
    pub resuelta_por: Option<String>,
    pub creada_en: String,
    pub resuelta_en: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AccionFila {
    pub id: i64,
    pub alerta_id: i64,
    pub regla: String,
    pub viaje_id: Option<i64>,
    pub folio: Option<String>,
    pub tramo_numero: Option<i64>,
    pub tipo: String,
    pub parametros: Value,
    pub estado: String,
    pub decidido_por: Option<i64>,
    pub decidido_en: Option<String>,
    pub motivo_descarte: Option<String>,
    pub version: i64,
    pub creada_en: String,
}

/// La acción con lo que el caso necesita para decidirla.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DetalleAccion {
    #[sqlx(flatten)]
    pub accion: AccionFila,
    pub tramo_id: Option<i64>,
    pub regla_nombre: String,
    pub viaje_borrado: bool,
}

const COLUMNAS_ACCION: &str = "ap.id, ap.alerta_id, r.clave AS regla, a.viaje_id, \
    v.folio::text AS folio, t.tramo_numero, ap.tipo, ap.parametros, ap.estado, \
    ap.decidido_por, to_char(ap.decidido_en, 'YYYY-MM-DD\"T\"HH24:MI:SSZHTZM') AS decidido_en, \
    ap.motivo_descarte, ap.version, \
    to_char(ap.creada_en, 'YYYY-MM-DD\"T\"HH24:MI:SSZHTZM') AS creada_en";

const DESDE_ACCIONES: &str = " FROM acciones_propuestas ap \
    JOIN alertas a ON a.id = ap.alerta_id \
    JOIN reglas r ON r.id = a.regla_id \
    LEFT JOIN viajes v ON v.id = a.viaje_id \
    LEFT JOIN viaje_tramos t ON t.id = a.tramo_id";

pub async fn listar_alertas(
    tx: &mut TransaccionDeUsuario,
    estado: &str,
    regla: Option<&str>,
    viaje: Option<i64>,
    limite: i64,
    desplazamiento: i64,
) -> Result<(Vec<AlertaFila>, i64), sqlx::Error> {
    let total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM alertas a JOIN reglas r ON r.id = a.regla_id \
          WHERE a.estado = $1 AND ($2::text IS NULL OR r.clave = $2) \
            AND ($3::bigint IS NULL OR a.viaje_id = $3)",
    )
    .bind(estado)
    .bind(regla)
    .bind(viaje)
    .fetch_one(tx.conexion())
    .await?;
    let filas = sqlx::query_as::<_, AlertaFila>(
        "SELECT a.id, r.clave AS regla, a.alcance, a.viaje_id, v.folio::text AS folio, \
                a.tramo_id, a.datos, a.estado, a.resuelta_por, \
                to_char(a.creada_en, 'YYYY-MM-DD\"T\"HH24:MI:SSZHTZM') AS creada_en, \
                to_char(a.resuelta_en, 'YYYY-MM-DD\"T\"HH24:MI:SSZHTZM') AS resuelta_en \
           FROM alertas a \
           JOIN reglas r ON r.id = a.regla_id \
           LEFT JOIN viajes v ON v.id = a.viaje_id \
          WHERE a.estado = $1 AND ($2::text IS NULL OR r.clave = $2) \
            AND ($3::bigint IS NULL OR a.viaje_id = $3) \
          ORDER BY a.creada_en DESC, a.id DESC LIMIT $4 OFFSET $5",
    )
    .bind(estado)
    .bind(regla)
    .bind(viaje)
    .bind(limite)
    .bind(desplazamiento)
    .fetch_all(tx.conexion())
    .await?;
    Ok((filas, total))
}

pub async fn listar_acciones(
    tx: &mut TransaccionDeUsuario,
    estado: Option<&str>,
    regla: Option<&str>,
    viaje: Option<i64>,
    limite: i64,
    desplazamiento: i64,
) -> Result<(Vec<AccionFila>, i64), sqlx::Error> {
    let total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM acciones_propuestas ap \
           JOIN alertas a ON a.id = ap.alerta_id \
           JOIN reglas r ON r.id = a.regla_id \
          WHERE ($1::text IS NULL OR ap.estado = $1) \
            AND ($2::text IS NULL OR r.clave = $2) \
            AND ($3::bigint IS NULL OR a.viaje_id = $3)",
    )
    .bind(estado)
    .bind(regla)
    .bind(viaje)
    .fetch_one(tx.conexion())
    .await?;
    let consulta = format!(
        "SELECT {COLUMNAS_ACCION}{DESDE_ACCIONES} \
          WHERE ($1::text IS NULL OR ap.estado = $1) \
            AND ($2::text IS NULL OR r.clave = $2) \
            AND ($3::bigint IS NULL OR a.viaje_id = $3) \
          ORDER BY (ap.estado = 'pendiente') DESC, ap.creada_en ASC, ap.id ASC \
          LIMIT $4 OFFSET $5"
    );
    let filas = sqlx::query_as::<_, AccionFila>(sqlx::AssertSqlSafe(consulta))
        .bind(estado)
        .bind(regla)
        .bind(viaje)
        .bind(limite)
        .bind(desplazamiento)
        .fetch_all(tx.conexion())
        .await?;
    Ok((filas, total))
}

/// Por viaje visible y no cancelado: alertas activas y si tiene retraso
/// (lectura, R10) para decidir `en_riesgo` (R11/R16).
pub async fn resumen(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    ids: &[i64],
) -> Result<Vec<(i64, i64, bool)>, sqlx::Error> {
    let mut consulta = sqlx::QueryBuilder::new("WITH reloj AS (SELECT to_timestamp(");
    consulta.push_bind(ahora);
    consulta.push(format!(
        "::float8) AS ahora) SELECT v.id, \
            (SELECT count(*) FROM alertas a WHERE a.viaje_id = v.id AND a.estado = 'activa'), \
            {} \
           FROM viajes v CROSS JOIN reloj r \
          WHERE v.id = ANY(",
        viaje_con_retraso(false)
    ));
    consulta.push_bind(ids);
    consulta.push(") AND v.eliminado_at IS NULL AND v.estado <> 'cancelado' ORDER BY v.id");
    consulta
        .build_query_as::<(i64, i64, bool)>()
        .fetch_all(tx.conexion())
        .await
}

fn fila_accion() -> String {
    format!("SELECT {COLUMNAS_ACCION}{DESDE_ACCIONES}")
}

pub async fn accion_por_id(
    tx: &mut TransaccionDeUsuario,
    id: i64,
) -> Result<Option<AccionFila>, sqlx::Error> {
    sqlx::query_as::<_, AccionFila>(sqlx::AssertSqlSafe(format!(
        "{} WHERE ap.id = $1",
        fila_accion()
    )))
    .bind(id)
    .fetch_optional(tx.conexion())
    .await
}

/// La acción bloqueada para decidirla, con su alerta y su viaje.
pub async fn detalle_para_decidir(
    tx: &mut TransaccionDeUsuario,
    id: i64,
) -> Result<Option<DetalleAccion>, sqlx::Error> {
    sqlx::query_as::<_, DetalleAccion>(sqlx::AssertSqlSafe(format!(
        "SELECT {COLUMNAS_ACCION}, a.tramo_id, r.nombre AS regla_nombre, \
                (v.eliminado_at IS NOT NULL) AS viaje_borrado \
           {DESDE_ACCIONES} \
           WHERE ap.id = $1 FOR UPDATE OF ap"
    )))
    .bind(id)
    .fetch_optional(tx.conexion())
    .await
}

pub async fn guardar_parametros(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    version: i64,
    parametros: &Value,
) -> Result<bool, sqlx::Error> {
    let filas = sqlx::query(
        "UPDATE acciones_propuestas SET parametros = $3, version = version + 1 \
          WHERE id = $1 AND version = $2 AND estado = 'pendiente'",
    )
    .bind(id)
    .bind(version)
    .bind(parametros)
    .execute(tx.conexion())
    .await?
    .rows_affected();
    Ok(filas == 1)
}

pub async fn decidir(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    estado: &str,
    motivo: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let filas = sqlx::query(
        "UPDATE acciones_propuestas SET estado = $2, \
            decidido_por = tracker_usuario_actual(), decidido_en = clock_timestamp(), \
            motivo_descarte = $3 \
          WHERE id = $1 AND estado = 'pendiente'",
    )
    .bind(id)
    .bind(estado)
    .bind(motivo)
    .execute(tx.conexion())
    .await?
    .rows_affected();
    Ok(filas == 1)
}

/// El tramo y su GEO actual, para revalidar una reasignación al aprobar (R12).
pub async fn tramo_para_reasignar(
    tx: &mut TransaccionDeUsuario,
    tramo_id: i64,
) -> Result<Option<(i64, Option<String>, bool)>, sqlx::Error> {
    sqlx::query_as::<_, (i64, Option<String>, bool)>(
        "SELECT viaje_id, operador_monitoreo, \
                (estado IN ('pendiente', 'en_curso')) \
           FROM viaje_tramos WHERE id = $1 AND eliminado_at IS NULL",
    )
    .bind(tramo_id)
    .fetch_optional(tx.conexion())
    .await
}

/// Publica el aviso de una acción `avisar_cliente` aprobada (0019, decisión
/// 8): la función comprueba sesión y estado, y delega en la de la 23.
/// `None` si la acción ya no está pendiente o el viaje no está a la vista.
pub async fn publicar_aviso_de_accion(
    tx: &mut TransaccionDeUsuario,
    accion_id: i64,
    cuerpo: &str,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_publicar_aviso_de_accion($1, $2)")
        .bind(accion_id)
        .bind(cuerpo)
        .fetch_one(tx.conexion())
        .await
}

pub async fn resolver_por_decision(
    tx: &mut TransaccionDeUsuario,
    alerta_id: i64,
) -> Result<(), sqlx::Error> {
    let regla_alcance: Option<(i64, String)> = sqlx::query_as(
        "UPDATE alertas SET estado = 'resuelta', resuelta_por = 'decision', \
            resuelta_en = clock_timestamp() \
          WHERE id = $1 AND estado = 'activa' \
        RETURNING regla_id, alcance",
    )
    .bind(alerta_id)
    .fetch_optional(tx.conexion())
    .await?;
    if let Some((regla_id, alcance)) = regla_alcance {
        // R14: no vuelve a disparar hasta que la condición se limpie.
        sqlx::query(
            "INSERT INTO motor_supresiones (regla_id, alcance) VALUES ($1, $2) \
             ON CONFLICT DO NOTHING",
        )
        .bind(regla_id)
        .bind(alcance)
        .execute(tx.conexion())
        .await?;
    }
    Ok(())
}

/// Quita las supresiones cuya condición ya no se cumple en esta pasada
/// (R14): el job la llama con los disparos vigentes tras aplicarlos.
pub async fn limpiar_supresiones(
    tx: &mut Transaction<'_, Postgres>,
    disparos: &[Disparo],
) -> Result<(), sqlx::Error> {
    let vigentes: BTreeSet<(String, String)> = disparos
        .iter()
        .map(|d| (d.regla.clone(), d.alcance.clone()))
        .collect();
    let filas: Vec<(i64, String, String)> = sqlx::query_as(
        "SELECT s.regla_id, r.clave, s.alcance FROM motor_supresiones s \
           JOIN reglas r ON r.id = s.regla_id",
    )
    .fetch_all(&mut **tx)
    .await?;
    for (regla_id, clave, alcance) in filas {
        if !vigentes.contains(&(clave, alcance.clone())) {
            sqlx::query("DELETE FROM motor_supresiones WHERE regla_id = $1 AND alcance = $2")
                .bind(regla_id)
                .bind(alcance)
                .execute(&mut **tx)
                .await?;
        }
    }
    Ok(())
}
