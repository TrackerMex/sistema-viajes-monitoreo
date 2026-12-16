-- ============================================================================
-- 0012_administracion — catálogos y cambios de clientes y usuarios desde la
-- web y desde el canal de operador (specs/migracion-administracion).
--
-- 1. usuarios.origen distingue las fichas importadas de las nativas. Solo una
--    nativa puede no tener password_hash: su contraseña vive en Clerk.
-- 2. Piezas que comparten la web y el operador: un solo bloqueo administrativo,
--    la comprobación del último admin con acceso y el evento del operador.
-- 3. Auditoría: acciones administrativas cerradas y sin datos de identidad.
--    Solo un admin las lee; monitoreo conserva el resto de la bitácora.
-- 4. Proyección administrativa y operaciones de la web. Son SECURITY DEFINER
--    de tracker_administracion, un rol sin LOGIN ni BYPASSRLS que no es dueño
--    de tablas. tracker_app no recibe escritura directa (R18).
--
-- Un rechazo de negocio sale con SQLSTATE TA001 y el código de error de la API
-- como mensaje (api/src/db/administracion.rs). Uno de permiso, con 42501.
-- ============================================================================

-- ----------------------------------------------------------------------------
-- 1. Origen de la ficha
-- ----------------------------------------------------------------------------
-- El importador no conoce esta columna: sus filas toman el valor por omisión.
ALTER TABLE usuarios
    ADD COLUMN origen text NOT NULL DEFAULT 'legacy',
    ADD CONSTRAINT ck_usuarios_origen CHECK (origen IN ('legacy', 'nativo')),
    ALTER COLUMN password_hash DROP NOT NULL,
    ADD CONSTRAINT ck_usuarios_password_hash
        CHECK (password_hash IS NOT NULL OR origen = 'nativo');

COMMENT ON COLUMN usuarios.origen IS
    'legacy: copiada por el importador. nativo: alta de la app nueva, sin '
    'contraseña local y con role = editor, que no concede ningún rol efectivo.';

-- ----------------------------------------------------------------------------
-- 2. Piezas compartidas por la web y el operador
-- ----------------------------------------------------------------------------
-- «trackadm». Se toma antes de leer el estado que se va a modificar y después
-- del lado compartido del bloqueo de fase (0006). Dura hasta el COMMIT. La
-- transacción va en READ COMMITTED: cada lectura posterior ve lo que confirmó
-- quien tenía el bloqueo.
CREATE FUNCTION tracker_bloquear_administracion() RETURNS void
    LANGUAGE sql VOLATILE SECURITY INVOKER
    SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT pg_advisory_xact_lock(0x7472_6163_6b61_646d)
$$;

-- Si este usuario es el único admin efectivo, activo, vinculado y sin baneo
-- registrado (R14). Se consulta bajo el bloqueo, antes de quitarle el rol, el
-- estado o el vínculo. Sin ningún admin con acceso (arranque) da false.
CREATE FUNCTION tracker_es_ultimo_admin(p_usuario_id bigint) RETURNS boolean
    LANGUAGE sql STABLE SECURITY INVOKER
    SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT count(*) = 1 AND coalesce(bool_or(a.usuario_id = p_usuario_id), false)
      FROM accesos_efectivos a
      JOIN vinculos_clerk v ON v.usuario_id = a.usuario_id AND NOT v.baneado
     WHERE a.rol_efectivo = 'admin'
$$;

-- Evento de un comando de operador, en la misma transacción que su cambio.
-- El operador no es un usuario de Tracker: se guarda la identidad que declara.
-- La ejecuta el dueño de las tablas; ningún rol de la API recibe EXECUTE.
CREATE FUNCTION tracker_evento_operador(
    p_operacion uuid,
    p_operador  text,
    p_accion    text,
    p_entidad   text,
    p_entidad_id bigint,
    p_antes     jsonb,
    p_despues   jsonb,
    p_motivo    text DEFAULT NULL
) RETURNS bigint
    LANGUAGE plpgsql VOLATILE SECURITY INVOKER
    SET search_path = pg_catalog, public, pg_temp
AS $$
DECLARE
    v_id bigint;
BEGIN
    IF coalesce(btrim(p_operador), '') = '' THEN
        RAISE EXCEPTION 'Falta la identidad del operador' USING ERRCODE = '23514';
    END IF;
    INSERT INTO bitacora_eventos (operacion_id, actor_nombre, accion, entidad, entidad_id,
        cliente_id, antes, despues, motivo)
    VALUES (p_operacion, 'Operador: ' || btrim(p_operador), p_accion, p_entidad, p_entidad_id,
        CASE WHEN p_entidad = 'cliente' THEN p_entidad_id END, p_antes, p_despues, p_motivo)
    RETURNING id INTO v_id;
    RETURN v_id;
