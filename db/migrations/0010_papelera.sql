-- R22–R24. La operación es el conjunto restaurable. Conserva los ids y
-- estados previos y la huella de las filas con sus marcas. Nunca inferir
-- una operación a partir de un folio, motivo o segundo de eliminación.
CREATE TABLE papelera_operaciones (
    operacion_id      uuid PRIMARY KEY,
    viaje_id          bigint NOT NULL,
    incluye_viaje     boolean NOT NULL,
    estado_viaje      viajes_estado NOT NULL,
    tramos            bigint[] NOT NULL,
    estados_tramo     text[] NOT NULL,
    despachos         bigint[] NOT NULL,
    actor_id          bigint NOT NULL,
    eliminado_at      timestamptz NOT NULL,
    motivo            varchar(255) NOT NULL CHECK (btrim(motivo) <> ''),
    huella            text NOT NULL,
    restaurada_at     timestamptz,
    CHECK (cardinality(tramos) = cardinality(estados_tramo)),
    CHECK (incluye_viaje OR cardinality(tramos) = 1)
);

CREATE INDEX papelera_por_viaje ON papelera_operaciones (viaje_id)
    WHERE restaurada_at IS NULL;

-- Solo participan las filas que se eliminaron juntas. Una modificación
-- posterior del padre aún visible se evalúa aparte, bajo bloqueo.
CREATE FUNCTION tracker_huella_papelera(bigint, boolean, bigint[], bigint[])
RETURNS text LANGUAGE sql STABLE SECURITY INVOKER AS $$
    SELECT encode(sha256(record_send(ROW(
        v.cliente_id, v.unidad_id, v.folio, v.fecha_inicio,
        CASE WHEN $2 THEN v END,
        ARRAY(SELECT t FROM viaje_tramos t
              WHERE t.viaje_id = v.id AND t.id = ANY($3) ORDER BY t.id),
        ARRAY(SELECT d FROM despachos d
              WHERE d.id = ANY($4) ORDER BY d.id)
    ))), 'hex')
    FROM viajes v WHERE v.id = $1 AND (SELECT tracker_es_monitoreo())
$$;
REVOKE ALL ON FUNCTION tracker_huella_papelera(bigint, boolean, bigint[], bigint[]) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_huella_papelera(bigint, boolean, bigint[], bigint[]) TO tracker_app;

ALTER TABLE papelera_operaciones ENABLE ROW LEVEL SECURITY;
GRANT SELECT ON papelera_operaciones TO tracker_app;
GRANT INSERT (operacion_id, viaje_id, incluye_viaje, estado_viaje, tramos,
              estados_tramo, despachos, actor_id, eliminado_at, motivo, huella)
    ON papelera_operaciones TO tracker_app;
GRANT UPDATE (restaurada_at) ON papelera_operaciones TO tracker_app;

CREATE POLICY leer_papelera ON papelera_operaciones FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo()));
CREATE POLICY enviar_papelera ON papelera_operaciones FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT tracker_es_monitoreo())
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND actor_id = (SELECT tracker_usuario_actual())
        AND huella = tracker_huella_papelera(viaje_id, incluye_viaje, tramos, despachos)
        AND EXISTS (
            SELECT 1 FROM viajes v WHERE v.id = papelera_operaciones.viaje_id
              AND ((NOT incluye_viaje AND v.eliminado_at IS NULL)
                OR (incluye_viaje AND v.eliminado_at = papelera_operaciones.eliminado_at
                    AND v.eliminado_por_usuario_id = actor_id AND v.eliminado_motivo = motivo))
        )
        AND cardinality(tramos) = (
            SELECT count(*) FROM viaje_tramos t WHERE t.viaje_id = papelera_operaciones.viaje_id
              AND t.id = ANY(papelera_operaciones.tramos)
              AND t.eliminado_at = papelera_operaciones.eliminado_at
              AND t.eliminado_por_usuario_id = actor_id AND t.eliminado_motivo = motivo
        )
        AND cardinality(despachos) = (
            SELECT count(*) FROM despachos d JOIN viajes v
              ON v.id = papelera_operaciones.viaje_id AND v.cliente_id = d.cliente_id
              AND v.unidad_id = d.unidad_id AND v.folio = d.folio
            WHERE d.id = ANY(papelera_operaciones.despachos)
              AND d.eliminado_at = papelera_operaciones.eliminado_at
              AND d.eliminado_por_usuario_id = actor_id AND d.eliminado_motivo = motivo
        )
    );
CREATE POLICY restaurar_papelera ON papelera_operaciones FOR UPDATE TO tracker_app
    USING ((SELECT tracker_es_monitoreo()) AND restaurada_at IS NULL
           AND (SELECT encendida FROM capacidad_escritura WHERE unica))
    WITH CHECK ((SELECT tracker_es_monitoreo()) AND restaurada_at IS NOT NULL
                AND (SELECT encendida FROM capacidad_escritura WHERE unica));

-- Las políticas de viaje y tramo de 0007 ya exigen fase y rol de monitoreo.
GRANT UPDATE (eliminado_at, eliminado_por_usuario_id, eliminado_motivo)
    ON viajes, viaje_tramos, despachos TO tracker_app;

CREATE POLICY papelera_despacho ON despachos FOR UPDATE TO tracker_app
    USING ((SELECT tracker_es_monitoreo())
           AND (SELECT encendida FROM capacidad_escritura WHERE unica))
    WITH CHECK (
        (SELECT tracker_es_monitoreo())
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND ((eliminado_at IS NULL AND eliminado_por_usuario_id IS NULL AND eliminado_motivo IS NULL)
          OR (eliminado_at IS NOT NULL AND eliminado_por_usuario_id = (SELECT tracker_usuario_actual())
              AND btrim(eliminado_motivo) <> ''))
    );

CREATE POLICY evento_papelera ON bitacora_eventos FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT tracker_es_monitoreo())
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND actor_id = (SELECT tracker_usuario_actual())
        AND actor_nombre = (SELECT u.nombre FROM usuarios u WHERE u.id = tracker_usuario_actual())
        AND regla_proponente IS NULL
        AND accion IN ('enviar_papelera', 'restaurar')
        AND EXISTS (
            SELECT 1 FROM viajes v
            WHERE v.id = bitacora_eventos.viaje_id AND v.cliente_id = bitacora_eventos.cliente_id
              AND v.folio::text COLLATE "C" = bitacora_eventos.folio
              AND (
                (entidad = 'viaje' AND entidad_id = v.id AND tramo_numero IS NULL)
                OR (entidad = 'tramo' AND EXISTS (
                    SELECT 1 FROM viaje_tramos t WHERE t.id = bitacora_eventos.entidad_id
                      AND t.viaje_id = v.id AND t.tramo_numero = bitacora_eventos.tramo_numero
                ))
                OR (entidad = 'despacho' AND EXISTS (
                    SELECT 1 FROM despachos d WHERE d.id = bitacora_eventos.entidad_id
                      AND d.cliente_id = v.cliente_id AND d.unidad_id = v.unidad_id
                      AND d.folio = v.folio AND d.tramo_numero = bitacora_eventos.tramo_numero
                ))
              )
        )
    );
