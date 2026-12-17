-- migracion-portal-cliente, R4, R7, R10–R27, R30–R40, R47 y R48.
-- El cliente_editor escribe lo programado solo con las funciones
-- tracker_prog_* de esta migración, y los catálogos de sus clientes con
-- permisos por columna. tracker_app no recibe INSERT ni UPDATE directos en
-- viajes, tramos, despachos ni rutas: la regla de oro queda en la base.

-- ----------------------------------------------------------------------------
-- 1. Rol dueño de las funciones
-- ----------------------------------------------------------------------------
-- No lo hereda la API, no entra con contraseña y no es dueño de tablas: RLS
-- también le aplica a él.
DO $$
BEGIN
    CREATE ROLE tracker_programacion NOLOGIN NOINHERIT NOBYPASSRLS;
EXCEPTION
    WHEN duplicate_object OR unique_violation THEN NULL;
END
$$;
DO $$
BEGIN
    IF EXISTS (SELECT FROM pg_roles WHERE rolname='tracker_programacion'
          AND (rolsuper OR rolcanlogin OR rolbypassrls OR rolcreaterole OR rolcreatedb OR rolreplication))
       OR EXISTS (SELECT FROM pg_class WHERE relowner='tracker_programacion'::regrole AND relkind IN ('r','p'))
       OR pg_has_role('tracker_app','tracker_programacion','MEMBER') THEN
        RAISE EXCEPTION 'Rol de programación con permisos incompatibles';
    END IF;
END
$$;

GRANT USAGE ON SCHEMA public TO tracker_programacion;
GRANT EXECUTE ON FUNCTION tracker_rol_actual(), tracker_usuario_actual(),
    tracker_clientes_del_usuario(), tracker_destino_edicion(despachos) TO tracker_programacion;
GRANT SELECT ON capacidad_escritura, unidades, viajes, viaje_tramos, despachos, tramos_catalogo
    TO tracker_programacion;
-- Sin estado, reales, GPS, notas, monitorista ni papelera: no existe la
-- función que los reciba ni el permiso que los deje escribir.
GRANT INSERT (cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, created_by_usuario_id)
    ON viajes TO tracker_programacion;
GRANT UPDATE (folio, fecha_inicio, fecha_fin) ON viajes TO tracker_programacion;
GRANT INSERT (viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones,
              salida_patio, cita_carga, salida_carga, descarga_programada,
              requiere_regreso_origen, regreso_origen_programado)
    ON viaje_tramos TO tracker_programacion;
GRANT UPDATE (ruta, origen, lugar_carga, destino, instrucciones,
              salida_patio, cita_carga, salida_carga, descarga_programada,
              requiere_regreso_origen, regreso_origen_programado)
    ON viaje_tramos TO tracker_programacion;
GRANT INSERT (cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen,
              lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga,
              salida_carga_programada, descarga_programada, source_system, created_by,
              planificador_creado_at)
    ON despachos TO tracker_programacion;
GRANT UPDATE (folio, fecha_programada, ruta, origen, lugar_carga, destino, instrucciones,
              salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada,
              planificador_editado_at, planificador_editado_por_usuario_id,
              planificador_campos_editados)
    ON despachos TO tracker_programacion;
GRANT INSERT (cliente_id, etiqueta, ruta, origen, lugar_carga, destino, firma_ruta,
              instrucciones, origen_tipo, activo)
    ON tramos_catalogo TO tracker_programacion;
GRANT UPDATE (ruta, origen, lugar_carga, destino, instrucciones, activo)
    ON tramos_catalogo TO tracker_programacion;

DO $$
DECLARE
    tabla text;
BEGIN
    FOREACH tabla IN ARRAY ARRAY['unidades','viajes','despachos','tramos_catalogo'] LOOP
        EXECUTE format('CREATE POLICY consultar_programacion ON %I FOR SELECT TO tracker_programacion
            USING ((SELECT tracker_rol_actual()) = ''cliente_editor''
                AND cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]))', tabla);
    END LOOP;
    FOREACH tabla IN ARRAY ARRAY['viajes','despachos','tramos_catalogo'] LOOP
        EXECUTE format('CREATE POLICY programar ON %I FOR INSERT TO tracker_programacion
            WITH CHECK ((SELECT tracker_rol_actual()) = ''cliente_editor''
                AND (SELECT encendida FROM capacidad_escritura WHERE unica)
                AND cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]))', tabla);
    END LOOP;
    FOREACH tabla IN ARRAY ARRAY['viajes','despachos'] LOOP
        EXECUTE format('CREATE POLICY corregir ON %I FOR UPDATE TO tracker_programacion
            USING ((SELECT tracker_rol_actual()) = ''cliente_editor''
                AND (SELECT encendida FROM capacidad_escritura WHERE unica)
                AND eliminado_at IS NULL
                AND cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]))
            WITH CHECK (eliminado_at IS NULL
                AND cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]))', tabla);
    END LOOP;
