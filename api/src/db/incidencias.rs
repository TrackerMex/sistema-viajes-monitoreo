//! Incidencias de viaje y de seguimiento. La tabla complementaria no
//! autoriza por sí sola una lectura, siempre se comprueba el padre original.
use super::{formato::instante, sesion::TransaccionDeUsuario, version};
use crate::{
    domain::{incidencias::Origen, paginacion::Paginacion},
    error::AppError,
};
use sqlx::{AssertSqlSafe, FromRow};

#[derive(FromRow)]
pub struct Fila {
    pub id: i64,
    pub estado: String,
    pub importada: bool,
    pub version: String,
    pub anulada: bool,
    pub viaje_id: Option<i64>,
    pub tramo_id: Option<i64>,
    pub tramo_numero: Option<i64>,
    pub despacho_id: Option<i64>,
    pub fecha_programada: Option<String>,
    pub folio: String,
    pub unidad: String,
    pub tipo: String,
    pub severidad: Option<String>,
    pub fecha: Option<String>,
    pub direccion: Option<String>,
    pub notas: Option<String>,
}

/// Campos y relaciones comunes a la cola y a la relectura bajo bloqueo.
/// No se buscan viajes por coincidencias de texto del historial de seguimiento.
fn consulta(origen: Origen) -> String {
    let (campos, desde) = match origen {
        Origen::Viaje => (
            "i.viaje_id, i.tramo_id, t.tramo_numero, NULL::bigint AS despacho_id,
             NULL::text AS fecha_programada, v.folio, u.economico AS unidad, i.notas",
            "viaje_incidencias i
             JOIN viaje_tramos t ON t.id = i.tramo_id AND t.viaje_id = i.viaje_id
                               AND t.eliminado_at IS NULL
             JOIN viajes v ON v.id=i.viaje_id AND v.eliminado_at IS NULL
             JOIN unidades u ON u.id = v.unidad_id",
        ),
        Origen::Seguimiento => (
            "NULL::bigint AS viaje_id, NULL::bigint AS tramo_id, d.tramo_numero, s.despacho_id,
             s.fecha_programada::text, s.folio, s.unidad, NULL::text AS notas",
            "seguimiento_incidencias i
             JOIN seguimiento_despacho s ON s.id=i.seguimiento_id
             LEFT JOIN despachos d ON d.id = s.despacho_id",
        ),
    };
    let visible = if origen == Origen::Seguimiento {
        " AND d.eliminado_at IS NULL"
    } else {
        ""
    };
    format!(
        "SELECT i.id, i.tipo, i.severidad::text, i.direccion, {} AS fecha, {campos},
                COALESCE(e.estado,'abierta') AS estado, COALESCE(e.importada,true) AS importada,
                COALESCE(e.anulada,false) AS anulada, {} AS version
         FROM {desde}
         LEFT JOIN estados_incidencia e ON e.origen='{}' AND e.incidencia_id=i.id
         WHERE (SELECT tracker_es_monitoreo()){visible}",
        instante("i.fecha"),
        version::incidencia(origen.nombre(), "i"),
        origen.nombre()
    )
}

pub async fn pagina(
    tx: &mut TransaccionDeUsuario,
    origen: Origen,
    estados: &[&str],
    pagina: Paginacion,
) -> Result<(Vec<Fila>, i64, i64), sqlx::Error> {
    let visibles = format!("{} AND e.anulada IS NOT TRUE", consulta(origen));
    let (total, activas) = sqlx::query_as(AssertSqlSafe(format!(
        "SELECT count(*) FILTER (WHERE estado = ANY($1)),
                count(*) FILTER (WHERE estado <> 'resuelta')
         FROM ({visibles}) visibles"
    )))
    .bind(estados)
    .fetch_one(tx.conexion())
    .await?;
    let filas = sqlx::query_as(AssertSqlSafe(format!(
        "{visibles} AND COALESCE(e.estado,'abierta') = ANY($1)
        ORDER BY i.fecha DESC NULLS LAST, i.id DESC LIMIT $2 OFFSET $3"
    )))
    .bind(estados)
    .bind(pagina.limite)
    .bind(pagina.desplazamiento())
    .fetch_all(tx.conexion())
    .await?;
    Ok((filas, total, activas))
}

