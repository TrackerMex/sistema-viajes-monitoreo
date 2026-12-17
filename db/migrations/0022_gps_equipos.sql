-- Equipos GPS confirmados (mapa-en-vivo, R2, enmienda del 2026-12-17):
-- qué unidad lleva cada equipo, confirmado por un operador con
-- `tracker-api gps`. La ingesta solo reconoce el identificador de un
-- equipo confirmado y solo desde su confirmación; lo que un cliente
-- escriba en `unidades.equipos` ya no empareja ningún reporte.
--
-- Sin sesión nadie lee ni escribe esta tabla (ni `tracker_app` ni
-- `tracker_servicio`): solo la usa el comando de operador, que se
-- conecta con el rol dueño, y la función de ingesta, que corre como
-- su dueño. Sin llave foránea hacia unidades a propósito: la lista
-- del comando debe poder decir «unidad inexistente» si la unidad se
-- borró después de confirmar el equipo.

CREATE TABLE gps_equipos (
    identificador   text PRIMARY KEY
        CONSTRAINT ck_gps_equipos_normalizado
        CHECK (identificador = lower(btrim(identificador))
               AND char_length(identificador) BETWEEN 1 AND 100),
    unidad_id       bigint NOT NULL,
    confirmado_por  text NOT NULL
        CONSTRAINT ck_gps_equipos_confirmado_por
        CHECK (char_length(btrim(confirmado_por)) BETWEEN 1 AND 100),
    confirmado_at   timestamptz NOT NULL DEFAULT now()
);

ALTER TABLE gps_equipos ENABLE ROW LEVEL SECURITY;
REVOKE ALL ON gps_equipos FROM PUBLIC, tracker_app, tracker_servicio;

-- ----------------------------------------------------------------------------
-- Ingesta (R2): primero el equipo confirmado, después el económico.
-- ----------------------------------------------------------------------------
-- Guarda el reporte de la unidad activa que tenga ese equipo confirmado
-- (con el reporte ya dentro de la ventana de esa confirmación) o, si el
-- identificador no es de ningún equipo confirmado ni está declarado
-- como equipo en `unidades.equipos`, de la única unidad activa con ese
-- económico. Lo declarado sin confirmar no empareja nada. Devuelve 'guardada',
-- 'repetida', 'sin_unidad' o 'ambigua'; nunca de quién es la unidad.
CREATE OR REPLACE FUNCTION tracker_registrar_posicion(
    p_identificador text, p_ts timestamptz, p_lat double precision, p_lng double precision,
    p_velocidad double precision, p_rumbo double precision
) RETURNS text
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
DECLARE
    unidades_halladas bigint[];
    clientes_hallados bigint[];
    unidad_destino bigint;
    cliente_destino bigint;
    filas bigint;
    v_identificador text := btrim(p_identificador);
    equipo record;