END
$$;

-- ----------------------------------------------------------------------------
-- 3. Auditoría
-- ----------------------------------------------------------------------------
-- El catálogo vale también para el operador. Los ids bastan para identificar
-- la cuenta: ni correos, ni contraseñas, ni enlaces, ni tokens (R15, R16).
ALTER TABLE bitacora_eventos
    ADD CONSTRAINT ck_bitacora_eventos_administracion CHECK (
        entidad NOT IN ('cliente', 'usuario')
        OR (
            ((entidad = 'cliente'
              AND accion IN ('cliente_creado', 'cliente_renombrado',
                             'cliente_desactivado', 'cliente_reactivado'))
             OR (entidad = 'usuario'
                 AND accion IN ('usuario_creado', 'usuario_renombrado', 'rol_cambiado',
                                'clientes_asignados', 'usuario_desactivado',
                                'usuario_reactivado', 'usuario_vinculado', 'correo_cambiado')))
            AND viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL
            AND regla_proponente IS NULL
            AND NOT coalesce(antes ?| ARRAY['correo', 'email', 'password', 'password_hash',
                                            'huella_clave', 'token', 'url', 'enlace'], false)
            AND NOT coalesce(despues ?| ARRAY['correo', 'email', 'password', 'password_hash',
                                              'huella_clave', 'token', 'url', 'enlace'], false)
        )
    );

ALTER POLICY lectura_monitoreo ON bitacora_eventos
    USING ((SELECT tracker_es_monitoreo())
           AND (entidad NOT IN ('cliente', 'usuario')
                OR (SELECT tracker_rol_actual()) = 'admin'));

-- ----------------------------------------------------------------------------
-- 4. Operaciones de la web
-- ----------------------------------------------------------------------------
-- Versión opaca de la ficha de un cliente: lo que se edita y su slug.
CREATE FUNCTION tracker_version_cliente(c clientes) RETURNS text
    LANGUAGE sql STABLE SECURITY INVOKER
    SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT encode(sha256(record_send(ROW(c.id, c.nombre, c.slug, c.activo))), 'hex')
$$;

-- Primer paso de toda operación: bloqueo, actor y fase. El actor se comprueba
-- después de esperar, porque otro admin pudo cambiarle el acceso entretanto.
CREATE FUNCTION tracker_admin_exigir() RETURNS void
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
DECLARE
    v_rol rol_usuario;
BEGIN
    PERFORM tracker_bloquear_administracion();
    v_rol := tracker_rol_actual();
    IF v_rol IS DISTINCT FROM 'admin' THEN
        RAISE EXCEPTION USING ERRCODE = 'insufficient_privilege',
            MESSAGE = CASE WHEN v_rol IS NULL THEN 'sin_acceso' ELSE 'sin_permiso' END;
    END IF;
    IF NOT EXISTS (SELECT FROM capacidad_escritura WHERE unica AND encendida) THEN
        RAISE EXCEPTION 'solo_lectura' USING ERRCODE = 'insufficient_privilege';
    END IF;
END
$$;

-- Las fichas de usuario con su acceso, o una sola. No devuelve el id de Clerk
-- ni la contraseña; sin un actor admin no devuelve filas. La versión cubre lo
-- editable y lo que decide el acceso: un cambio del operador también la mueve.
CREATE FUNCTION tracker_admin_usuarios(p_id bigint DEFAULT NULL)
    RETURNS TABLE (
        id bigint, nombre text, correo text, activo boolean, created_at timestamptz,
        rol rol_usuario, origen text, motivo text, vinculado boolean, clientes jsonb, version text
    )
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
    SELECT u.id, u.nombre::text, u.email::text, u.activo, u.created_at,
           a.rol_efectivo, a.origen, a.motivo, v.usuario_id IS NOT NULL,
           coalesce(k.lista, '[]'::jsonb),
           encode(sha256(record_send(ROW(
               u.id, u.nombre, u.email, u.activo, u.role, d.rol, d.rol_legacy_al_decidir,
               v.clerk_user_id, k.ids
           ))), 'hex')
      FROM usuarios u
      JOIN accesos_efectivos a ON a.usuario_id = u.id
      LEFT JOIN decisiones_rol d ON d.usuario_id = u.id
      LEFT JOIN vinculos_clerk v ON v.usuario_id = u.id
      LEFT JOIN LATERAL (
          SELECT jsonb_agg(jsonb_build_object('id', c.id, 'nombre', c.nombre, 'activo', c.activo)
                           ORDER BY c.nombre, c.id) AS lista,
                 array_agg(c.id ORDER BY c.id) AS ids
            FROM usuario_clientes uc
            JOIN clientes c ON c.id = uc.cliente_id
           WHERE uc.usuario_id = u.id
      ) k ON true
     WHERE (SELECT tracker_rol_actual()) = 'admin'
       AND (p_id IS NULL OR u.id = p_id)
