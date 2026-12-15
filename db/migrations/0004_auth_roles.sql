-- ============================================================================
-- 0004_auth_roles — roles de PostgreSQL, RLS por cliente y lo que necesita
-- la autenticación con Clerk (specs/migracion-auth-roles).
--
-- 1. Roles tracker_app (lo que la API usa en cada petición con sesión) y
--    tracker_importador (el que puede usar tracker.importando), sin LOGIN
--    (R14). Son del servidor, no de la base: se crean una sola vez aunque
--    las migraciones se apliquen en varias bases, también en paralelo.
-- 2. Permisos de tracker_app: solo SELECT, y solo en las 26 tablas de R16 y
--    en numeros_emergencia_estado. En usuarios, todas las columnas menos
--    password_hash (R14).
-- 3. El rol efectivo (R8): enum rol_usuario, vinculos_clerk (usuario de
--    Clerk → usuarios.id), decisiones_rol y la vista accesos_efectivos, la
--    única implementación de las reglas de R8. Las dos tablas quedan fuera
--    del catálogo del importador y sin FK hacia usuarios: el modo completo
--    hace TRUNCATE de usuarios, y así sobreviven a cualquier corrida.
-- 4. Funciones SECURITY DEFINER que leen el rol efectivo: las usan las
--    políticas de RLS y el extractor de la API.
-- 5. RLS en las 26 tablas de R16, con una política de lectura para
--    tracker_app: monitoreo ve todo; un rol cliente, lo de sus clientes
--    activos; sin usuario o sin rol efectivo, nada. Sin FORCE: el dueño de
--    las tablas (quien migra e importa) no pasa por RLS.
-- 6. tocar_updated_at(): tracker.importando solo la puede usar un rol
--    miembro de tracker_importador (R18). Cierra el riesgo aceptado de
--    0002_importador.sql (docs/security.md).
-- ============================================================================

-- ----------------------------------------------------------------------------
-- 1. Roles (R14)
-- ----------------------------------------------------------------------------
-- Otra base del mismo servidor puede estar creándolos a la vez: el error de
-- «ya existe» (o el choque en el índice único del catálogo) se ignora.
DO $$
BEGIN
    CREATE ROLE tracker_app NOLOGIN;
EXCEPTION
    WHEN duplicate_object OR unique_violation THEN NULL;
END
$$;

DO $$
BEGIN
    CREATE ROLE tracker_importador NOLOGIN;
EXCEPTION
    WHEN duplicate_object OR unique_violation THEN NULL;
END
$$;

-- El rol que aplica las migraciones (dueño de las tablas, el mismo que
-- importa) es miembro de los dos: puede hacer SET ROLE tracker_app, y
-- tocar_updated_at() lo reconoce como importador (R18).
DO $$
BEGIN
    EXECUTE format('GRANT tracker_app TO %I', current_user);
EXCEPTION
    WHEN duplicate_object OR unique_violation THEN NULL;
END
$$;

DO $$
BEGIN
    EXECUTE format('GRANT tracker_importador TO %I', current_user);
EXCEPTION
    WHEN duplicate_object OR unique_violation THEN NULL;
END
$$;

-- ----------------------------------------------------------------------------
-- 2. Permisos de tracker_app (R14)
-- ----------------------------------------------------------------------------
-- Solo lectura: las escrituras, con sus políticas WITH CHECK, llegan con cada
-- feature que escribe. Ningún privilegio por omisión: una tabla nueva no la
-- ve tracker_app hasta que su feature lo concede (y la prueba de R16 obliga a
-- decidir su RLS).
GRANT USAGE ON SCHEMA public TO tracker_app;

GRANT SELECT ON
    -- con cliente
    clientes, unidades, viajes, despachos, seguimiento_despacho,
    despacho_origen_destino, solicitudes_edicion_tramo, tramos_catalogo,
    import_plantillas_excel, import_lotes, informes_guardados,
    directorio_monitoreo, contactos, notificaciones, operadores,
    -- hijas
    viaje_tramos, viaje_incidencias, viaje_reaperturas, notificacion_viajes,
    despacho_lectores, seguimiento_incidencias, import_lote_errores,
    notificacion_lecturas,
    -- de usuario (usuarios va aparte, por columnas)
    usuario_clientes, usuario_tabs,
    -- catálogo sin cliente
    numeros_emergencia_estado
TO tracker_app;

GRANT SELECT (id, email, nombre, role, activo, created_at, updated_at)
    ON usuarios TO tracker_app;

