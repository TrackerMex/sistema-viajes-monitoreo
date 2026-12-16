-- R25. Como superusuario en la base de Tracker, antes de migrar.
-- Asignar las contraseñas por separado con \password en psql.
CREATE EXTENSION IF NOT EXISTS postgis;

DO $$
BEGIN
    CREATE ROLE tracker_owner LOGIN CREATEROLE NOSUPERUSER NOCREATEDB
        NOREPLICATION NOBYPASSRLS;
EXCEPTION
    WHEN duplicate_object THEN NULL;
END
$$;

-- En PostgreSQL 18 pg_database_owner es dueño del esquema public.
DO $$
BEGIN
    EXECUTE format('ALTER DATABASE %I OWNER TO tracker_owner', current_database());
END
$$;
