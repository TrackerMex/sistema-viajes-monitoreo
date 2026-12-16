//! Persistencia de seguimiento y estados bajo la transacción de monitoreo.
//! Los bloqueos del conjunto se toman antes, al verificar la versión.
//! Los SQL marcados con AssertSqlSafe solo interpolan columnas y alias
//! constantes del módulo. Todos los datos de la petición pasan por bind.
use super::{formato::instante, sesion::TransaccionDeUsuario as Tx, viajes::firma};
use crate::domain::estados::{EstadoTramo, Tramo};
use sqlx::Error;

pub async fn viaje(tx: &mut Tx, id: i64) -> Result<Option<String>, Error> {
    sqlx::query_scalar(
        "SELECT estado::text FROM viajes WHERE id=$1 AND eliminado_at IS NULL
        AND (SELECT tracker_es_monitoreo()) FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(tx.conexion())
    .await
}

pub async fn tramos(tx: &mut Tx, id: i64) -> Result<Vec<Tramo>, Error> {
    let filas: Vec<(i64, i32, String, bool)> = sqlx::query_as(
        "SELECT id, tramo_numero::int, estado::text,
                num_nonnulls(salida_patio_real,cita_carga_real,salida_carga_real,
                             descarga_real,vacio_real,regreso_origen_real) > 0
         FROM viaje_tramos WHERE viaje_id=$1 AND eliminado_at IS NULL ORDER BY id FOR UPDATE",
    )
    .bind(id)
    .fetch_all(tx.conexion())
    .await?;
    filas
        .into_iter()
        .map(|(id, numero, estado, reales)| {
            let estado = EstadoTramo::leer(&estado)
                .ok_or_else(|| Error::Protocol("Estado de tramo inválido".into()))?;
            Ok(Tramo {
                id,
                numero,
                estado,
                reales,
            })
        })
        .collect()
}

pub async fn estado_tramo(tx: &mut Tx, viaje: i64, t: Tramo) -> Result<(), Error> {
    sqlx::query_scalar::<_, i64>(
        "UPDATE viaje_tramos SET estado=$3::text::viaje_tramos_estado
        WHERE viaje_id=$1 AND id=$2 AND eliminado_at IS NULL RETURNING id",
    )
    .bind(viaje)
    .bind(t.id)
    .bind(t.estado.texto())
    .fetch_one(tx.conexion())
    .await?;
    Ok(())
}

pub async fn estado_viaje(tx: &mut Tx, id: i64, estado: &str) -> Result<(), Error> {
    sqlx::query_scalar::<_, i64>(
        "UPDATE viajes SET estado=$2::text::viajes_estado
         WHERE id=$1 AND eliminado_at IS NULL RETURNING id",
    )
    .bind(id)
    .bind(estado)
    .fetch_one(tx.conexion())
    .await?;
    Ok(())
}

/// Se envían únicamente las siete columnas ya validadas. PostgreSQL interpreta
/// cada instante con su desfase y compara instantes, no la grafía del JSON.
#[derive(sqlx::FromRow)]
pub struct Captura {
    pub antes: String,
    pub despues: String,
    pub cambio_real: bool,
    pub quedan_reales: bool,
}

fn reales(prefijo: &str) -> String {
    format!(
        "{prefijo}.salida_patio_real, {prefijo}.cita_carga_real,
             {prefijo}.salida_carga_real, {prefijo}.descarga_real,
             {prefijo}.vacio_real, {prefijo}.regreso_origen_real"
    )
}

fn valores(prefijo: &str) -> String {
    let campos = [
        "salida_patio_real",
        "cita_carga_real",
        "salida_carga_real",
        "descarga_real",
        "vacio_real",
        "regreso_origen_real",
    ]
    .map(|campo| format!("'{campo}', {}", instante(&format!("{prefijo}.{campo}"))))
    .join(", ");
    format!(
        "jsonb_build_object('id', {prefijo}.id, 'estado', {prefijo}.estado, 'operador_monitoreo', {prefijo}.operador_monitoreo, {campos})::text"
    )
}

pub async fn capturar(
    tx: &mut Tx,
    viaje: i64,
    tramo: i64,
    parche: &str,
) -> Result<Option<Captura>, Error> {
    // La fila de base de jsonb_populate_record proporciona los valores omitidos;
    // el nulo explícito sí limpia. El SET solo tiene columnas de seguimiento.
    let sql = format!(
        "WITH propuesta AS (
            SELECT p.* FROM viaje_tramos x,
                   LATERAL jsonb_populate_record(x, $3::text::jsonb) p
             WHERE x.viaje_id=$1 AND x.id=$2 AND x.eliminado_at IS NULL
        )
        UPDATE viaje_tramos t SET
            salida_patio_real=p.salida_patio_real, cita_carga_real=p.cita_carga_real,
            salida_carga_real=p.salida_carga_real, descarga_real=p.descarga_real,
            vacio_real=p.vacio_real, regreso_origen_real=p.regreso_origen_real,
            operador_monitoreo=p.operador_monitoreo
        FROM propuesta p WHERE t.viaje_id=$1 AND t.id=$2
          AND ROW({},t.operador_monitoreo) IS DISTINCT FROM ROW({},p.operador_monitoreo)
        RETURNING {} AS antes, {} AS despues,
           ROW({}) IS DISTINCT FROM ROW({}) AS cambio_real, num_nonnulls({}) > 0 AS quedan_reales",
        reales("t"),
        reales("p"),
        valores("old"),
        valores("new"),
        reales("old"),
        reales("new"),
        reales("new")
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(viaje)
        .bind(tramo)
        .bind(parche)
        .fetch_optional(tx.conexion())
        .await
}

pub async fn gps(
    tx: &mut Tx,
    viaje: i64,
    tramo: i64,
    gps: &str,
) -> Result<(Option<String>, Option<String>, String), Error> {
    let sql = format!(
        "UPDATE viaje_tramos SET gps_estado=$3, gps_timestamp=clock_timestamp()
        WHERE viaje_id=$1 AND id=$2 AND eliminado_at IS NULL
        RETURNING old.gps_estado, {}, {}",
        instante("old.gps_timestamp"),
        instante("new.gps_timestamp")
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(viaje)
        .bind(tramo)
        .bind(gps)
        .fetch_one(tx.conexion())
        .await
}

/// Marcar también al reabrir un completado heredado: ya tuvo un primer cierre.
pub async fn marcar_cierre(tx: &mut Tx, viaje: i64, tramo: i64) -> Result<bool, Error> {
    let resultado = sqlx::query(
        "INSERT INTO cierres_de_tramo (tramo_id,viaje_id) VALUES ($1,$2)
            ON CONFLICT (tramo_id) DO NOTHING",
    )
    .bind(tramo)
    .bind(viaje)
    .execute(tx.conexion())
    .await?;
    Ok(resultado.rows_affected() == 1)
}

#[derive(sqlx::FromRow)]
pub struct Uso {
    pub id: i64,
    pub previo: i64,
    pub usos: i64,
    pub anterior: Option<String>,
    pub ultima: String,
}

pub async fn sumar_uso(tx: &mut Tx, viaje: i64, tramo: i64) -> Result<Option<Uso>, Error> {
    // R13 y R15. Dos viajes pueden recorrer las mismas rutas en orden
    // inverso. Serializar el catálogo del cliente antes de tomar la primera
    // fila y conservar el bloqueo durante todos los cierres de la transacción.
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtextextended('catalogo_rutas:' || cliente_id::text, 0))
         FROM viajes WHERE id = $1 AND (SELECT tracker_es_monitoreo())",
    )
    .bind(viaje)
    .execute(tx.conexion())
    .await?;
    let sql = format!(
        "UPDATE tramos_catalogo c
            SET veces_usada = c.veces_usada + 1, ultima_vez_usada = clock_timestamp()
           FROM viaje_tramos t JOIN viajes v ON t.viaje_id = v.id
          WHERE v.id = $1 AND t.id = $2 AND c.cliente_id = v.cliente_id AND c.activo
            AND c.firma_ruta = {} COLLATE ci_ai
        RETURNING c.id, old.veces_usada AS previo, new.veces_usada AS usos,
                  {} AS anterior, {} AS ultima",
        firma("t"),
        instante("old.ultima_vez_usada"),
        instante("new.ultima_vez_usada")
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(viaje)
        .bind(tramo)
        .fetch_optional(tx.conexion())
        .await
}

pub async fn reapertura(
    tx: &mut Tx,
    viaje: i64,
    estado: &str,
    motivo: &str,
    tramos: &[i64],
) -> Result<i64, Error> {
    sqlx::query_scalar(
        "INSERT INTO viaje_reaperturas (viaje_id, usuario_id, estado_previo, motivo, tramo_ids)
        VALUES ($1,tracker_usuario_actual(),$2,$3,array_to_json($4::bigint[])::text) RETURNING id",
    )
    .bind(viaje)
    .bind(estado)
    .bind(motivo)
    .bind(tramos)
    .fetch_one(tx.conexion())
    .await
}