$$;

-- El evento de una acción directa de la web: sin regla que la proponga.
CREATE FUNCTION tracker_admin_evento(p_operacion uuid, p_accion text, p_entidad text,
    p_entidad_id bigint, p_antes jsonb, p_despues jsonb) RETURNS void
    LANGUAGE sql VOLATILE SECURITY INVOKER
    SET search_path = pg_catalog, public, pg_temp
AS $$
    INSERT INTO bitacora_eventos (operacion_id, actor_id, actor_nombre, accion, entidad,
        entidad_id, cliente_id, antes, despues)
    SELECT p_operacion, u.id, u.nombre, p_accion, p_entidad, p_entidad_id,
           CASE WHEN p_entidad = 'cliente' THEN p_entidad_id END, p_antes, p_despues
      FROM usuarios u
     WHERE u.id = tracker_usuario_actual()
$$;

-- El acceso de una cuenta con decisión vigente de admin, aunque esté inactiva,
-- solo lo cambia el operador. La del actor es siempre una de ellas (R9).
CREATE FUNCTION tracker_admin_exigir_delegable(p_usuario_id bigint, p_reduce boolean)
    RETURNS void
    LANGUAGE plpgsql STABLE SECURITY INVOKER
    SET search_path = pg_catalog, public, pg_temp
AS $$
BEGIN
    IF EXISTS (SELECT FROM decisiones_rol d
                 JOIN usuarios u ON u.id = d.usuario_id AND u.role = d.rol_legacy_al_decidir
                WHERE d.usuario_id = p_usuario_id AND d.rol = 'admin') THEN
        RAISE EXCEPTION USING ERRCODE = 'TA001',
            MESSAGE = CASE WHEN p_reduce AND tracker_es_ultimo_admin(p_usuario_id)
                           THEN 'ultimo_admin' ELSE 'reservado_al_operador' END;
    END IF;
END
$$;

-- El nombre se compara como en MariaDB: sin mayúsculas, acentos ni espacios
-- al final. El slug sigue la regla del PHP, con sufijos -2, -3 en colisión:
-- bajo el bloqueo nadie más lo toma, y uq_clientes_slug lo garantiza.
CREATE FUNCTION tracker_admin_crear_cliente(p_nombre text, p_operacion uuid) RETURNS bigint
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
DECLARE
    v_nombre text := btrim(p_nombre);
    v_base   text;
    v_slug   text;
    v_numero integer := 1;
    v_id     bigint;
BEGIN
    PERFORM tracker_admin_exigir();
    IF coalesce(v_nombre, '') = '' OR length(v_nombre) > 150 THEN
        RAISE EXCEPTION 'datos_invalidos' USING ERRCODE = 'TA001';
    END IF;
    IF EXISTS (SELECT FROM clientes c WHERE btrim(c.nombre) COLLATE ci_ai = v_nombre) THEN
        RAISE EXCEPTION 'cliente_ya_existe' USING ERRCODE = 'TA001';
    END IF;
    v_base := coalesce(nullif(btrim(regexp_replace(
        lower(v_nombre COLLATE "C"), '[^a-z0-9]+', '-', 'g'), '-'), ''), 'cliente');
    v_slug := v_base;
    WHILE EXISTS (SELECT FROM clientes c WHERE c.slug = v_slug) LOOP
        v_numero := v_numero + 1;
        v_slug := left(v_base, 149 - length(v_numero::text)) || '-' || v_numero;
    END LOOP;
    INSERT INTO clientes (nombre, slug) VALUES (v_nombre, v_slug) RETURNING id INTO v_id;
    PERFORM tracker_admin_evento(p_operacion, 'cliente_creado', 'cliente', v_id, NULL,
        jsonb_build_object('nombre', v_nombre, 'activo', true));
    RETURN v_id;
END
$$;

-- Exactamente uno de nombre o activo. No cambia el slug ni las asignaciones.
CREATE FUNCTION tracker_admin_editar_cliente(p_id bigint, p_version text, p_nombre text,
    p_activo boolean, p_operacion uuid) RETURNS void
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
DECLARE
    v_nombre  text := btrim(p_nombre);
    v_cliente clientes;