BEGIN
    -- Sin identificador no hay unidad que buscar: uno vacío casaría con unos equipos vacíos.
    IF v_identificador IS NULL OR v_identificador = '' THEN
        RETURN 'sin_unidad';
    END IF;
    -- geography no rechaza una latitud de 91: la convierte en 89. NaN es mayor
    -- que cualquier número, así que abs() > 90 también lo detiene.
    IF p_lat IS NULL OR p_lng IS NULL OR abs(p_lat) > 90 OR abs(p_lng) > 180 THEN
        RAISE EXCEPTION 'coordenadas fuera de rango' USING ERRCODE = '22023';
    END IF;
    -- Una posición del futuro taparía a todas las siguientes como la última.
    IF p_ts IS NULL OR p_ts > now() + interval '5 minutes'
       OR p_ts < now() - interval '30 days' THEN
        RAISE EXCEPTION 'instante fuera de ventana' USING ERRCODE = '22023';
    END IF;

    -- Equipo confirmado: manda su unidad, y solo desde la confirmación.
    -- Un reporte anterior es de cuando lo llevaba otra unidad (o ninguna).
    SELECT e.unidad_id, e.confirmado_at
      INTO equipo
      FROM gps_equipos e
     WHERE e.identificador = lower(v_identificador);
    IF FOUND THEN
        -- A segundos: los reportes llegan con esa precisión, y la
        -- confirmación se guarda con microsegundos.
        IF p_ts < date_trunc('second', equipo.confirmado_at) THEN
            RETURN 'sin_unidad';
        END IF;
        SELECT u.id, u.cliente_id INTO unidad_destino, cliente_destino
          FROM unidades u JOIN clientes c ON c.id = u.cliente_id AND c.activo
         WHERE u.id = equipo.unidad_id AND u.activo;
        IF cliente_destino IS NULL THEN
            RETURN 'sin_unidad';
        END IF;
    ELSIF EXISTS (
        SELECT FROM unidades u
         WHERE EXISTS (SELECT FROM regexp_split_to_table(u.equipos, '\s*[,;/|\n]\s*') e
                        WHERE btrim(e) <> '' AND lower(btrim(e)) = lower(v_identificador))
    ) THEN
        -- Declarado como equipo por algún cliente pero sin confirmar:
        -- no se guarda, ni siquiera si además es el económico de una
        -- unidad (un cliente no puede registrarse el equipo ajeno como
        -- su económico para recibir sus posiciones).
        RETURN 'sin_unidad';
    ELSE
        -- Sin equipo confirmado ni declarado: solo el económico empareja.
        SELECT array_agg(u.id), array_agg(u.cliente_id)
          INTO unidades_halladas, clientes_hallados
          FROM unidades u JOIN clientes c ON c.id = u.cliente_id AND c.activo
         WHERE u.activo AND u.economico = v_identificador COLLATE ci_ai;
        IF unidades_halladas IS NULL THEN
            RETURN 'sin_unidad';
        ELSIF cardinality(unidades_halladas) > 1 THEN
            RETURN 'ambigua';
        END IF;
        unidad_destino := unidades_halladas[1];
        cliente_destino := clientes_hallados[1];
    END IF;

    INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo)
    VALUES (unidad_destino, cliente_destino, p_ts,
            ST_SetSRID(ST_MakePoint(p_lng, p_lat), 4326)::geography, p_velocidad, p_rumbo)
    ON CONFLICT (unidad_id, ts) DO NOTHING;
    GET DIAGNOSTICS filas = ROW_COUNT;
    RETURN CASE WHEN filas = 1 THEN 'guardada' ELSE 'repetida' END;
END
$$;

-- ----------------------------------------------------------------------------
-- Auditoría (R2): el evento de un equipo no es de ningún cliente ni viaje.
-- ----------------------------------------------------------------------------
ALTER TABLE bitacora_eventos
    ADD CONSTRAINT ck_bitacora_eventos_gps_equipo CHECK (
        entidad <> 'gps_equipo'
        OR (
            accion IN ('gps_equipo_vinculado', 'gps_equipo_desvinculado')
            AND cliente_id IS NULL AND viaje_id IS NULL AND folio IS NULL
            AND tramo_numero IS NULL AND motivo IS NULL
            AND regla_proponente IS NULL
            AND coalesce(antes, '{}'::jsonb)
                - ARRAY['equipo', 'economico'] = '{}'::jsonb
            AND coalesce(despues, '{}'::jsonb)
                - ARRAY['equipo', 'economico'] = '{}'::jsonb
            AND (accion = 'gps_equipo_vinculado') = (despues IS NOT NULL)
            AND (accion = 'gps_equipo_desvinculado') = (antes IS NOT NULL)
        )
    );

-- Sin política nueva: la lectura de monitoreo ya ve estos eventos (no
-- tienen cliente, así que ningún cliente los ve), y escribirlos con
-- sesión no se permite (sin política de INSERT para tracker_app): los
-- escribe el operador, con el rol dueño.
