-- ============================================================================
-- 0017_importar_informes — importación de programación desde Excel y copias
-- guardadas de informes (specs/migracion-importar-informes, R2, R4–R7, R13–R16,
-- R21–R25).
--
-- 1. tracker_importacion es el dueño de las funciones de esta migración. RLS
--    también le aplica.
-- 2. Tablas nativas: fuera del catálogo del importador y sin FK hacia tablas
--    que el importador recarga.
-- 3. Se estrecha la lectura de plantillas, lotes e informes de la 0004.
-- 4. tracker_imp_*: el admin escribe la programación de un lote validado suyo,
--    nunca columnas reales, GPS, estado ni papelera.
-- 5. tracker_informe_*: admin y monitorista guardan, reemplazan y retiran.
-- 6. Eventos, con listas cerradas de acciones y campos.
-- ============================================================================

-- ----------------------------------------------------------------------------
-- 1. Rol dueño de las funciones
-- ----------------------------------------------------------------------------
DO $$
BEGIN
    CREATE ROLE tracker_importacion NOLOGIN NOINHERIT NOBYPASSRLS;
EXCEPTION
    WHEN duplicate_object OR unique_violation THEN NULL;
END
$$;
DO $$
BEGIN
    IF EXISTS (SELECT FROM pg_roles WHERE rolname='tracker_importacion'
          AND (rolsuper OR rolcanlogin OR rolbypassrls OR rolcreaterole OR rolcreatedb OR rolreplication))
       OR EXISTS (SELECT FROM pg_class WHERE relowner='tracker_importacion'::regrole AND relkind IN ('r','p'))
       OR pg_has_role('tracker_app','tracker_importacion','MEMBER') THEN
        RAISE EXCEPTION 'Rol de importación con permisos incompatibles';
    END IF;
END
$$;

-- ----------------------------------------------------------------------------
-- 2. Tablas nativas
-- ----------------------------------------------------------------------------
-- Acredita un lote creado por esta API. Una vista previa tiene huellas; el lote
-- de su confirmación apunta a ella con vista_id, que es único: una vista previa
-- se confirma una sola vez aunque lleguen dos confirmaciones a la vez.
CREATE TABLE importacion_lotes (
    lote_id            bigint      PRIMARY KEY,
    vista_id           bigint      UNIQUE,
    actor_id           bigint      NOT NULL,
    cliente_id         bigint      NOT NULL,
    version            text        NOT NULL CHECK (version ~ '^[A-Za-z0-9_-]{1,128}$'),
    huella_archivo     text        CHECK (huella_archivo ~ '^[0-9a-f]{64}$'),
    huella_seleccion   text        CHECK (huella_seleccion ~ '^[0-9a-f]{64}$'),
    huella_resultado   text        CHECK (huella_resultado ~ '^[0-9a-f]{64}$'),
    plantilla_id       bigint,
    version_plantilla  text,
    avisos             bigint      NOT NULL DEFAULT 0 CHECK (avisos >= 0),
    viajes_afectados   bigint      NOT NULL DEFAULT 0 CHECK (viajes_afectados >= 0),
    creado_en          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT ck_importacion_lotes_clase CHECK (
        (vista_id IS NULL AND num_nulls(huella_archivo, huella_seleccion, huella_resultado) = 0)
        OR (vista_id IS NOT NULL AND vista_id <> lote_id
            AND num_nonnulls(huella_archivo, huella_seleccion, huella_resultado) = 0)
    ),
    CONSTRAINT ck_importacion_lotes_plantilla CHECK (
        (plantilla_id IS NULL) = (version_plantilla IS NULL)
    )
);
COMMENT ON TABLE importacion_lotes IS
    'Lotes de import_lotes creados por la API de Rust. Sin nombre de archivo ni valores de filas.';

-- import_lote_errores no sirve: el importador la deja vacía.
CREATE TABLE importacion_diagnosticos (
    lote_id     bigint  NOT NULL,
    orden       integer NOT NULL CHECK (orden > 0),
    hoja        text    NOT NULL,
    fila        bigint  NOT NULL CHECK (fila >= 0),
    columna     integer CHECK (columna > 0),
    campo       text    CHECK (campo ~ '^[a-z_]{1,80}$'),
    gravedad    text    NOT NULL CHECK (gravedad IN ('error', 'aviso')),
    codigo      text    NOT NULL CHECK (codigo ~ '^[a-z0-9_]{1,60}$'),
    mensaje     text    NOT NULL CHECK (btrim(mensaje) <> ''),
    correccion  text,
    PRIMARY KEY (lote_id, orden)
);
COMMENT ON TABLE importacion_diagnosticos IS
    'Errores y avisos de una vista previa, en el orden en que se muestran. Nunca el valor de la celda.';

-- nativo acredita la copia hecha por esta API. Un informe heredado solo tiene
-- fila aquí cuando se retira: su registro de origen no cambia.
CREATE TABLE informes_control (
    informe_id      bigint      PRIMARY KEY,
    nativo          boolean     NOT NULL,
    autor_id        bigint,
    autor_nombre    text,
    cliente_id      bigint,
    desde           date,
    hasta           date,
    filtros         jsonb,
    -- Para buscar y filtrar la lista en SQL sin leer el detalle (2h):
    -- la unidad del filtro y los económicos de las filas guardadas.
    unidad_id       bigint,
    economicos      text[]      NOT NULL DEFAULT '{}',
    version         text        NOT NULL CHECK (version ~ '^[A-Za-z0-9_-]{1,128}$'),
    cancelados      integer,
    calculado_en    timestamptz,
    creado_en       timestamptz NOT NULL DEFAULT now(),
    actualizado_en  timestamptz NOT NULL DEFAULT now(),
    retirado_en     timestamptz,
    retirado_por    bigint,
    CONSTRAINT ck_informes_control_clase CHECK (
        (nativo AND num_nulls(autor_id, autor_nombre, cliente_id, desde, hasta, filtros,
                              cancelados, calculado_en) = 0
                AND desde <= hasta AND cancelados >= 0
                AND jsonb_typeof(filtros) = 'object')
        OR (NOT nativo AND retirado_en IS NOT NULL
            AND num_nonnulls(autor_id, autor_nombre, desde, hasta, filtros, cancelados,
                             calculado_en) = 0)
    ),
    CONSTRAINT ck_informes_control_retiro CHECK ((retirado_en IS NULL) = (retirado_por IS NULL))
);
-- R22: una copia vigente por autor, cliente, periodo y filtros.
CREATE UNIQUE INDEX uq_informes_control_vigente
    ON informes_control (autor_id, cliente_id, desde, hasta, filtros)
    WHERE nativo AND retirado_en IS NULL;

