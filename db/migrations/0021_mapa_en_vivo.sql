-- ============================================================================
-- 0021_mapa_en_vivo — lugares fijos y posiciones GPS (specs/mapa-en-vivo, R1–R6
-- y R12).
--
-- Las dos tablas viven solo en PostgreSQL: el importador no las conoce y se
-- escriben también durante la convivencia. Sin FK hacia unidades ni clientes,
-- como las demás tablas nativas (0007).
--
-- 1. ubicaciones: coordenadas de un lugar, por su texto normalizado.
-- 2. posiciones_gps: cada reporte de una unidad, con el cliente que tenía.
-- 3. Permisos y RLS: un cliente lee sus posiciones; las ubicaciones, solo
--    monitoreo. Nadie con sesión escribe posiciones.
-- 4. Reglas del viaje que comparten las rutas con sesión y el enlace público.
-- 5. Lo que corre sin sesión: recibir una posición, purgar y el mapa del enlace.
-- 6. Auditoría del cambio de una ubicación.
-- ============================================================================

-- ----------------------------------------------------------------------------
-- 1. Lugares fijos
-- ----------------------------------------------------------------------------
-- La clave con la que el texto de un tramo encuentra su ubicación: minúsculas,
-- sin acentos y con un solo espacio. NULL si no hay texto.
CREATE FUNCTION tracker_normalizar_lugar(p_texto text) RETURNS text
    LANGUAGE sql IMMUTABLE PARALLEL SAFE
    SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT nullif(btrim(regexp_replace(
               regexp_replace(normalize(lower(p_texto COLLATE "und-x-icu"), NFD),
                              '[\u0300-\u036f]', '', 'g'),
               '\s+', ' ', 'g')), '')
$$;

CREATE TABLE ubicaciones (
    id                bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    texto_normalizado text        NOT NULL,
    etiqueta          text        NOT NULL,
    punto             geography(Point, 4326) NOT NULL,
    geocerca          geography(Polygon, 4326),
    fuente            text        NOT NULL DEFAULT 'manual',
    verificado        boolean     NOT NULL DEFAULT false,
    created_at        timestamptz NOT NULL DEFAULT now(),
    updated_at        timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT uq_ubicaciones_texto UNIQUE (texto_normalizado),
    CONSTRAINT ck_ubicaciones_texto CHECK (
        texto_normalizado IS NOT DISTINCT FROM tracker_normalizar_lugar(texto_normalizado)
    ),
    CONSTRAINT ck_ubicaciones_etiqueta CHECK (
        btrim(etiqueta) <> '' AND char_length(etiqueta) <= 150
    ),
    CONSTRAINT ck_ubicaciones_fuente CHECK (btrim(fuente) <> '')
);

CREATE INDEX idx_ubicaciones_punto ON ubicaciones USING gist (punto);
CREATE INDEX idx_ubicaciones_geocerca ON ubicaciones USING gist (geocerca);

CREATE TRIGGER trg_ubicaciones_updated_at
    BEFORE UPDATE ON ubicaciones
    FOR EACH ROW EXECUTE FUNCTION tocar_updated_at();

-- ----------------------------------------------------------------------------
-- 2. Posiciones de las unidades
-- ----------------------------------------------------------------------------
CREATE TABLE posiciones_gps (
    id         bigint           GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    unidad_id  bigint           NOT NULL,
    cliente_id bigint           NOT NULL,
    ts         timestamptz      NOT NULL,
    punto      geography(Point, 4326) NOT NULL,
    velocidad  double precision NOT NULL,
    rumbo      double precision NOT NULL,
    created_at timestamptz      NOT NULL DEFAULT now(),
    CONSTRAINT ck_posiciones_gps_velocidad CHECK (
        velocidad >= 0 AND velocidad < 'Infinity'
    ),
    CONSTRAINT ck_posiciones_gps_rumbo CHECK (rumbo BETWEEN 0 AND 360)
);

COMMENT ON COLUMN posiciones_gps.cliente_id IS
    'El cliente de la unidad al recibir el reporte: si la unidad cambia de cliente, su historial no.';

