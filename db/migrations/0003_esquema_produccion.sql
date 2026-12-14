-- ============================================================================
-- 0003_esquema_produccion — PostgreSQL con la forma de producción
-- (specs/migracion-esquema-produccion, R4–R8).
--
-- La fuente es la estructura de la base de producción,
-- db/dev/produccion/estructura.sql (sin filas). Donde no coincide con
-- legacy/bitacora/docker/db/01_schema.sql, manda producción. Diferencias y
-- decisiones: db/migrations/README.md, sección 0003.
--
-- 1. Columnas que producción tiene y 0001 no (R4), y contactos.nombre
--    NOT NULL. Las restricciones nuevas llevan el nombre de producción.
-- ============================================================================

-- ----------------------------------------------------------------------------
-- 1. Columnas de producción (R4)
-- ----------------------------------------------------------------------------
ALTER TABLE usuario_tabs
    ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();

ALTER TABLE despachos
    ADD COLUMN created_by bigint NULL,
    ADD CONSTRAINT fk_despachos_created_by
        FOREIGN KEY (created_by) REFERENCES usuarios (id)
        ON DELETE SET NULL ON UPDATE CASCADE;

ALTER TABLE despacho_origen_destino
    ADD COLUMN cliente_id bigint NULL,
    ADD COLUMN despacho_id bigint NULL,
    ADD CONSTRAINT uk_origen_destino_despacho_id UNIQUE (despacho_id),
    ADD CONSTRAINT fk_origen_destino_cliente
        FOREIGN KEY (cliente_id) REFERENCES clientes (id)
        ON DELETE RESTRICT ON UPDATE CASCADE,
    ADD CONSTRAINT fk_origen_destino_despacho
        FOREIGN KEY (despacho_id) REFERENCES despachos (id)
        ON DELETE SET NULL ON UPDATE CASCADE;

ALTER TABLE informes_guardados
    ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();

ALTER TABLE contactos
    ADD COLUMN departamento varchar(150) NULL,
    ALTER COLUMN nombre SET NOT NULL;

ALTER TABLE migration_map
    ADD COLUMN migrated_at timestamptz NULL DEFAULT now();
