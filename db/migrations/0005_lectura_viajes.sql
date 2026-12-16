-- ============================================================================
-- 0005_lectura_viajes — lo que necesitan las rutas de lectura de /api/v2
-- (specs/migracion-lectura-viajes).
--
-- 1. Un índice en toda clave foránea (R24): las 4 de 0003 que faltaban, con
--    el nombre que tienen en producción, y sin idx_viaje_tramos_viaje_numero,
--    que repite a la única uq_viaje_tramo (viaje_id, tramo_numero).
-- 2. RLS de seguimiento_despacho y despacho_origen_destino (R21): además de
--    su cliente_id, un rol cliente ve la fila cuyo despacho le es visible,
--    como el filtro de obtener_seguimiento.php y obtener_origen_destino.php.
--    La subconsulta a despachos (y a unidades) pasa por su propia RLS, así
--    que la regla del cliente sigue en un solo lugar. Las 26 tablas con RLS
--    de 0004 son las mismas, cada una con una sola política de lectura.
-- ============================================================================

-- ----------------------------------------------------------------------------
-- 1. Índices de las claves foráneas (R24)
-- ----------------------------------------------------------------------------
CREATE INDEX idx_despachos_created_by ON despachos (created_by);
CREATE INDEX idx_origen_destino_cliente ON despacho_origen_destino (cliente_id);
CREATE INDEX fk_viajes_created_by ON viajes (created_by_usuario_id);
CREATE INDEX idx_informes_cliente ON informes_guardados (cliente_id);

DROP INDEX idx_viaje_tramos_viaje_numero;

-- ----------------------------------------------------------------------------
-- 2. RLS por el despacho visible (R21)
-- ----------------------------------------------------------------------------
-- Seguimiento: su cliente, o, si no tiene, el de su despacho
-- (COALESCE(s.cliente_id, d.cliente_id) del PHP). Una fila sin cliente ni
-- despacho solo la ve monitoreo.
DROP POLICY lectura_tracker_app ON seguimiento_despacho;
CREATE POLICY lectura_tracker_app ON seguimiento_despacho FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo())
           OR cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])
           OR (cliente_id IS NULL
               AND EXISTS (SELECT 1
                             FROM despachos d
                            WHERE d.id = seguimiento_despacho.despacho_id)));

-- Origen-destino: su cliente, o un despacho visible con el mismo folio, la
-- misma fecha programada y una unidad con ese económico (el EXISTS del PHP,
-- que no mira la papelera del despacho). En producción cliente_id siempre es
-- NULL: sin esto, un cliente no vería ningún registro.
DROP POLICY lectura_tracker_app ON despacho_origen_destino;
CREATE POLICY lectura_tracker_app ON despacho_origen_destino FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo())
           OR cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])
           OR EXISTS (SELECT 1
                        FROM despachos d
                        JOIN unidades u ON u.id = d.unidad_id
                       WHERE d.folio = despacho_origen_destino.folio
                         AND d.fecha_programada = despacho_origen_destino.fecha_programada
                         AND u.economico = despacho_origen_destino.unidad));