BEGIN
    PERFORM tracker_admin_exigir();
    IF num_nonnulls(p_nombre, p_activo) <> 1 OR v_nombre = '' OR length(v_nombre) > 150 THEN
        RAISE EXCEPTION 'datos_invalidos' USING ERRCODE = 'TA001';
    END IF;
    SELECT * INTO v_cliente FROM clientes c WHERE c.id = p_id;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'no_encontrado' USING ERRCODE = 'TA001';
    END IF;
    IF tracker_version_cliente(v_cliente) IS DISTINCT FROM p_version THEN
        RAISE EXCEPTION 'ficha_actualizada' USING ERRCODE = 'TA001';
    END IF;

    IF v_nombre IS NOT NULL THEN
        -- Un duplicado importado puede conservar su nombre tal como está.
        IF v_nombre COLLATE "C" = v_cliente.nombre::text COLLATE "C" THEN
            RETURN;
        END IF;
        IF EXISTS (SELECT FROM clientes c
                    WHERE c.id <> p_id AND btrim(c.nombre) COLLATE ci_ai = v_nombre) THEN
            RAISE EXCEPTION 'cliente_ya_existe' USING ERRCODE = 'TA001';
        END IF;
        UPDATE clientes SET nombre = v_nombre WHERE id = p_id;
        PERFORM tracker_admin_evento(p_operacion, 'cliente_renombrado', 'cliente', p_id,
            jsonb_build_object('nombre', v_cliente.nombre), jsonb_build_object('nombre', v_nombre));
    ELSIF p_activo <> v_cliente.activo THEN
        UPDATE clientes SET activo = p_activo WHERE id = p_id;
        PERFORM tracker_admin_evento(p_operacion,
            CASE WHEN p_activo THEN 'cliente_reactivado' ELSE 'cliente_desactivado' END,
            'cliente', p_id, jsonb_build_object('activo', v_cliente.activo),
            jsonb_build_object('activo', p_activo));
    END IF;
END
$$;

-- Ficha, decisión de rol y asignaciones. Queda sin acceso hasta que el
-- operador la vincule (R8). role = editor no concede nada por sí mismo.
CREATE FUNCTION tracker_admin_crear_usuario(p_nombre text, p_correo text, p_rol rol_usuario,
    p_clientes bigint[], p_operacion uuid) RETURNS bigint
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
DECLARE
    v_nombre   text := btrim(p_nombre);
    v_correo   text := lower(btrim(p_correo));
    v_clientes bigint[] := ARRAY(SELECT DISTINCT x FROM unnest(p_clientes) x ORDER BY x);
    v_id       bigint;
BEGIN
    PERFORM tracker_admin_exigir();
    IF p_rol = 'admin' THEN
        RAISE EXCEPTION 'reservado_al_operador' USING ERRCODE = 'TA001';
    END IF;
    IF p_rol IS NULL OR coalesce(v_nombre, '') = '' OR length(v_nombre) > 150
       OR coalesce(v_correo, '') !~ '^[^@[:space:]]+@[^@[:space:]]+$' OR length(v_correo) > 190
       OR (p_rol = 'monitorista' AND cardinality(v_clientes) > 0) THEN
        RAISE EXCEPTION 'datos_invalidos' USING ERRCODE = 'TA001';
    END IF;
    IF p_rol <> 'monitorista' AND cardinality(v_clientes) = 0 THEN
        RAISE EXCEPTION 'sin_cliente_activo' USING ERRCODE = 'TA001';
    END IF;
    IF (SELECT count(*) FROM clientes c WHERE c.id = ANY (v_clientes)) <> cardinality(v_clientes) THEN
        RAISE EXCEPTION 'cliente_inexistente' USING ERRCODE = 'TA001';
    END IF;
    IF EXISTS (SELECT FROM clientes c WHERE c.id = ANY (v_clientes) AND NOT c.activo) THEN
        RAISE EXCEPTION 'cliente_inactivo' USING ERRCODE = 'TA001';
    END IF;

    INSERT INTO usuarios (email, nombre, role, activo, origen)
    VALUES (v_correo, v_nombre, 'editor', true, 'nativo')
    ON CONFLICT (email) DO NOTHING
    RETURNING id INTO v_id;
    IF v_id IS NULL THEN
        RAISE EXCEPTION 'correo_ya_registrado' USING ERRCODE = 'TA001';
    END IF;
    INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por)
    VALUES (v_id, p_rol, 'editor', 'usuario:' || tracker_usuario_actual());
    INSERT INTO usuario_clientes (usuario_id, cliente_id) SELECT v_id, unnest(v_clientes);
    PERFORM tracker_admin_evento(p_operacion, 'usuario_creado', 'usuario', v_id, NULL,
        jsonb_build_object('nombre', v_nombre, 'activo', true, 'rol', p_rol,
                           'clientes', v_clientes));
    RETURN v_id;
END
$$;

