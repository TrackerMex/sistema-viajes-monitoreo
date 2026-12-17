-- Planificaciones registradas (R1, R2, R9, R11). La política de lectura de
-- 0004 se conserva. Solo monitoreo puede guardar su propio avance tras el corte.
GRANT SELECT, INSERT, UPDATE ON notificacion_lecturas TO tracker_app;

CREATE POLICY insertar_lectura ON notificacion_lecturas FOR INSERT TO tracker_app
    WITH CHECK (
        usuario_id = (SELECT tracker_usuario_actual())
        AND (SELECT tracker_es_monitoreo())
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
    );

CREATE POLICY actualizar_lectura ON notificacion_lecturas FOR UPDATE TO tracker_app
    USING (
        usuario_id = (SELECT tracker_usuario_actual())
        AND (SELECT tracker_es_monitoreo())
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
    )
    WITH CHECK (
        usuario_id = (SELECT tracker_usuario_actual())
        AND (SELECT tracker_es_monitoreo())
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
    );

-- Una sola operación acotada. El servicio no elige los viajes, los clientes,
-- los totales ni la referencia. Tampoco recibe acceso a las tablas de origen.
CREATE FUNCTION tracker_detectar_planificaciones(ahora timestamptz) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER STRICT
    SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    referencia bigint;
    cantidad bigint;
BEGIN
    -- «tracknot», independiente de «trackfas» (0006). También protegemos
    -- llamadas directas a la función, fuera de confirmar_escritura.
    IF NOT pg_try_advisory_xact_lock(0x7472_6163_6b6e_6f74) THEN
        RETURN 0;
    END IF;
    PERFORM pg_advisory_xact_lock_shared(0x7472_6163_6b66_6173);
    IF current_setting('transaction_isolation') <> 'read committed'
        OR NOT EXISTS (SELECT FROM capacidad_escritura WHERE unica AND encendida) THEN
        RETURN 0;
    END IF;

    INSERT INTO notificaciones_estado (clave, valor)
    SELECT 'planificacion_baseline_viaje_id', COALESCE(MAX(id), 0)
    FROM viajes
    ON CONFLICT (clave) DO NOTHING;

    SELECT GREATEST(valor, (SELECT MAX(viaje_id) - 10000 FROM notificacion_viajes))
    INTO STRICT referencia
    FROM notificaciones_estado
    WHERE clave = 'planificacion_baseline_viaje_id';

    WITH candidatos AS MATERIALIZED (
        SELECT v.id,
               v.cliente_id,
               COALESCE(v.created_by_usuario_id, 0) AS creador_usuario_id,
               v.fecha_inicio,
               COALESCE(v.fecha_fin, v.fecha_inicio) AS fecha_fin,
               LEAST(v.created_at, ahora) AS registrado_at,
               (LEAST(v.created_at, ahora) AT TIME ZONE 'America/Mexico_City')::date AS lote_fecha
        FROM viajes v
        JOIN clientes c ON c.id = v.cliente_id AND c.activo
        LEFT JOIN usuarios u ON u.id = v.created_by_usuario_id
        LEFT JOIN accesos_efectivos a ON a.usuario_id = u.id
        WHERE v.id > referencia
          AND v.eliminado_at IS NULL
          AND u.role IS DISTINCT FROM 'admin'
          AND a.rol_efectivo IS DISTINCT FROM 'admin'
          AND a.rol_efectivo IS DISTINCT FROM 'monitorista'
          AND NOT EXISTS (SELECT FROM notificacion_viajes nv WHERE nv.viaje_id = v.id)
        ORDER BY v.id
        LIMIT 2000
    ), lotes AS (
        INSERT INTO notificaciones AS n (
            tipo, cliente_id, creador_usuario_id, lote_fecha, total_viajes,
            fecha_viaje_desde, fecha_viaje_hasta, ultimo_viaje_id, registrado_at
        )
        SELECT 'planificacion_registrada',
               cliente_id,
               creador_usuario_id,
               lote_fecha,
               COUNT(*),
               MIN(fecha_inicio),
               MAX(fecha_fin),
               MAX(id),
               MAX(registrado_at)
        FROM candidatos
        GROUP BY cliente_id, creador_usuario_id, lote_fecha
        -- El PHP asigna los ids en el orden de aparición del primer viaje.
        ORDER BY MIN(id)
        ON CONFLICT (tipo, cliente_id, creador_usuario_id, lote_fecha) DO UPDATE
        SET total_viajes = n.total_viajes + EXCLUDED.total_viajes,
            fecha_viaje_desde = LEAST(n.fecha_viaje_desde, EXCLUDED.fecha_viaje_desde),
            fecha_viaje_hasta = GREATEST(n.fecha_viaje_hasta, EXCLUDED.fecha_viaje_hasta),
            ultimo_viaje_id = GREATEST(n.ultimo_viaje_id, EXCLUDED.ultimo_viaje_id),
            registrado_at = GREATEST(n.registrado_at, EXCLUDED.registrado_at)
        RETURNING n.id, n.cliente_id, n.creador_usuario_id, n.lote_fecha
    )
    -- No ignorar conflictos: si un vínculo falla, se revierte también el total.
    INSERT INTO notificacion_viajes (viaje_id, notificacion_id)
    SELECT c.id, l.id
    FROM candidatos c
    JOIN lotes l USING (cliente_id, creador_usuario_id, lote_fecha);

    GET DIAGNOSTICS cantidad = ROW_COUNT;
    RETURN cantidad;
END
$$;

REVOKE ALL ON FUNCTION tracker_detectar_planificaciones(timestamptz) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_detectar_planificaciones(timestamptz) TO tracker_servicio;