-- ----------------------------------------------------------------------------
-- 3. Rol efectivo (R8)
-- ----------------------------------------------------------------------------
-- usuarios.role sigue siendo el rol legacy (usuarios_role), que copia el
-- importador. El rol de la app nueva es otro enum.
CREATE TYPE rol_usuario AS ENUM ('admin', 'monitorista', 'cliente_editor', 'cliente_lector');

CREATE TABLE vinculos_clerk (
    usuario_id      bigint       NOT NULL,
    -- El sub del token de sesión de Clerk.
    clerk_user_id   text         NOT NULL,
    -- El último correo que se mandó a Clerk (tracker-api clerk, R19 y R20).
    correo_enviado  varchar(190) COLLATE ci_ai NULL,
    -- sha256 en hexadecimal del último hash de contraseña que se mandó: dice
    -- si cambió sin guardar el hash dos veces. No sirve para entrar.
    huella_clave    char(64)     NULL,
    baneado         boolean      NOT NULL DEFAULT false,
    sincronizado_at timestamptz  NULL,
    created_at      timestamptz  NOT NULL DEFAULT now(),
    PRIMARY KEY (usuario_id),
    CONSTRAINT uq_vinculos_clerk_clerk_user_id UNIQUE (clerk_user_id),
    CONSTRAINT ck_vinculos_clerk_clerk_user_id CHECK (clerk_user_id ~ '^user_[A-Za-z0-9]+$'),
    CONSTRAINT ck_vinculos_clerk_huella CHECK (huella_clave ~ '^[0-9a-f]{64}$')
);

COMMENT ON TABLE vinculos_clerk IS
    'Usuario de Clerk de cada usuarios.id (migracion-auth-roles). '
    'Sin FK hacia usuarios hasta el corte.';

CREATE TABLE decisiones_rol (
    usuario_id             bigint        NOT NULL,
    rol                    rol_usuario   NOT NULL,
    -- El rol legacy cuando se decidió: si el PHP lo cambia, la decisión deja
    -- de valer y el usuario vuelve a revisión (R8, motivo rol_legacy_cambio).
    rol_legacy_al_decidir  usuarios_role NOT NULL,
    decidido_por           varchar(100)  NOT NULL,
    decidido_at            timestamptz   NOT NULL DEFAULT now(),
    nota                   varchar(500)  NULL,
    PRIMARY KEY (usuario_id),
    CONSTRAINT ck_decisiones_rol_decidido_por CHECK (btrim(decidido_por) <> '')
);

COMMENT ON TABLE decisiones_rol IS
    'Rol nuevo que una persona asignó (tracker-api accesos asignar). '
    'Sin FK hacia usuarios hasta el corte.';

-- Reglas de R8, en orden, para cada usuario:
--   1. decisión cuyo rol legacy al decidir es el de hoy → el de la decisión;
--   2. si no, rol legacy lector con al menos un cliente activo → cliente_lector;
--   3. si no, ninguno: pendiente de revisión, con su motivo.
-- Un usuario inactivo no tiene rol efectivo ni motivo.
CREATE VIEW accesos_efectivos AS
WITH base AS (
    SELECT u.id,
           u.activo,
           u.role,
           d.rol AS rol_decidido,
           d.rol IS NOT NULL AND d.rol_legacy_al_decidir = u.role AS decision_vigente,
           EXISTS (SELECT 1
                     FROM usuario_clientes uc
                     JOIN clientes c ON c.id = uc.cliente_id
                    WHERE uc.usuario_id = u.id AND c.activo) AS tiene_clientes
      FROM usuarios u
      LEFT JOIN decisiones_rol d ON d.usuario_id = u.id
)
SELECT id AS usuario_id,
       activo,
       CASE
           WHEN NOT activo THEN NULL
           WHEN decision_vigente THEN rol_decidido
           WHEN role = 'lector' AND tiene_clientes THEN 'cliente_lector'::rol_usuario
       END AS rol_efectivo,
       CASE
           WHEN NOT activo THEN NULL
           WHEN decision_vigente THEN 'decision'
           WHEN role = 'lector' AND tiene_clientes THEN 'automatico'
       END AS origen,
       CASE
           WHEN NOT activo OR decision_vigente THEN NULL
           WHEN role = 'lector' AND tiene_clientes THEN NULL
           WHEN rol_decidido IS NOT NULL THEN 'rol_legacy_cambio'
           WHEN role = 'admin' THEN 'admin_legacy'
           WHEN role = 'editor' THEN 'editor_legacy'
           ELSE 'lector_sin_clientes'
       END AS motivo
  FROM base;

COMMENT ON VIEW accesos_efectivos IS
    'Rol efectivo de cada usuario (R8 de migracion-auth-roles). '
    'La usan RLS, la API y tracker-api accesos.';

