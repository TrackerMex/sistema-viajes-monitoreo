-- ============================================================================
-- 0016_enlaces — enlace público de seguimiento de un viaje
-- (specs/enlace-publico-seguimiento, R1–R8 y R19).
--
-- Vive solo en PostgreSQL: el importador no conoce esta tabla. Sin FK hacia
-- viajes ni usuarios, como las demás tablas nativas (0007): el viaje y el actor
-- se comprueban al escribir.
--
-- 1. enlaces guarda la huella del token (para buscar) y el token (para volver a
--    mostrar la URL). Al revocar se borra el token y queda la fila.
-- 2. tracker_app escribe con RLS: monitoreo, o un cliente_editor en los viajes
--    de sus clientes. Ningún rol de la API lee token_hash.
-- 3. Auditoría: los eventos de un enlace solo llevan permisos y vencimiento.
-- 4. tracker_enlace_publico es la única lectura sin sesión. Solo la ejecuta
--    tracker_servicio y solo devuelve lo que el enlace permite ver.
-- ============================================================================

-- ----------------------------------------------------------------------------
-- 1. Tabla
-- ----------------------------------------------------------------------------
CREATE TABLE enlaces (
    id               bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    viaje_id         bigint      NOT NULL,
    token_hash       text        NOT NULL,
    token            text,
    mostrar_mapa     boolean     NOT NULL,
    mostrar_horarios boolean     NOT NULL,
    mostrar_operador boolean     NOT NULL,
    vence_el         timestamptz NOT NULL,
    creado_por       bigint      NOT NULL,
    creado_en        timestamptz NOT NULL DEFAULT now(),
    revocado_en      timestamptz,
    CONSTRAINT uq_enlaces_token_hash UNIQUE (token_hash),
    -- Un enlace revocado no conserva su token: ningún reintento lo recupera.
    CONSTRAINT ck_enlaces_token_revocado CHECK ((token IS NULL) = (revocado_en IS NOT NULL)),
    -- sha256 en hexadecimal de los 43 caracteres del token.
    CONSTRAINT ck_enlaces_huella CHECK (
        token_hash ~ '^[0-9a-f]{64}$'
        AND (token IS NULL
             OR (token ~ '^[A-Za-z0-9_-]{43}$'
                 AND token_hash = encode(sha256(convert_to(token, 'UTF8')), 'hex')))
    ),
    -- En horas: un día de calendario puede no tener 24.
    CONSTRAINT ck_enlaces_vigencia CHECK (
        vence_el > creado_en AND vence_el <= creado_en + interval '720 hours'
    )
);

COMMENT ON COLUMN enlaces.token_hash IS
    'Huella con la que busca tracker_enlace_publico. Ningún rol de la API la lee.';
COMMENT ON COLUMN enlaces.token IS
    'Solo mientras el enlace no está revocado, para mostrar su URL a quien puede compartirlo.';

-- Un enlace vigente por viaje. Uno vencido sigue ocupando el lugar hasta que
-- se crea otro, que primero lo revoca: el índice no puede mirar el reloj.
CREATE UNIQUE INDEX uq_enlaces_sin_revocar ON enlaces (viaje_id) WHERE revocado_en IS NULL;
CREATE INDEX idx_enlaces_viaje ON enlaces (viaje_id);

-- ----------------------------------------------------------------------------
-- 2. Permisos y RLS
-- ----------------------------------------------------------------------------
ALTER TABLE enlaces ENABLE ROW LEVEL SECURITY;

-- Por columnas: todas menos token_hash, que solo se inserta. Actualizar token
-- solo sirve para borrarlo, porque cambiarlo rompería ck_enlaces_huella.
GRANT SELECT (id, viaje_id, token, mostrar_mapa, mostrar_horarios, mostrar_operador,
              vence_el, creado_por, creado_en, revocado_en)
    ON enlaces TO tracker_app;
GRANT INSERT (viaje_id, token_hash, token, mostrar_mapa, mostrar_horarios, mostrar_operador,
              vence_el, creado_por)
    ON enlaces TO tracker_app;
GRANT UPDATE (token, mostrar_mapa, mostrar_horarios, mostrar_operador, vence_el, revocado_en)
    ON enlaces TO tracker_app;

