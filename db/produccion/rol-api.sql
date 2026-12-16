-- R25. Como tracker_owner, una vez aplicadas las migraciones por ese rol.
-- Fijar la contraseña aparte con \password en psql. El servidor usa este
-- login, nunca el del dueño que migra e importa.
DO $$
BEGIN
    CREATE ROLE tracker_api LOGIN INHERIT NOSUPERUSER NOCREATEDB NOCREATEROLE
        NOREPLICATION NOBYPASSRLS;
EXCEPTION
    WHEN duplicate_object THEN NULL;
END
$$;

-- El siguiente salto (tracker_servicio a tracker_app) corta la herencia.
GRANT tracker_servicio TO tracker_api WITH INHERIT TRUE, SET TRUE;
ALTER ROLE tracker_api SET statement_timeout = '15s';
ALTER ROLE tracker_api SET idle_in_transaction_session_timeout = '30s';