END
$$;
CREATE POLICY corregir ON tramos_catalogo FOR UPDATE TO tracker_programacion
    USING ((SELECT tracker_rol_actual()) = 'cliente_editor'
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]))
    WITH CHECK (cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]));
-- El padre pasa por su propia política: un tramo solo se ve, se agrega o se
-- corrige dentro de un viaje de los clientes del editor.
CREATE POLICY consultar_programacion ON viaje_tramos FOR SELECT TO tracker_programacion
    USING (EXISTS (SELECT FROM viajes v WHERE v.id = viaje_tramos.viaje_id));
CREATE POLICY programar ON viaje_tramos FOR INSERT TO tracker_programacion
    WITH CHECK ((SELECT encendida FROM capacidad_escritura WHERE unica)
        AND estado = 'pendiente'
        AND EXISTS (SELECT FROM viajes v WHERE v.id = viaje_tramos.viaje_id
            AND v.eliminado_at IS NULL AND v.estado IN ('planificado','en_curso')));
CREATE POLICY corregir ON viaje_tramos FOR UPDATE TO tracker_programacion
    USING ((SELECT encendida FROM capacidad_escritura WHERE unica)
        AND eliminado_at IS NULL AND estado IN ('pendiente','en_curso')
        AND EXISTS (SELECT FROM viajes v WHERE v.id = viaje_tramos.viaje_id
            AND v.eliminado_at IS NULL AND v.estado IN ('planificado','en_curso')))
    WITH CHECK (eliminado_at IS NULL);

-- ----------------------------------------------------------------------------
-- 2. Funciones de programación (R11, R20–R23, R25, R30)
-- ----------------------------------------------------------------------------
-- Toda función empieza aquí: 42501 si la sesión no es de un cliente_editor,
-- si el cliente no es suyo o si la escritura nativa está apagada.
CREATE FUNCTION tracker_prog_exigir(cliente bigint) RETURNS void
    LANGUAGE plpgsql STABLE SECURITY INVOKER SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    IF tracker_rol_actual() IS DISTINCT FROM 'cliente_editor'
       OR cliente IS NULL OR NOT (cliente = ANY (tracker_clientes_del_usuario()))
       OR NOT EXISTS (SELECT FROM capacidad_escritura WHERE unica AND encendida) THEN
        RAISE EXCEPTION 'Operación reservada al editor del cliente'
            USING ERRCODE = 'insufficient_privilege';
    END IF;
END
$$;

-- El cliente del viaje, solo si admite cambios de programación.
CREATE FUNCTION tracker_prog_exigir_viaje(viaje bigint) RETURNS bigint
    LANGUAGE plpgsql STABLE SECURITY INVOKER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    dueno bigint;
BEGIN
    SELECT v.cliente_id INTO dueno FROM viajes v
     WHERE v.id = viaje AND v.eliminado_at IS NULL AND v.estado IN ('planificado','en_curso');
    PERFORM tracker_prog_exigir(dueno);
    RETURN dueno;
END
$$;

CREATE FUNCTION tracker_prog_insertar_viaje(cliente bigint, unidad bigint, folio_nuevo text,
    inicio date, fin date) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    nuevo bigint;
BEGIN
    PERFORM tracker_prog_exigir(cliente);
    IF nullif(btrim(folio_nuevo), '') IS NULL THEN
        RAISE EXCEPTION 'Folio requerido' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (SELECT FROM viajes v WHERE v.cliente_id = cliente
               AND v.eliminado_at IS NULL
               AND btrim(v.folio) COLLATE ci_ai = btrim(folio_nuevo)) THEN
        RAISE EXCEPTION 'Folio duplicado' USING ERRCODE = 'unique_violation';
    END IF;
    IF NOT EXISTS (SELECT FROM unidades u
                   WHERE u.id = unidad AND u.cliente_id = cliente AND u.activo) THEN
        RAISE EXCEPTION 'La unidad no es del cliente' USING ERRCODE = 'insufficient_privilege';
    END IF;
    INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, created_by_usuario_id)
    VALUES (cliente, unidad, folio_nuevo, inicio, fin, tracker_usuario_actual())
    RETURNING id INTO nuevo;
    RETURN nuevo;
END
$$;

CREATE FUNCTION tracker_prog_insertar_tramo(viaje bigint, numero bigint, ruta_nueva text,
    origen_nuevo text, lugar_carga_nuevo text, destino_nuevo text, instrucciones_nuevas text,
    salida_patio_nueva timestamptz, cita_carga_nueva timestamptz, salida_carga_nueva timestamptz,
    descarga_nueva timestamptz, requiere_regreso boolean, regreso_nuevo timestamptz) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    nuevo bigint;
