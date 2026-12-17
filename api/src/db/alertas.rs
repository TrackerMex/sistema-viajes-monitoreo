//! Acceso del job del motor (motor-reglas, R4–R7): lee las entradas de los
//! viajes vigentes, aplica los disparos del dominio con las funciones
//! acotadas de la 0019 y resuelve las alertas cuya condición se limpió.
//! El módulo se cita siempre `crate::db::alertas` (no confundir con el
//! emisor de Sentry, `crate::alertas`).

use std::collections::{BTreeMap, BTreeSet};

use crate::domain::reglas::{Disparo, HitoRetraso, TramoParaEvaluar};
use sqlx::{PgExecutor, Postgres, Transaction};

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
/// hace el dedupe dentro de la misma pasada. Devuelve cuántas alertas nuevas
/// se crearon.
pub async fn aplicar_disparos(
    tx: &mut Transaction<'_, Postgres>,
    disparos: &[Disparo],
) -> Result<i64, sqlx::Error> {
    let mut creadas = 0;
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
        if nueva.is_some() {
            creadas += 1;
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
) -> Result<i64, sqlx::Error> {
    let vigentes: BTreeSet<(&str, &str)> = disparos
        .iter()
        .map(|d| (d.regla.as_str(), d.alcance.as_str()))
        .collect();
    let mut resueltas = 0;
    for alerta in activas {
        if vigentes.contains(&(alerta.clave.as_str(), alerta.alcance.as_str())) {
            continue;
        }
        let cerrada: bool = sqlx::query_scalar("SELECT tracker_motor_resolver_alerta($1)")
            .bind(alerta.id)
            .fetch_one(&mut **tx)
            .await?;
        if cerrada {
            resueltas += 1;
        }
    }
    Ok(resueltas)
}