-- Nombre y/o rol, los dos o ninguno. El nombre se edita en cualquier cuenta.
CREATE FUNCTION tracker_admin_editar_usuario(p_id bigint, p_version text, p_nombre text,
    p_rol rol_usuario, p_operacion uuid) RETURNS void
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
DECLARE
    v_nombre text := btrim(p_nombre);
    v_ficha  record;
BEGIN
    PERFORM tracker_admin_exigir();
    IF num_nonnulls(p_nombre, p_rol) = 0 OR v_nombre = '' OR length(v_nombre) > 150 THEN
        RAISE EXCEPTION 'datos_invalidos' USING ERRCODE = 'TA001';
    END IF;
    SELECT * INTO v_ficha FROM tracker_admin_usuarios(p_id);
    IF NOT FOUND THEN
        RAISE EXCEPTION 'no_encontrado' USING ERRCODE = 'TA001';
    END IF;
    IF p_rol IS NOT NULL THEN
        PERFORM tracker_admin_exigir_delegable(p_id, p_rol <> 'admin');
        IF p_rol = 'admin' THEN
            RAISE EXCEPTION 'reservado_al_operador' USING ERRCODE = 'TA001';
        END IF;
    END IF;
    IF v_ficha.version IS DISTINCT FROM p_version THEN
        RAISE EXCEPTION 'ficha_actualizada' USING ERRCODE = 'TA001';
    END IF;

    IF p_rol IS NOT NULL THEN
        IF NOT v_ficha.activo THEN
            RAISE EXCEPTION 'cuenta_inactiva' USING ERRCODE = 'TA001';
        END IF;
        IF p_rol <> 'monitorista' AND NOT EXISTS (
            SELECT FROM usuario_clientes uc JOIN clientes c ON c.id = uc.cliente_id
             WHERE uc.usuario_id = p_id AND c.activo) THEN
            RAISE EXCEPTION 'sin_cliente_activo' USING ERRCODE = 'TA001';
        END IF;
        IF (v_ficha.rol, v_ficha.origen) IS DISTINCT FROM (p_rol, 'decision') THEN
            INSERT INTO decisiones_rol AS d (usuario_id, rol, rol_legacy_al_decidir, decidido_por)
            SELECT u.id, p_rol, u.role, 'usuario:' || tracker_usuario_actual()
              FROM usuarios u WHERE u.id = p_id
            ON CONFLICT (usuario_id) DO UPDATE
               SET rol = EXCLUDED.rol, rol_legacy_al_decidir = EXCLUDED.rol_legacy_al_decidir,
                   decidido_por = EXCLUDED.decidido_por, decidido_at = now(), nota = NULL;
            PERFORM tracker_admin_evento(p_operacion, 'rol_cambiado', 'usuario', p_id,
                jsonb_build_object('rol', v_ficha.rol, 'origen', v_ficha.origen),
                jsonb_build_object('rol', p_rol, 'origen', 'decision'));
        END IF;
    END IF;
    IF v_nombre IS NOT NULL AND v_nombre COLLATE "C" <> v_ficha.nombre COLLATE "C" THEN
        PERFORM tracker_admin_evento(p_operacion, 'usuario_renombrado', 'usuario', p_id,
            jsonb_build_object('nombre', v_ficha.nombre), jsonb_build_object('nombre', v_nombre));
        UPDATE usuarios SET nombre = v_nombre WHERE id = p_id;
    END IF;
END
$$;

-- Baja o reactivación. Conserva historial, asignaciones, decisión y vínculo.
CREATE FUNCTION tracker_admin_activar_usuario(p_id bigint, p_version text, p_activo boolean,
    p_operacion uuid) RETURNS void
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
DECLARE
    v_ficha record;
BEGIN
    PERFORM tracker_admin_exigir();
    IF p_activo IS NULL THEN
        RAISE EXCEPTION 'datos_invalidos' USING ERRCODE = 'TA001';
    END IF;
    SELECT * INTO v_ficha FROM tracker_admin_usuarios(p_id);
    IF NOT FOUND THEN
        RAISE EXCEPTION 'no_encontrado' USING ERRCODE = 'TA001';
    END IF;
    PERFORM tracker_admin_exigir_delegable(p_id, NOT p_activo);
    IF v_ficha.version IS DISTINCT FROM p_version THEN
        RAISE EXCEPTION 'ficha_actualizada' USING ERRCODE = 'TA001';
    END IF;
    IF p_activo = v_ficha.activo THEN
        RETURN;
    END IF;
    -- El rol que tendría al volver: su decisión vigente o, sin ella, el de
    -- lector, que también es un rol cliente.
    IF p_activo AND EXISTS (
        SELECT FROM usuarios u
          LEFT JOIN decisiones_rol d ON d.usuario_id = u.id AND d.rol_legacy_al_decidir = u.role
         WHERE u.id = p_id
           AND (d.rol IN ('cliente_editor', 'cliente_lector')
                OR (d.rol IS NULL AND u.role = 'lector'))
    ) AND NOT EXISTS (
        SELECT FROM usuario_clientes uc JOIN clientes c ON c.id = uc.cliente_id
         WHERE uc.usuario_id = p_id AND c.activo) THEN
        RAISE EXCEPTION 'sin_cliente_activo' USING ERRCODE = 'TA001';
    END IF;
    UPDATE usuarios SET activo = p_activo WHERE id = p_id;
    PERFORM tracker_admin_evento(p_operacion,
        CASE WHEN p_activo THEN 'usuario_reactivado' ELSE 'usuario_desactivado' END,
        'usuario', p_id, jsonb_build_object('activo', v_ficha.activo),
        jsonb_build_object('activo', p_activo));