BEGIN
    PERFORM tracker_prog_exigir_viaje(viaje);
    INSERT INTO viaje_tramos (viaje_id, tramo_numero, ruta, origen, lugar_carga, destino,
        instrucciones, salida_patio, cita_carga, salida_carga, descarga_programada,
        requiere_regreso_origen, regreso_origen_programado)
    VALUES (viaje, numero, ruta_nueva, origen_nuevo, lugar_carga_nuevo, destino_nuevo,
        instrucciones_nuevas, salida_patio_nueva, cita_carga_nueva, salida_carga_nueva,
        descarga_nueva, requiere_regreso, regreso_nuevo)
    RETURNING id INTO nuevo;
    RETURN nuevo;
END
$$;

-- Falso si el tramo no existe, está cerrado o en la papelera.
CREATE FUNCTION tracker_prog_actualizar_tramo(tramo bigint, ruta_nueva text,
    origen_nuevo text, lugar_carga_nuevo text, destino_nuevo text, instrucciones_nuevas text,
    salida_patio_nueva timestamptz, cita_carga_nueva timestamptz, salida_carga_nueva timestamptz,
    descarga_nueva timestamptz, requiere_regreso boolean, regreso_nuevo timestamptz) RETURNS boolean
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    PERFORM tracker_prog_exigir_viaje((SELECT t.viaje_id FROM viaje_tramos t WHERE t.id = tramo));
    UPDATE viaje_tramos t SET ruta = ruta_nueva, origen = origen_nuevo,
        lugar_carga = lugar_carga_nuevo, destino = destino_nuevo,
        instrucciones = instrucciones_nuevas, salida_patio = salida_patio_nueva,
        cita_carga = cita_carga_nueva, salida_carga = salida_carga_nueva,
        descarga_programada = descarga_nueva, requiere_regreso_origen = requiere_regreso,
        regreso_origen_programado = regreso_nuevo
    WHERE t.id = tramo AND t.eliminado_at IS NULL AND t.estado IN ('pendiente','en_curso');
    RETURN FOUND;
END
$$;

CREATE FUNCTION tracker_prog_actualizar_folio(viaje bigint, folio_nuevo text) RETURNS boolean
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    PERFORM tracker_prog_exigir_viaje(viaje);
    IF nullif(btrim(folio_nuevo), '') IS NULL THEN
        RAISE EXCEPTION 'Folio requerido' USING ERRCODE = 'check_violation';
    END IF;
    IF EXISTS (SELECT FROM viajes v JOIN viajes actual ON actual.id = viaje
                WHERE v.cliente_id = actual.cliente_id AND v.id <> viaje
                  AND v.eliminado_at IS NULL
                  AND btrim(v.folio) COLLATE ci_ai = btrim(folio_nuevo)) THEN
        RAISE EXCEPTION 'Folio duplicado' USING ERRCODE = 'unique_violation';
    END IF;
    UPDATE viajes v SET folio = folio_nuevo WHERE v.id = viaje;
    RETURN FOUND;
END
$$;

-- R22. Las fechas las calcula domain/horarios.rs con los tramos vigentes.
CREATE FUNCTION tracker_prog_actualizar_fechas(viaje bigint, inicio date, fin date) RETURNS boolean
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    PERFORM tracker_prog_exigir_viaje(viaje);
    UPDATE viajes v SET fecha_inicio = inicio, fecha_fin = fin WHERE v.id = viaje;
    RETURN FOUND;
END
$$;

-- R20. El despacho sale del tramo ya guardado: quien llama no puede darle
-- otro cliente, otra unidad, otro folio ni otros horarios. Una fila con la
-- misma clave, aun en la papelera, hace fallar la única y no se pisa.
CREATE FUNCTION tracker_prog_insertar_despacho(tramo bigint, creado timestamptz) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    nuevo bigint;
BEGIN
    PERFORM tracker_prog_exigir_viaje((SELECT t.viaje_id FROM viaje_tramos t
        WHERE t.id = tramo AND t.eliminado_at IS NULL AND t.estado IN ('pendiente','en_curso')));
    INSERT INTO despachos (cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta,
        origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga,
        salida_carga_programada, descarga_programada, source_system, created_by,
        planificador_creado_at)
    SELECT v.cliente_id, v.unidad_id, v.folio,
        (t.salida_patio AT TIME ZONE 'America/Mexico_City')::date, t.tramo_numero, left(t.ruta, 100),
        t.origen, t.lugar_carga, t.destino, t.instrucciones, t.salida_patio, t.cita_carga,
        t.salida_carga, t.descarga_programada, 'planificador', tracker_usuario_actual(), creado
      FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id
     WHERE t.id = tramo
    RETURNING id INTO nuevo;
    RETURN nuevo;