pub async fn leer(
    tx: &mut TransaccionDeUsuario,
    origen: Origen,
    id: i64,
) -> Result<Fila, AppError> {
    sqlx::query_as(AssertSqlSafe(format!("{} AND i.id=$1", consulta(origen))))
        .bind(id)
        .fetch_optional(tx.conexion())
        .await?
        .ok_or(AppError::NoEncontrado)
}

/// El bloqueo asesor cubre también la ausencia del estado importado. No
/// se otorga UPDATE en las tablas originales para poder usar FOR UPDATE.
pub async fn bloquear(
    tx: &mut TransaccionDeUsuario,
    origen: Origen,
    id: i64,
) -> Result<Fila, AppError> {
    let previa = leer(tx, origen, id).await?;
    if let Some(viaje) = previa.viaje_id {
        super::programacion::bloquear_viaje(tx, viaje).await?;
    } else if let Some(despacho) = previa.despacho_id {
        super::programacion::bloquear_asesor(tx, &format!("despacho:{despacho}")).await?;
    }
    super::programacion::bloquear_asesor(tx, &format!("incidencia:{}:{id}", origen.nombre()))
        .await?;
    let actual = leer(tx, origen, id).await?;
    if (actual.viaje_id, actual.tramo_id, actual.despacho_id)
        != (previa.viaje_id, previa.tramo_id, previa.despacho_id)
    {
        return Err(AppError::Conflicto);
    }
    Ok(actual)
}

pub struct Captura<'a> {
    pub tipo: &'a str,
    pub severidad: &'a str,
    pub fecha: &'a str,
    pub direccion: Option<&'a str>,
    pub notas: Option<&'a str>,
}

/// Se bloqueó y comprobó la relación viaje/tramo en guardar_viaje.
pub async fn alta(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    tramo: i64,
    captura: Captura<'_>,
) -> Result<Fila, AppError> {
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO viaje_incidencias
            (viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, creado_por)
         SELECT t.viaje_id, t.id, $3, $4::text::viaje_incidencias_severidad,
                $5::text::timestamptz, $6, $7, tracker_usuario_actual()
         FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id
         WHERE t.id = $2 AND t.viaje_id = $1
           AND t.eliminado_at IS NULL AND v.eliminado_at IS NULL
           AND v.estado IN ('planificado', 'en_curso')
           AND t.estado IN ('pendiente', 'en_curso') RETURNING id",
    )
    .bind(viaje)
    .bind(tramo)
    .bind(captura.tipo)
    .bind(captura.severidad)
    .bind(captura.fecha)
    .bind(captura.direccion)
    .bind(captura.notas)
    .fetch_optional(tx.conexion())
    .await?
    .ok_or(AppError::Conflicto)?;
    sqlx::query(
        "INSERT INTO estados_incidencia (origen,incidencia_id,importada) VALUES ('viaje',$1,false)",
    )
    .bind(id)
    .execute(tx.conexion())
    .await?;
    leer(tx, Origen::Viaje, id).await
}

pub async fn cambiar(
    tx: &mut TransaccionDeUsuario,
    origen: Origen,
    id: i64,
    estado: &str,
    anular: bool,
) -> Result<Fila, AppError> {
    sqlx::query(
        "INSERT INTO estados_incidencia (origen,incidencia_id,importada) VALUES ($1,$2,true)
         ON CONFLICT (origen,incidencia_id) DO NOTHING",
    )
    .bind(origen.nombre())
    .bind(id)
    .execute(tx.conexion())
    .await?;
    let filas = sqlx::query(
        "UPDATE estados_incidencia SET estado=$3,anulada=$4,version=version+1
         WHERE origen=$1 AND incidencia_id=$2 AND NOT anulada",
    )
    .bind(origen.nombre())
    .bind(id)
    .bind(estado)
    .bind(anular)
    .execute(tx.conexion())
    .await?;
    if filas.rows_affected() != 1 {
        return Err(AppError::Conflicto);
    }
    leer(tx, origen, id).await
}
