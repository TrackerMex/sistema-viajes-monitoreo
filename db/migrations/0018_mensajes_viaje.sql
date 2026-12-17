-- ============================================================================
-- 0018_mensajes_viaje — conversación de un viaje, aviso al operador y lecturas
-- (specs/mensajes-viaje, R1–R9).
--
-- Vive solo en PostgreSQL: el importador no conoce estas tablas. Sin FK hacia
-- viajes, tramos ni usuarios, como las demás tablas nativas (0007): se
-- comprueban al escribir.
--
-- 1. viaje_mensajes: un hilo por viaje. Nadie lo edita ni lo borra, tampoco
--    un admin: tracker_app no recibe UPDATE ni DELETE.
-- 2. viaje_mensaje_lecturas: hasta dónde leyó cada usuario cada viaje.
-- 3. viaje_avisos_operador: solo monitoreo. Es el único lugar que guarda el
--    teléfono al que se avisó.
-- 4. Recibos para cliente_lector, que también envía mensajes.
-- 5. Auditoría: los eventos no llevan el texto, el teléfono ni la URL.
-- 6. tracker_publicar_aviso_regla: la única forma de escribir un mensaje de
--    una regla. Solo la ejecuta tracker_servicio.
-- ============================================================================

-- ----------------------------------------------------------------------------
-- 1. Mensajes (R2, R3, R4)
-- ----------------------------------------------------------------------------
CREATE TABLE viaje_mensajes (
    id               bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    viaje_id         bigint      NOT NULL,
    cliente_id       bigint      NOT NULL,
    autor_id         bigint,
    autor_nombre     text        NOT NULL,
    origen           text        NOT NULL,
    cuerpo           text        NOT NULL,
    regla_proponente text,
    -- El reloj y no el inicio de la transacción: quien escribe toma antes el
    -- bloqueo del viaje, así que la hora sigue el orden de los ids del viaje.
    created_at       timestamptz NOT NULL DEFAULT clock_timestamp(),
    CONSTRAINT ck_viaje_mensajes_origen CHECK (origen IN ('monitoreo', 'cliente', 'regla')),
    CONSTRAINT ck_viaje_mensajes_cuerpo CHECK (
        btrim(cuerpo) <> '' AND char_length(cuerpo) <= 2000
    ),
    -- Un mensaje es de una persona o de una regla, nunca de las dos.
    CONSTRAINT ck_viaje_mensajes_autor CHECK (
        (origen = 'regla') = (autor_id IS NULL)
        AND (origen = 'regla') = (regla_proponente IS NOT NULL)
    ),
    CONSTRAINT ck_viaje_mensajes_regla CHECK (
        origen <> 'regla' OR (btrim(regla_proponente) <> '' AND btrim(autor_nombre) <> '')
    )
);

COMMENT ON COLUMN viaje_mensajes.cliente_id IS
    'Cliente del viaje al enviar. La RLS lo compara con los clientes del usuario y con el viaje.';
COMMENT ON COLUMN viaje_mensajes.autor_nombre IS
    'Nombre de entonces: el del usuario o el nombre visible de la regla.';
COMMENT ON COLUMN viaje_mensajes.regla_proponente IS
    'Clave de la regla que propuso el mensaje. Nula en los mensajes de personas.';

-- La conversación de un viaje, de lo más reciente hacia atrás.
CREATE INDEX idx_viaje_mensajes_viaje ON viaje_mensajes (viaje_id, created_at, id);
-- Lo que cada parte tiene por leer. La campana los consulta cada 30 segundos.
CREATE INDEX idx_viaje_mensajes_para_monitoreo ON viaje_mensajes (viaje_id, id)
    WHERE origen = 'cliente';
CREATE INDEX idx_viaje_mensajes_para_cliente ON viaje_mensajes (cliente_id, viaje_id, id)
    WHERE origen <> 'cliente';

ALTER TABLE viaje_mensajes ENABLE ROW LEVEL SECURITY;
GRANT SELECT ON viaje_mensajes TO tracker_app;
-- Sin created_at ni regla_proponente: la hora la pone la base y un usuario no
-- firma como una regla.
GRANT INSERT (viaje_id, cliente_id, autor_id, autor_nombre, origen, cuerpo)
    ON viaje_mensajes TO tracker_app;

CREATE POLICY ver_mensajes ON viaje_mensajes FOR SELECT TO tracker_app
    USING (
        (SELECT tracker_es_monitoreo())
        OR (cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])
            AND EXISTS (
                SELECT FROM viajes v
                 WHERE v.id = viaje_mensajes.viaje_id
                   AND v.cliente_id = viaje_mensajes.cliente_id
                   AND v.eliminado_at IS NULL
            ))
    );