-- Un solo índice para no repetir un reporte y para leer del más nuevo al más viejo.
CREATE UNIQUE INDEX uq_posiciones_gps_unidad_ts ON posiciones_gps (unidad_id, ts DESC);
-- La última posición de una unidad con su cliente actual. Sin el cliente en el
-- índice, una unidad recién reasignada haría recorrer el historial del anterior.
CREATE INDEX idx_posiciones_gps_ultima ON posiciones_gps (unidad_id, cliente_id, ts DESC);
CREATE INDEX idx_posiciones_gps_ts ON posiciones_gps (ts);
CREATE INDEX idx_posiciones_gps_punto ON posiciones_gps USING gist (punto);

-- ----------------------------------------------------------------------------
-- 3. Permisos y RLS
-- ----------------------------------------------------------------------------
ALTER TABLE ubicaciones ENABLE ROW LEVEL SECURITY;
ALTER TABLE posiciones_gps ENABLE ROW LEVEL SECURITY;

GRANT SELECT ON ubicaciones, posiciones_gps TO tracker_app;
GRANT UPDATE (etiqueta, punto, fuente, verificado) ON ubicaciones TO tracker_app;

CREATE POLICY ver_ubicaciones ON ubicaciones FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo()));
CREATE POLICY cambiar_ubicacion ON ubicaciones FOR UPDATE TO tracker_app
    USING ((SELECT tracker_es_monitoreo()))
    WITH CHECK ((SELECT tracker_es_monitoreo()));

CREATE POLICY ver_posiciones ON posiciones_gps FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo())
           OR cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]));

-- ----------------------------------------------------------------------------
-- 4. Reglas del viaje
-- ----------------------------------------------------------------------------
-- Las dos primeras leen con los permisos de quien las llama.

-- El tramo del que salen la ETA y el avance, con la regla de Mis viajes: el
-- primero en curso; si no hay, el primero pendiente; si no, el último. Los
-- cancelados solo cuentan si el viaje entero está cancelado.
CREATE FUNCTION tracker_tramo_en_curso(p_viaje bigint) RETURNS bigint
    LANGUAGE sql STABLE
    SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT t.id
      FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id
     WHERE t.viaje_id = p_viaje AND t.eliminado_at IS NULL
       AND (t.estado <> 'cancelado' OR v.estado = 'cancelado')
     ORDER BY CASE t.estado WHEN 'en_curso' THEN 0 WHEN 'pendiente' THEN 1 ELSE 2 END,
              CASE WHEN t.estado IN ('en_curso', 'pendiente')
                   THEN t.tramo_numero ELSE -t.tramo_numero END,
              t.id
     LIMIT 1
$$;

-- Desde cuándo y hasta cuándo una posición de la unidad es de este viaje: del
-- primer real capturado al último. Sin reales, inicio es NULL y ninguna lo es;
-- con el viaje abierto, fin es NULL.
CREATE FUNCTION tracker_ventana_del_viaje(p_viaje bigint)
    RETURNS TABLE (inicio timestamptz, fin timestamptz)
    LANGUAGE sql STABLE ROWS 1
    SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT min(LEAST(t.salida_patio_real, t.cita_carga_real, t.salida_carga_real,
                     t.descarga_real, t.vacio_real, t.regreso_origen_real)),
           CASE WHEN v.estado IN ('completado', 'cancelado')
                THEN max(GREATEST(t.salida_patio_real, t.cita_carga_real, t.salida_carga_real,
                                  t.descarga_real, t.vacio_real, t.regreso_origen_real)) END
      FROM viajes v
      JOIN viaje_tramos t ON t.viaje_id = v.id AND t.eliminado_at IS NULL
           AND (t.estado <> 'cancelado' OR v.estado = 'cancelado')
     WHERE v.id = p_viaje
     GROUP BY v.estado
$$;

-- Las coordenadas de origen, carga y destino de unos tramos. Un cliente no lee
-- ubicaciones, así que corre como el dueño y comprueba aquí de quién es cada tramo.
CREATE FUNCTION tracker_lugares_de_tramos(p_tramos bigint[])
    RETURNS TABLE (tramo_id bigint, origen geography, carga geography, destino geography)
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT t.id, o.punto, c.punto, d.punto
      FROM viaje_tramos t
      JOIN viajes v ON v.id = t.viaje_id
      LEFT JOIN ubicaciones o ON o.texto_normalizado = tracker_normalizar_lugar(t.origen)
      LEFT JOIN ubicaciones c ON c.texto_normalizado = tracker_normalizar_lugar(t.lugar_carga)
      LEFT JOIN ubicaciones d ON d.texto_normalizado = tracker_normalizar_lugar(t.destino)
     WHERE t.id = ANY (p_tramos)
       AND t.eliminado_at IS NULL AND v.eliminado_at IS NULL
       AND ((SELECT tracker_es_monitoreo())
            OR v.cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]))
