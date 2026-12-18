-- R25. Como tracker_owner, una vez aplicadas las migraciones por ese rol.
-- Fijar la contraseña aparte con \password en psql. El servidor usa este
-- login, nunca el del dueño que migra e importa.
DO $$
BEGIN
    -- Solo se concede acceso a una cuenta recién creada. Una cuenta previa
    -- debe tener ya el perfil exacto. Cualquier error revierte el bloque entero.
    IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'tracker_api') THEN
        CREATE ROLE tracker_api LOGIN INHERIT NOSUPERUSER NOCREATEDB NOCREATEROLE
            NOREPLICATION NOBYPASSRLS;
        GRANT tracker_servicio TO tracker_api WITH INHERIT TRUE, SET TRUE;
    END IF;

    IF EXISTS (
        SELECT FROM pg_roles
        WHERE rolname IN ('tracker_api', 'tracker_servicio', 'tracker_app')
          AND (
              rolcanlogin <> (rolname = 'tracker_api')
              OR (rolname = 'tracker_api' AND NOT rolinherit)
              OR rolsuper OR rolcreatedb OR rolcreaterole OR rolreplication OR rolbypassrls
          )
    ) THEN
        RAISE EXCEPTION 'Los atributos de los roles de la API no corresponden al despliegue';
    END IF;

    -- Única cadena permitida. El segundo salto requiere SET LOCAL ROLE.
    IF NOT pg_has_role('tracker_api', 'tracker_servicio', 'USAGE')
        OR NOT pg_has_role('tracker_api', 'tracker_app', 'SET')
        OR pg_has_role('tracker_api', 'tracker_app', 'USAGE')
        OR EXISTS (
            SELECT FROM pg_auth_members AS m
            WHERE m.member IN (
                'tracker_api'::regrole, 'tracker_servicio'::regrole, 'tracker_app'::regrole
            )
              AND (
                  m.admin_option OR NOT m.set_option
                  OR NOT (
                      (m.member = 'tracker_api'::regrole
                       AND m.roleid = 'tracker_servicio'::regrole AND m.inherit_option)
                      OR (m.member = 'tracker_servicio'::regrole
                          AND m.roleid = 'tracker_app'::regrole AND NOT m.inherit_option)
                  )
              )
        )
    THEN
        RAISE EXCEPTION 'Las membresías de los roles de la API no corresponden al despliegue';
    END IF;

    -- Fuera de una sesión solo se lee la capacidad. PostGIS instala objetos
    -- propios con permisos públicos que no son tablas de Tracker.
    IF EXISTS (
        SELECT FROM pg_class AS t
        WHERE t.relnamespace = 'public'::regnamespace
          AND t.relkind IN ('r', 'p', 'v', 'm', 'f')
          AND NOT EXISTS (
              SELECT FROM pg_depend AS d
              WHERE d.classid = 'pg_class'::regclass AND d.objid = t.oid AND d.deptype = 'e'
          )
          AND (
              -- Fuera de sesión solo se lee la capacidad y, desde la 0025, lo
              -- que los jobs en segundo plano leen como `tracker_servicio`
              -- (heredado por `tracker_api`): notificaciones, reglas, alertas,
              -- viajes y viaje_tramos. Ninguna escritura directa.
              (t.relname NOT IN ('capacidad_escritura', 'notificaciones', 'reglas',
                                 'alertas', 'viajes', 'viaje_tramos')
               AND has_any_column_privilege('tracker_api', t.oid, 'SELECT'))
              OR has_any_column_privilege('tracker_api', t.oid, 'INSERT, UPDATE')
              OR has_table_privilege('tracker_api', t.oid, 'DELETE, TRUNCATE')
          )
    ) THEN
        RAISE EXCEPTION 'El rol de la API tiene permisos directos sobre datos de Tracker';
    END IF;

    ALTER ROLE tracker_api SET statement_timeout = '15s';
    ALTER ROLE tracker_api SET idle_in_transaction_session_timeout = '30s';
END
$$;