-- Lo único que leen los roles de cliente. detalle es una lista positiva que
-- arma el servidor; la restricción impide que se cuele un dato interno.
CREATE TABLE informes_proyeccion (
    informe_id         bigint      PRIMARY KEY,
    cliente_id         bigint      NOT NULL,
    desde              date        NOT NULL,
    hasta              date        NOT NULL,
    version            text        NOT NULL,
    creado_en          timestamptz NOT NULL,
    total_tramos       integer     NOT NULL CHECK (total_tramos > 0),
    a_tiempo           integer     NOT NULL CHECK (a_tiempo >= 0),
    con_retraso        integer     NOT NULL CHECK (con_retraso >= 0),
    en_ruta            integer     NOT NULL CHECK (en_ruta >= 0),
    programados        integer     NOT NULL CHECK (programados >= 0),
    cancelados         integer     NOT NULL CHECK (cancelados >= 0),
    total_incidencias  integer     NOT NULL CHECK (total_incidencias >= 0),
    detalle            jsonb       NOT NULL,
    unidad_id          bigint,
    economicos         text[]      NOT NULL DEFAULT '{}',
    retirado_en        timestamptz,
    CONSTRAINT ck_informes_proyeccion_totales CHECK (
        a_tiempo + con_retraso + en_ruta + programados + cancelados = total_tramos
    ),
    CONSTRAINT ck_informes_proyeccion_detalle CHECK (
        jsonb_typeof(detalle) = 'object'
        AND NOT jsonb_path_exists(detalle,
            '$.** ? (@.type() == "object").keyvalue() ? (@.key like_regex "telefono|correo|contacto|nota|instruccion|operador|autor|descripcion|titulo" flag "i")')
    )
);
CREATE INDEX idx_informes_proyeccion_cliente
    ON informes_proyeccion (cliente_id, creado_en DESC, informe_id DESC) WHERE retirado_en IS NULL;
CREATE INDEX idx_informes_guardados_creacion ON informes_guardados (fecha_creacion DESC, id DESC);

-- ----------------------------------------------------------------------------
-- 3. Lectura (R2, R4, R21)
-- ----------------------------------------------------------------------------
ALTER TABLE importacion_lotes ENABLE ROW LEVEL SECURITY;
ALTER TABLE importacion_diagnosticos ENABLE ROW LEVEL SECURITY;
ALTER TABLE informes_control ENABLE ROW LEVEL SECURITY;
ALTER TABLE informes_proyeccion ENABLE ROW LEVEL SECURITY;
GRANT SELECT ON importacion_lotes, importacion_diagnosticos, informes_control, informes_proyeccion
    TO tracker_app;

-- Las políticas permisivas se suman con OR: se cambia la de la 0004 en vez de
-- agregar otra. Los diagnósticos heredados siguen la de su lote.
ALTER POLICY lectura_tracker_app ON import_plantillas_excel
    USING ((SELECT tracker_rol_actual()) = 'admin');
ALTER POLICY lectura_tracker_app ON import_lotes
    USING ((SELECT tracker_rol_actual()) = 'admin'
           AND usuario_id = (SELECT tracker_usuario_actual()));

CREATE POLICY lote_propio ON importacion_lotes FOR SELECT TO tracker_app
    USING ((SELECT tracker_rol_actual()) = 'admin'
           AND actor_id = (SELECT tracker_usuario_actual()));
CREATE POLICY diagnostico_propio ON importacion_diagnosticos FOR SELECT TO tracker_app
    USING (EXISTS (SELECT FROM importacion_lotes l WHERE l.lote_id = importacion_diagnosticos.lote_id));

-- Sin filtrar los retirados: quien lista parte de informes_guardados, que sí
-- los oculta.
CREATE POLICY control_de_informes ON informes_control FOR SELECT TO tracker_app
    USING ((SELECT tracker_rol_actual()) = 'admin'
           OR ((SELECT tracker_rol_actual()) = 'monitorista' AND nativo
               AND autor_id = (SELECT tracker_usuario_actual())));
ALTER POLICY lectura_tracker_app ON informes_guardados
    USING (
        CASE (SELECT tracker_rol_actual())
            WHEN 'admin' THEN NOT EXISTS (
                SELECT FROM informes_control c
                 WHERE c.informe_id = informes_guardados.id AND c.retirado_en IS NOT NULL)
            WHEN 'monitorista' THEN EXISTS (
                SELECT FROM informes_control c
                 WHERE c.informe_id = informes_guardados.id AND c.nativo AND c.retirado_en IS NULL
                   AND c.autor_id = (SELECT tracker_usuario_actual()))
            ELSE false
        END
    );
CREATE POLICY informe_del_cliente ON informes_proyeccion FOR SELECT TO tracker_app
    USING ((SELECT tracker_rol_actual()) IN ('cliente_editor', 'cliente_lector')
           AND retirado_en IS NULL
           AND cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]));

-- ----------------------------------------------------------------------------
-- 4. Plantillas (R7)
-- ----------------------------------------------------------------------------
-- El admin las escribe directo, por columnas. Sin DELETE.
GRANT INSERT (cliente_id, nombre, mapeo_json, encabezados_json, created_by_usuario_id),
      UPDATE (mapeo_json, encabezados_json, activo, created_by_usuario_id)
    ON import_plantillas_excel TO tracker_app;
CREATE POLICY alta_de_plantilla ON import_plantillas_excel FOR INSERT TO tracker_app
    WITH CHECK ((SELECT tracker_rol_actual()) = 'admin'
                AND (SELECT encendida FROM capacidad_escritura WHERE unica)
                AND activo AND created_by_usuario_id = (SELECT tracker_usuario_actual())
                AND EXISTS (SELECT FROM clientes c
                             WHERE c.id = import_plantillas_excel.cliente_id AND c.activo));
CREATE POLICY cambio_de_plantilla ON import_plantillas_excel FOR UPDATE TO tracker_app
    USING ((SELECT tracker_rol_actual()) = 'admin'
           AND (SELECT encendida FROM capacidad_escritura WHERE unica)
           AND EXISTS (SELECT FROM clientes c
                        WHERE c.id = import_plantillas_excel.cliente_id AND c.activo))
    WITH CHECK ((SELECT tracker_rol_actual()) = 'admin'
                AND created_by_usuario_id = (SELECT tracker_usuario_actual()));

-- ----------------------------------------------------------------------------
-- 5. Permisos del rol dueño
-- ----------------------------------------------------------------------------
GRANT USAGE ON SCHEMA public TO tracker_importacion;
GRANT EXECUTE ON FUNCTION tracker_rol_actual(), tracker_usuario_actual(), tracker_es_monitoreo()
    TO tracker_importacion;
