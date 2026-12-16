-- R25–R28. Un editor nunca recibe permisos de UPDATE sobre la programación.
-- Solo el administrador ve la bandeja completa. Incluso dentro del mismo
-- cliente, cada solicitante conserva acceso exclusivamente a su historial.
ALTER POLICY lectura_tracker_app ON solicitudes_edicion_tramo
    USING ((SELECT tracker_rol_actual()) = 'admin' OR (
        (SELECT tracker_rol_actual()) IN ('cliente_editor','cliente_lector')
        AND solicitado_por_usuario_id = (SELECT tracker_usuario_actual())
        AND cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])
    ));

-- Predicado mínimo para evitar dos solicitudes simultáneas de distintos
-- editores. No revela identidad, estado, id ni contenido de la otra.
CREATE FUNCTION tracker_edicion_pendiente(despacho bigint) RETURNS boolean
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
    SELECT EXISTS (
        SELECT FROM solicitudes_edicion_tramo s
        WHERE s.despacho_id = despacho AND s.estado IN ('pendiente','en_revision')
          AND (tracker_rol_actual() = 'admin' OR (
               tracker_rol_actual() = 'cliente_editor'
               AND s.cliente_id = ANY(tracker_clientes_del_usuario())))
    )
$$;

-- La relación 1:1 exige el día local además del folio y el número de tramo.
-- Una coincidencia adicional incluso en papelera impide elegir el destino.
CREATE FUNCTION tracker_destino_edicion(d despachos)
RETURNS TABLE(viaje bigint, tramo bigint, abierto boolean, actuales jsonb, programa jsonb,
              version text, vinculados bigint[], todos_abiertos boolean)
    LANGUAGE sql STABLE SECURITY INVOKER SET search_path = pg_catalog, public, pg_temp AS $$
    WITH candidatos AS (
        SELECT t.id FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id
        WHERE v.cliente_id = d.cliente_id AND v.unidad_id = d.unidad_id AND v.folio = d.folio
          AND t.tramo_numero = d.tramo_numero
          AND coalesce((t.salida_patio AT TIME ZONE 'America/Mexico_City')::date, v.fecha_inicio)
              = d.fecha_programada
    )
    SELECT v.id, t.id,
        v.eliminado_at IS NULL AND t.eliminado_at IS NULL AND d.eliminado_at IS NULL
          AND v.estado IN ('planificado','en_curso') AND t.estado IN ('pendiente','en_curso'),
        jsonb_build_object(
          'folio',d.folio,'ruta',d.ruta,'origen',d.origen,'lugar_carga',d.lugar_carga,
          'destino',d.destino,'instrucciones',d.instrucciones,
          'salida_patio_programada',d.salida_patio_programada,'cita_carga',d.cita_carga,
          'salida_carga_programada',d.salida_carga_programada,'descarga_programada',d.descarga_programada),
        jsonb_build_object(
          'folio',v.folio,'ruta',t.ruta,'origen',t.origen,'lugar_carga',t.lugar_carga,
          'destino',t.destino,'instrucciones',t.instrucciones,
          'salida_patio_programada',t.salida_patio,'cita_carga',t.cita_carga,
          'salida_carga_programada',t.salida_carga,'descarga_programada',t.descarga_programada),
        encode(sha256(record_send(ROW(d,v,t,otros.ids))), 'hex'), otros.ids, otros.abiertos
    FROM (SELECT min(id) AS id FROM candidatos HAVING count(*) = 1) unico
    JOIN viaje_tramos t ON t.id = unico.id
    JOIN viajes v ON v.id = t.viaje_id
    CROSS JOIN LATERAL (
        SELECT array_agg(dd.id ORDER BY dd.id) FILTER (WHERE dd.id IS NOT NULL) AS ids,
               bool_and(tt.estado IN ('pendiente','en_curso') AND tt.eliminado_at IS NULL
                   AND dd.eliminado_at IS NULL AND (dd.id IS NULL OR dd.folio::text COLLATE "C" = v.folio)) AS abiertos
        FROM viaje_tramos tt LEFT JOIN despachos dd ON dd.cliente_id = v.cliente_id
           AND dd.unidad_id = v.unidad_id AND dd.folio = v.folio AND dd.tramo_numero = tt.tramo_numero
           AND dd.fecha_programada = coalesce((tt.salida_patio AT TIME ZONE 'America/Mexico_City')::date,v.fecha_inicio)
        WHERE tt.viaje_id = v.id
    ) otros