END
$$;

-- R25–R27. Se llama antes de cambiar el tramo o el folio del viaje: así el
-- resolvedor de la 13 comprueba que el despacho es el vinculado del tramo y
-- que los dos siguen abiertos. Falso si no lo es.
-- Solo escribe las columnas que nombra `cambian`: un despacho puede diferir
-- de su tramo, y lo que la petición no cambia se conserva. El día va con la
-- salida de patio, porque es parte del vínculo. El despacho de un tramo
-- cancelado solo recibe el folio, para seguir vinculado a su viaje.
CREATE FUNCTION tracker_prog_actualizar_despacho(despacho bigint, tramo bigint, cambian text[],
    folio_nuevo text, ruta_nueva text, origen_nuevo text, lugar_carga_nuevo text,
    destino_nuevo text, instrucciones_nuevas text, salida_patio_nueva timestamptz,
    cita_carga_nueva timestamptz, salida_carga_nueva timestamptz, descarga_nueva timestamptz,
    campos text, editado timestamptz) RETURNS boolean
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    d despachos;
    destino record;
BEGIN
    PERFORM tracker_prog_exigir_viaje((SELECT t.viaje_id FROM viaje_tramos t WHERE t.id = tramo));
    SELECT * INTO d FROM despachos x WHERE x.id = despacho AND x.eliminado_at IS NULL;
    IF NOT FOUND THEN RETURN false; END IF;
    SELECT x.abierto, t.estado INTO destino
      FROM tracker_destino_edicion(d) x JOIN viaje_tramos t ON t.id = x.tramo
     WHERE x.tramo = tracker_prog_actualizar_despacho.tramo AND t.eliminado_at IS NULL;
    IF NOT FOUND OR NOT (destino.abierto OR destino.estado = 'cancelado') THEN
        RETURN false;
    END IF;
    IF NOT destino.abierto THEN
        cambian := ARRAY(SELECT c FROM unnest(cambian) c WHERE c = 'folio');
    END IF;
    UPDATE despachos x SET
        folio = CASE WHEN 'folio' = ANY (cambian) THEN folio_nuevo ELSE x.folio END,
        ruta = CASE WHEN 'ruta' = ANY (cambian) THEN left(ruta_nueva, 100) ELSE x.ruta END,
        origen = CASE WHEN 'origen' = ANY (cambian) THEN origen_nuevo ELSE x.origen END,
        lugar_carga = CASE WHEN 'lugar_carga' = ANY (cambian)
            THEN lugar_carga_nuevo ELSE x.lugar_carga END,
        destino = CASE WHEN 'destino' = ANY (cambian) THEN destino_nuevo ELSE x.destino END,
        instrucciones = CASE WHEN 'instrucciones' = ANY (cambian)
            THEN instrucciones_nuevas ELSE x.instrucciones END,
        salida_patio_programada = CASE WHEN 'salida_patio_programada' = ANY (cambian)
            THEN salida_patio_nueva ELSE x.salida_patio_programada END,
        fecha_programada = CASE WHEN 'salida_patio_programada' = ANY (cambian)
            THEN (salida_patio_nueva AT TIME ZONE 'America/Mexico_City')::date
            ELSE x.fecha_programada END,
        cita_carga = CASE WHEN 'cita_carga' = ANY (cambian)
            THEN cita_carga_nueva ELSE x.cita_carga END,
        salida_carga_programada = CASE WHEN 'salida_carga_programada' = ANY (cambian)
            THEN salida_carga_nueva ELSE x.salida_carga_programada END,
        descarga_programada = CASE WHEN 'descarga_programada' = ANY (cambian)
            THEN descarga_nueva ELSE x.descarga_programada END,
        planificador_editado_at = editado,
        planificador_editado_por_usuario_id = tracker_usuario_actual(),
        planificador_campos_editados = campos
    WHERE x.id = despacho;
    RETURN FOUND;
END
$$;

-- Firma de R12 de migracion-lectura-viajes (db/viajes.rs); nula sin lugares.
CREATE FUNCTION tracker_prog_firma(origen text, lugar_carga text, destino text) RETURNS text
    LANGUAGE sql IMMUTABLE SECURITY INVOKER SET search_path = pg_catalog, public, pg_temp AS $$
    SELECT nullif(
        lower(btrim(coalesce(origen, ''), E' \t\n\r\x0B') COLLATE "und-x-icu") || '|' ||
        lower(btrim(coalesce(lugar_carga, ''), E' \t\n\r\x0B') COLLATE "und-x-icu") || '|' ||
        lower(btrim(coalesce(destino, ''), E' \t\n\r\x0B') COLLATE "und-x-icu"), '||')
