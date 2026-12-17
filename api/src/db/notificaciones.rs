//! Acceso del detector sin sesión y consultas de monitoreo con RLS.
use super::{formato::segundos, sesion::TransaccionDeUsuario};
use sqlx::{Postgres, Transaction};
use std::time::SystemTime;

pub async fn detectar(
    tx: &mut Transaction<'_, Postgres>,
    ahora: SystemTime,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_detectar_planificaciones(to_timestamp($1::float8))")
        .bind(segundos(ahora))
        .fetch_one(&mut **tx)
        .await
}

#[derive(sqlx::FromRow)]
pub struct Fila {
    pub id: i64,
    pub cliente_id: i64,
    pub cliente: String,
    pub nombre: Option<String>,
    pub email: Option<String>,
    pub lote_fecha: String,
    pub total_viajes: i64,
    pub viajes_leidos: i64,
    pub fecha_viaje_desde: Option<String>,
    pub fecha_viaje_hasta: Option<String>,
    pub registrado_at: String,
    pub no_leidas: i64,
}

/// El contador de ventana se evalúa antes del LIMIT. Una sola foto también
/// para las respuestas de las marcas, cuya transacción usa READ COMMITTED.
pub async fn listar(
    tx: &mut TransaccionDeUsuario,
    ahora: SystemTime,
) -> Result<Vec<Fila>, sqlx::Error> {
    sqlx::query_as(
        r#"SELECT n.id, n.cliente_id, c.nombre AS cliente, u.nombre, u.email,
                  to_char(n.lote_fecha, 'YYYY-MM-DD') AS lote_fecha,
                  n.total_viajes, COALESCE(l.viajes_leidos, 0) AS viajes_leidos,
                  to_char(n.fecha_viaje_desde, 'YYYY-MM-DD') AS fecha_viaje_desde,
                  to_char(n.fecha_viaje_hasta, 'YYYY-MM-DD') AS fecha_viaje_hasta,
                  to_char(n.registrado_at, 'YYYY-MM-DD"T"HH24:MI:SSTZH:TZM') AS registrado_at,
                  COUNT(*) FILTER (WHERE n.total_viajes > COALESCE(l.viajes_leidos, 0))
                      OVER () AS no_leidas
             FROM notificaciones n
             JOIN clientes c ON c.id = n.cliente_id
             LEFT JOIN usuarios u ON u.id = n.creador_usuario_id
             LEFT JOIN notificacion_lecturas l ON l.notificacion_id = n.id
                  AND l.usuario_id = (SELECT tracker_usuario_actual())
            WHERE (SELECT tracker_es_monitoreo())
              AND n.tipo = 'planificacion_registrada'
              AND n.registrado_at >= to_timestamp($1::float8) - INTERVAL '14 days'
            ORDER BY n.registrado_at DESC, n.id DESC
            LIMIT 30"#,
    )
    .bind(segundos(ahora))
    .fetch_all(tx.conexion())
    .await
}

/// El orden común de los ids evita interbloqueos entre dos marcas múltiples.
/// Las marcas comparten la clave «tracknot» de 0014. El detector no puede
/// cambiar los totales entre el marcado y su respuesta, ni introducir un
/// lote nuevo a media operación de «Marcar todas».
pub async fn marcar(
    tx: &mut TransaccionDeUsuario,
    ids: Option<&[i64]>,
    ahora: SystemTime,
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock_shared(0x7472_6163_6b6e_6f74)")
        .execute(tx.conexion())
        .await?;
    sqlx::query(
        "INSERT INTO notificacion_lecturas (usuario_id, notificacion_id, viajes_leidos, leida_at)
         SELECT tracker_usuario_actual(), n.id, n.total_viajes, to_timestamp($1::float8)
           FROM notificaciones n
          WHERE (SELECT tracker_es_monitoreo())
            AND n.tipo = 'planificacion_registrada'
            AND CASE WHEN $2::bigint[] IS NULL
                     THEN n.registrado_at >= to_timestamp($1::float8) - INTERVAL '14 days'
                     ELSE n.id = ANY($2) END
          ORDER BY n.id
         ON CONFLICT (usuario_id, notificacion_id) DO UPDATE
            SET viajes_leidos = EXCLUDED.viajes_leidos, leida_at = EXCLUDED.leida_at",
    )
    .bind(segundos(ahora))
    .bind(ids)
    .execute(tx.conexion())
    .await?;
    Ok(())
}