$$;

-- Solo invocable desde las operaciones cerradas de esta migración.
CREATE FUNCTION tracker_evento_edicion(op uuid, did bigint, accion_edicion text,
    tipo text, entidad bigint, previo jsonb, siguiente jsonb, razon text) RETURNS void
    LANGUAGE sql SECURITY INVOKER SET search_path = pg_catalog, public, pg_temp AS $$
    INSERT INTO bitacora_eventos(operacion_id,actor_id,actor_nombre,accion,entidad,entidad_id,
        cliente_id,viaje_id,folio,tramo_numero,antes,despues,motivo)
    SELECT op,u.id,u.nombre,accion_edicion,tipo,entidad,d.cliente_id,x.viaje,d.folio,
        CASE WHEN tipo <> 'viaje' THEN d.tramo_numero::int END,previo,siguiente,razon
    FROM despachos d JOIN usuarios u ON u.id = tracker_usuario_actual()
    LEFT JOIN LATERAL tracker_destino_edicion(d) x ON true
    WHERE d.id = did
$$;

CREATE FUNCTION tracker_crear_solicitud(did bigint, razon text, propuesta jsonb,
    originales jsonb, op uuid) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    d despachos;
    x record;
    sid bigint;
BEGIN
    IF tracker_rol_actual() IS DISTINCT FROM 'cliente_editor'
       OR NOT EXISTS (SELECT FROM capacidad_escritura WHERE unica AND encendida) THEN
        RETURN NULL;
    END IF;
    PERFORM pg_advisory_xact_lock(hashtextextended('despacho:' || did, 0));
    SELECT * INTO d FROM despachos WHERE id = did AND eliminado_at IS NULL
        AND cliente_id = ANY(tracker_clientes_del_usuario());
    IF NOT FOUND OR tracker_edicion_pendiente(did) THEN RETURN NULL; END IF;
    SELECT * INTO x FROM tracker_destino_edicion(d);
    IF NOT FOUND OR NOT x.abierto OR length(btrim(razon)) NOT BETWEEN 5 AND 500
       OR jsonb_typeof(propuesta) <> 'object' OR propuesta = '{}'::jsonb
       OR EXISTS (SELECT FROM jsonb_object_keys(propuesta) k
           WHERE NOT (x.actuales ? k) OR x.actuales->k IS DISTINCT FROM originales->k
             OR x.programa->k IS DISTINCT FROM originales->k)
       THEN RETURN NULL; END IF;

    INSERT INTO solicitudes_edicion_tramo(despacho_id,cliente_id,solicitado_por_usuario_id,
        motivo,campos_solicitados,valores_actuales)
    VALUES (d.id,d.cliente_id,tracker_usuario_actual(),razon,propuesta::text,originales::text)
    RETURNING id INTO sid;
    PERFORM tracker_evento_edicion(op,d.id,'solicitud_creada','solicitud',sid,NULL,
        jsonb_build_object('estado','pendiente','cambios',propuesta,'despachos',x.vinculados,
            'tramo_id',x.tramo),razon);
    RETURN sid;
END
$$;

-- Ningún parámetro permite reemplazar la propuesta almacenada. Los campos
-- programados se escriben solamente al confirmar el estado aplicada.
CREATE FUNCTION tracker_resolver_solicitud(sid bigint, nuevo solicitudes_edicion_tramo_estado,
    comentario text, op uuid) RETURNS boolean
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp
    SET timezone = 'America/Mexico_City' AS $$
DECLARE
    s solicitudes_edicion_tramo;
    d despachos;
    x record;
    cambio jsonb;
    final jsonb;
    antes jsonb;
    dd bigint;
    campo text;
    texto text;
    inicio date;
    fin date;
    anterior jsonb;
