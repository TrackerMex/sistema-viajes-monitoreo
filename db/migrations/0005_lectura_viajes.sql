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

-- R25: el día consultado se cruza con el intervalo del viaje. Los dos
-- brazos del filtro «desde» usan este índice, incluido fecha_fin IS NULL.
CREATE INDEX idx_viajes_fin ON viajes (fecha_fin) WHERE eliminado_at IS NULL;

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

-- Para una fila sin cliente, comprobar todos los despachos candidatos, incluidos
-- los que oculta RLS. Un vínculo explícito no admite sustitutos por coincidencia
-- textual. Sin vínculo, todos los candidatos deben pertenecer al usuario.
-- El llamador solo puede restringir su acceso. Incluso invocada directamente
-- la función devuelve false tanto para una fila ajena como para una inexistente.
CREATE FUNCTION tracker_origen_visible(p_id bigint, p_clientes bigint[])
    RETURNS boolean
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
    SELECT coalesce(bool_and(
               d.cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])
               AND coalesce(d.cliente_id = ANY (p_clientes), false)
           ), false)
      FROM despacho_origen_destino o
      JOIN despachos d ON (o.despacho_id IS NULL OR d.id = o.despacho_id)
                      AND d.folio = o.folio AND d.fecha_programada = o.fecha_programada
      JOIN unidades u ON u.id = d.unidad_id AND u.cliente_id = d.cliente_id
                     AND u.economico = o.unidad
     WHERE o.id = p_id AND o.cliente_id IS NULL
$$;
REVOKE ALL ON FUNCTION tracker_origen_visible(bigint, bigint[]) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_origen_visible(bigint, bigint[]) TO tracker_app;

DROP POLICY lectura_tracker_app ON despacho_origen_destino;
CREATE POLICY lectura_tracker_app ON despacho_origen_destino FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo())
           OR cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])
           OR (cliente_id IS NULL
               AND tracker_origen_visible(id, (SELECT tracker_clientes_del_usuario()))));