GRANT SELECT ON capacidad_escritura, clientes, unidades, operadores, viajes, viaje_tramos, despachos,
    tramos_catalogo, import_lotes, informes_guardados, importacion_lotes, informes_control,
    informes_proyeccion TO tracker_importacion;
GRANT SELECT (id, nombre) ON usuarios TO tracker_importacion;
-- Ninguna columna real, GPS, estado, monitorista ni de papelera, y ningún
-- DELETE. notas solo recibe el texto fijo de tracker_imp_insertar_viaje.
GRANT INSERT (cliente_id, economico, placas, operador, telefonos, equipos, operador_id)
    ON unidades TO tracker_importacion;
GRANT INSERT (cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, notas, created_by_usuario_id),
      UPDATE (fecha_inicio, fecha_fin)
    ON viajes TO tracker_importacion;
GRANT INSERT (viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones,
              salida_patio, cita_carga, salida_carga, descarga_programada,
              requiere_regreso_origen, regreso_origen_programado)
    ON viaje_tramos TO tracker_importacion;
GRANT INSERT (cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen,
              lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga,
              salida_carga_programada, descarga_programada, source_system, created_by)
    ON despachos TO tracker_importacion;
GRANT INSERT (cliente_id, etiqueta, ruta, origen, lugar_carga, destino, firma_ruta, instrucciones),
      UPDATE (ruta, origen, lugar_carga, destino, instrucciones)
    ON tramos_catalogo TO tracker_importacion;
GRANT INSERT (cliente_id, plantilla_id, usuario_id, hoja_nombre, total_filas, filas_validas,
              filas_error, filas_duplicadas, viajes_creados, tramos_creados, estado, resumen_json)
    ON import_lotes TO tracker_importacion;
GRANT INSERT ON importacion_lotes, importacion_diagnosticos, informes_control, informes_proyeccion
    TO tracker_importacion;
GRANT INSERT (cliente_id, created_by_usuario_id, titulo, fecha_despacho, total_despachos, a_tiempo,
              con_retraso, en_ruta, programados, total_incidencias, datos_informe),
      UPDATE (titulo, total_despachos, a_tiempo, con_retraso, en_ruta, programados,
              total_incidencias, datos_informe)
    ON informes_guardados TO tracker_importacion;
GRANT UPDATE (version, cancelados, calculado_en, actualizado_en, retirado_en, retirado_por,
              unidad_id, economicos)
    ON informes_control TO tracker_importacion;
GRANT UPDATE (version, total_tramos, a_tiempo, con_retraso, en_ruta, programados, cancelados,
              total_incidencias, detalle, retirado_en, unidad_id, economicos)
    ON informes_proyeccion TO tracker_importacion;

-- Importación: solo admin, con la escritura encendida y un cliente activo.
DO $$
DECLARE
    tabla text;