BEGIN
    IF tracker_rol_actual() IS DISTINCT FROM 'admin'
       OR NOT EXISTS (SELECT FROM capacidad_escritura WHERE unica AND encendida)
       OR nuevo NOT IN ('en_revision','rechazada','aplicada')
       OR (nuevo = 'rechazada' AND coalesce(btrim(comentario),'') = '') THEN
        RETURN false;
    END IF;
    SELECT * INTO s FROM solicitudes_edicion_tramo WHERE id = sid FOR UPDATE;
    IF NOT FOUND OR s.estado NOT IN ('pendiente','en_revision') OR s.estado = nuevo THEN
        RETURN false;
    END IF;
    SELECT * INTO d FROM despachos WHERE id = s.despacho_id AND cliente_id = s.cliente_id FOR UPDATE;
    IF NOT FOUND THEN RETURN false; END IF;
    IF nuevo = 'aplicada' THEN
        SELECT * INTO x FROM tracker_destino_edicion(d);
        IF NOT FOUND OR NOT x.abierto THEN RETURN false; END IF;
        cambio := s.campos_solicitados::jsonb;
        antes := s.valores_actuales::jsonb;
        IF jsonb_typeof(cambio) <> 'object' OR cambio = '{}'::jsonb OR
           EXISTS (SELECT FROM jsonb_object_keys(cambio) k WHERE NOT (x.actuales ? k)
                   OR NOT (antes ? k) OR x.programa->k IS DISTINCT FROM x.actuales->k) THEN
            RETURN false;
        END IF;
        -- Los DATETIME importados tienen el desfase histórico fijo de -06.
        FOREACH campo IN ARRAY ARRAY['salida_patio_programada','cita_carga',
                'salida_carga_programada','descarga_programada'] LOOP
            IF cambio ? campo THEN
                texto := cambio->>campo;
                IF length(texto) = 19 THEN texto := texto || '-06:00'; END IF;
                cambio := jsonb_set(cambio,ARRAY[campo],to_jsonb(texto::timestamptz));
                texto := antes->>campo;
                IF texto IS NOT NULL THEN
                    IF length(texto) = 19 THEN texto := texto || '-06:00'; END IF;
                    antes := jsonb_set(antes,ARRAY[campo],to_jsonb(texto::timestamptz));
                END IF;
            END IF;
        END LOOP;
        IF NOT x.actuales @> antes THEN RETURN false; END IF;
        final := x.actuales || cambio;
        IF cambio ? 'folio' THEN
            IF NOT x.todos_abiertos OR nullif(btrim(final->>'folio'),'') IS NULL
               OR EXISTS (SELECT FROM viajes v WHERE v.cliente_id = s.cliente_id
                  AND v.id <> x.viaje AND v.eliminado_at IS NULL
                  AND btrim(v.folio) COLLATE ci_ai = btrim(final->>'folio'))
               OR EXISTS (SELECT FROM despachos otro
                   LEFT JOIN LATERAL tracker_destino_edicion(otro) vinculo ON true
                   WHERE otro.cliente_id = s.cliente_id AND otro.unidad_id = d.unidad_id
                     AND otro.folio = d.folio AND vinculo.viaje IS DISTINCT FROM x.viaje)
               THEN RETURN false; END IF;
            FOREACH dd IN ARRAY x.vinculados LOOP
                IF dd <> d.id THEN
                    PERFORM tracker_evento_edicion(op,dd,'folio_corregido','despacho',dd,
                        jsonb_build_object('folio',d.folio),jsonb_build_object('folio',final->>'folio'),NULL);
                END IF;
            END LOOP;
        END IF;
        PERFORM tracker_evento_edicion(op,d.id,'programacion_corregida','despacho',d.id,antes,cambio,NULL);
        IF (cambio - 'folio') <> '{}'::jsonb THEN
            PERFORM tracker_evento_edicion(op,d.id,'programacion_corregida','tramo',x.tramo,
                antes - 'folio', cambio - 'folio',NULL);
        END IF;
        -- Preservar diferencias históricas ajenas a la solicitud.
        final := x.programa || cambio;
        UPDATE viaje_tramos SET ruta=final->>'ruta', origen=final->>'origen',
            lugar_carga=final->>'lugar_carga', destino=final->>'destino', instrucciones=final->>'instrucciones',
            salida_patio=(final->>'salida_patio_programada')::timestamptz,
            cita_carga=(final->>'cita_carga')::timestamptz,
            salida_carga=(final->>'salida_carga_programada')::timestamptz,
            descarga_programada=(final->>'descarga_programada')::timestamptz
        WHERE id = x.tramo AND viaje_id = x.viaje AND (cambio - 'folio') <> '{}'::jsonb;

        final := x.actuales || cambio;
        UPDATE despachos SET folio=final->>'folio', ruta=final->>'ruta', origen=final->>'origen',
            lugar_carga=final->>'lugar_carga', destino=final->>'destino', instrucciones=final->>'instrucciones',
            salida_patio_programada=(final->>'salida_patio_programada')::timestamptz,
            cita_carga=(final->>'cita_carga')::timestamptz,
            salida_carga_programada=(final->>'salida_carga_programada')::timestamptz,
            descarga_programada=(final->>'descarga_programada')::timestamptz,
            fecha_programada=(final->>'salida_patio_programada')::timestamptz::date
        WHERE id=d.id;
        IF cambio ? 'folio' THEN
            UPDATE despachos SET folio=final->>'folio'
             WHERE id = ANY(x.vinculados) AND id <> d.id AND cliente_id=d.cliente_id;
        END IF;
        IF cambio ?| ARRAY['folio','salida_patio_programada','descarga_programada'] THEN
            SELECT jsonb_build_object('folio',folio,'fecha_inicio',fecha_inicio,'fecha_fin',fecha_fin)
              INTO anterior FROM viajes WHERE id=x.viaje;
            -- ci_ai permite que viaje y despacho conserven ortografías distintas.
            -- Solo una petición explícita de folio cambia el del viaje.
            IF NOT (cambio ? 'folio') THEN
                final := jsonb_set(final, '{folio}', anterior->'folio');
            END IF;
            SELECT min(salida_patio)::date,max(coalesce(regreso_origen_programado,descarga_programada))::date
              INTO inicio,fin FROM viaje_tramos WHERE viaje_id=x.viaje AND eliminado_at IS NULL AND estado <> 'cancelado';
            IF inicio IS NULL OR fin IS NULL THEN RAISE EXCEPTION 'Fechas incompletas' USING ERRCODE = '23505'; END IF;
            IF NOT (cambio ?| ARRAY['salida_patio_programada','descarga_programada']) THEN
                inicio := (anterior->>'fecha_inicio')::date;
                fin := (anterior->>'fecha_fin')::date;
            END IF;
            IF anterior IS DISTINCT FROM jsonb_build_object('folio',final->>'folio','fecha_inicio',inicio,'fecha_fin',fin) THEN
                UPDATE viajes SET folio=final->>'folio', fecha_inicio=inicio,fecha_fin=fin WHERE id=x.viaje;
                PERFORM tracker_evento_edicion(op,d.id,'programacion_corregida','viaje',x.viaje,
                    anterior,jsonb_build_object('folio',final->>'folio','fecha_inicio',inicio,'fecha_fin',fin),NULL);
            END IF;
        END IF;
        IF EXISTS (SELECT FROM despachos despues
             LEFT JOIN LATERAL tracker_destino_edicion(despues) vinculo ON true
             WHERE despues.id = ANY(x.vinculados) AND vinculo.viaje IS DISTINCT FROM x.viaje) THEN
            RAISE EXCEPTION 'Cambio de vínculo' USING ERRCODE = '23505';
        END IF;
    END IF;
    UPDATE solicitudes_edicion_tramo SET estado=nuevo, comentario_admin=comentario,
        revisado_por_usuario_id=tracker_usuario_actual(), reviewed_at=clock_timestamp(),
        applied_at=CASE WHEN nuevo='aplicada' THEN clock_timestamp() END,
        valores_aplicados=CASE WHEN nuevo='aplicada' THEN cambio::text END
    WHERE id=sid;
    PERFORM tracker_evento_edicion(op,d.id,'solicitud_'||nuevo::text,'solicitud',sid,
        jsonb_build_object('estado',s.estado),jsonb_build_object('estado',nuevo),comentario);
    RETURN true;