$$;

-- ----------------------------------------------------------------------------
-- 5. Sin sesión: solo tracker_servicio
-- ----------------------------------------------------------------------------
-- Guarda el reporte de la unidad activa que tenga ese económico o ese equipo.
-- El económico puede repetirse entre clientes: si el identificador no señala a
-- una sola unidad, no guarda nada. Devuelve 'guardada', 'repetida',
-- 'sin_unidad' o 'ambigua'; nunca de quién es la unidad.
CREATE FUNCTION tracker_registrar_posicion(
    p_identificador text, p_ts timestamptz, p_lat double precision, p_lng double precision,
    p_velocidad double precision, p_rumbo double precision
) RETURNS text
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
DECLARE
    unidades_halladas bigint[];
    clientes_hallados bigint[];
    filas bigint;
    v_identificador text := btrim(p_identificador);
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
    SELECT array_agg(u.id), array_agg(u.cliente_id)
      INTO unidades_halladas, clientes_hallados
      FROM unidades u JOIN clientes c ON c.id = u.cliente_id AND c.activo
     WHERE u.activo
       AND (u.economico = v_identificador COLLATE ci_ai
            OR EXISTS (SELECT FROM regexp_split_to_table(u.equipos, '\s*[,;/|\n]\s*') e
                        WHERE btrim(e) <> '' AND lower(btrim(e)) = lower(v_identificador)));
    IF unidades_halladas IS NULL THEN
        RETURN 'sin_unidad';
    ELSIF cardinality(unidades_halladas) > 1 THEN
        RETURN 'ambigua';
    END IF;

    INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo)
    VALUES (unidades_halladas[1], clientes_hallados[1], p_ts,
            ST_SetSRID(ST_MakePoint(p_lng, p_lat), 4326)::geography, p_velocidad, p_rumbo)
    ON CONFLICT (unidad_id, ts) DO NOTHING;
    GET DIAGNOSTICS filas = ROW_COUNT;
    RETURN CASE WHEN filas = 1 THEN 'guardada' ELSE 'repetida' END;
END
$$;

-- Borra hasta p_lote posiciones de más de 90 días y dice cuántas. El plazo está
-- aquí y no puede acortarse: un reloj adelantado en la API no borra de más.
CREATE FUNCTION tracker_purgar_posiciones(p_ahora timestamptz, p_lote integer) RETURNS bigint
    LANGUAGE sql SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
    WITH viejas AS (
        SELECT id FROM posiciones_gps
         WHERE ts < LEAST(p_ahora, now()) - interval '90 days'
         ORDER BY ts LIMIT p_lote
           FOR UPDATE SKIP LOCKED
    ), borradas AS (
        DELETE FROM posiciones_gps p USING viejas WHERE p.id = viejas.id RETURNING 1
    )
    SELECT count(*) FROM borradas
$$;

-- El mapa de un enlace activo con mostrar_mapa y el viaje en curso, o ninguna
-- fila. La visibilidad es la de tracker_enlace_publico (0016). La posición solo
-- sale si es de la ventana del viaje: la anterior puede ser de otro viaje.
-- velocidad, inicio y las distancias son para calcular la ETA en la API, que no
-- los publica.
CREATE FUNCTION tracker_enlace_mapa(p_huella text)
    RETURNS TABLE (
        gps_lng double precision, gps_lat double precision, gps_ts text,
        gps_segundos double precision, gps_velocidad double precision,
        gps_rumbo double precision, inicio_segundos double precision,
        metros_restantes double precision, metros_totales double precision,
        origen text, origen_lng double precision, origen_lat double precision,
        carga text, carga_lng double precision, carga_lat double precision,
        destino text, destino_lng double precision, destino_lat double precision
    )
    LANGUAGE sql STABLE SECURITY DEFINER ROWS 1
    SET search_path = pg_catalog, public, pg_temp
    SET timezone = 'America/Mexico_City'
