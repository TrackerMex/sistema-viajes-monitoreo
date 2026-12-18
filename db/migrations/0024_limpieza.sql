-- ============================================================================
-- 0024_limpieza — retiro de las tablas del importador y de la sincronización
-- (migracion-limpieza, R3/R4).
--
-- 1. `migration_map` e `importador_corridas` ya nadie las usa: el importador
--    y el refresco se retiraron del código. Se sueltan sin tocar
--    `0002_importador.sql` (histórico).
-- 2. `tracker_ultimo_refresco()` pasa a devolver NULL: `GET /api/v2/fase`
--    conserva su forma con `ultimo_refresco` nulo y `atrasado` falso (R3).
-- 3. `tocar_updated_at()` se conserva: la usan los disparadores de las
--    tablas vivas de `0001_base.sql`.
-- ============================================================================

DROP TABLE IF EXISTS migration_map;
DROP TABLE IF EXISTS importador_corridas;

CREATE OR REPLACE FUNCTION tracker_ultimo_refresco() RETURNS timestamptz
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
    SELECT NULL::timestamptz
$$;
REVOKE ALL ON FUNCTION tracker_ultimo_refresco() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION tracker_ultimo_refresco() TO tracker_app, tracker_servicio;