END
$$;

REVOKE ALL ON FUNCTION tracker_edicion_pendiente(bigint),
    tracker_destino_edicion(despachos),
    tracker_evento_edicion(uuid,bigint,text,text,bigint,jsonb,jsonb,text),
    tracker_crear_solicitud(bigint,text,jsonb,jsonb,uuid),
    tracker_resolver_solicitud(bigint,solicitudes_edicion_tramo_estado,text,uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_edicion_pendiente(bigint),
    tracker_destino_edicion(despachos),
    tracker_crear_solicitud(bigint,text,jsonb,jsonb,uuid),
    tracker_resolver_solicitud(bigint,solicitudes_edicion_tramo_estado,text,uuid) TO tracker_app;

-- R4/R25–R28. Rol de ejecución no heredado por la API ni propietario de
-- tablas. Las funciones cerradas son su única vía de escritura.
DO $$
BEGIN
    CREATE ROLE tracker_solicitudes NOLOGIN NOINHERIT NOBYPASSRLS;
EXCEPTION
    WHEN duplicate_object OR unique_violation THEN NULL;
END
$$;
DO $$
BEGIN
    IF EXISTS (SELECT FROM pg_roles WHERE rolname='tracker_solicitudes'
          AND (rolsuper OR rolcanlogin OR rolbypassrls OR rolcreaterole OR rolcreatedb OR rolreplication))
       OR EXISTS (SELECT FROM pg_class WHERE relowner='tracker_solicitudes'::regrole AND relkind IN ('r','p'))
       OR pg_has_role('tracker_app','tracker_solicitudes','MEMBER') THEN
        RAISE EXCEPTION 'Rol de solicitudes con permisos incompatibles';
    END IF;
END
$$;
GRANT USAGE ON SCHEMA public TO tracker_solicitudes;
GRANT EXECUTE ON FUNCTION tracker_rol_actual(), tracker_usuario_actual(), tracker_clientes_del_usuario(),
    tracker_destino_edicion(despachos),
    tracker_evento_edicion(uuid,bigint,text,text,bigint,jsonb,jsonb,text) TO tracker_solicitudes;
GRANT SELECT ON solicitudes_edicion_tramo,viajes,viaje_tramos,despachos,capacidad_escritura TO tracker_solicitudes;
GRANT SELECT (id,nombre) ON usuarios TO tracker_solicitudes;
GRANT INSERT (despacho_id,cliente_id,solicitado_por_usuario_id,motivo,campos_solicitados,valores_actuales)
    ON solicitudes_edicion_tramo TO tracker_solicitudes;
GRANT UPDATE (estado,comentario_admin,revisado_por_usuario_id,reviewed_at,applied_at,valores_aplicados)
    ON solicitudes_edicion_tramo TO tracker_solicitudes;
GRANT INSERT (operacion_id,actor_id,actor_nombre,accion,entidad,entidad_id,cliente_id,viaje_id,folio,
    tramo_numero,antes,despues,motivo) ON bitacora_eventos TO tracker_solicitudes;
GRANT UPDATE (folio,fecha_inicio,fecha_fin) ON viajes TO tracker_solicitudes;
GRANT UPDATE (ruta,origen,lugar_carga,destino,instrucciones,salida_patio,cita_carga,salida_carga,descarga_programada)
    ON viaje_tramos TO tracker_solicitudes;
GRANT UPDATE (folio,ruta,origen,lugar_carga,destino,instrucciones,salida_patio_programada,cita_carga,
    salida_carga_programada,descarga_programada,fecha_programada) ON despachos TO tracker_solicitudes;

CREATE POLICY actor_solicitudes ON usuarios FOR SELECT TO tracker_solicitudes
    USING (id = (SELECT tracker_usuario_actual()));
DO $$
DECLARE
    tabla text;
BEGIN
    FOREACH tabla IN ARRAY ARRAY['viajes','despachos','solicitudes_edicion_tramo'] LOOP
        EXECUTE format('CREATE POLICY consultar_destino ON %I FOR SELECT TO tracker_solicitudes
            USING ((SELECT tracker_rol_actual()) = ''admin'' OR
                ((SELECT tracker_rol_actual()) = ''cliente_editor''
                AND cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])))',tabla);
    END LOOP;
    FOREACH tabla IN ARRAY ARRAY['viajes','viaje_tramos','despachos','solicitudes_edicion_tramo'] LOOP
        EXECUTE format('CREATE POLICY aplicar_cambio ON %I FOR UPDATE TO tracker_solicitudes
            USING ((SELECT tracker_rol_actual()) = ''admin'' AND (SELECT encendida FROM capacidad_escritura WHERE unica))
            WITH CHECK ((SELECT tracker_rol_actual()) = ''admin'' AND (SELECT encendida FROM capacidad_escritura WHERE unica))',tabla);
    END LOOP;
END
$$;
CREATE POLICY consultar_destino ON viaje_tramos FOR SELECT TO tracker_solicitudes
    USING (EXISTS (SELECT FROM viajes v WHERE v.id = viaje_tramos.viaje_id));
CREATE POLICY alta_solicitud ON solicitudes_edicion_tramo FOR INSERT TO tracker_solicitudes
    WITH CHECK ((SELECT tracker_rol_actual()) = 'cliente_editor'
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND solicitado_por_usuario_id = (SELECT tracker_usuario_actual()) AND estado = 'pendiente'
        AND cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])
        AND EXISTS (SELECT FROM despachos d WHERE d.id = solicitudes_edicion_tramo.despacho_id
            AND d.cliente_id = solicitudes_edicion_tramo.cliente_id AND d.eliminado_at IS NULL));
