-- Primer cierre efectivo de un tramo (R13). La marca permanece incluso si la
-- ruta no tenía firma o estaba oculta al cerrar. Sin FK a tablas recargables.
CREATE TABLE cierres_de_tramo (
    tramo_id bigint PRIMARY KEY,
    viaje_id bigint NOT NULL
);
ALTER TABLE cierres_de_tramo ENABLE ROW LEVEL SECURITY;
GRANT SELECT, INSERT ON cierres_de_tramo TO tracker_app;
CREATE POLICY ver_cierres ON cierres_de_tramo FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo()));
CREATE POLICY marcar_cierre ON cierres_de_tramo FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND (SELECT tracker_es_monitoreo())
        AND EXISTS (
            SELECT 1 FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id
            WHERE t.id = cierres_de_tramo.tramo_id AND v.id = cierres_de_tramo.viaje_id
              AND t.estado = 'completado' AND t.eliminado_at IS NULL AND v.eliminado_at IS NULL
        )
    );

GRANT UPDATE (veces_usada, ultima_vez_usada) ON tramos_catalogo TO tracker_app;
CREATE POLICY registrar_uso ON tramos_catalogo FOR UPDATE TO tracker_app
    USING (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND (SELECT tracker_es_monitoreo()) AND activo AND firma_ruta IS NOT NULL
    )
    WITH CHECK (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND (SELECT tracker_es_monitoreo()) AND activo AND firma_ruta IS NOT NULL
    );

-- El id y la fecha se generan en la base. El usuario lo determina la sesión.
GRANT INSERT (viaje_id, usuario_id, estado_previo, motivo, tramo_ids)
    ON viaje_reaperturas TO tracker_app;
CREATE POLICY nueva_reapertura ON viaje_reaperturas FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND (SELECT tracker_es_monitoreo())
        AND usuario_id = (SELECT tracker_usuario_actual())
        AND char_length(btrim(motivo)) BETWEEN 10 AND 500
        AND EXISTS (
            SELECT 1 FROM viajes v WHERE v.id = viaje_reaperturas.viaje_id
              AND v.eliminado_at IS NULL
        )
    );

CREATE POLICY evento_cierre_reapertura ON bitacora_eventos FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND (SELECT tracker_es_monitoreo())
        AND actor_id = (SELECT tracker_usuario_actual())
        AND actor_nombre = (SELECT u.nombre FROM usuarios u WHERE u.id = tracker_usuario_actual())
        AND regla_proponente IS NULL
        AND EXISTS (
            SELECT 1 FROM viajes v WHERE v.id = bitacora_eventos.viaje_id
              AND v.eliminado_at IS NULL AND v.cliente_id = bitacora_eventos.cliente_id
              AND v.folio::text COLLATE "C" = bitacora_eventos.folio
        )
        AND (
            (entidad = 'reapertura' AND accion = 'reapertura' AND tramo_numero IS NULL
              AND EXISTS (
                SELECT 1 FROM viaje_reaperturas r
                WHERE r.id = bitacora_eventos.entidad_id AND r.viaje_id = bitacora_eventos.viaje_id
                  AND r.usuario_id = bitacora_eventos.actor_id AND r.motivo = bitacora_eventos.motivo
            ))
            OR (entidad = 'tramo_catalogo' AND accion = 'uso_ruta' AND EXISTS (
                SELECT 1 FROM tramos_catalogo c
                JOIN viaje_tramos t ON t.viaje_id = bitacora_eventos.viaje_id
                JOIN cierres_de_tramo m ON m.tramo_id = t.id AND m.viaje_id = t.viaje_id
                WHERE c.id = bitacora_eventos.entidad_id AND c.activo
                  AND c.cliente_id = bitacora_eventos.cliente_id
                  AND t.tramo_numero = bitacora_eventos.tramo_numero
                  AND t.estado = 'completado' AND t.eliminado_at IS NULL
                  AND c.firma_ruta = lower((
                      btrim(coalesce(t.origen, ''), E' \t\n\r\x0B') || '|' ||
                      btrim(coalesce(t.lugar_carga, ''), E' \t\n\r\x0B') || '|' ||
                      btrim(coalesce(t.destino, ''), E' \t\n\r\x0B')
                  ) COLLATE "und-x-icu") COLLATE ci_ai
            ))
        )
    );