-- Un cliente_lector no ve ningún enlace: no puede compartir.
CREATE POLICY ver_enlaces ON enlaces FOR SELECT TO tracker_app
    USING (
        (SELECT tracker_es_monitoreo())
        OR ((SELECT tracker_rol_actual()) = 'cliente_editor' AND EXISTS (
            SELECT FROM viajes v
             WHERE v.id = enlaces.viaje_id AND v.eliminado_at IS NULL
               AND v.cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])
        ))
    );

CREATE POLICY crear_enlace ON enlaces FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND creado_por = (SELECT tracker_usuario_actual())
        AND revocado_en IS NULL
        AND EXISTS (
            SELECT FROM viajes v
             WHERE v.id = enlaces.viaje_id AND v.eliminado_at IS NULL
               AND ((SELECT tracker_es_monitoreo())
                    OR ((SELECT tracker_rol_actual()) = 'cliente_editor'
                        AND v.cliente_id
                            = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])))
        )
    );

-- Un enlace revocado ya no cambia. Monitoreo también revoca el de un viaje que
-- está enviando a la papelera (R19).
CREATE POLICY cambiar_enlace ON enlaces FOR UPDATE TO tracker_app
    USING (
        revocado_en IS NULL
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND ((SELECT tracker_es_monitoreo())
             OR ((SELECT tracker_rol_actual()) = 'cliente_editor' AND EXISTS (
                SELECT FROM viajes v
                 WHERE v.id = enlaces.viaje_id AND v.eliminado_at IS NULL
                   AND v.cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])
             )))
    )
    WITH CHECK ((SELECT encendida FROM capacidad_escritura WHERE unica));

-- ----------------------------------------------------------------------------
-- 3. Auditoría
-- ----------------------------------------------------------------------------
-- La lista de campos es cerrada: ni el token ni la URL caben en un evento.
ALTER TABLE bitacora_eventos
    ADD CONSTRAINT ck_bitacora_eventos_enlace CHECK (
        entidad <> 'enlace'
        OR (
            accion IN ('enlace_creado', 'enlace_actualizado', 'enlace_revocado')
            AND viaje_id IS NOT NULL AND tramo_numero IS NULL AND motivo IS NULL
            AND coalesce(antes, '{}'::jsonb) - ARRAY['mostrar_mapa', 'mostrar_horarios',
                'mostrar_operador', 'vence_el'] = '{}'::jsonb
            AND coalesce(despues, '{}'::jsonb) - ARRAY['mostrar_mapa', 'mostrar_horarios',
                'mostrar_operador', 'vence_el'] = '{}'::jsonb
        )
    );

-- La RLS de enlaces decide de quién puede ser el evento. Un cliente_editor lo
-- inserta, pero sigue sin poder leer la bitácora.
CREATE POLICY evento_enlace ON bitacora_eventos FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND entidad = 'enlace'
        AND actor_id = (SELECT tracker_usuario_actual())
        AND actor_nombre = (SELECT u.nombre FROM usuarios u
                             WHERE u.id = (SELECT tracker_usuario_actual()))
        AND regla_proponente IS NULL
        AND EXISTS (
            SELECT FROM enlaces e JOIN viajes v ON v.id = e.viaje_id
             WHERE e.id = bitacora_eventos.entidad_id
               AND v.id = bitacora_eventos.viaje_id
               AND v.cliente_id = bitacora_eventos.cliente_id
               AND v.folio::text COLLATE "C" = bitacora_eventos.folio
        )
    );

-- ----------------------------------------------------------------------------
-- 4. Lectura pública (R7, R8)
-- ----------------------------------------------------------------------------
-- El viaje de un enlace activo, ya recortado por sus permisos, o ninguna fila.
-- Corre como el dueño de las tablas: la lista de columnas es el límite, y no
-- incluye ids, placas, teléfonos, cliente, notas ni operador de monitoreo.
-- Visibilidad y retraso siguen a api/src/db/viajes.rs: cliente y unidad activos
-- y del mismo cliente, y algún tramo visible. Los tramos cancelados solo salen
-- si el viaje entero está cancelado.
CREATE FUNCTION tracker_enlace_publico(p_huella text)
    RETURNS TABLE (
        folio text, economico text, estado text, con_retraso boolean,
        mostrar_operador boolean, mostrar_horarios boolean, mostrar_mapa boolean,
        operador_nombre text, tramos jsonb
    )
    LANGUAGE sql STABLE SECURITY DEFINER ROWS 1
    SET search_path = pg_catalog, public, pg_temp
    SET timezone = 'America/Mexico_City'