-- ----------------------------------------------------------------------------
-- 4. Funciones del rol efectivo
-- ----------------------------------------------------------------------------
-- SECURITY DEFINER: corren como el dueño de las tablas, que no pasa por RLS,
-- así que las políticas pueden leer usuarios y sus clientes sin recursión.
-- search_path fijo y EXECUTE solo para tracker_app.

-- El usuario de la transacción de usuario (R15), o NULL.
CREATE FUNCTION tracker_usuario_actual() RETURNS bigint
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
    SELECT nullif(current_setting('tracker.usuario_id', true), '')::bigint
$$;

-- Su rol efectivo, o NULL (sin usuario, inactivo o pendiente).
CREATE FUNCTION tracker_rol_actual() RETURNS rol_usuario
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
    SELECT a.rol_efectivo
      FROM accesos_efectivos a
     WHERE a.usuario_id = tracker_usuario_actual()
$$;

-- El vínculo de un usuario de Clerk, con el rol efectivo y los clientes
-- activos del usuario (vacío para monitoreo). Lo usa el extractor de la API
-- antes de abrir la transacción de usuario (R6, R7). Sin fila: sin vínculo.
-- rol NULL: el usuario no existe, está inactivo o no tiene rol efectivo.
CREATE FUNCTION tracker_acceso_por_clerk(p_clerk_user_id text)
    RETURNS TABLE (usuario_id bigint, rol rol_usuario, clientes bigint[])
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
    SELECT v.usuario_id,
           a.rol_efectivo,
           CASE
               WHEN a.rol_efectivo IN ('cliente_editor', 'cliente_lector') THEN
                   coalesce((SELECT array_agg(uc.cliente_id ORDER BY uc.cliente_id)
                               FROM usuario_clientes uc
                               JOIN clientes c ON c.id = uc.cliente_id
                              WHERE uc.usuario_id = v.usuario_id AND c.activo),
                            '{}')
               ELSE '{}'
           END
      FROM vinculos_clerk v
      LEFT JOIN accesos_efectivos a ON a.usuario_id = v.usuario_id
     WHERE v.clerk_user_id = p_clerk_user_id
$$;

-- Si el usuario actual es de monitoreo (admin o monitorista).
CREATE FUNCTION tracker_es_monitoreo() RETURNS boolean
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
    SELECT coalesce(tracker_rol_actual() IN ('admin', 'monitorista'), false)
$$;

-- Los clientes activos del usuario actual; vacío sin rol efectivo.
CREATE FUNCTION tracker_clientes_del_usuario() RETURNS bigint[]
    LANGUAGE sql STABLE SECURITY DEFINER
    SET search_path = pg_catalog, public
AS $$
    SELECT coalesce(array_agg(uc.cliente_id ORDER BY uc.cliente_id), '{}')
      FROM usuario_clientes uc
      JOIN clientes c ON c.id = uc.cliente_id
     WHERE uc.usuario_id = tracker_usuario_actual()
       AND c.activo
       AND tracker_rol_actual() IS NOT NULL
$$;

REVOKE ALL ON FUNCTION tracker_usuario_actual() FROM PUBLIC;
REVOKE ALL ON FUNCTION tracker_rol_actual() FROM PUBLIC;
REVOKE ALL ON FUNCTION tracker_acceso_por_clerk(text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_usuario_actual() TO tracker_app;
GRANT EXECUTE ON FUNCTION tracker_rol_actual() TO tracker_app;
GRANT EXECUTE ON FUNCTION tracker_acceso_por_clerk(text) TO tracker_app;
REVOKE ALL ON FUNCTION tracker_es_monitoreo() FROM PUBLIC;
REVOKE ALL ON FUNCTION tracker_clientes_del_usuario() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_es_monitoreo() TO tracker_app;
GRANT EXECUTE ON FUNCTION tracker_clientes_del_usuario() TO tracker_app;

-- ----------------------------------------------------------------------------
-- 5. RLS (R16)
-- ----------------------------------------------------------------------------
-- Cada (SELECT f()) es un subplan que corre una vez por consulta, no una vez
-- por fila. Con ANY, el ::bigint[] hace que se lea como arreglo y no como
-- «ANY (subconsulta)». Solo hay políticas FOR SELECT: las de escritura
-- (WITH CHECK) llegan con cada feature que escribe.

-- Tablas con cliente: monitoreo, o una fila de un cliente del usuario. Una
-- fila con cliente_id NULL solo la ve monitoreo.
ALTER TABLE clientes ENABLE ROW LEVEL SECURITY;
CREATE POLICY lectura_tracker_app ON clientes FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo())
           OR id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]));