$$;

-- La etiqueta es única por cliente: «<origen> → <destino>», después con el
-- lugar de carga y después con un número, siempre en 100 caracteres.
CREATE FUNCTION tracker_prog_etiqueta(cliente bigint, origen text, lugar_carga text, destino text)
    RETURNS text
    LANGUAGE plpgsql STABLE SECURITY INVOKER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    base text := coalesce(nullif(btrim(origen), ''), 'Origen') || ' → '
                 || coalesce(nullif(btrim(destino), ''), 'Destino');
    sufijo text := '';
    candidata text := left(base, 100);
    intento integer := 1;
BEGIN
    WHILE EXISTS (SELECT FROM tramos_catalogo c
                  WHERE c.cliente_id = cliente AND c.etiqueta = candidata) LOOP
        IF intento = 1 AND nullif(btrim(lugar_carga), '') IS NOT NULL THEN
            base := base || ' · ' || btrim(lugar_carga);
            candidata := left(base, 100);
        ELSE
            sufijo := ' (' || greatest(intento, 2) || ')';
            candidata := left(base, 100 - length(sufijo)) || sufijo;
            intento := greatest(intento, 2);
        END IF;
        intento := intento + 1;
    END LOOP;
    RETURN candidata;
END
$$;

-- R21. Sin filas si no cambió nada (sin firma, oculta o ya completa). No
-- toca veces_usada: el uso lo suma el primer cierre del tramo (0008), con el
-- mismo bloqueo del catálogo (db/monitoreo.rs) para no interbloquearse.
CREATE FUNCTION tracker_prog_registrar_ruta(cliente bigint, ruta_nueva text, origen_nuevo text,
    lugar_carga_nuevo text, destino_nuevo text, instrucciones_nuevas text)
    RETURNS TABLE (id bigint, accion text, antes jsonb, despues jsonb)
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    blancos CONSTANT text := E' \t\n\r\x0B';
    firma text := tracker_prog_firma(origen_nuevo, lugar_carga_nuevo, destino_nuevo);
    c tramos_catalogo;
    n tramos_catalogo;
BEGIN
    PERFORM tracker_prog_exigir(cliente);
    -- Tres lugares casi llenos no caben en firma_ruta (700 caracteres) o en su
    -- índice (2 704 bytes por fila): el viaje se guarda y la ruta no se ofrece.
    IF firma IS NULL OR length(firma) > 700 OR octet_length(firma) > 2600 THEN RETURN; END IF;
    -- Un tramo heredado trae textos vacíos, que no borran los del catálogo, y
    -- una ruta de hasta 500 caracteres.
    ruta_nueva := left(nullif(btrim(ruta_nueva, blancos), ''), 100);
    origen_nuevo := nullif(btrim(origen_nuevo, blancos), '');
    lugar_carga_nuevo := nullif(btrim(lugar_carga_nuevo, blancos), '');
    destino_nuevo := nullif(btrim(destino_nuevo, blancos), '');
    instrucciones_nuevas := nullif(btrim(instrucciones_nuevas, blancos), '');
    PERFORM pg_advisory_xact_lock(hashtextextended('catalogo_rutas:' || cliente, 0));
    SELECT * INTO c FROM tramos_catalogo x WHERE x.cliente_id = cliente AND x.firma_ruta = firma;
    IF NOT FOUND THEN
        INSERT INTO tramos_catalogo AS x (cliente_id, etiqueta, ruta, origen, lugar_carga, destino,
            firma_ruta, instrucciones, origen_tipo, activo)
        VALUES (cliente, tracker_prog_etiqueta(cliente, origen_nuevo, lugar_carga_nuevo, destino_nuevo),
            ruta_nueva, origen_nuevo, lugar_carga_nuevo, destino_nuevo, firma, instrucciones_nuevas,
            'historial', true)
        RETURNING x.* INTO n;
        RETURN QUERY SELECT n.id, 'ruta_agregada'::text, NULL::jsonb,
            jsonb_build_object('etiqueta', n.etiqueta, 'ruta', n.ruta, 'origen', n.origen,
                'lugar_carga', n.lugar_carga, 'destino', n.destino, 'instrucciones', n.instrucciones);
    ELSIF c.activo THEN
        -- La firma no distingue mayúsculas ni acentos: los lugares también
        -- pueden cambiar.
        n := c;
        n.ruta := coalesce(ruta_nueva, c.ruta);
        n.origen := coalesce(origen_nuevo, c.origen);
        n.lugar_carga := coalesce(lugar_carga_nuevo, c.lugar_carga);
        n.destino := coalesce(destino_nuevo, c.destino);
        n.instrucciones := coalesce(instrucciones_nuevas, c.instrucciones);
        IF n IS NOT DISTINCT FROM c THEN RETURN; END IF;
        UPDATE tramos_catalogo x SET ruta = n.ruta, origen = n.origen, lugar_carga = n.lugar_carga,
            destino = n.destino, instrucciones = n.instrucciones
        WHERE x.id = c.id;
        RETURN QUERY SELECT c.id, 'ruta_cambiada'::text,
            jsonb_build_object('ruta', c.ruta, 'origen', c.origen, 'lugar_carga', c.lugar_carga,
                'destino', c.destino, 'instrucciones', c.instrucciones),
            jsonb_build_object('ruta', n.ruta, 'origen', n.origen, 'lugar_carga', n.lugar_carga,
                'destino', n.destino, 'instrucciones', n.instrucciones);
    END IF;