AS $$
    SELECT v.folio::text, u.economico::text, v.estado::text,
           v.estado <> 'cancelado' AND t.con_retraso,
           e.mostrar_operador, e.mostrar_horarios, e.mostrar_mapa,
           CASE WHEN e.mostrar_operador
                THEN coalesce(nullif(btrim(u.operador::text), ''), o.nombre::text) END,
           t.lista
      FROM enlaces e
      JOIN viajes v ON v.id = e.viaje_id AND v.eliminado_at IS NULL
      JOIN clientes c ON c.id = v.cliente_id AND c.activo
      JOIN unidades u ON u.id = v.unidad_id AND u.cliente_id = v.cliente_id AND u.activo
      LEFT JOIN operadores o ON o.id = u.operador_id AND o.cliente_id = u.cliente_id
     CROSS JOIN LATERAL (
          SELECT bool_or(vt.estado <> 'cancelado' AND (
                        (vt.estado IN ('pendiente', 'en_curso') AND vt.salida_patio IS NOT NULL
                            AND coalesce(vt.salida_patio_real, now()) > vt.salida_patio)
                     OR (vt.estado = 'en_curso' AND vt.cita_carga IS NOT NULL
                            AND coalesce(vt.cita_carga_real, now()) > vt.cita_carga)
                     OR (vt.descarga_programada IS NOT NULL
                            AND coalesce(vt.descarga_real, now()) > vt.descarga_programada)
                     OR (vt.requiere_regreso_origen AND vt.regreso_origen_programado IS NOT NULL
                            AND coalesce(vt.regreso_origen_real, now())
                                > vt.regreso_origen_programado))) AS con_retraso,
                 jsonb_agg(
                     jsonb_build_object(
                         'tramo_numero', vt.tramo_numero, 'ruta', vt.ruta, 'origen', vt.origen,
                         'lugar_carga', vt.lugar_carga, 'destino', vt.destino,
                         'estado', vt.estado::text)
                     || CASE WHEN e.mostrar_horarios THEN jsonb_build_object(
                         'salida_patio', to_char(vt.salida_patio, f.formato),
                         'salida_patio_real', to_char(vt.salida_patio_real, f.formato),
                         'cita_carga', to_char(vt.cita_carga, f.formato),
                         'cita_carga_real', to_char(vt.cita_carga_real, f.formato),
                         'salida_carga', to_char(vt.salida_carga, f.formato),
                         'salida_carga_real', to_char(vt.salida_carga_real, f.formato),
                         'descarga_programada', to_char(vt.descarga_programada, f.formato),
                         'descarga_real', to_char(vt.descarga_real, f.formato),
                         'requiere_regreso_origen', vt.requiere_regreso_origen,
                         'regreso_origen_programado',
                             to_char(vt.regreso_origen_programado, f.formato),
                         'regreso_origen_real', to_char(vt.regreso_origen_real, f.formato))
                       ELSE '{}'::jsonb END
                     ORDER BY vt.tramo_numero, vt.id) AS lista
            FROM viaje_tramos vt
           CROSS JOIN (VALUES ('YYYY-MM-DD"T"HH24:MI:SSTZH:TZM')) AS f (formato)
           WHERE vt.viaje_id = v.id AND vt.eliminado_at IS NULL
             AND (vt.estado <> 'cancelado' OR v.estado = 'cancelado')
      ) t
     WHERE e.token_hash = p_huella
       AND e.revocado_en IS NULL AND e.vence_el > now()
       AND t.lista IS NOT NULL
$$;

REVOKE ALL ON FUNCTION tracker_enlace_publico(text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_enlace_publico(text) TO tracker_servicio;