-- El origen sale del rol de quien envía y no de lo que pide.
CREATE POLICY enviar_mensaje ON viaje_mensajes FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND autor_id = (SELECT tracker_usuario_actual())
        AND autor_nombre = (SELECT u.nombre FROM usuarios u
                             WHERE u.id = (SELECT tracker_usuario_actual()))
        AND regla_proponente IS NULL
        AND origen = CASE
            WHEN (SELECT tracker_es_monitoreo()) THEN 'monitoreo'
            WHEN (SELECT tracker_rol_actual()) IN ('cliente_editor', 'cliente_lector')
                THEN 'cliente'
        END
        AND EXISTS (
            SELECT FROM viajes v
             WHERE v.id = viaje_mensajes.viaje_id
               AND v.cliente_id = viaje_mensajes.cliente_id
               AND v.eliminado_at IS NULL
               AND ((SELECT tracker_es_monitoreo())
                    OR v.cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]))
        )
    );

-- ----------------------------------------------------------------------------
-- 2. Lecturas (R7, R8)
-- ----------------------------------------------------------------------------
CREATE TABLE viaje_mensaje_lecturas (
    usuario_id        bigint NOT NULL,
    viaje_id          bigint NOT NULL,
    ultimo_mensaje_id bigint NOT NULL CHECK (ultimo_mensaje_id > 0),
    PRIMARY KEY (usuario_id, viaje_id)
);

ALTER TABLE viaje_mensaje_lecturas ENABLE ROW LEVEL SECURITY;
GRANT SELECT ON viaje_mensaje_lecturas TO tracker_app;
GRANT INSERT (usuario_id, viaje_id, ultimo_mensaje_id) ON viaje_mensaje_lecturas TO tracker_app;
GRANT UPDATE (ultimo_mensaje_id) ON viaje_mensaje_lecturas TO tracker_app;

-- Las dos condiciones a la vez: la fila es propia y el viaje sigue a la vista.
CREATE POLICY ver_lectura_propia ON viaje_mensaje_lecturas FOR SELECT TO tracker_app
    USING (
        usuario_id = (SELECT tracker_usuario_actual())
        AND EXISTS (
            SELECT FROM viajes v
             WHERE v.id = viaje_mensaje_lecturas.viaje_id AND v.eliminado_at IS NULL
               AND ((SELECT tracker_es_monitoreo())
                    OR v.cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]))
        )
    );

CREATE POLICY guardar_lectura_propia ON viaje_mensaje_lecturas FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND usuario_id = (SELECT tracker_usuario_actual())
        AND EXISTS (
            SELECT FROM viajes v
             WHERE v.id = viaje_mensaje_lecturas.viaje_id AND v.eliminado_at IS NULL
               AND ((SELECT tracker_es_monitoreo())
                    OR v.cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]))
        )
    );

CREATE POLICY avanzar_lectura_propia ON viaje_mensaje_lecturas FOR UPDATE TO tracker_app
    USING (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND usuario_id = (SELECT tracker_usuario_actual())
        AND EXISTS (
            SELECT FROM viajes v
             WHERE v.id = viaje_mensaje_lecturas.viaje_id AND v.eliminado_at IS NULL
               AND ((SELECT tracker_es_monitoreo())
                    OR v.cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]))
        )
    )
    WITH CHECK (usuario_id = (SELECT tracker_usuario_actual()));

-- ----------------------------------------------------------------------------
-- 3. Avisos al operador por WhatsApp (R5, R6)
-- ----------------------------------------------------------------------------
CREATE TABLE viaje_avisos_operador (
    id         bigint      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    viaje_id   bigint      NOT NULL,
    tramo_id   bigint,
    cliente_id bigint      NOT NULL,
    actor_id   bigint      NOT NULL,
    operador   text,
    telefono   text        NOT NULL,
    mensaje    text        NOT NULL,
    created_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    CONSTRAINT ck_viaje_avisos_operador_telefono CHECK (telefono ~ '^[1-9][0-9]{9,14}$'),
    CONSTRAINT ck_viaje_avisos_operador_mensaje CHECK (
        btrim(mensaje) <> '' AND char_length(mensaje) <= 1000
    )
);

COMMENT ON COLUMN viaje_avisos_operador.telefono IS
    'Dato personal. Dígitos del número al que se avisó; ningún rol cliente lee esta tabla.';

CREATE INDEX idx_viaje_avisos_operador_viaje ON viaje_avisos_operador (viaje_id, id);

