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
-- 2. Ensanches (R5): ninguna columna más estrecha que en producción. Donde la
--    columna tenía ci_ai, el COLLATE va explícito: cambiar el tipo sin él
--    deja la collation por omisión.
-- 3. Columnas que PostgreSQL tiene y producción no (R6): vienen de
--    01_schema.sql y quedan NULL sin DEFAULT hasta migracion-limpieza, para
--    que al importar producción no lleven la hora de la importación ni otro
--    valor inventado. El trigger de migration_map.updated_at se queda.
-- 4. Únicas de producción (R7), con toda columna de texto en ci_ai. La de
--    operadores es parcial (WHERE activo): el nombre es único solo entre los
--    activos (pregunta 3). De las dos únicas idénticas de tramos_catalogo
--    (cliente_id, firma_ruta), PostgreSQL ya tiene una.
-- 5. Claves foráneas de producción (R8), con su nombre y su ON DELETE (una FK
--    sin cláusula en MariaDB es RESTRICT). unidades.cliente_id pasa de
--    CASCADE a RESTRICT, como en producción.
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

-- ----------------------------------------------------------------------------
-- 2. Ensanches (R5)
-- ----------------------------------------------------------------------------
ALTER TABLE seguimiento_incidencias
    ALTER COLUMN tipo TYPE varchar(255),
    ALTER COLUMN direccion TYPE text;

ALTER TABLE directorio_monitoreo
    ALTER COLUMN prioridad TYPE varchar(190);

ALTER TABLE clientes
    ALTER COLUMN slug TYPE varchar(160) COLLATE ci_ai;

ALTER TABLE unidades
    ALTER COLUMN economico TYPE varchar(100) COLLATE ci_ai,
    ALTER COLUMN placas TYPE varchar(100) COLLATE ci_ai,
    ALTER COLUMN telefonos TYPE text,
    ALTER COLUMN equipos TYPE text;

ALTER TABLE despachos
    ALTER COLUMN ruta TYPE varchar(150),
    ALTER COLUMN origen TYPE text,
    ALTER COLUMN lugar_carga TYPE text,
    ALTER COLUMN destino TYPE text;

ALTER TABLE despacho_origen_destino
    ALTER COLUMN unidad TYPE varchar(100) COLLATE ci_ai,
    ALTER COLUMN origen TYPE text,
    ALTER COLUMN destino TYPE text;

ALTER TABLE numeros_emergencia_estado
    ALTER COLUMN estado TYPE varchar(255),
    ALTER COLUMN municipio TYPE varchar(255);

ALTER TABLE usuario_tabs
    ALTER COLUMN tab_index TYPE integer;

-- ----------------------------------------------------------------------------
-- 3. Columnas sin dato en producción (R6)
-- ----------------------------------------------------------------------------
ALTER TABLE contactos
    ALTER COLUMN telefono DROP DEFAULT,
    ALTER COLUMN correo DROP DEFAULT,
    ALTER COLUMN notas DROP DEFAULT,
    ALTER COLUMN activo DROP NOT NULL,
    ALTER COLUMN activo DROP DEFAULT,
    ALTER COLUMN created_at DROP NOT NULL,
    ALTER COLUMN created_at DROP DEFAULT;

ALTER TABLE despacho_origen_destino
    ALTER COLUMN lugar_carga DROP DEFAULT,
    ALTER COLUMN created_at DROP NOT NULL,
    ALTER COLUMN created_at DROP DEFAULT;

ALTER TABLE migration_map
    ALTER COLUMN created_at DROP NOT NULL,
    ALTER COLUMN created_at DROP DEFAULT,
    ALTER COLUMN updated_at DROP NOT NULL,
    ALTER COLUMN updated_at DROP DEFAULT;

ALTER TABLE seguimiento_incidencias
    ALTER COLUMN created_at DROP NOT NULL,
    ALTER COLUMN created_at DROP DEFAULT;

-- ----------------------------------------------------------------------------
-- 4. Únicas (R7)
-- ----------------------------------------------------------------------------
ALTER TABLE viaje_tramos
    ADD CONSTRAINT uq_viaje_tramo UNIQUE (viaje_id, tramo_numero);

-- Global, como en producción. La columna sigue admitiendo NULL: el origen de
-- desarrollo no la tiene, y una única de PostgreSQL admite varios NULL.
ALTER TABLE directorio_monitoreo
    ALTER COLUMN legacy_key TYPE varchar(190) COLLATE ci_ai,
    ADD CONSTRAINT uq_directorio_monitoreo_legacy_key UNIQUE (legacy_key);

-- La de 0001 (3 columnas) era más estricta que la de producción.
ALTER TABLE migration_map
    DROP CONSTRAINT uq_migration_map_source,
    ALTER COLUMN target_table TYPE varchar(64) COLLATE ci_ai,
    ADD CONSTRAINT uk_migration_map_source
        UNIQUE (source_system, source_entity, source_key, target_table);

CREATE UNIQUE INDEX uk_cliente_nombre ON operadores (cliente_id, nombre) WHERE activo;

-- ----------------------------------------------------------------------------
-- 5. Claves foráneas (R8)
-- ----------------------------------------------------------------------------
ALTER TABLE viajes
    ADD CONSTRAINT fk_viajes_created_by
        FOREIGN KEY (created_by_usuario_id) REFERENCES usuarios (id)
        ON DELETE SET NULL ON UPDATE CASCADE;

ALTER TABLE seguimiento_despacho
    ADD CONSTRAINT fk_seguimiento_cliente
        FOREIGN KEY (cliente_id) REFERENCES clientes (id)
        ON DELETE RESTRICT ON UPDATE CASCADE;

ALTER TABLE informes_guardados
    ADD CONSTRAINT fk_informes_cliente
        FOREIGN KEY (cliente_id) REFERENCES clientes (id)
        ON DELETE RESTRICT ON UPDATE CASCADE,
    ADD CONSTRAINT fk_informes_created_by_usuario
        FOREIGN KEY (created_by_usuario_id) REFERENCES usuarios (id)
        ON DELETE SET NULL ON UPDATE RESTRICT;

ALTER TABLE contactos
    ADD CONSTRAINT fk_contactos_cliente
        FOREIGN KEY (cliente_id) REFERENCES clientes (id)
        ON DELETE RESTRICT ON UPDATE CASCADE;

ALTER TABLE unidades
    DROP CONSTRAINT fk_unidades_cliente,
    ADD CONSTRAINT fk_unidades_cliente
        FOREIGN KEY (cliente_id) REFERENCES clientes (id)
        ON DELETE RESTRICT ON UPDATE CASCADE;
