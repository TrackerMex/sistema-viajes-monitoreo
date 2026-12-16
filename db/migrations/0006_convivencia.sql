-- migracion-convivencia-lectura, R11, R12, R20 y R25.
-- Los roles y sus membresías son globales. Otras bases de prueba del mismo
-- clúster pueden estar aplicando la misma migración en paralelo (como 0004).
DO $$
BEGIN
    CREATE ROLE tracker_servicio NOLOGIN;
EXCEPTION
    WHEN duplicate_object OR unique_violation THEN NULL;
END
$$;

-- Fuera de la transacción de usuario el servidor no hereda los permisos
-- sobre datos de negocio. Dentro usa SET LOCAL ROLE tracker_app con RLS.
DO $$
BEGIN
    GRANT tracker_app TO tracker_servicio WITH INHERIT FALSE, SET TRUE;
EXCEPTION
    WHEN duplicate_object OR unique_violation THEN NULL;
END
$$;

GRANT USAGE ON SCHEMA public TO tracker_servicio;
GRANT EXECUTE ON FUNCTION tracker_acceso_por_clerk(text) TO tracker_servicio;

CREATE TABLE capacidad_escritura (
    unica        boolean PRIMARY KEY DEFAULT true CHECK (unica),
    encendida    boolean NOT NULL DEFAULT false,
    cambiada_at  timestamptz NOT NULL DEFAULT now(),
    cambiada_por text NOT NULL DEFAULT 'instalación'
);
INSERT INTO capacidad_escritura DEFAULT VALUES;
GRANT SELECT ON capacidad_escritura TO tracker_app, tracker_servicio;

-- Solo el dueño (o el rol de despliegue con permisos explícitos en el corte)
-- puede hacer el cambio. Espera tanto a los escritores como a los comandos.
CREATE FUNCTION tracker_cambiar_fase(encender boolean, por text) RETURNS void
    LANGUAGE plpgsql SECURITY INVOKER SET search_path = public, pg_temp AS $$
BEGIN
    -- CLAVE_FASE («trackfas») de api/src/db/fase.rs.
    PERFORM pg_advisory_xact_lock(0x7472_6163_6b66_6173);
    UPDATE capacidad_escritura
       SET encendida = encender, cambiada_at = clock_timestamp(), cambiada_por = por
     WHERE unica;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'Falta la capacidad de escritura';
    END IF;
END
$$;
REVOKE ALL ON FUNCTION tracker_cambiar_fase(boolean, text) FROM PUBLIC;

-- Solo sale la marca del origen, nunca los resúmenes de la importación.
-- iniciada_at es el inicio de la corrida en 0002. El id desempata.
CREATE INDEX idx_importador_corridas_ultimo_refresco
    ON importador_corridas (iniciada_at DESC, id DESC) WHERE codigo_salida = 0;

CREATE FUNCTION tracker_ultimo_refresco() RETURNS timestamptz
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
    SELECT marca_origen FROM public.importador_corridas
     WHERE codigo_salida = 0
     ORDER BY iniciada_at DESC, id DESC LIMIT 1
$$;
REVOKE ALL ON FUNCTION tracker_ultimo_refresco() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_ultimo_refresco() TO tracker_app, tracker_servicio;
