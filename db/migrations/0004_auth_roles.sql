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
