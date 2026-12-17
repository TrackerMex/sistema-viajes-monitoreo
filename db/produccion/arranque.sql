-- R25. Como superusuario en la base de Tracker, antes de migrar.
-- Asignar las contraseñas por separado con \password en psql.
CREATE EXTENSION IF NOT EXISTS postgis;

-- Un nombre existente no basta para entregar la propiedad de la base.
-- PostgreSQL puede conceder ADMIN al creador de un rol sin herencia ni SET.
DO $$
BEGIN
    IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'tracker_owner') THEN
        CREATE ROLE tracker_owner LOGIN CREATEROLE NOSUPERUSER NOCREATEDB
            NOREPLICATION NOBYPASSRLS;
    END IF;

    IF NOT EXISTS (
        SELECT FROM pg_roles
        WHERE rolname = 'tracker_owner' AND rolcanlogin AND rolcreaterole
          AND NOT (rolsuper OR rolcreatedb OR rolreplication OR rolbypassrls)
    ) OR EXISTS (
        SELECT FROM pg_auth_members AS m
        JOIN pg_roles AS grupo ON grupo.oid = m.roleid
        WHERE m.member = 'tracker_owner'::regrole
          AND grupo.rolname NOT IN ('tracker_app', 'tracker_importador')
          AND NOT (
              grupo.rolname IN ('tracker_servicio', 'tracker_api', 'tracker_solicitudes',
                                'tracker_programacion', 'tracker_administracion',
                                'tracker_importacion')
              AND m.admin_option AND NOT m.inherit_option AND NOT m.set_option
          )
    ) THEN
        RAISE EXCEPTION 'tracker_owner no cumple el perfil de permisos de despliegue';
    END IF;

    -- En PostgreSQL 18 pg_database_owner es dueño del esquema public.
    EXECUTE format('ALTER DATABASE %I OWNER TO tracker_owner', current_database());
END
$$;