END
$$;

-- R30. Sin filas si ya estaba oculta o si su firma no está ni cabe en el
-- catálogo.
CREATE FUNCTION tracker_prog_ocultar_ruta(cliente bigint, origen_nuevo text,
    lugar_carga_nuevo text, destino_nuevo text)
    RETURNS TABLE (id bigint, accion text, antes jsonb, despues jsonb)
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    firma text := tracker_prog_firma(origen_nuevo, lugar_carga_nuevo, destino_nuevo);
    c tramos_catalogo;
BEGIN
    PERFORM tracker_prog_exigir(cliente);
    IF firma IS NULL OR length(firma) > 700 OR octet_length(firma) > 2600 THEN RETURN; END IF;
    PERFORM pg_advisory_xact_lock(hashtextextended('catalogo_rutas:' || cliente, 0));
    SELECT * INTO c FROM tramos_catalogo x WHERE x.cliente_id = cliente AND x.firma_ruta = firma;
    IF NOT FOUND THEN
        INSERT INTO tramos_catalogo AS x (cliente_id, etiqueta, origen, lugar_carga, destino,
            firma_ruta, origen_tipo, activo)
        VALUES (cliente, tracker_prog_etiqueta(cliente, origen_nuevo, lugar_carga_nuevo, destino_nuevo),
            origen_nuevo, lugar_carga_nuevo, destino_nuevo, firma, 'historial', false)
        RETURNING x.* INTO c;
        RETURN QUERY SELECT c.id, 'ruta_oculta'::text, NULL::jsonb,
            jsonb_build_object('etiqueta', c.etiqueta, 'activo', false);
    ELSIF c.activo THEN
        UPDATE tramos_catalogo x SET activo = false WHERE x.id = c.id;
        RETURN QUERY SELECT c.id, 'ruta_oculta'::text,
            jsonb_build_object('etiqueta', c.etiqueta, 'activo', true),
            jsonb_build_object('etiqueta', c.etiqueta, 'activo', false);
    END IF;
END
$$;

-- ----------------------------------------------------------------------------
-- 3. Catálogos del cliente (R31–R40, R47, R48)
-- ----------------------------------------------------------------------------
-- Unidades, operadores y directorio no tienen columnas de monitoreo: el
-- editor los escribe directo, por columna y con RLS. Sin DELETE: una baja es
-- activo = false. Monitoreo y cliente_lector no tienen política de escritura.
GRANT INSERT (cliente_id, economico, placas, operador, telefonos, equipos, operador_id),
      UPDATE (economico, placas, operador, telefonos, equipos, operador_id, activo)
    ON unidades TO tracker_app;
GRANT INSERT (cliente_id, nombre, telefonos), UPDATE (nombre, telefonos, activo)
    ON operadores TO tracker_app;
GRANT INSERT (cliente_id, nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones),
      UPDATE (nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones, activo)
    ON directorio_monitoreo TO tracker_app;

DO $$
DECLARE
    tabla text;
    editor text := '(SELECT tracker_rol_actual()) = ''cliente_editor''
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])';
    -- El operador de una unidad es siempre del mismo cliente.
    propio text := ' AND (operador_id IS NULL OR EXISTS (SELECT FROM operadores o
        WHERE o.id = unidades.operador_id AND o.cliente_id = unidades.cliente_id))';
BEGIN
    FOREACH tabla IN ARRAY ARRAY['unidades','operadores','directorio_monitoreo'] LOOP
        EXECUTE format('CREATE POLICY alta_del_portal ON %I FOR INSERT TO tracker_app WITH CHECK (%s)',
            tabla, editor || CASE WHEN tabla = 'unidades' THEN propio ELSE '' END);
        -- En unidades el WITH CHECK exige activo: el portal solo reactiva
        -- (unidad_reactivada), nunca da de baja por SQL directo.
        EXECUTE format('CREATE POLICY cambio_del_portal ON %I FOR UPDATE TO tracker_app
            USING (%s) WITH CHECK (%s)',
            tabla, editor,
            editor || CASE WHEN tabla = 'unidades' THEN propio || ' AND activo' ELSE '' END);
    END LOOP;
