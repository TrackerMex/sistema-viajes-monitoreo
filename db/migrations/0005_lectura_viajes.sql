-- ============================================================================
-- 0005_lectura_viajes — lo que necesitan las rutas de lectura de /api/v2
-- (specs/migracion-lectura-viajes).
--
-- 1. Un índice en toda clave foránea (R24): las 4 de 0003 que faltaban, con
--    el nombre que tienen en producción, y sin idx_viaje_tramos_viaje_numero,
--    que repite a la única uq_viaje_tramo (viaje_id, tramo_numero).
-- 2. RLS de seguimiento_despacho y despacho_origen_destino (R21 con la
--    enmienda E1–E2): un rol cliente ve la fila de su cliente_id o, si no
--    tiene cliente, la de un despacho suyo. Una fila con cliente_id de otro
--    cliente no se ve aunque su despacho coincida. Las 26 tablas con RLS de
--    0004 son las mismas, cada una con una sola política de lectura.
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

-- Origen-destino: su cliente, o, sin cliente, el de los despachos con el
-- mismo folio, la misma fecha programada y una unidad del mismo cliente que
-- el despacho con ese económico (el EXISTS de obtener_origen_destino.php, que
-- no mira la papelera). El económico es único por cliente, no entre
-- clientes: si coinciden despachos de varios clientes, la fila es de todos
-- ellos y un rol cliente solo la ve si son todos suyos (E1). La función lo
-- decide sin RLS (SECURITY DEFINER, como las de 0004): bajo la RLS del
-- usuario no se verían los despachos de los demás clientes. En producción
-- cliente_id siempre es NULL.
CREATE FUNCTION tracker_clientes_de_origen_destino(p_folio text, p_unidad text, p_fecha date)
    RETURNS bigint[]
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
    SELECT coalesce(array_agg(DISTINCT d.cliente_id ORDER BY d.cliente_id), '{}')
      FROM despachos d
      JOIN unidades u ON u.id = d.unidad_id AND u.cliente_id = d.cliente_id
     WHERE d.folio = p_folio COLLATE ci_ai
       AND d.fecha_programada = p_fecha
       AND u.economico = p_unidad COLLATE ci_ai
$$;
REVOKE ALL ON FUNCTION tracker_clientes_de_origen_destino(text, text, date) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_clientes_de_origen_destino(text, text, date) TO tracker_app;

DROP POLICY lectura_tracker_app ON despacho_origen_destino;
CREATE POLICY lectura_tracker_app ON despacho_origen_destino FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo())
           OR cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])
           OR (cliente_id IS NULL
               AND (SELECT cardinality(c.ids) > 0
                           AND c.ids <@ (SELECT tracker_clientes_del_usuario())::bigint[]
                      FROM (SELECT tracker_clientes_de_origen_destino(
                                       folio, unidad, fecha_programada) AS ids) c)));