ALTER TABLE viaje_avisos_operador ENABLE ROW LEVEL SECURITY;
GRANT SELECT ON viaje_avisos_operador TO tracker_app;
GRANT INSERT (viaje_id, tramo_id, cliente_id, actor_id, operador, telefono, mensaje)
    ON viaje_avisos_operador TO tracker_app;

CREATE POLICY ver_avisos ON viaje_avisos_operador FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo()));

CREATE POLICY registrar_aviso ON viaje_avisos_operador FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND (SELECT tracker_es_monitoreo())
        AND actor_id = (SELECT tracker_usuario_actual())
        AND EXISTS (
            SELECT FROM viajes v
             WHERE v.id = viaje_avisos_operador.viaje_id
               AND v.cliente_id = viaje_avisos_operador.cliente_id
               AND v.eliminado_at IS NULL
        )
        AND (tramo_id IS NULL OR EXISTS (
            SELECT FROM viaje_tramos t
             WHERE t.id = viaje_avisos_operador.tramo_id
               AND t.viaje_id = viaje_avisos_operador.viaje_id
               AND t.eliminado_at IS NULL
        ))
    );

-- ----------------------------------------------------------------------------
-- 4. Recibos (R3)
-- ----------------------------------------------------------------------------
-- 0007 solo los admitía para monitoreo y cliente_editor. Un cliente_lector
-- también envía mensajes. Cada rol cliente ve solo los recibos que guardó con
-- ese rol y de un cliente que sigue siendo suyo.
ALTER POLICY recibo_propio ON recibos_escritura
    USING (actor_id = (SELECT tracker_usuario_actual())
           AND ((rol IN ('admin', 'monitorista') AND (SELECT tracker_es_monitoreo())
                 AND (NOT solo_admin OR (SELECT tracker_rol_actual()) = 'admin'))
                OR (rol IN ('cliente_editor', 'cliente_lector')
                    AND rol = (SELECT tracker_rol_actual())
                    AND cliente_id = ANY (tracker_clientes_del_usuario()))));
ALTER POLICY guardar_recibo_propio ON recibos_escritura
    WITH CHECK ((SELECT encendida FROM capacidad_escritura WHERE unica)
                AND actor_id = (SELECT tracker_usuario_actual())
                AND rol = (SELECT tracker_rol_actual())
                AND (NOT solo_admin OR rol = 'admin')
                AND ((rol IN ('admin', 'monitorista') AND cliente_id IS NULL)
                     OR (rol IN ('cliente_editor', 'cliente_lector')
                         AND cliente_id = ANY (tracker_clientes_del_usuario()))));

-- ----------------------------------------------------------------------------
-- 5. Auditoría (R3, R6, R9)
-- ----------------------------------------------------------------------------
-- Entidades propias: con «viaje» cada mensaje cambiaría la versión del viaje
-- (db/version.rs) y un formulario abierto en monitoreo recibiría un 409 falso.
-- La lista de campos es cerrada: ni el texto, ni el teléfono, ni la URL caben.
ALTER TABLE bitacora_eventos
    ADD CONSTRAINT ck_bitacora_eventos_mensaje CHECK (
        entidad <> 'mensaje'
        OR (
            accion = 'mensaje_enviado'
            AND viaje_id IS NOT NULL AND cliente_id IS NOT NULL
            AND tramo_numero IS NULL AND motivo IS NULL AND antes IS NULL
            AND coalesce(despues IN ('{"origen": "monitoreo"}'::jsonb,
                                     '{"origen": "cliente"}'::jsonb,
                                     '{"origen": "regla"}'::jsonb), false)
            AND (despues = '{"origen": "regla"}'::jsonb) = (regla_proponente IS NOT NULL)
            AND (actor_id IS NULL) = (regla_proponente IS NOT NULL)
        )
    ),
    ADD CONSTRAINT ck_bitacora_eventos_aviso_operador CHECK (
        entidad <> 'aviso_operador'
        OR (
            accion = 'aviso_operador_whatsapp'
            AND viaje_id IS NOT NULL AND cliente_id IS NOT NULL AND actor_id IS NOT NULL
            AND motivo IS NULL AND antes IS NULL AND despues IS NULL AND regla_proponente IS NULL
        )
    );