END
$$;

-- Reemplaza el conjunto completo. Un conjunto igual al guardado es un reintento
-- y no mira la versión. Un cliente inactivo puede conservarse, no añadirse. Una
-- cuenta de monitoreo o sin rol decidido también puede recibir clientes, para
-- darle después un rol cliente. Solo el lector heredado sin decisión cambia de
-- acceso aquí: la vista de 0004 lo vuelve cliente_lector con su primer cliente.
CREATE FUNCTION tracker_admin_asignar_clientes(p_id bigint, p_version text, p_clientes bigint[],
    p_operacion uuid) RETURNS void
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
DECLARE
    v_clientes bigint[] := ARRAY(SELECT DISTINCT x FROM unnest(p_clientes) x ORDER BY x);
    v_antes    bigint[];
    v_ficha    record;
BEGIN
    PERFORM tracker_admin_exigir();
    SELECT * INTO v_ficha FROM tracker_admin_usuarios(p_id);
    IF NOT FOUND THEN
        RAISE EXCEPTION 'no_encontrado' USING ERRCODE = 'TA001';
    END IF;
    PERFORM tracker_admin_exigir_delegable(p_id, false);
    v_antes := ARRAY(SELECT uc.cliente_id FROM usuario_clientes uc
                      WHERE uc.usuario_id = p_id ORDER BY uc.cliente_id);
    IF v_clientes = v_antes THEN
        RETURN;
    END IF;
    IF v_ficha.version IS DISTINCT FROM p_version THEN
        RAISE EXCEPTION 'ficha_actualizada' USING ERRCODE = 'TA001';
    END IF;
    IF (SELECT count(*) FROM clientes c WHERE c.id = ANY (v_clientes)) <> cardinality(v_clientes) THEN
        RAISE EXCEPTION 'cliente_inexistente' USING ERRCODE = 'TA001';
    END IF;
    IF EXISTS (SELECT FROM clientes c
                WHERE c.id = ANY (v_clientes) AND c.id <> ALL (v_antes) AND NOT c.activo) THEN
        RAISE EXCEPTION 'cliente_inactivo' USING ERRCODE = 'TA001';
    END IF;
    IF v_ficha.rol IN ('cliente_editor', 'cliente_lector')
       AND NOT EXISTS (SELECT FROM clientes c WHERE c.id = ANY (v_clientes) AND c.activo) THEN
        RAISE EXCEPTION 'sin_cliente_activo' USING ERRCODE = 'TA001';
    END IF;
    DELETE FROM usuario_clientes uc
     WHERE uc.usuario_id = p_id AND uc.cliente_id <> ALL (v_clientes);
    INSERT INTO usuario_clientes (usuario_id, cliente_id)
    SELECT p_id, x FROM unnest(v_clientes) x WHERE x <> ALL (v_antes);
    PERFORM tracker_admin_evento(p_operacion, 'clientes_asignados', 'usuario', p_id,
        jsonb_build_object('clientes', v_antes), jsonb_build_object('clientes', v_clientes));
END
$$;

REVOKE ALL ON FUNCTION
    tracker_bloquear_administracion(),
    tracker_es_ultimo_admin(bigint),
    tracker_evento_operador(uuid, text, text, text, bigint, jsonb, jsonb, text),
    tracker_version_cliente(clientes),
    tracker_admin_exigir(),
    tracker_admin_usuarios(bigint),
    tracker_admin_evento(uuid, text, text, bigint, jsonb, jsonb),
    tracker_admin_exigir_delegable(bigint, boolean),
    tracker_admin_crear_cliente(text, uuid),
    tracker_admin_editar_cliente(bigint, text, text, boolean, uuid),
    tracker_admin_crear_usuario(text, text, rol_usuario, bigint[], uuid),
    tracker_admin_editar_usuario(bigint, text, text, rol_usuario, uuid),
    tracker_admin_activar_usuario(bigint, text, boolean, uuid),
    tracker_admin_asignar_clientes(bigint, text, bigint[], uuid)