BEGIN
    FOREACH tabla IN ARRAY ARRAY['unidades','operadores','viajes','despachos','tramos_catalogo',
                                 'import_lotes'] LOOP
        EXECUTE format('CREATE POLICY consultar_importacion ON %I FOR SELECT TO tracker_importacion
            USING ((SELECT tracker_rol_actual()) = ''admin'')', tabla);
    END LOOP;
    FOREACH tabla IN ARRAY ARRAY['unidades','viajes','despachos','tramos_catalogo','import_lotes'] LOOP
        EXECUTE format('CREATE POLICY importar ON %1$I FOR INSERT TO tracker_importacion
            WITH CHECK ((SELECT tracker_rol_actual()) = ''admin''
                AND (SELECT encendida FROM capacidad_escritura WHERE unica)
                AND EXISTS (SELECT FROM clientes c WHERE c.id = %1$I.cliente_id AND c.activo))', tabla);
    END LOOP;
END
$$;
CREATE POLICY consultar_importacion ON clientes FOR SELECT TO tracker_importacion
    USING ((SELECT tracker_es_monitoreo()));
CREATE POLICY actor_importacion ON usuarios FOR SELECT TO tracker_importacion
    USING (id = (SELECT tracker_usuario_actual()));
CREATE POLICY consultar_importacion ON viaje_tramos FOR SELECT TO tracker_importacion
    USING (EXISTS (SELECT FROM viajes v WHERE v.id = viaje_tramos.viaje_id));
CREATE POLICY importar ON viaje_tramos FOR INSERT TO tracker_importacion
    WITH CHECK ((SELECT encendida FROM capacidad_escritura WHERE unica) AND estado = 'pendiente'
        AND EXISTS (SELECT FROM viajes v WHERE v.id = viaje_tramos.viaje_id
            AND v.eliminado_at IS NULL AND v.estado = 'planificado'));
CREATE POLICY ampliar ON viajes FOR UPDATE TO tracker_importacion
    USING ((SELECT tracker_rol_actual()) = 'admin'
           AND (SELECT encendida FROM capacidad_escritura WHERE unica)
           AND eliminado_at IS NULL AND estado = 'planificado')
    WITH CHECK (eliminado_at IS NULL AND estado = 'planificado');
CREATE POLICY completar ON tramos_catalogo FOR UPDATE TO tracker_importacion
    USING ((SELECT tracker_rol_actual()) = 'admin'
           AND (SELECT encendida FROM capacidad_escritura WHERE unica) AND activo)
    WITH CHECK (activo);
CREATE POLICY consultar_importacion ON importacion_lotes FOR SELECT TO tracker_importacion
    USING ((SELECT tracker_rol_actual()) = 'admin'
           AND actor_id = (SELECT tracker_usuario_actual()));
CREATE POLICY importar ON importacion_lotes FOR INSERT TO tracker_importacion
    WITH CHECK ((SELECT tracker_rol_actual()) = 'admin'
                AND (SELECT encendida FROM capacidad_escritura WHERE unica)
                AND actor_id = (SELECT tracker_usuario_actual()));
CREATE POLICY importar ON importacion_diagnosticos FOR INSERT TO tracker_importacion
    WITH CHECK (EXISTS (SELECT FROM importacion_lotes l
                         WHERE l.lote_id = importacion_diagnosticos.lote_id AND l.vista_id IS NULL));

-- Informes: admin y monitorista, y cada uno solo firma y reemplaza lo suyo.
CREATE POLICY consultar_informes ON informes_guardados FOR SELECT TO tracker_importacion
    USING ((SELECT tracker_es_monitoreo()));
CREATE POLICY guardar_informes ON informes_guardados FOR INSERT TO tracker_importacion
    WITH CHECK ((SELECT tracker_es_monitoreo())
                AND (SELECT encendida FROM capacidad_escritura WHERE unica)
                AND created_by_usuario_id = (SELECT tracker_usuario_actual())
                AND EXISTS (SELECT FROM clientes c
                             WHERE c.id = informes_guardados.cliente_id AND c.activo));
CREATE POLICY reemplazar_informes ON informes_guardados FOR UPDATE TO tracker_importacion
    USING ((SELECT tracker_es_monitoreo())
           AND (SELECT encendida FROM capacidad_escritura WHERE unica)
           AND created_by_usuario_id = (SELECT tracker_usuario_actual()));
CREATE POLICY consultar_informes ON informes_control FOR SELECT TO tracker_importacion
    USING ((SELECT tracker_es_monitoreo()));
CREATE POLICY guardar_informes ON informes_control FOR INSERT TO tracker_importacion
    WITH CHECK ((SELECT encendida FROM capacidad_escritura WHERE unica)
                AND ((nativo AND (SELECT tracker_es_monitoreo())
                      AND autor_id = (SELECT tracker_usuario_actual()))
                     OR (NOT nativo AND (SELECT tracker_rol_actual()) = 'admin'
                         AND retirado_por = (SELECT tracker_usuario_actual()))));
CREATE POLICY cambiar_informes ON informes_control FOR UPDATE TO tracker_importacion
    USING (nativo AND retirado_en IS NULL
           AND (SELECT encendida FROM capacidad_escritura WHERE unica)
           AND ((SELECT tracker_rol_actual()) = 'admin'
                OR ((SELECT tracker_rol_actual()) = 'monitorista'
                    AND autor_id = (SELECT tracker_usuario_actual()))))
    WITH CHECK (retirado_por IS NULL OR retirado_por = (SELECT tracker_usuario_actual()));
CREATE POLICY consultar_informes ON informes_proyeccion FOR SELECT TO tracker_importacion
    USING ((SELECT tracker_es_monitoreo()));
CREATE POLICY guardar_informes ON informes_proyeccion FOR INSERT TO tracker_importacion
    WITH CHECK ((SELECT encendida FROM capacidad_escritura WHERE unica)
                AND EXISTS (SELECT FROM informes_control c
                             WHERE c.informe_id = informes_proyeccion.informe_id AND c.nativo
                               AND c.cliente_id = informes_proyeccion.cliente_id
                               AND c.autor_id = (SELECT tracker_usuario_actual())));
CREATE POLICY cambiar_informes ON informes_proyeccion FOR UPDATE TO tracker_importacion
    USING (retirado_en IS NULL
           AND (SELECT encendida FROM capacidad_escritura WHERE unica)
           AND EXISTS (SELECT FROM informes_control c
                        WHERE c.informe_id = informes_proyeccion.informe_id
                          AND ((SELECT tracker_rol_actual()) = 'admin'
                               OR c.autor_id = (SELECT tracker_usuario_actual()))))
    WITH CHECK (true);

-- ----------------------------------------------------------------------------
-- 6. Importación (R13–R16)
-- ----------------------------------------------------------------------------
-- 42501 si la sesión no es de un admin, si el cliente no está activo o si la
-- escritura nativa está apagada.
CREATE FUNCTION tracker_imp_exigir(cliente bigint) RETURNS void
    LANGUAGE plpgsql STABLE SECURITY INVOKER SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    IF tracker_rol_actual() IS DISTINCT FROM 'admin'
       OR NOT EXISTS (SELECT FROM clientes c WHERE c.id = cliente AND c.activo)
       OR NOT EXISTS (SELECT FROM capacidad_escritura WHERE unica AND encendida) THEN
        RAISE EXCEPTION 'Operación reservada a la importación de un administrador'
            USING ERRCODE = 'insufficient_privilege';
    END IF;
END
$$;

-- El cliente del lote, solo si es una vista previa propia, sin errores y sin
-- confirmar. Toda alta empieza aquí: sin lote validado no hay escritura.
CREATE FUNCTION tracker_imp_exigir_lote(lote bigint) RETURNS bigint
    LANGUAGE plpgsql STABLE SECURITY INVOKER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    dueno bigint;
BEGIN
    SELECT l.cliente_id INTO dueno
      FROM importacion_lotes l
      JOIN import_lotes p ON p.id = l.lote_id AND p.cliente_id = l.cliente_id
     WHERE l.lote_id = lote AND l.vista_id IS NULL
       AND l.actor_id = tracker_usuario_actual() AND p.usuario_id = l.actor_id
       AND p.estado = 'preview' AND p.filas_error = 0 AND p.filas_validas > p.filas_duplicadas
       AND NOT EXISTS (SELECT FROM importacion_lotes c WHERE c.vista_id = l.lote_id);
    PERFORM tracker_imp_exigir(dueno);
    RETURN dueno;
END
$$;

-- El viaje del lote: del mismo cliente, planificado y fuera de la papelera.
CREATE FUNCTION tracker_imp_exigir_viaje(lote bigint, viaje bigint) RETURNS void
    LANGUAGE plpgsql STABLE SECURITY INVOKER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    dueno bigint := tracker_imp_exigir_lote(lote);
BEGIN
    IF NOT EXISTS (SELECT FROM viajes v WHERE v.id = viaje AND v.cliente_id = dueno
                   AND v.eliminado_at IS NULL AND v.estado = 'planificado') THEN
        RAISE EXCEPTION 'El viaje no admite la importación de este lote'
            USING ERRCODE = 'insufficient_privilege';
    END IF;
END
$$;

-- R14. Guarda el lote preview, sus huellas y sus diagnósticos. diagnosticos es
-- un arreglo de objetos con las columnas de importacion_diagnosticos salvo
-- lote_id y orden, que es su posición.
CREATE FUNCTION tracker_imp_guardar_vista(cliente bigint, plantilla bigint, version_de_plantilla text,
    hoja text, seleccionadas bigint, nuevas bigint, omitidas bigint, con_errores bigint,
    total_avisos bigint, archivo text, seleccion text, resultado text, version_nueva text,
    diagnosticos jsonb) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    nuevo bigint;
BEGIN
    PERFORM tracker_imp_exigir(cliente);
    IF seleccionadas NOT BETWEEN 1 AND 2000 OR nuevas < 0 OR omitidas < 0 OR con_errores < 0
       OR nuevas + omitidas + con_errores <> seleccionadas THEN
        RAISE EXCEPTION 'Los conteos del lote no cuadran' USING ERRCODE = 'check_violation';
    END IF;
    INSERT INTO import_lotes (cliente_id, plantilla_id, usuario_id, hoja_nombre, total_filas,
        filas_validas, filas_error, filas_duplicadas, estado, resumen_json)
    VALUES (cliente, plantilla, tracker_usuario_actual(), left(hoja, 120), seleccionadas,
        nuevas + omitidas, con_errores, omitidas, 'preview',
        jsonb_build_object('total_rows', seleccionadas, 'valid_rows', nuevas + omitidas,
            'error_rows', con_errores, 'duplicate_rows', omitidas, 'avisos', total_avisos))
    RETURNING id INTO nuevo;
    INSERT INTO importacion_lotes (lote_id, actor_id, cliente_id, version, huella_archivo,
        huella_seleccion, huella_resultado, plantilla_id, version_plantilla, avisos)
    VALUES (nuevo, tracker_usuario_actual(), cliente, version_nueva, archivo, seleccion, resultado,
        plantilla, version_de_plantilla, total_avisos);
    INSERT INTO importacion_diagnosticos (lote_id, orden, hoja, fila, columna, campo, gravedad,
        codigo, mensaje, correccion)
    SELECT nuevo, d.orden, d.valor->>'hoja', (d.valor->>'fila')::bigint,
           (d.valor->>'columna')::integer, d.valor->>'campo', d.valor->>'gravedad',
           d.valor->>'codigo', d.valor->>'mensaje', d.valor->>'correccion'
      FROM jsonb_array_elements(diagnosticos) WITH ORDINALITY AS d (valor, orden);
    RETURN nuevo;
END
$$;

-- R16. Solo da de alta: la ficha de una unidad que ya existe no cambia. El
-- nombre y los teléfonos salen del operador activo del mismo cliente.
CREATE FUNCTION tracker_imp_crear_unidad(lote bigint, economico_nuevo text, placas_nuevas text,
    equipos_nuevos text, operador_nuevo bigint) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    dueno bigint := tracker_imp_exigir_lote(lote);
    o operadores;
    nueva bigint;
BEGIN
    SELECT * INTO o FROM operadores x WHERE x.id = operador_nuevo AND x.cliente_id = dueno AND x.activo;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'El operador no es del cliente' USING ERRCODE = 'insufficient_privilege';
    END IF;
    INSERT INTO unidades (cliente_id, economico, placas, operador, telefonos, equipos, operador_id)
    VALUES (dueno, economico_nuevo, placas_nuevas, o.nombre, o.telefonos, equipos_nuevos, o.id)
    RETURNING id INTO nueva;
    RETURN nueva;
END
$$;

CREATE FUNCTION tracker_imp_insertar_viaje(lote bigint, unidad bigint, folio_nuevo text,
    inicio date, fin date) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    dueno bigint := tracker_imp_exigir_lote(lote);
    nuevo bigint;
BEGIN
    IF NOT EXISTS (SELECT FROM unidades u
                   WHERE u.id = unidad AND u.cliente_id = dueno AND u.activo) THEN
        RAISE EXCEPTION 'La unidad no es del cliente' USING ERRCODE = 'insufficient_privilege';
    END IF;
    INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, notas,
                        created_by_usuario_id)
    VALUES (dueno, unidad, folio_nuevo, inicio, fin, 'Importado desde Excel',
            tracker_usuario_actual())
    RETURNING id INTO nuevo;
    RETURN nuevo;
END
$$;

CREATE FUNCTION tracker_imp_insertar_tramo(lote bigint, viaje bigint, numero bigint, ruta_nueva text,
    origen_nuevo text, lugar_carga_nuevo text, destino_nuevo text, instrucciones_nuevas text,
    salida_patio_nueva timestamptz, cita_carga_nueva timestamptz, salida_carga_nueva timestamptz,
    descarga_nueva timestamptz, requiere_regreso boolean, regreso_nuevo timestamptz) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    nuevo bigint;
BEGIN
    PERFORM tracker_imp_exigir_viaje(lote, viaje);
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

-- Al ampliar un viaje. Las fechas las calcula domain/horarios.rs.
CREATE FUNCTION tracker_imp_actualizar_fechas(lote bigint, viaje bigint, inicio date, fin date)
    RETURNS boolean
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    PERFORM tracker_imp_exigir_viaje(lote, viaje);
    UPDATE viajes v SET fecha_inicio = inicio, fecha_fin = fin WHERE v.id = viaje;
    RETURN FOUND;
END
$$;

-- El despacho sale del tramo ya guardado, como en la 0015. Sin
-- planificador_creado_at: no nació en el portal.
CREATE FUNCTION tracker_imp_insertar_despacho(lote bigint, tramo bigint) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    nuevo bigint;
BEGIN
    PERFORM tracker_imp_exigir_viaje(lote, (SELECT t.viaje_id FROM viaje_tramos t
        WHERE t.id = tramo AND t.eliminado_at IS NULL AND t.estado = 'pendiente'));
    INSERT INTO despachos (cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta,
        origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga,
        salida_carga_programada, descarga_programada, source_system, created_by)
    SELECT v.cliente_id, v.unidad_id, v.folio,
        (t.salida_patio AT TIME ZONE 'America/Mexico_City')::date, t.tramo_numero, left(t.ruta, 100),
        t.origen, t.lugar_carga, t.destino, t.instrucciones, t.salida_patio, t.cita_carga,
        t.salida_carga, t.descarga_programada, 'importacion', tracker_usuario_actual()
      FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id
     WHERE t.id = tramo
    RETURNING id INTO nuevo;
    RETURN nuevo;
END
$$;

-- Firma del PHP: minúsculas y espacios normalizados, unida con barras.
CREATE FUNCTION tracker_imp_firma(origen text, lugar_carga text, destino text) RETURNS text
    LANGUAGE sql IMMUTABLE SECURITY INVOKER SET search_path = pg_catalog, public, pg_temp AS $$
    SELECT nullif(
        lower(btrim(regexp_replace(coalesce(origen, ''), '\s+', ' ', 'g')) COLLATE "und-x-icu") || '|' ||
        lower(btrim(regexp_replace(coalesce(lugar_carga, ''), '\s+', ' ', 'g')) COLLATE "und-x-icu") || '|' ||
        lower(btrim(regexp_replace(coalesce(destino, ''), '\s+', ' ', 'g')) COLLATE "und-x-icu"), '||')
$$;

-- Sin filas si no cambió nada (ruta oculta, ya completa o que no cabe en la
-- firma). No suma usos: los suma el primer cierre del tramo. etiqueta_nueva la
-- arma quien llama (PHP: 86 caracteres y 8 dígitos SHA-1 de la firma).
CREATE FUNCTION tracker_imp_registrar_ruta(lote bigint, etiqueta_nueva text, ruta_nueva text,
    origen_nuevo text, lugar_carga_nuevo text, destino_nuevo text, instrucciones_nuevas text)
    RETURNS TABLE (id bigint, accion text, antes jsonb, despues jsonb)
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    dueno bigint := tracker_imp_exigir_lote(lote);
    firma text := tracker_imp_firma(origen_nuevo, lugar_carga_nuevo, destino_nuevo);
    etiqueta_libre text := left(etiqueta_nueva, 100);
    intento integer := 1;
    c tramos_catalogo;
    n tramos_catalogo;
BEGIN
    IF firma IS NULL OR length(firma) > 700 OR octet_length(firma) > 2600 THEN RETURN; END IF;
    ruta_nueva := left(nullif(btrim(ruta_nueva), ''), 100);
    PERFORM pg_advisory_xact_lock(hashtextextended('catalogo_rutas:' || dueno, 0));
    SELECT * INTO c FROM tramos_catalogo x WHERE x.cliente_id = dueno AND x.firma_ruta = firma;
    IF NOT FOUND THEN
        WHILE EXISTS (SELECT FROM tramos_catalogo x
                      WHERE x.cliente_id = dueno AND x.etiqueta = etiqueta_libre) LOOP
            intento := intento + 1;
            etiqueta_libre := left(etiqueta_nueva, 90) || ' (' || intento || ')';
        END LOOP;
        INSERT INTO tramos_catalogo AS x (cliente_id, etiqueta, ruta, origen, lugar_carga, destino,
            firma_ruta, instrucciones)
        VALUES (dueno, etiqueta_libre, ruta_nueva, origen_nuevo, lugar_carga_nuevo, destino_nuevo,
            firma, instrucciones_nuevas)
        RETURNING x.* INTO n;
        RETURN QUERY SELECT n.id, 'ruta_agregada'::text, NULL::jsonb,
            jsonb_build_object('etiqueta', n.etiqueta, 'ruta', n.ruta, 'origen', n.origen,
                'lugar_carga', n.lugar_carga, 'destino', n.destino, 'instrucciones', n.instrucciones);
    ELSIF c.activo THEN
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

-- R15, R16. Va al final: crea el lote importado y deja la vista previa
-- consumida. La única de vista_id impide una segunda confirmación.
CREATE FUNCTION tracker_imp_cerrar_lote(lote bigint, viajes_nuevos bigint, afectados bigint,
    tramos_nuevos bigint) RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    nuevo bigint;
BEGIN
    PERFORM tracker_imp_exigir_lote(lote);
    IF tramos_nuevos < 1 OR afectados < 1 OR viajes_nuevos NOT BETWEEN 0 AND afectados THEN
        RAISE EXCEPTION 'Los conteos del lote no cuadran' USING ERRCODE = 'check_violation';
    END IF;
    INSERT INTO import_lotes (cliente_id, plantilla_id, usuario_id, hoja_nombre, total_filas,
        filas_validas, filas_error, filas_duplicadas, viajes_creados, tramos_creados, estado,
        resumen_json)
    SELECT p.cliente_id, p.plantilla_id, p.usuario_id, p.hoja_nombre, p.total_filas, p.filas_validas,
        p.filas_error, p.filas_duplicadas, viajes_nuevos, tramos_nuevos, 'importado',
        p.resumen_json || jsonb_build_object('viajes_creados', viajes_nuevos,
            'viajes_afectados', afectados, 'tramos_creados', tramos_nuevos)
      FROM import_lotes p WHERE p.id = lote
    RETURNING id INTO nuevo;
    INSERT INTO importacion_lotes (lote_id, vista_id, actor_id, cliente_id, version, plantilla_id,
        version_plantilla, avisos, viajes_afectados)
    SELECT nuevo, l.lote_id, l.actor_id, l.cliente_id, l.version, l.plantilla_id,
        l.version_plantilla, l.avisos, afectados
      FROM importacion_lotes l WHERE l.lote_id = lote;
    RETURN nuevo;
END
$$;

-- ----------------------------------------------------------------------------
-- 7. Informes (R21–R25)
-- ----------------------------------------------------------------------------
CREATE FUNCTION tracker_informe_exigir(cliente bigint) RETURNS void
    LANGUAGE plpgsql STABLE SECURITY INVOKER SET search_path = pg_catalog, public, pg_temp AS $$
BEGIN
    IF tracker_es_monitoreo() IS NOT TRUE
       OR NOT EXISTS (SELECT FROM clientes c WHERE c.id = cliente AND c.activo)
       OR NOT EXISTS (SELECT FROM capacidad_escritura WHERE unica AND encendida) THEN
        RAISE EXCEPTION 'Operación reservada a monitoreo' USING ERRCODE = 'insufficient_privilege';
    END IF;
END
$$;

-- La versión de un informe heredado, que no tiene fila en informes_control. La
-- usan la lectura y el retiro.
CREATE FUNCTION tracker_informe_version_heredada(i informes_guardados) RETURNS text
    LANGUAGE sql STABLE SECURITY INVOKER SET search_path = pg_catalog, public, pg_temp AS $$
    SELECT encode(sha256(record_send(i)), 'hex')
$$;

-- R22. Escribe la copia interna, su registro nativo y la proyección del cliente
-- juntos. totales trae total_tramos, a_tiempo, con_retraso, en_ruta,
-- programados, cancelados y total_incidencias. Si el autor ya tiene una copia
-- vigente con esa identidad, falla uq_informes_control_vigente (23505).
CREATE FUNCTION tracker_informe_guardar(cliente bigint, titulo_nuevo text, periodo_desde date,
    periodo_hasta date, filtros_nuevos jsonb, version_nueva text, calculado timestamptz,
    totales jsonb, interno text, visible jsonb, p_unidad bigint)
    RETURNS TABLE (id bigint, creado_en timestamptz)
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    nuevo bigint;
    creado timestamptz;
    econ text[];
BEGIN
    econ := COALESCE((SELECT array_agg(DISTINCT f->>'economico')
                        FILTER (WHERE f->>'economico' IS NOT NULL AND f->>'economico' <> '')
                        FROM jsonb_array_elements(interno::jsonb -> 'filas') f), '{}');
    PERFORM tracker_informe_exigir(cliente);
    IF octet_length(interno) > 16 * 1024 * 1024 OR btrim(titulo_nuevo) = '' THEN
        RAISE EXCEPTION 'La copia del informe no es válida' USING ERRCODE = 'check_violation';
    END IF;
    INSERT INTO informes_guardados AS g (cliente_id, created_by_usuario_id, titulo, fecha_despacho,
        total_despachos, a_tiempo, con_retraso, en_ruta, programados, total_incidencias, datos_informe)
    VALUES (cliente, tracker_usuario_actual(), titulo_nuevo, periodo_desde,
        (totales->>'total_tramos')::integer, (totales->>'a_tiempo')::integer,
        (totales->>'con_retraso')::integer, (totales->>'en_ruta')::integer,
        (totales->>'programados')::integer, (totales->>'total_incidencias')::integer, interno)
    RETURNING g.id, g.fecha_creacion INTO nuevo, creado;
    INSERT INTO informes_control (informe_id, nativo, autor_id, autor_nombre, cliente_id, desde, hasta,
        filtros, unidad_id, economicos, version, cancelados, calculado_en, creado_en, actualizado_en)
    SELECT nuevo, true, u.id, u.nombre, cliente, periodo_desde, periodo_hasta, filtros_nuevos,
        p_unidad, econ, version_nueva, (totales->>'cancelados')::integer, calculado, creado, creado
      FROM usuarios u WHERE u.id = tracker_usuario_actual();
    INSERT INTO informes_proyeccion (informe_id, cliente_id, desde, hasta, version, creado_en,
        total_tramos, a_tiempo, con_retraso, en_ruta, programados, cancelados, total_incidencias,
        detalle, unidad_id, economicos)
    VALUES (nuevo, cliente, periodo_desde, periodo_hasta, version_nueva, creado,
        (totales->>'total_tramos')::integer, (totales->>'a_tiempo')::integer,
        (totales->>'con_retraso')::integer, (totales->>'en_ruta')::integer,
        (totales->>'programados')::integer, (totales->>'cancelados')::integer,
        (totales->>'total_incidencias')::integer, visible, p_unidad, econ);
    RETURN QUERY SELECT nuevo, creado;
END
$$;

-- Solo el autor reemplaza, y solo su copia vigente con la versión que vio.
-- Cliente, periodo, filtros y fecha de creación no cambian. Falso si no hay una
-- copia suya con esa versión.
CREATE FUNCTION tracker_informe_reemplazar(informe bigint, version_esperada text, titulo_nuevo text,
    version_nueva text, calculado timestamptz, totales jsonb, interno text, visible jsonb,
    p_unidad bigint)
    RETURNS boolean
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    c informes_control;
    econ text[];
BEGIN
    econ := COALESCE((SELECT array_agg(DISTINCT f->>'economico')
                        FILTER (WHERE f->>'economico' IS NOT NULL AND f->>'economico' <> '')
                        FROM jsonb_array_elements(interno::jsonb -> 'filas') f), '{}');
    SELECT * INTO c FROM informes_control x WHERE x.informe_id = informe AND x.nativo
       AND x.autor_id = tracker_usuario_actual() AND x.retirado_en IS NULL;
    IF NOT FOUND THEN RETURN false; END IF;
    PERFORM tracker_informe_exigir(c.cliente_id);
    IF octet_length(interno) > 16 * 1024 * 1024 OR btrim(titulo_nuevo) = '' THEN
        RAISE EXCEPTION 'La copia del informe no es válida' USING ERRCODE = 'check_violation';
    END IF;
    UPDATE informes_control x SET version = version_nueva, calculado_en = calculado,
        cancelados = (totales->>'cancelados')::integer, actualizado_en = now(),
        unidad_id = p_unidad, economicos = econ
     WHERE x.informe_id = informe AND x.version = version_esperada AND x.retirado_en IS NULL;
    IF NOT FOUND THEN RETURN false; END IF;
    UPDATE informes_guardados g SET titulo = titulo_nuevo,
        total_despachos = (totales->>'total_tramos')::integer,
        a_tiempo = (totales->>'a_tiempo')::integer, con_retraso = (totales->>'con_retraso')::integer,
        en_ruta = (totales->>'en_ruta')::integer, programados = (totales->>'programados')::integer,
        total_incidencias = (totales->>'total_incidencias')::integer, datos_informe = interno
     WHERE g.id = informe;
    UPDATE informes_proyeccion p SET version = version_nueva,
        total_tramos = (totales->>'total_tramos')::integer, a_tiempo = (totales->>'a_tiempo')::integer,
        con_retraso = (totales->>'con_retraso')::integer, en_ruta = (totales->>'en_ruta')::integer,
        programados = (totales->>'programados')::integer, cancelados = (totales->>'cancelados')::integer,
        total_incidencias = (totales->>'total_incidencias')::integer, detalle = visible,
        unidad_id = p_unidad, economicos = econ
     WHERE p.informe_id = informe;
    RETURN true;
END
$$;

-- R21, R25. El autor retira la suya y admin cualquiera, también una heredada.
-- No borra nada y no exige cliente activo. Falso si no existe, no es suya, ya
-- está retirada o cambió de versión.
CREATE FUNCTION tracker_informe_retirar(informe bigint, version_esperada text) RETURNS boolean
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public, pg_temp AS $$
DECLARE
    instante timestamptz := now();
BEGIN
    IF tracker_es_monitoreo() IS NOT TRUE
       OR NOT EXISTS (SELECT FROM capacidad_escritura WHERE unica AND encendida) THEN
        RAISE EXCEPTION 'Operación reservada a monitoreo' USING ERRCODE = 'insufficient_privilege';
    END IF;
    UPDATE informes_control c SET retirado_en = instante, retirado_por = tracker_usuario_actual()
     WHERE c.informe_id = informe AND c.nativo AND c.retirado_en IS NULL
       AND c.version = version_esperada
       AND (tracker_rol_actual() = 'admin' OR c.autor_id = tracker_usuario_actual());
    IF FOUND THEN
        UPDATE informes_proyeccion p SET retirado_en = instante WHERE p.informe_id = informe;
        RETURN true;
    END IF;
    IF tracker_rol_actual() IS DISTINCT FROM 'admin' THEN RETURN false; END IF;
    INSERT INTO informes_control (informe_id, nativo, cliente_id, version, retirado_en, retirado_por)
    SELECT g.id, false, g.cliente_id, version_esperada, instante, tracker_usuario_actual()
      FROM informes_guardados g
     WHERE g.id = informe AND tracker_informe_version_heredada(g) = version_esperada
    ON CONFLICT (informe_id) DO NOTHING;
    RETURN FOUND;
END
$$;

-- ----------------------------------------------------------------------------
-- 8. Eventos (R5)
-- ----------------------------------------------------------------------------
-- Sin nombre de archivo, título libre, encabezados ni valores de las filas.
ALTER TABLE bitacora_eventos
    ADD CONSTRAINT ck_bitacora_eventos_importar_informes CHECK (
        entidad NOT IN ('plantilla', 'lote', 'informe')
        OR (
            viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL AND motivo IS NULL
            AND CASE entidad
                WHEN 'plantilla' THEN
                    accion IN ('plantilla_creada', 'plantilla_cambiada', 'plantilla_reactivada')
                    AND coalesce(antes, '{}'::jsonb) - ARRAY['version', 'campos', 'columnas', 'activo']
                        = '{}'::jsonb
                    AND coalesce(despues, '{}'::jsonb) - ARRAY['version', 'campos', 'columnas',
                        'activo'] = '{}'::jsonb
                WHEN 'lote' THEN
                    accion IN ('lote_validado', 'lote_importado') AND antes IS NULL
                    AND coalesce(despues, '{}'::jsonb) - ARRAY['version', 'vista_previa',
                        'filas_seleccionadas', 'filas_nuevas', 'filas_omitidas', 'filas_con_errores',
                        'avisos', 'codigos', 'viajes_creados', 'viajes_afectados', 'tramos_creados',
                        'desde', 'hasta'] = '{}'::jsonb
                ELSE
                    accion IN ('informe_guardado', 'informe_reemplazado', 'informe_retirado')
                    AND coalesce(antes, '{}'::jsonb) - ARRAY['version', 'desde', 'hasta', 'filtros',
                        'total_tramos', 'a_tiempo', 'con_retraso', 'en_ruta', 'programados',
                        'cancelados', 'total_incidencias', 'heredado', 'retirado'] = '{}'::jsonb
                    AND coalesce(despues, '{}'::jsonb) - ARRAY['version', 'desde', 'hasta', 'filtros',
                        'total_tramos', 'a_tiempo', 'con_retraso', 'en_ruta', 'programados',
                        'cancelados', 'total_incidencias', 'heredado', 'retirado'] = '{}'::jsonb
                END
        )
    );

CREATE POLICY evento_importacion ON bitacora_eventos FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT tracker_rol_actual()) = 'admin'
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND actor_id = (SELECT tracker_usuario_actual())
        AND actor_nombre = (SELECT u.nombre FROM usuarios u
                             WHERE u.id = (SELECT tracker_usuario_actual()))
        AND regla_proponente IS NULL AND motivo IS NULL
        AND EXISTS (SELECT FROM clientes c WHERE c.id = bitacora_eventos.cliente_id AND c.activo)
        AND ((viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL)
             OR EXISTS (SELECT FROM viajes v WHERE v.id = bitacora_eventos.viaje_id
                AND v.cliente_id = bitacora_eventos.cliente_id
                AND v.folio::text COLLATE "C" = bitacora_eventos.folio))
        AND CASE entidad
            WHEN 'plantilla' THEN EXISTS (SELECT FROM import_plantillas_excel p
                WHERE p.id = bitacora_eventos.entidad_id
                  AND p.cliente_id = bitacora_eventos.cliente_id)
            WHEN 'lote' THEN EXISTS (SELECT FROM importacion_lotes l
                WHERE l.lote_id = bitacora_eventos.entidad_id
                  AND l.cliente_id = bitacora_eventos.cliente_id)
            WHEN 'unidad' THEN accion = 'unidad_creada'
                AND EXISTS (SELECT FROM unidades u WHERE u.id = bitacora_eventos.entidad_id
                    AND u.cliente_id = bitacora_eventos.cliente_id)
            WHEN 'viaje' THEN entidad_id = viaje_id AND tramo_numero IS NULL
                AND accion IN ('viaje_creado', 'viaje_corregido')
            WHEN 'tramo' THEN accion = 'tramo_creado'
                AND EXISTS (SELECT FROM viaje_tramos t WHERE t.id = bitacora_eventos.entidad_id
                    AND t.viaje_id = bitacora_eventos.viaje_id
                    AND t.tramo_numero = bitacora_eventos.tramo_numero)
            WHEN 'despacho' THEN accion = 'despacho_creado'
                AND EXISTS (SELECT FROM despachos d JOIN viajes v ON v.id = bitacora_eventos.viaje_id
                    WHERE d.id = bitacora_eventos.entidad_id AND d.cliente_id = v.cliente_id
                      AND d.unidad_id = v.unidad_id AND d.tramo_numero = bitacora_eventos.tramo_numero)
            WHEN 'ruta' THEN accion IN ('ruta_agregada', 'ruta_cambiada')
                AND EXISTS (SELECT FROM tramos_catalogo c WHERE c.id = bitacora_eventos.entidad_id
                    AND c.cliente_id = bitacora_eventos.cliente_id)
            ELSE false
        END
    );