END
$$;

-- ----------------------------------------------------------------------------
-- 4. Eventos del portal (R7)
-- ----------------------------------------------------------------------------
-- El editor solo firma con su nombre, sobre entidades de sus clientes y con
-- las acciones del portal. No lee la bitácora.
CREATE POLICY evento_portal ON bitacora_eventos FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT tracker_rol_actual()) = 'cliente_editor'
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND actor_id = (SELECT tracker_usuario_actual())
        AND actor_nombre = (SELECT u.nombre FROM usuarios u WHERE u.id = tracker_usuario_actual())
        AND regla_proponente IS NULL AND motivo IS NULL
        AND cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[])
        AND ((viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL)
             OR EXISTS (SELECT FROM viajes v WHERE v.id = bitacora_eventos.viaje_id
                AND v.cliente_id = bitacora_eventos.cliente_id
                AND v.folio::text COLLATE "C" = bitacora_eventos.folio))
        AND CASE entidad
            WHEN 'viaje' THEN entidad_id = viaje_id AND tramo_numero IS NULL
                AND accion IN ('viaje_creado','viaje_corregido','folio_corregido')
            WHEN 'tramo' THEN accion IN ('tramo_creado','tramo_corregido')
                AND EXISTS (SELECT FROM viaje_tramos t WHERE t.id = bitacora_eventos.entidad_id
                    AND t.viaje_id = bitacora_eventos.viaje_id
                    AND t.tramo_numero = bitacora_eventos.tramo_numero)
            WHEN 'despacho' THEN accion IN ('despacho_creado','despacho_corregido')
                AND EXISTS (SELECT FROM despachos d JOIN viajes v ON v.id = bitacora_eventos.viaje_id
                    WHERE d.id = bitacora_eventos.entidad_id AND d.eliminado_at IS NULL
                      AND d.cliente_id = v.cliente_id AND d.unidad_id = v.unidad_id
                      AND d.folio = v.folio AND d.tramo_numero = bitacora_eventos.tramo_numero)
            WHEN 'unidad' THEN viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL
                AND accion IN ('unidad_creada','unidad_reactivada','unidad_cambiada')
                AND EXISTS (SELECT FROM unidades u WHERE u.id = bitacora_eventos.entidad_id
                    AND u.cliente_id = bitacora_eventos.cliente_id)
            WHEN 'operador' THEN viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL
                AND accion IN ('operador_creado','operador_cambiado','operador_baja')
                AND EXISTS (SELECT FROM operadores o WHERE o.id = bitacora_eventos.entidad_id
                    AND o.cliente_id = bitacora_eventos.cliente_id)
            WHEN 'contacto' THEN viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL
                AND accion IN ('contacto_creado','contacto_cambiado','contacto_baja')
                AND EXISTS (SELECT FROM directorio_monitoreo c WHERE c.id = bitacora_eventos.entidad_id
                    AND c.cliente_id = bitacora_eventos.cliente_id)
            WHEN 'ruta' THEN viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL
                AND accion IN ('ruta_agregada','ruta_cambiada','ruta_oculta')
                AND EXISTS (SELECT FROM tramos_catalogo c WHERE c.id = bitacora_eventos.entidad_id
                    AND c.cliente_id = bitacora_eventos.cliente_id)
            ELSE false
        END
    );

-- ----------------------------------------------------------------------------
-- 5. Índices
-- ----------------------------------------------------------------------------
-- R19: el folio se busca por cliente, sin espacios a los lados, mayúsculas
-- ni acentos, entre los viajes fuera de la papelera.
CREATE INDEX idx_viajes_cliente_folio_normalizado
    ON viajes (cliente_id, (btrim(folio) COLLATE ci_ai)) WHERE eliminado_at IS NULL;