FROM PUBLIC;
GRANT EXECUTE ON FUNCTION
    tracker_version_cliente(clientes),
    tracker_admin_exigir(),
    tracker_admin_usuarios(bigint),
    tracker_admin_crear_cliente(text, uuid),
    tracker_admin_editar_cliente(bigint, text, text, boolean, uuid),
    tracker_admin_crear_usuario(text, text, rol_usuario, bigint[], uuid),
    tracker_admin_editar_usuario(bigint, text, text, rol_usuario, uuid),
    tracker_admin_activar_usuario(bigint, text, boolean, uuid),
    tracker_admin_asignar_clientes(bigint, text, bigint[], uuid)
TO tracker_app;

-- ----------------------------------------------------------------------------
-- 5. El rol que ejecuta las operaciones (R18)
-- ----------------------------------------------------------------------------
DO $$
BEGIN
    CREATE ROLE tracker_administracion NOLOGIN NOINHERIT NOBYPASSRLS;
EXCEPTION
    WHEN duplicate_object OR unique_violation THEN NULL;
END
$$;
DO $$
BEGIN
    IF EXISTS (SELECT FROM pg_roles WHERE rolname = 'tracker_administracion'
          AND (rolsuper OR rolcanlogin OR rolbypassrls OR rolcreaterole OR rolcreatedb
               OR rolreplication))
       OR EXISTS (SELECT FROM pg_class
                   WHERE relowner = 'tracker_administracion'::regrole AND relkind IN ('r', 'p'))
       OR pg_has_role('tracker_app', 'tracker_administracion', 'MEMBER') THEN
        RAISE EXCEPTION 'Rol de administración con permisos incompatibles';
    END IF;
END
$$;

GRANT USAGE ON SCHEMA public TO tracker_administracion;
GRANT EXECUTE ON FUNCTION
    tracker_usuario_actual(), tracker_rol_actual(),
    tracker_bloquear_administracion(), tracker_es_ultimo_admin(bigint),
    tracker_version_cliente(clientes),
    tracker_admin_evento(uuid, text, text, bigint, jsonb, jsonb),
    tracker_admin_exigir_delegable(bigint, boolean)
TO tracker_administracion;

GRANT SELECT ON capacidad_escritura, accesos_efectivos, clientes, usuario_clientes, decisiones_rol
    TO tracker_administracion;
GRANT SELECT (id, email, nombre, role, activo, created_at) ON usuarios TO tracker_administracion;
GRANT SELECT (usuario_id, clerk_user_id, baneado) ON vinculos_clerk TO tracker_administracion;
GRANT INSERT (nombre, slug), UPDATE (nombre, activo) ON clientes TO tracker_administracion;
GRANT INSERT (email, nombre, role, activo, origen), UPDATE (nombre, activo) ON usuarios
    TO tracker_administracion;
GRANT INSERT (usuario_id, cliente_id), DELETE ON usuario_clientes TO tracker_administracion;
GRANT INSERT (usuario_id, rol, rol_legacy_al_decidir, decidido_por),
      UPDATE (rol, rol_legacy_al_decidir, decidido_por, decidido_at, nota)
    ON decisiones_rol TO tracker_administracion;
GRANT INSERT (operacion_id, actor_id, actor_nombre, accion, entidad, entidad_id, cliente_id,
              antes, despues) ON bitacora_eventos TO tracker_administracion;

-- Hasta hoy estas dos tablas solo las alcanzaba su dueño, que no pasa por RLS:
-- la vista accesos_efectivos y los comandos de operador siguen igual.
ALTER TABLE decisiones_rol ENABLE ROW LEVEL SECURITY;
ALTER TABLE vinculos_clerk ENABLE ROW LEVEL SECURITY;

DO $$
DECLARE
    tabla text;
