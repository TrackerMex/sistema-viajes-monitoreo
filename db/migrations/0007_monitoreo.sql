-- migracion-escritura-monitoreo, R4–R9. Datos nativos fuera del importador.
-- No hay FK a tablas que la recarga completa vacía. Al insertar se comprueban
-- la sesión y las referencias; el historial conserva los valores de entonces.
CREATE TABLE bitacora_eventos (
    id                bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    operacion_id      uuid NOT NULL,
    instante          timestamptz NOT NULL DEFAULT clock_timestamp(),
    actor_id          bigint,
    actor_nombre      text NOT NULL,
    accion            text NOT NULL CHECK (btrim(accion) <> ''),
    entidad           text NOT NULL CHECK (btrim(entidad) <> ''),
    entidad_id        bigint NOT NULL,
    cliente_id        bigint,
    viaje_id          bigint,
    folio             text,
    tramo_numero      integer,
    antes             jsonb,
    despues           jsonb,
    motivo            text,
    regla_proponente  text
);

CREATE INDEX idx_bitacora_eventos_viaje
    ON bitacora_eventos (viaje_id, instante DESC, id DESC);
CREATE INDEX idx_bitacora_eventos_operacion ON bitacora_eventos (operacion_id);

CREATE TABLE recibos_escritura (
    actor_id   bigint NOT NULL,
    solo_admin boolean NOT NULL DEFAULT false,
    rol        rol_usuario NOT NULL DEFAULT tracker_rol_actual(),
    cliente_id bigint,
    clave      uuid NOT NULL,
    huella     text NOT NULL CHECK (btrim(huella) <> ''),
    estado     smallint NOT NULL CHECK (estado BETWEEN 200 AND 299),
    resultado  jsonb NOT NULL,
    PRIMARY KEY (actor_id, clave)
);

-- El extractor y confirmar_escritura siguen siendo obligatorios: esta
-- comprobación adicional de RLS no sustituye al bloqueo compartido de 0006.
ALTER TABLE bitacora_eventos ENABLE ROW LEVEL SECURITY;
GRANT SELECT ON bitacora_eventos TO tracker_app;
GRANT INSERT (operacion_id, actor_id, actor_nombre, accion, entidad, entidad_id,
              cliente_id, viaje_id, folio, tramo_numero, antes, despues, motivo)
    ON bitacora_eventos TO tracker_app;

CREATE POLICY lectura_monitoreo ON bitacora_eventos FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo()));

-- Solo acciones manuales sobre viajes y tramos. Cada migración posterior
-- autoriza sus propias entidades y comprueba sus relaciones al insertarlas.
CREATE POLICY evento_monitoreo ON bitacora_eventos FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND (SELECT tracker_es_monitoreo())
        AND actor_id = (SELECT tracker_usuario_actual())
        AND actor_nombre = (SELECT u.nombre FROM usuarios u WHERE u.id = tracker_usuario_actual())
        AND regla_proponente IS NULL
        AND EXISTS (
            SELECT 1 FROM viajes v
            WHERE v.id = bitacora_eventos.viaje_id
              AND v.cliente_id = bitacora_eventos.cliente_id
              AND v.folio::text COLLATE "C" = bitacora_eventos.folio
        )
        AND (
            (entidad = 'viaje' AND entidad_id = viaje_id AND tramo_numero IS NULL
             AND accion IN ('nota_agregada', 'estado_viaje'))
            OR (entidad = 'tramo'
                AND accion IN ('seguimiento', 'gps',
                               'estado_tramo')
                AND EXISTS (
                SELECT 1 FROM viaje_tramos t
                WHERE t.id = bitacora_eventos.entidad_id
                  AND t.viaje_id = bitacora_eventos.viaje_id
                  AND t.tramo_numero = bitacora_eventos.tramo_numero
            ))
        )
    );

ALTER TABLE recibos_escritura ENABLE ROW LEVEL SECURITY;
GRANT SELECT, INSERT ON recibos_escritura TO tracker_app;
CREATE POLICY recibo_propio ON recibos_escritura FOR SELECT TO tracker_app
    USING (actor_id = (SELECT tracker_usuario_actual())
           AND ((rol IN ('admin','monitorista') AND (SELECT tracker_es_monitoreo())
                 AND (NOT solo_admin OR (SELECT tracker_rol_actual()) = 'admin'))
                OR (rol = 'cliente_editor' AND (SELECT tracker_rol_actual()) = 'cliente_editor'
                    AND cliente_id = ANY(tracker_clientes_del_usuario()))));
CREATE POLICY guardar_recibo_propio ON recibos_escritura FOR INSERT TO tracker_app
    WITH CHECK ((SELECT encendida FROM capacidad_escritura WHERE unica)
                AND actor_id = (SELECT tracker_usuario_actual())
                AND rol = (SELECT tracker_rol_actual())
                AND (NOT solo_admin OR rol = 'admin')
                AND ((rol IN ('admin', 'monitorista') AND cliente_id IS NULL)
                OR (rol = 'cliente_editor' AND cliente_id = ANY(tracker_clientes_del_usuario()))));

-- Los triggers existentes mantienen updated_at. No se concede escritura de
-- horarios programados, ni cambios de viaje, cliente, unidad o número de tramo.
GRANT UPDATE (estado) ON viajes TO tracker_app;
GRANT UPDATE (salida_patio_real, cita_carga_real, salida_carga_real, descarga_real,
              vacio_real, regreso_origen_real, gps_estado, gps_timestamp,
              operador_monitoreo, estado)
    ON viaje_tramos TO tracker_app;

CREATE POLICY actualizar_monitoreo ON viajes FOR UPDATE TO tracker_app
    USING ((SELECT tracker_es_monitoreo())
           AND (SELECT encendida FROM capacidad_escritura WHERE unica))
    WITH CHECK ((SELECT tracker_es_monitoreo())
                AND (SELECT encendida FROM capacidad_escritura WHERE unica));

CREATE POLICY actualizar_monitoreo ON viaje_tramos FOR UPDATE TO tracker_app
    USING ((SELECT tracker_es_monitoreo())
           AND (SELECT encendida FROM capacidad_escritura WHERE unica))
    WITH CHECK ((SELECT tracker_es_monitoreo())
                AND (SELECT encendida FROM capacidad_escritura WHERE unica));