-- informes_control ya limita a monitorista a lo suyo. Un informe heredado
-- puede no tener cliente.
CREATE POLICY evento_informe ON bitacora_eventos FOR INSERT TO tracker_app
    WITH CHECK (
        (SELECT tracker_es_monitoreo())
        AND (SELECT encendida FROM capacidad_escritura WHERE unica)
        AND entidad = 'informe'
        AND actor_id = (SELECT tracker_usuario_actual())
        AND actor_nombre = (SELECT u.nombre FROM usuarios u
                             WHERE u.id = (SELECT tracker_usuario_actual()))
        AND regla_proponente IS NULL
        AND EXISTS (SELECT FROM informes_control c
                     WHERE c.informe_id = bitacora_eventos.entidad_id
                       AND c.cliente_id IS NOT DISTINCT FROM bitacora_eventos.cliente_id)
    );

-- ----------------------------------------------------------------------------
-- 9. Ejecución y propiedad de las funciones
-- ----------------------------------------------------------------------------
DO $$
DECLARE
    temporal boolean := NOT pg_has_role(current_user, 'tracker_importacion', 'SET');
    funcion  record;
BEGIN
    FOR funcion IN
        SELECT p.oid::regprocedure AS firma, p.prosecdef AS definer FROM pg_proc p
         WHERE p.pronamespace = 'public'::regnamespace
           AND (p.proname LIKE 'tracker\_imp\_%' OR p.proname LIKE 'tracker\_informe\_%')
    LOOP
        EXECUTE format('REVOKE ALL ON FUNCTION %s FROM PUBLIC', funcion.firma);
        EXECUTE format('GRANT EXECUTE ON FUNCTION %s TO %I', funcion.firma,
            CASE WHEN funcion.definer THEN 'tracker_app' ELSE 'tracker_importacion' END);
    END LOOP;
    GRANT EXECUTE ON FUNCTION tracker_informe_version_heredada(informes_guardados),
        tracker_imp_firma(text, text, text) TO tracker_app;

    -- Como en 0011: el migrador restringido recibe el rol solo en este bloque.
    IF temporal THEN
        EXECUTE format('GRANT tracker_importacion TO %I WITH SET TRUE, INHERIT FALSE', current_user);
    END IF;
    GRANT CREATE ON SCHEMA public TO tracker_importacion;
    FOR funcion IN
        SELECT p.oid::regprocedure AS firma FROM pg_proc p
         WHERE p.pronamespace = 'public'::regnamespace AND p.prosecdef
           AND (p.proname LIKE 'tracker\_imp\_%' OR p.proname LIKE 'tracker\_informe\_%')
    LOOP
        EXECUTE format('ALTER FUNCTION %s OWNER TO tracker_importacion', funcion.firma);
    END LOOP;
    REVOKE CREATE ON SCHEMA public FROM tracker_importacion;
    IF temporal THEN
        EXECUTE format('REVOKE tracker_importacion FROM %I GRANTED BY %I', current_user, current_user);
    END IF;
END
$$;