-- ----------------------------------------------------------------------------
-- 6. Ejecución y propiedad de las funciones
-- ----------------------------------------------------------------------------
REVOKE ALL ON FUNCTION tracker_prog_exigir(bigint), tracker_prog_exigir_viaje(bigint),
    tracker_prog_firma(text,text,text), tracker_prog_etiqueta(bigint,text,text,text),
    tracker_prog_insertar_viaje(bigint,bigint,text,date,date),
    tracker_prog_insertar_tramo(bigint,bigint,text,text,text,text,text,timestamptz,timestamptz,
        timestamptz,timestamptz,boolean,timestamptz),
    tracker_prog_actualizar_tramo(bigint,text,text,text,text,text,timestamptz,timestamptz,
        timestamptz,timestamptz,boolean,timestamptz),
    tracker_prog_actualizar_folio(bigint,text),
    tracker_prog_actualizar_fechas(bigint,date,date),
    tracker_prog_insertar_despacho(bigint,timestamptz),
    tracker_prog_actualizar_despacho(bigint,bigint,text[],text,text,text,text,text,text,
        timestamptz,timestamptz,timestamptz,timestamptz,text,timestamptz),
    tracker_prog_registrar_ruta(bigint,text,text,text,text,text),
    tracker_prog_ocultar_ruta(bigint,text,text,text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_prog_exigir(bigint), tracker_prog_exigir_viaje(bigint),
    tracker_prog_firma(text,text,text), tracker_prog_etiqueta(bigint,text,text,text)
    TO tracker_programacion;
GRANT EXECUTE ON FUNCTION
    tracker_prog_insertar_viaje(bigint,bigint,text,date,date),
    tracker_prog_insertar_tramo(bigint,bigint,text,text,text,text,text,timestamptz,timestamptz,
        timestamptz,timestamptz,boolean,timestamptz),
    tracker_prog_actualizar_tramo(bigint,text,text,text,text,text,timestamptz,timestamptz,
        timestamptz,timestamptz,boolean,timestamptz),
    tracker_prog_actualizar_folio(bigint,text),
    tracker_prog_actualizar_fechas(bigint,date,date),
    tracker_prog_insertar_despacho(bigint,timestamptz),
    tracker_prog_actualizar_despacho(bigint,bigint,text[],text,text,text,text,text,text,
        timestamptz,timestamptz,timestamptz,timestamptz,text,timestamptz),
    tracker_prog_registrar_ruta(bigint,text,text,text,text,text),
    tracker_prog_ocultar_ruta(bigint,text,text,text) TO tracker_app;

-- Como en 0011: el migrador restringido se concede el rol solo durante este
-- bloque; como superusuario de pruebas no se toca ninguna membresía global.
DO $$
DECLARE
    temporal boolean := NOT pg_has_role(current_user,'tracker_programacion','SET');
    funcion regprocedure;
BEGIN
    IF temporal THEN
        EXECUTE format('GRANT tracker_programacion TO %I WITH SET TRUE, INHERIT FALSE',current_user);
    END IF;
    GRANT CREATE ON SCHEMA public TO tracker_programacion;
    FOR funcion IN SELECT p.oid::regprocedure FROM pg_proc p
        WHERE p.pronamespace = 'public'::regnamespace AND p.proname LIKE 'tracker\_prog\_%' AND p.prosecdef
    LOOP
        EXECUTE format('ALTER FUNCTION %s OWNER TO tracker_programacion', funcion);
    END LOOP;
    REVOKE CREATE ON SCHEMA public FROM tracker_programacion;
    IF temporal THEN
        EXECUTE format('REVOKE tracker_programacion FROM %I GRANTED BY %I',current_user,current_user);
    END IF;
END
$$;

-- ----------------------------------------------------------------------------
-- 7. Tablas temporales (R48)
-- ----------------------------------------------------------------------------
-- Sin nombrar pg_temp en search_path, PostgreSQL lo busca antes que nada: con
-- SQL directo, una tabla temporal accesos_efectivos daba otro rol y otros
-- clientes a la sesión. Se cierra dos veces: las guardas de las migraciones
-- anteriores la buscan al final y la API no puede crearla.
ALTER FUNCTION tracker_usuario_actual() SET search_path = pg_catalog, public, pg_temp;
ALTER FUNCTION tracker_rol_actual() SET search_path = pg_catalog, public, pg_temp;
ALTER FUNCTION tracker_acceso_por_clerk(text) SET search_path = pg_catalog, public, pg_temp;
ALTER FUNCTION tracker_es_monitoreo() SET search_path = pg_catalog, public, pg_temp;
ALTER FUNCTION tracker_clientes_del_usuario() SET search_path = pg_catalog, public, pg_temp;
ALTER FUNCTION tracker_origen_visible(bigint, bigint[]) SET search_path = pg_catalog, public, pg_temp;
ALTER FUNCTION tracker_huella_papelera(bigint, boolean, bigint[], bigint[])
    SET search_path = pg_catalog, public, pg_temp;

-- Solo el importador usa una tabla temporal (importador/destino.rs) y corre
-- como el dueño de la base, que conserva el permiso. Quien no es dueño no
-- puede retirarlo y PostgreSQL solo avisa: aquí es un error.
DO $$
BEGIN
    EXECUTE format('REVOKE TEMPORARY ON DATABASE %I FROM PUBLIC', current_database());
    IF has_database_privilege('tracker_app', current_database(), 'TEMPORARY')
       OR has_database_privilege('tracker_servicio', current_database(), 'TEMPORARY') THEN
        RAISE EXCEPTION 'La API todavía puede crear tablas temporales';
    END IF;
END
$$;
