//! Versión opaca del viaje para el detalle y `If-Match` (monitoreo, R7).

use crate::db::sesion::TransaccionDeUsuario;

/// La lectura usa la misma fotografía que el detalle. Al escribir, llamar
/// después de bloquear y revalidar el conjunto. El reloj, la paginación y
/// los indicadores calculados no intervienen. No se excluyen tramos de la
/// papelera: tanto su baja como su restauración invalidan la versión previa.
///
/// El formato binario de PostgreSQL preserva tipos, nulos y límites de los
/// campos sin depender de TimeZone (CDMX en el GET y la del pool al guardar).
/// Orden explícito en cada colección. Un evento nuevo, incluso una mera
/// nota que no toca el viaje, también invalida la versión anterior.
///
/// Un rol cliente solo obtiene la de sus viajes (migracion-portal-cliente,
/// R9). Como no lee la bitácora, en la suya los eventos no cuentan: es igual
/// al leer y al escribir, pero no es la que ve monitoreo.
pub async fn viaje(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT encode(sha256(record_send(ROW(
             v,
             ARRAY(SELECT t FROM viaje_tramos t WHERE t.viaje_id = v.id ORDER BY t.id),
             ARRAY(SELECT d FROM viaje_tramos t
                   JOIN despachos d ON d.cliente_id = v.cliente_id
                      AND d.unidad_id = v.unidad_id AND d.folio = v.folio
                      AND d.tramo_numero = t.tramo_numero
                      AND d.fecha_programada = COALESCE(
                         (t.salida_patio AT TIME ZONE 'America/Mexico_City')::date, v.fecha_inicio)
                   WHERE t.viaje_id = v.id ORDER BY d.id),
             ARRAY(SELECT i FROM viaje_incidencias i WHERE i.viaje_id = v.id ORDER BY i.id),
             (SELECT max(e.id) FROM bitacora_eventos e
                WHERE e.viaje_id = v.id AND e.cliente_id = v.cliente_id AND e.entidad = ANY($2))
         ))), 'hex')
         FROM viajes v WHERE v.id = $1
           AND (tracker_es_monitoreo() OR v.cliente_id = ANY(tracker_clientes_del_usuario()))",
    )
    .bind(viaje_id)
    .bind(super::viajes::ENTIDADES_DEL_VIAJE)
    .fetch_optional(tx.conexion())
    .await
}

/// Misma versión en detalle, cola y escritura bajo bloqueo. La fila original
/// puede cambiar durante la convivencia, incluso antes del primer cambio nativo.
/// Ambos alias y el origen son constantes del SQL de la aplicación.
pub(super) fn incidencia(origen: &'static str, fila: &'static str) -> String {
    format!(
        "encode(sha256(record_send(ROW('{origen}'::text, {fila}, COALESCE(e.version, 0)))), 'hex')"
    )
}
