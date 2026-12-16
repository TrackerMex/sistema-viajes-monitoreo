-- R17–R21. El importador reemplaza las dos tablas de origen. Sin FK ni
-- backfill, siempre se lee partiendo de la fila original y su padre.
CREATE TABLE estados_incidencia (
    origen        text NOT NULL CHECK (origen IN ('viaje', 'seguimiento')),
    incidencia_id bigint NOT NULL,
    estado        text NOT NULL DEFAULT 'abierta'
                  CHECK (estado IN ('abierta', 'en_seguimiento', 'resuelta')),
    importada     boolean NOT NULL,
    version       bigint NOT NULL DEFAULT 1 CHECK (version > 0),
    anulada       boolean NOT NULL DEFAULT false,
    PRIMARY KEY (origen, incidencia_id)
);
-- El motivo de anulación solo se almacena en bitacora_eventos (monitoreo).
ALTER TABLE estados_incidencia ENABLE ROW LEVEL SECURITY;
GRANT SELECT ON estados_incidencia TO tracker_app;
GRANT INSERT (origen, incidencia_id, importada) ON estados_incidencia TO tracker_app;
GRANT UPDATE (estado, version, anulada) ON estados_incidencia TO tracker_app;

-- La RLS del padre filtra el cliente efectivo también en seguimiento.
CREATE POLICY estado_visible ON estados_incidencia FOR SELECT TO tracker_app
    USING (
        (origen = 'viaje' AND EXISTS (
            SELECT FROM viaje_incidencias i JOIN viaje_tramos t
                ON t.id = i.tramo_id AND t.viaje_id = i.viaje_id
            WHERE i.id = estados_incidencia.incidencia_id
        ))
        OR (origen = 'seguimiento' AND EXISTS (
            SELECT FROM seguimiento_incidencias i
            WHERE i.id = estados_incidencia.incidencia_id
        ))
    );

CREATE POLICY materializar_estado ON estados_incidencia FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT tracker_es_monitoreo()) AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND (
            (origen = 'viaje' AND EXISTS (
                SELECT FROM viaje_incidencias i JOIN viaje_tramos t
                    ON t.id = i.tramo_id AND t.viaje_id = i.viaje_id
                JOIN viajes v ON v.id = i.viaje_id
                WHERE i.id = estados_incidencia.incidencia_id
                  AND t.eliminado_at IS NULL AND v.eliminado_at IS NULL
                  AND (importada OR i.creado_por = tracker_usuario_actual())
            ))
            OR (origen = 'seguimiento' AND importada AND EXISTS (
                SELECT FROM seguimiento_incidencias i
                JOIN seguimiento_despacho s ON s.id = i.seguimiento_id
                LEFT JOIN despachos d ON d.id = s.despacho_id
                WHERE i.id = estados_incidencia.incidencia_id AND d.eliminado_at IS NULL
            ))
        )
    );

CREATE POLICY actualizar_estado ON estados_incidencia FOR UPDATE TO tracker_app
    USING ((SELECT tracker_es_monitoreo()) AND NOT anulada
        AND (SELECT encendida FROM capacidad_escritura WHERE unica))
    WITH CHECK ((SELECT tracker_es_monitoreo()) AND (SELECT encendida FROM capacidad_escritura WHERE unica));

GRANT INSERT (viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, creado_por)
    ON viaje_incidencias TO tracker_app;
CREATE POLICY registrar_incidencia ON viaje_incidencias FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT tracker_es_monitoreo()) AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND creado_por = (SELECT tracker_usuario_actual())
        AND EXISTS (
            SELECT FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id
            WHERE t.id = viaje_incidencias.tramo_id AND t.viaje_id = viaje_incidencias.viaje_id
              AND t.eliminado_at IS NULL AND v.eliminado_at IS NULL
              AND v.estado IN ('planificado', 'en_curso')
              AND t.estado IN ('pendiente', 'en_curso')
        )
    );

CREATE POLICY evento_incidencia ON bitacora_eventos FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT tracker_es_monitoreo()) AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND actor_id = (SELECT tracker_usuario_actual())
        AND actor_nombre = (SELECT u.nombre FROM usuarios u WHERE u.id = tracker_usuario_actual())
        AND regla_proponente IS NULL
        AND (accion <> 'anular_incidencia' OR length(btrim(motivo)) BETWEEN 1 AND 255)
        AND (
            (entidad = 'incidencia'
             AND accion IN ('registrar_incidencia', 'estado_incidencia', 'anular_incidencia')
             AND EXISTS (
                SELECT FROM viaje_incidencias i
                JOIN viaje_tramos t ON t.id = i.tramo_id AND t.viaje_id = i.viaje_id
                JOIN viajes v ON v.id = i.viaje_id
                WHERE i.id = bitacora_eventos.entidad_id
                  AND t.eliminado_at IS NULL AND v.eliminado_at IS NULL
                  AND v.id = bitacora_eventos.viaje_id
                  AND v.cliente_id = bitacora_eventos.cliente_id
                  AND v.folio::text COLLATE "C" = bitacora_eventos.folio
                  AND t.tramo_numero = bitacora_eventos.tramo_numero
             ))
            OR (entidad = 'incidencia_seguimiento' AND viaje_id IS NULL
                AND accion IN ('estado_incidencia', 'anular_incidencia')
                AND EXISTS (
                    SELECT FROM seguimiento_incidencias i
                    JOIN seguimiento_despacho s ON s.id = i.seguimiento_id
                    LEFT JOIN despachos d ON d.id = s.despacho_id
                    WHERE i.id = bitacora_eventos.entidad_id AND d.eliminado_at IS NULL
                      AND COALESCE(s.cliente_id, d.cliente_id) IS NOT DISTINCT FROM bitacora_eventos.cliente_id
                      AND s.folio::text COLLATE "C" = bitacora_eventos.folio
                      AND d.tramo_numero IS NOT DISTINCT FROM bitacora_eventos.tramo_numero
                ))
        )
    );