-- El evento tiene que ser de un mensaje que el propio usuario escribió.
CREATE POLICY evento_mensaje ON bitacora_eventos FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND entidad = 'mensaje'
        AND actor_id = (SELECT tracker_usuario_actual())
        AND actor_nombre = (SELECT u.nombre FROM usuarios u
                             WHERE u.id = (SELECT tracker_usuario_actual()))
        AND regla_proponente IS NULL
        AND EXISTS (
            SELECT FROM viaje_mensajes m JOIN viajes v ON v.id = m.viaje_id
             WHERE m.id = bitacora_eventos.entidad_id
               AND m.autor_id = bitacora_eventos.actor_id
               AND m.origen = bitacora_eventos.despues ->> 'origen'
               AND v.id = bitacora_eventos.viaje_id
               AND v.cliente_id = bitacora_eventos.cliente_id
               AND v.folio::text COLLATE "C" = bitacora_eventos.folio
        )
    );

CREATE POLICY evento_aviso_operador ON bitacora_eventos FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND (SELECT tracker_es_monitoreo())
        AND entidad = 'aviso_operador'
        AND actor_id = (SELECT tracker_usuario_actual())
        AND actor_nombre = (SELECT u.nombre FROM usuarios u
                             WHERE u.id = (SELECT tracker_usuario_actual()))
        AND regla_proponente IS NULL
        AND EXISTS (
            SELECT FROM viaje_avisos_operador a JOIN viajes v ON v.id = a.viaje_id
              LEFT JOIN viaje_tramos t ON t.id = a.tramo_id
             WHERE a.id = bitacora_eventos.entidad_id
               AND a.actor_id = bitacora_eventos.actor_id
               AND t.tramo_numero IS NOT DISTINCT FROM bitacora_eventos.tramo_numero
               AND v.id = bitacora_eventos.viaje_id
               AND v.cliente_id = bitacora_eventos.cliente_id
               AND v.folio::text COLLATE "C" = bitacora_eventos.folio
        )
    );

-- ----------------------------------------------------------------------------
-- 6. Mensaje de una regla (R9)
-- ----------------------------------------------------------------------------
-- Corre como el dueño de las tablas, dentro de la transacción de quien llama:
-- si la revierte, no queda el mensaje ni su evento. Devuelve el id del mensaje,
-- o NULL si el viaje no está a la vista del cliente (la misma visibilidad que
-- api/src/db/enlaces.rs). Quien llama no elige el cliente, el folio ni la hora.
CREATE FUNCTION tracker_publicar_aviso_regla(p_viaje bigint, p_regla text, p_nombre text,
    p_cuerpo text) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    destino record;
    nuevo bigint;
BEGIN
    -- «trackfas» (0006): el corte espera a que termine esta transacción.
    PERFORM pg_advisory_xact_lock_shared(0x7472_6163_6b66_6173);
    IF current_setting('transaction_isolation') <> 'read committed'
       OR NOT EXISTS (SELECT FROM capacidad_escritura WHERE unica AND encendida) THEN
        RAISE EXCEPTION 'La escritura nativa está apagada'
            USING ERRCODE = 'insufficient_privilege';
    END IF;
    -- El mismo bloqueo por viaje que toman las demás escrituras de la API.
    PERFORM pg_advisory_xact_lock(hashtextextended('viaje:' || p_viaje, 0));
    SELECT v.id, v.cliente_id, v.folio::text AS folio INTO destino
      FROM viajes v
      JOIN clientes c ON c.id = v.cliente_id AND c.activo
      JOIN unidades u ON u.id = v.unidad_id AND u.cliente_id = v.cliente_id AND u.activo
     WHERE v.id = p_viaje AND v.eliminado_at IS NULL
       AND EXISTS (SELECT FROM viaje_tramos t
                    WHERE t.viaje_id = v.id AND t.eliminado_at IS NULL
                      AND (t.estado <> 'cancelado' OR v.estado = 'cancelado'));
    IF NOT FOUND THEN
        RETURN NULL;
    END IF;
    INSERT INTO viaje_mensajes (viaje_id, cliente_id, autor_nombre, origen, cuerpo,
                                regla_proponente)
    VALUES (destino.id, destino.cliente_id, p_nombre, 'regla', p_cuerpo, p_regla)
    RETURNING id INTO nuevo;
    INSERT INTO bitacora_eventos (operacion_id, actor_nombre, accion, entidad, entidad_id,
                                  cliente_id, viaje_id, folio, despues, regla_proponente)
    VALUES (gen_random_uuid(), p_nombre, 'mensaje_enviado', 'mensaje', nuevo,
            destino.cliente_id, destino.id, destino.folio,
            jsonb_build_object('origen', 'regla'), p_regla);
    RETURN nuevo;
END
$$;

REVOKE ALL ON FUNCTION tracker_publicar_aviso_regla(bigint, text, text, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_publicar_aviso_regla(bigint, text, text, text)
    TO tracker_servicio;
