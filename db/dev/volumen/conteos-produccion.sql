-- ============================================================================
-- conteos-produccion.sql — el volumen de producción en números, para los
-- parámetros de scripts/volumen-sintetico (R25 de specs/migracion-importador).
--
-- Lo corre un humano en la MariaDB de producción con una cuenta de solo
-- lectura, por ejemplo:
--   mariadb --table -h <host> -u <usuario_lectura> -p <base> < db/dev/volumen/conteos-produccion.sql
--
-- Solo hay SELECT de agregados: conteos, promedios, máximos y fechas. Ningún
-- SELECT devuelve un valor de texto de las filas (nombres, correos, folios,
-- notas…), así que la salida se puede pegar tal cual en el chat o en un issue.
--
-- Cómo se traduce a los parámetros de scripts/volumen-sintetico:
--   --dias          dias_con_viajes del bloque 3 (o 730 si hay más historia)
--   --viajes-dia    viajes_por_dia_promedio del bloque 3
--   --viajes-pico   viajes_dia_pico del bloque 3
--   --tramos        tramos_por_viaje_promedio del bloque 4, redondeado
--   --clientes      clientes del bloque 2
--   --unidades      unidades_por_cliente_promedio del bloque 5, redondeado
--   --usuarios      usuarios del bloque 2
--   --ancla         la fecha en que se corre (o ultima_fecha del bloque 3)
-- ============================================================================

-- 1. Filas y tamaño de cada tabla, según information_schema. En InnoDB
--    table_rows es una estimación; los conteos exactos de las tablas que
--    genera el volumen están en el bloque 2.
SELECT table_name AS tabla,
       table_rows AS filas_estimadas,
       ROUND(data_length / 1048576, 1) AS datos_mb,
       ROUND(index_length / 1048576, 1) AS indices_mb
  FROM information_schema.tables
 WHERE table_schema = DATABASE()
   AND table_type = 'BASE TABLE'
 ORDER BY table_name;

-- 2. Conteos exactos de las tablas del volumen.
SELECT (SELECT COUNT(*) FROM clientes) AS clientes,
       (SELECT COUNT(*) FROM clientes WHERE activo = 1) AS clientes_activos,
       (SELECT COUNT(*) FROM unidades) AS unidades,
       (SELECT COUNT(*) FROM usuarios) AS usuarios,
       (SELECT COUNT(*) FROM usuario_clientes) AS usuario_clientes,
       (SELECT COUNT(*) FROM viajes) AS viajes,
       (SELECT COUNT(*) FROM viajes WHERE eliminado_at IS NOT NULL) AS viajes_eliminados,
       (SELECT COUNT(*) FROM viaje_tramos) AS viaje_tramos,
       (SELECT COUNT(*) FROM despachos) AS despachos,
       (SELECT COUNT(*) FROM seguimiento_despacho) AS seguimiento_despacho,
       (SELECT COUNT(*) FROM viaje_incidencias) AS viaje_incidencias;

-- 3. Viajes por día: historia, promedio y día pico (por fecha_inicio).
SELECT COUNT(*) AS dias_con_viajes,
       MIN(dia) AS primera_fecha,
       MAX(dia) AS ultima_fecha,
       ROUND(AVG(viajes), 1) AS viajes_por_dia_promedio,
       MAX(viajes) AS viajes_dia_pico,
       ROUND(AVG(CASE WHEN dia >= CURDATE() - INTERVAL 365 DAY THEN viajes END), 1)
         AS viajes_por_dia_ultimo_anio
  FROM (SELECT fecha_inicio AS dia, COUNT(*) AS viajes
          FROM viajes
         GROUP BY fecha_inicio) AS por_dia;

-- 4. Tramos por viaje.
SELECT ROUND(AVG(tramos), 2) AS tramos_por_viaje_promedio,
       MAX(tramos) AS tramos_por_viaje_maximo
  FROM (SELECT viaje_id, COUNT(*) AS tramos
          FROM viaje_tramos
         GROUP BY viaje_id) AS por_viaje;

-- 5. Unidades por cliente.
SELECT ROUND(AVG(unidades), 1) AS unidades_por_cliente_promedio,
       MAX(unidades) AS unidades_por_cliente_maximo
  FROM (SELECT cliente_id, COUNT(*) AS unidades
          FROM unidades
         GROUP BY cliente_id) AS por_cliente;

-- 6. Usuarios por rol.
SELECT role AS rol, COUNT(*) AS usuarios
  FROM usuarios
 GROUP BY role
 ORDER BY role;