DO $$
DECLARE
    tabla text;
BEGIN
    FOREACH tabla IN ARRAY ARRAY[
        'unidades', 'viajes', 'despachos', 'seguimiento_despacho',
        'despacho_origen_destino', 'solicitudes_edicion_tramo', 'tramos_catalogo',
        'import_plantillas_excel', 'import_lotes', 'informes_guardados',
        'directorio_monitoreo', 'contactos', 'notificaciones', 'operadores'
    ]
    LOOP
        EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', tabla);
        EXECUTE format(
            'CREATE POLICY lectura_tracker_app ON %I FOR SELECT TO tracker_app '
            'USING ((SELECT tracker_es_monitoreo()) '
            'OR cliente_id = ANY ((SELECT tracker_clientes_del_usuario())::bigint[]))',
            tabla);
    END LOOP;
END
$$;

-- Tablas hijas: la fila cuyo padre es visible. La consulta al padre pasa por
-- su propia RLS, así que la regla vive en un solo lugar.
DO $$
DECLARE
    hija record;
BEGIN
    FOR hija IN
        SELECT * FROM (VALUES
            ('viaje_tramos', 'viaje_id', 'viajes'),
            ('viaje_incidencias', 'viaje_id', 'viajes'),
            ('viaje_reaperturas', 'viaje_id', 'viajes'),
            ('notificacion_viajes', 'viaje_id', 'viajes'),
            ('despacho_lectores', 'despacho_id', 'despachos'),
            ('seguimiento_incidencias', 'seguimiento_id', 'seguimiento_despacho'),
            ('import_lote_errores', 'lote_id', 'import_lotes'),
            ('notificacion_lecturas', 'notificacion_id', 'notificaciones')
        ) AS h (tabla, columna, padre)
    LOOP
        EXECUTE format('ALTER TABLE %I ENABLE ROW LEVEL SECURITY', hija.tabla);
        EXECUTE format(
            'CREATE POLICY lectura_tracker_app ON %1$I FOR SELECT TO tracker_app '
            'USING (EXISTS (SELECT 1 FROM %3$I p WHERE p.id = %1$I.%2$I))',
            hija.tabla, hija.columna, hija.padre);
    END LOOP;
END
$$;

-- Usuarios: monitoreo, o la fila propia de un usuario con rol efectivo.
ALTER TABLE usuarios ENABLE ROW LEVEL SECURITY;
CREATE POLICY lectura_tracker_app ON usuarios FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo())
           OR (id = (SELECT tracker_usuario_actual())
               AND (SELECT tracker_rol_actual()) IS NOT NULL));

ALTER TABLE usuario_clientes ENABLE ROW LEVEL SECURITY;
CREATE POLICY lectura_tracker_app ON usuario_clientes FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo())
           OR (usuario_id = (SELECT tracker_usuario_actual())
               AND (SELECT tracker_rol_actual()) IS NOT NULL));

ALTER TABLE usuario_tabs ENABLE ROW LEVEL SECURITY;
CREATE POLICY lectura_tracker_app ON usuario_tabs FOR SELECT TO tracker_app
    USING ((SELECT tracker_es_monitoreo())
           OR (usuario_id = (SELECT tracker_usuario_actual())
               AND (SELECT tracker_rol_actual()) IS NOT NULL));

-- ----------------------------------------------------------------------------
-- 6. tracker.importando, solo para el importador (R18)
-- ----------------------------------------------------------------------------
-- Igual que en 0002_importador.sql, salvo que quien fija la variable sin ser
-- miembro de tracker_importador recibe 42501 en vez de pasar en silencio.
-- PostgreSQL no limita quién fija una variable propia: se limita quién la
-- usa. El importador corre con el rol de su conexión, que aplicó las
-- migraciones (o es superusuario): es miembro y conserva el updated_at del
-- origen como antes (R11 de migracion-importador).
CREATE OR REPLACE FUNCTION tocar_updated_at() RETURNS trigger
    LANGUAGE plpgsql
AS $$
BEGIN
    IF current_setting('tracker.importando', true) = 'si' THEN
        IF NOT pg_has_role(current_user, 'tracker_importador', 'MEMBER') THEN
            RAISE EXCEPTION 'tracker.importando solo lo puede usar el importador'
                USING ERRCODE = 'insufficient_privilege';
        END IF;
        RETURN NEW;
    END IF;
    IF NEW::text IS DISTINCT FROM OLD::text
        AND NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at
    THEN
        NEW.updated_at := now();
    END IF;
    RETURN NEW;
END;
$$;
