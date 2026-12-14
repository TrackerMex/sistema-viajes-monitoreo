-- ============================================================================
-- 0002_importador — lo que necesita el importador MariaDB → PostgreSQL
-- (specs/migracion-importador). Se retira en migracion-limpieza.
--
-- 1. importador_corridas: una fila por corrida (R22). La marca de la última
--    corrida correcta es la ventana del modo incremental (R20).
-- 2. tocar_updated_at(): dentro de la transacción del importador
--    (SET LOCAL tracker.importando = 'si') no toca updated_at, para conservar
--    el del origen (R11, R21).
-- ============================================================================

CREATE TABLE importador_corridas (
    id            bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    modo          text        NOT NULL CHECK (modo IN ('completo', 'incremental')),
    iniciada_at   timestamptz NOT NULL,
    terminada_at  timestamptz NOT NULL,
    codigo_salida smallint    NOT NULL CHECK (codigo_salida BETWEEN 0 AND 4),
    -- Hora de MariaDB al abrir el snapshot. Solo la lleva una corrida
    -- confirmada: la de una fallida no cuenta para la ventana (R22).
    marca_origen  timestamptz NULL,
    -- Resumen por tabla (R17), sin valores de columnas del origen (R15).
    resumen       jsonb       NOT NULL,
    CONSTRAINT ck_importador_corridas_marca
        CHECK (marca_origen IS NULL OR codigo_salida = 0),
    CONSTRAINT ck_importador_corridas_orden
        CHECK (terminada_at >= iniciada_at)
);

COMMENT ON TABLE importador_corridas IS
    'Corridas de tracker-api importar (migracion-importador). Se borra en migracion-limpieza.';

-- La última corrida correcta (ventana del incremental y, más adelante, la
-- hora del último refresco en la interfaz).
CREATE INDEX idx_importador_corridas_correctas
    ON importador_corridas (id DESC)
    WHERE codigo_salida = 0;

-- Igual que en 0001_base.sql, salvo la primera condición. Cualquier sesión
-- podría fijar tracker.importando, pero solo evita que se toque updated_at:
-- no salta ningún permiso (riesgo aceptado en docs/security.md).
CREATE OR REPLACE FUNCTION tocar_updated_at() RETURNS trigger
    LANGUAGE plpgsql
AS $$
BEGIN
    IF current_setting('tracker.importando', true) = 'si' THEN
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