AS $$
    SELECT ST_X(p.punto::geometry), ST_Y(p.punto::geometry),
           to_char(p.ts, 'YYYY-MM-DD"T"HH24:MI:SSTZH:TZM'),
           extract(epoch FROM p.ts)::double precision, p.velocidad, p.rumbo,
           extract(epoch FROM w.inicio)::double precision,
           ST_Distance(p.punto, d.punto), ST_Distance(o.punto, d.punto),
           t.origen::text, ST_X(o.punto::geometry), ST_Y(o.punto::geometry),
           t.lugar_carga::text, ST_X(k.punto::geometry), ST_Y(k.punto::geometry),
           t.destino::text, ST_X(d.punto::geometry), ST_Y(d.punto::geometry)
      FROM enlaces e
      JOIN viajes v ON v.id = e.viaje_id AND v.eliminado_at IS NULL AND v.estado = 'en_curso'
      JOIN clientes c ON c.id = v.cliente_id AND c.activo
      JOIN unidades u ON u.id = v.unidad_id AND u.cliente_id = v.cliente_id AND u.activo
      JOIN viaje_tramos t ON t.id = tracker_tramo_en_curso(v.id)
     CROSS JOIN LATERAL tracker_ventana_del_viaje(v.id) w
      LEFT JOIN ubicaciones o ON o.texto_normalizado = tracker_normalizar_lugar(t.origen)
      LEFT JOIN ubicaciones k ON k.texto_normalizado = tracker_normalizar_lugar(t.lugar_carga)
      LEFT JOIN ubicaciones d ON d.texto_normalizado = tracker_normalizar_lugar(t.destino)
      LEFT JOIN LATERAL (
          SELECT g.punto, g.ts, g.velocidad, g.rumbo
            FROM posiciones_gps g
           WHERE g.unidad_id = u.id AND g.cliente_id = u.cliente_id AND g.ts >= w.inicio
             AND g.ts <= now() + interval '5 minutes'
           ORDER BY g.ts DESC LIMIT 1
      ) p ON true
     WHERE e.token_hash = p_huella AND e.mostrar_mapa
       AND e.revocado_en IS NULL AND e.vence_el > now()
$$;

REVOKE ALL ON FUNCTION
    tracker_normalizar_lugar(text), tracker_tramo_en_curso(bigint),
    tracker_ventana_del_viaje(bigint), tracker_lugares_de_tramos(bigint[]),
    tracker_registrar_posicion(text, timestamptz, double precision, double precision,
                               double precision, double precision),
    tracker_purgar_posiciones(timestamptz, integer), tracker_enlace_mapa(text)
    FROM PUBLIC;
GRANT EXECUTE ON FUNCTION
    tracker_normalizar_lugar(text), tracker_tramo_en_curso(bigint),
    tracker_ventana_del_viaje(bigint), tracker_lugares_de_tramos(bigint[])
    TO tracker_app;
GRANT EXECUTE ON FUNCTION
    tracker_registrar_posicion(text, timestamptz, double precision, double precision,
                               double precision, double precision),
    tracker_purgar_posiciones(timestamptz, integer), tracker_enlace_mapa(text)
    TO tracker_servicio;

-- ----------------------------------------------------------------------------
-- 6. Auditoría (AGENTS.md §9.1)
-- ----------------------------------------------------------------------------
-- Una ubicación no es de ningún cliente ni viaje, así que su evento tampoco.
ALTER TABLE bitacora_eventos
    ADD CONSTRAINT ck_bitacora_eventos_ubicacion CHECK (
        entidad <> 'ubicacion'
        OR (
            accion = 'ubicacion_actualizada'
            AND cliente_id IS NULL AND viaje_id IS NULL AND folio IS NULL
            AND tramo_numero IS NULL AND motivo IS NULL
            AND coalesce(antes, '{}'::jsonb)
                - ARRAY['etiqueta', 'lat', 'lng', 'verificado'] = '{}'::jsonb
            AND coalesce(despues, '{}'::jsonb)
                - ARRAY['etiqueta', 'lat', 'lng', 'verificado'] = '{}'::jsonb
        )
    );

-- Sin mirar la fase: las ubicaciones se verifican también durante la convivencia.
CREATE POLICY evento_ubicacion ON bitacora_eventos FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT tracker_es_monitoreo())
        AND entidad = 'ubicacion'
        AND actor_id = (SELECT tracker_usuario_actual())
        AND actor_nombre = (SELECT u.nombre FROM usuarios u
                             WHERE u.id = (SELECT tracker_usuario_actual()))
        AND regla_proponente IS NULL
        AND EXISTS (SELECT FROM ubicaciones u WHERE u.id = bitacora_eventos.entidad_id)
    );