CREATE POLICY evento_solicitud ON bitacora_eventos FOR INSERT TO tracker_solicitudes
    WITH CHECK ((SELECT encendida FROM capacidad_escritura WHERE unica)
        AND actor_id = (SELECT tracker_usuario_actual())
        AND actor_nombre = (SELECT nombre FROM usuarios WHERE id = tracker_usuario_actual())
        AND regla_proponente IS NULL AND ((SELECT tracker_rol_actual()) = 'admin' OR
            ((SELECT tracker_rol_actual()) = 'cliente_editor' AND entidad = 'solicitud'
              AND accion = 'solicitud_creada' AND EXISTS (SELECT FROM solicitudes_edicion_tramo s
                WHERE s.id = bitacora_eventos.entidad_id AND s.cliente_id = bitacora_eventos.cliente_id
                  AND s.solicitado_por_usuario_id = tracker_usuario_actual()))));
-- El migrador restringido recibe ADMIN del rol que crea. La cesión
-- requiere SET ROLE y CREATE en public solo durante este bloque atómico.
-- Como superusuario de pruebas no se modifica ninguna membresía global.
DO $$
DECLARE
    temporal boolean := NOT pg_has_role(current_user,'tracker_solicitudes','SET');
BEGIN
    IF temporal THEN
        EXECUTE format('GRANT tracker_solicitudes TO %I WITH SET TRUE, INHERIT FALSE',current_user);
    END IF;
    GRANT CREATE ON SCHEMA public TO tracker_solicitudes;
    ALTER FUNCTION tracker_edicion_pendiente(bigint) OWNER TO tracker_solicitudes;
    ALTER FUNCTION tracker_crear_solicitud(bigint,text,jsonb,jsonb,uuid) OWNER TO tracker_solicitudes;
    ALTER FUNCTION tracker_resolver_solicitud(bigint,solicitudes_edicion_tramo_estado,text,uuid)
        OWNER TO tracker_solicitudes;
    REVOKE CREATE ON SCHEMA public FROM tracker_solicitudes;
    IF temporal THEN
        EXECUTE format('REVOKE tracker_solicitudes FROM %I GRANTED BY %I',current_user,current_user);
    END IF;
END
$$;
