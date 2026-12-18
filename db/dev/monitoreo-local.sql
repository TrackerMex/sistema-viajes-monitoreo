-- Solo el proyecto desechable de scripts/tracker-local --monitoreo.
BEGIN;
SET LOCAL TIME ZONE 'America/Mexico_City';

DO $$
DECLARE
    operador_local bigint;
    unidad_local bigint;
    viaje_local bigint;
    salida timestamptz := current_date + time '08:00';
BEGIN
    IF current_database() <> 'tracker_local' OR current_user <> 'tracker'
       OR (SELECT encendida FROM capacidad_escritura WHERE unica) IS DISTINCT FROM true
       OR NOT EXISTS (SELECT FROM usuario_clientes WHERE usuario_id = 5 AND cliente_id = 2)
       OR NOT EXISTS (SELECT FROM vinculos_clerk WHERE usuario_id = 4 AND clerk_user_id = 'user_escenario4') THEN
        RAISE EXCEPTION 'Falta el escenario de monitoreo local';
    END IF;

    INSERT INTO vinculos_clerk (usuario_id, clerk_user_id)
    VALUES (1, 'user_escenario1'), (5, 'user_escenario5')
    ON CONFLICT (usuario_id) DO NOTHING;

    INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por)
    SELECT id, (CASE id WHEN 1 THEN 'admin' ELSE 'cliente_editor' END)::rol_usuario,
           role, 'Entorno local de monitoreo'
    FROM usuarios WHERE id IN (1, 5)
    ON CONFLICT (usuario_id) DO NOTHING;

    -- Un viaje con recursos exclusivos. Ayer se capturó la programación
    -- de hoy, por lo que el editor puede solicitar cambios en este despacho.
    INSERT INTO operadores (cliente_id, nombre) VALUES (2, 'Lucía Castillo')
    RETURNING id INTO operador_local;
    INSERT INTO unidades (cliente_id, economico, operador, operador_id)
    VALUES (2, 'LB-701', 'Lucía Castillo', operador_local) RETURNING id INTO unidad_local;
    INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, created_by_usuario_id)
    VALUES (2, unidad_local, 'LB-0701', current_date, current_date, 5)
    RETURNING id INTO viaje_local;
    INSERT INTO viaje_tramos (viaje_id, tramo_numero, ruta, origen, lugar_carga, destino,
                              salida_patio, cita_carga, salida_carga, descarga_programada)
    VALUES (viaje_local, 1, 'LEO-QRO', 'Patio León', 'Planta Silao', 'Patio Querétaro',
            salida, salida + interval '1 hour', salida + interval '2 hours', salida + interval '6 hours');
    INSERT INTO despachos (cliente_id, unidad_id, folio, fecha_programada, tramo_numero,
                           ruta, origen, lugar_carga, destino, salida_patio_programada,
                           cita_carga, salida_carga_programada, descarga_programada, planificador_creado_at)
    SELECT 2, unidad_local, 'LB-0701', current_date, tramo_numero, ruta, origen, lugar_carga, destino,
           salida_patio, cita_carga, salida_carga, descarga_programada, salida - interval '1 day'
    FROM viaje_tramos WHERE viaje_id = viaje_local;
END
$$;
COMMIT;