BEGIN
    FOREACH tabla IN ARRAY ARRAY['clientes', 'usuarios', 'usuario_clientes', 'decisiones_rol',
                                 'vinculos_clerk'] LOOP
        EXECUTE format('CREATE POLICY consultar_administracion ON %I FOR SELECT
            TO tracker_administracion USING ((SELECT tracker_rol_actual()) = ''admin'')', tabla);
    END LOOP;
    FOREACH tabla IN ARRAY ARRAY['clientes', 'usuarios'] LOOP
        EXECUTE format('CREATE POLICY editar_administracion ON %I FOR UPDATE
            TO tracker_administracion
            USING ((SELECT tracker_rol_actual()) = ''admin''
                   AND (SELECT encendida FROM capacidad_escritura WHERE unica))
            WITH CHECK ((SELECT tracker_rol_actual()) = ''admin''
                   AND (SELECT encendida FROM capacidad_escritura WHERE unica))', tabla);
    END LOOP;
END
$$;
CREATE POLICY alta_administracion ON clientes FOR INSERT TO tracker_administracion
    WITH CHECK ((SELECT tracker_rol_actual()) = 'admin' AND activo
                AND (SELECT encendida FROM capacidad_escritura WHERE unica));
CREATE POLICY alta_administracion ON usuarios FOR INSERT TO tracker_administracion
    WITH CHECK ((SELECT tracker_rol_actual()) = 'admin' AND origen = 'nativo' AND role = 'editor'
                AND (SELECT encendida FROM capacidad_escritura WHERE unica));
CREATE POLICY asignar_administracion ON usuario_clientes FOR INSERT TO tracker_administracion
    WITH CHECK ((SELECT tracker_rol_actual()) = 'admin'
                AND (SELECT encendida FROM capacidad_escritura WHERE unica));
CREATE POLICY retirar_administracion ON usuario_clientes FOR DELETE TO tracker_administracion
    USING ((SELECT tracker_rol_actual()) = 'admin'
           AND (SELECT encendida FROM capacidad_escritura WHERE unica));
-- Ni siquiera estas funciones conceden admin ni tocan una decisión vigente suya.
CREATE POLICY decidir_administracion ON decisiones_rol FOR INSERT TO tracker_administracion
    WITH CHECK ((SELECT tracker_rol_actual()) = 'admin' AND rol <> 'admin'
                AND decidido_por = 'usuario:' || (SELECT tracker_usuario_actual())
                AND (SELECT encendida FROM capacidad_escritura WHERE unica));
CREATE POLICY corregir_administracion ON decisiones_rol FOR UPDATE TO tracker_administracion
    USING ((SELECT tracker_rol_actual()) = 'admin'
           AND (SELECT encendida FROM capacidad_escritura WHERE unica)
           AND (rol <> 'admin' OR NOT EXISTS (
                SELECT FROM usuarios u
                 WHERE u.id = decisiones_rol.usuario_id AND u.role = rol_legacy_al_decidir)))
    WITH CHECK ((SELECT tracker_rol_actual()) = 'admin' AND rol <> 'admin'
                AND decidido_por = 'usuario:' || (SELECT tracker_usuario_actual())
                AND (SELECT encendida FROM capacidad_escritura WHERE unica));
CREATE POLICY evento_administracion ON bitacora_eventos FOR INSERT TO tracker_administracion
    WITH CHECK ((SELECT tracker_rol_actual()) = 'admin'
                AND (SELECT encendida FROM capacidad_escritura WHERE unica)
                AND actor_id = (SELECT tracker_usuario_actual())
                AND actor_nombre = (SELECT u.nombre FROM usuarios u
                                     WHERE u.id = (SELECT tracker_usuario_actual()))
                AND entidad IN ('cliente', 'usuario')
                AND accion NOT IN ('usuario_vinculado', 'correo_cambiado'));

-- Cede las funciones a su rol, como en 0011: el migrador restringido recibe
-- SET y el rol CREATE en public solo dentro de este bloque.
DO $$
DECLARE
    temporal boolean := NOT pg_has_role(current_user, 'tracker_administracion', 'SET');
    funcion  regprocedure;
BEGIN
    IF temporal THEN
        EXECUTE format('GRANT tracker_administracion TO %I WITH SET TRUE, INHERIT FALSE',
                       current_user);
    END IF;
    GRANT CREATE ON SCHEMA public TO tracker_administracion;
    FOREACH funcion IN ARRAY ARRAY[
        'tracker_admin_exigir()',
        'tracker_admin_usuarios(bigint)',
        'tracker_admin_crear_cliente(text, uuid)',
        'tracker_admin_editar_cliente(bigint, text, text, boolean, uuid)',
        'tracker_admin_crear_usuario(text, text, rol_usuario, bigint[], uuid)',
        'tracker_admin_editar_usuario(bigint, text, text, rol_usuario, uuid)',
        'tracker_admin_activar_usuario(bigint, text, boolean, uuid)',
        'tracker_admin_asignar_clientes(bigint, text, bigint[], uuid)'
    ]::regprocedure[] LOOP
        EXECUTE format('ALTER FUNCTION %s OWNER TO tracker_administracion', funcion);
    END LOOP;
    REVOKE CREATE ON SCHEMA public FROM tracker_administracion;
    IF temporal THEN
        EXECUTE format('REVOKE tracker_administracion FROM %I GRANTED BY %I',
                       current_user, current_user);
    END IF;
END
$$;
