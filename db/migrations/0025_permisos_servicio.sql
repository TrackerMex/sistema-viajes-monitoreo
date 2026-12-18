-- ============================================================================
-- 0025_permisos_servicio — lo que los jobs en segundo plano leen como
-- `tracker_servicio` (corrección de la limpieza; jobs de la 12 y la 18).
--
-- Los jobs corren como `tracker_servicio` **sin** `SET LOCAL ROLE
-- tracker_app` (con INHERIT FALSE no hereda los permisos de la sesión), así
-- que todo lo que leen o ejecutan fuera de una función `SECURITY DEFINER`
-- necesita su propio GRANT:
--
-- 1. Detector de planificaciones (0014): su función acotada escribe como el
--    dueño, pero el repaso posterior (`concursos` en
--    `api/src/casos/notificaciones/detectar_planificaciones.rs`) lee
--    `notificaciones` como servicio. Sin SELECT, cada pasada tras detectar
--    fallaba con 42501 y no emitía el evento (R19 de la 17).
-- 2. Motor de reglas (0019): la pasada lee `reglas` (umbrales), `alertas`
--    (activas), `viajes` y `viaje_tramos` (entradas), y aplica disparos con
--    las funciones `SECURITY DEFINER` ya concedidas. Sin SELECT en esas
--    tablas, cada pasada moría en `reglas::listar`.
-- 3. La limpieza de supresiones del motor era un DELETE directo como
--    servicio: pasa a la función acotada
--    `tracker_motor_limpiar_supresiones(claves text[], alcances text[])`,
--    `SECURITY DEFINER` y con EXECUTE solo para `tracker_servicio`, para no
--    abrir ningún DELETE nuevo.
--
-- Sin secuencias: ningún job inserta directo (todo WRITE va por las
-- funciones `SECURITY DEFINER` del dueño, que usan sus secuencias), así que
-- no se concede USAGE sobre ninguna. Nada para `tracker_app` cambia.
-- ============================================================================

GRANT SELECT ON notificaciones, reglas, alertas, viajes, viaje_tramos
    TO tracker_servicio;

CREATE FUNCTION tracker_motor_limpiar_supresiones(claves text[], alcances text[])
    RETURNS bigint
    LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE
    borradas bigint;
BEGIN
    DELETE FROM motor_supresiones s
     USING reglas r
     WHERE s.regla_id = r.id
       AND NOT EXISTS (
           SELECT 1 FROM unnest(COALESCE(claves, '{}'::text[]),
                                 COALESCE(alcances, '{}'::text[])) AS v(clave, alcance)
            WHERE v.clave = r.clave AND v.alcance = s.alcance
       );
    GET DIAGNOSTICS borradas = ROW_COUNT;
    RETURN borradas;
END;
$$;
REVOKE ALL ON FUNCTION tracker_motor_limpiar_supresiones(text[], text[]) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_motor_limpiar_supresiones(text[], text[])
    TO tracker_servicio;
