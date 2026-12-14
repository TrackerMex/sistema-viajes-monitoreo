-- ============================================================================
-- generar.sql — volumen sintético y determinista para la línea base
-- (R25 de specs/migracion-importador).
--
-- Es una plantilla: scripts/volumen-sintetico reemplaza las marcas {{…}} por
-- los parámetros (siempre números o una fecha validados) y la ejecuta como
-- root en la base elegida de legacy-db. No lo ejecutes a mano.
--
-- Determinista: sin RAND() ni NOW(). Cada fila y cada fecha salen de la fecha
-- ancla y de su índice, así que con los mismos parámetros sobre la misma base
-- inicial deja las mismas filas (mismo CHECKSUM TABLE).
--
-- Solo toca filas con id (o usuario_id) mayor que 100000: el seed y lo demás
-- de la base no se tocan. Antes de insertar borra lo que generó una corrida
-- anterior, así que se puede repetir.
--
-- Filas que agrega (D días, V viajes por día, P viajes el día pico, que es el
-- día ancla, T tramos por viaje, C clientes, U unidades por cliente, N usuarios):
--   clientes C · unidades C·U · usuarios N · usuario_clientes N
--   viajes (D−1)·V + P · viaje_tramos y despachos viajes·T
--   seguimiento_despacho viajes · viaje_incidencias ⌊viajes / 10⌋
-- ============================================================================

SET NAMES utf8mb4;
SET SESSION sql_mode = 'STRICT_TRANS_TABLES,ERROR_FOR_DIVISION_BY_ZERO,NO_ENGINE_SUBSTITUTION';
SET SESSION time_zone = '-06:00';
SET FOREIGN_KEY_CHECKS = 0;

SET @primer_dia = DATE('{{ANCLA}}') - INTERVAL ({{DIAS}} - 1) DAY;

-- Los usuarios generados entran con la contraseña del admin del seed (la de
-- desarrollo): sin seed, el INSERT de usuarios falla por NOT NULL.
SET @clave_admin = (
  SELECT password_hash FROM usuarios WHERE email = 'admin@bitacora.local'
);

-- ── 1. Lo que generó una corrida anterior ──────────────────────────────────
DELETE FROM viaje_incidencias    WHERE id > 100000;
DELETE FROM seguimiento_despacho WHERE id > 100000;
DELETE FROM despachos            WHERE id > 100000;
DELETE FROM viaje_tramos         WHERE id > 100000;
DELETE FROM viajes               WHERE id > 100000;
DELETE FROM usuario_clientes     WHERE usuario_id > 100000;
DELETE FROM usuarios             WHERE id > 100000;
DELETE FROM unidades             WHERE id > 100000;
DELETE FROM clientes             WHERE id > 100000;

-- ── 2. Clientes, unidades y usuarios ───────────────────────────────────────
INSERT INTO clientes (id, nombre, slug, activo, created_at, updated_at)
SELECT 100000 + seq,
       CONCAT('Cliente sintético ', LPAD(seq, 4, '0')),
       CONCAT('cliente-sintetico-', seq),
       1,
       TIMESTAMP(@primer_dia - INTERVAL 30 DAY, '09:00:00'),
       TIMESTAMP(@primer_dia - INTERVAL 30 DAY, '09:00:00')
  FROM seq_1_to_{{CLIENTES}};

INSERT INTO unidades
  (id, cliente_id, economico, placas, operador, telefonos, equipos, activo, created_at, updated_at)
SELECT 100000 + seq,
       100001 + (seq - 1) DIV {{UNIDADES_CLIENTE}},
       CONCAT('S', LPAD(1 + (seq - 1) DIV {{UNIDADES_CLIENTE}}, 4, '0'),
              '-', LPAD(1 + (seq - 1) MOD {{UNIDADES_CLIENTE}}, 3, '0')),
       CONCAT('SIN', LPAD(seq, 5, '0')),
       CONCAT('Operador sintético ', seq),
       CONCAT('442', LPAD(seq, 7, '0')),
       CONCAT('GPS-', LPAD(seq, 6, '0')),
       1,
       TIMESTAMP(@primer_dia - INTERVAL 20 DAY, '09:00:00'),
       TIMESTAMP(@primer_dia - INTERVAL 20 DAY, '09:00:00')
  FROM seq_1_to_{{TOTAL_UNIDADES}};

INSERT INTO usuarios (id, email, password_hash, nombre, role, activo, created_at, updated_at)
SELECT 100000 + seq,
       CONCAT('usuario', seq, '@volumen.local'),
       @clave_admin,
       CONCAT('Usuario sintético ', seq),
       ELT(1 + seq MOD 3, 'lector', 'admin', 'editor'),
       1,
       TIMESTAMP(@primer_dia - INTERVAL 10 DAY, '09:00:00'),
       TIMESTAMP(@primer_dia - INTERVAL 10 DAY, '09:00:00')
  FROM seq_1_to_{{USUARIOS}};

INSERT INTO usuario_clientes (usuario_id, cliente_id, created_at)
SELECT 100000 + seq,
       100001 + (seq - 1) MOD {{CLIENTES}},
       TIMESTAMP(@primer_dia - INTERVAL 10 DAY, '09:00:00')
  FROM seq_1_to_{{USUARIOS}};

-- ── 3. Viajes: V por día y P el día ancla ──────────────────────────────────
-- El viaje k va al cliente (k−1) mod C, a la unidad ((k−1) div C) mod U de
-- ese cliente, y al día min((k−1) div V, D−1).
INSERT INTO viajes
  (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas,
   created_by_usuario_id, created_at, updated_at)
SELECT 100000 + g.k,
       100001 + g.c,
       100001 + g.c * {{UNIDADES_CLIENTE}} + g.u,
       CONCAT('SV-', LPAD(g.k, 7, '0')),
       g.fecha,
       g.fecha,
       ELT(1 + g.k MOD 10, 'cancelado', 'en_curso', 'en_curso', 'planificado',
           'completado', 'completado', 'completado', 'completado', 'completado', 'completado'),
       CONCAT('Viaje sintético ', g.k, ': Querétaro → Monterrey'),
       1,
       TIMESTAMP(g.fecha - INTERVAL 1 DAY, '17:00:00'),
       TIMESTAMP(g.fecha, '21:00:00')
  FROM (SELECT seq AS k,
               (seq - 1) MOD {{CLIENTES}} AS c,
               ((seq - 1) DIV {{CLIENTES}}) MOD {{UNIDADES_CLIENTE}} AS u,
               @primer_dia + INTERVAL LEAST((seq - 1) DIV {{VIAJES_DIA}}, {{DIAS}} - 1) DAY AS fecha
          FROM seq_1_to_{{TOTAL_VIAJES}}) AS g;

-- ── 4. Tramos: T por viaje, el mismo día, cada uno 4 horas después ─────────
INSERT INTO viaje_tramos
  (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones,
   operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada,
   salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real,
   requiere_regreso_origen, gps_estado, gps_timestamp, estado, created_at, updated_at)
SELECT 100000 + x.seq,
       x.viaje,
       x.t,
       CONCAT('RUTA-', LPAD(1 + x.k MOD 50, 2, '0')),
       CONCAT('Patio sintético ', 1 + x.k MOD 12),
       CONCAT('Planta sintética ', 1 + (x.k + x.t) MOD 30),
       CONCAT('CEDIS sintético ', 1 + (x.k * 7 + x.t) MOD 40),
       'Instrucciones de carga sintéticas.',
       CONCAT('GEO-0', 1 + x.k MOD 6),
       -- Programados: 6, 7, 8 y 9 horas después del inicio del tramo (h).
       x.h + INTERVAL 6 HOUR,
       x.h + INTERVAL 7 HOUR,
       x.h + INTERVAL 8 HOUR,
       x.h + INTERVAL 9 HOUR,
       -- Reales, solo en viajes completados: 6 h 10 min, 7 h 5 min,
       -- 8 h 20 min, 9 h 15 min y 9 h 50 min después de h.
       IF(x.estado = 'completado', x.h + INTERVAL 370 MINUTE, NULL),
       IF(x.estado = 'completado', x.h + INTERVAL 425 MINUTE, NULL),
       IF(x.estado = 'completado', x.h + INTERVAL 500 MINUTE, NULL),
       IF(x.estado = 'completado', x.h + INTERVAL 555 MINUTE, NULL),
       IF(x.estado = 'completado', x.h + INTERVAL 590 MINUTE, NULL),
       0,
       IF(x.estado = 'en_curso', 'En ruta', NULL),
       -- GPS, solo en viajes en curso: 6 h 30 min después de h.
       IF(x.estado = 'en_curso', x.h + INTERVAL 390 MINUTE, NULL),
       CASE x.estado
         WHEN 'completado' THEN 'completado'
         WHEN 'cancelado' THEN 'cancelado'
         WHEN 'en_curso' THEN IF(x.t = 1, 'en_curso', 'pendiente')
         ELSE 'pendiente'
       END,
       x.created_at,
       x.updated_at
  FROM (SELECT s.seq, s.k, s.t, v.id AS viaje, v.estado, v.created_at, v.updated_at,
               -- Cada tramo empieza 4 horas después del anterior.
               TIMESTAMP(v.fecha_inicio) + INTERVAL (4 * (s.t - 1)) HOUR AS h
          FROM (SELECT seq,
                       (seq - 1) DIV {{TRAMOS}} + 1 AS k,
                       (seq - 1) MOD {{TRAMOS}} + 1 AS t
                  FROM seq_1_to_{{TOTAL_TRAMOS}}) AS s
          JOIN viajes v ON v.id = 100000 + s.k) AS x;

-- ── 5. Un despacho por tramo, con la clave de obtener_viajes.php ───────────
-- (cliente_id, unidad_id, folio, tramo_numero,
--  fecha_programada = DATE(COALESCE(salida_patio, fecha_inicio)))
INSERT INTO despachos
  (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen,
   lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga,
   salida_carga_programada, descarga_programada, source_system, created_at, updated_at)
SELECT vt.id,
       v.cliente_id,
       v.unidad_id,
       v.folio,
       DATE(COALESCE(vt.salida_patio, v.fecha_inicio)),
       vt.tramo_numero,
       vt.ruta,
       vt.origen,
       vt.lugar_carga,
       vt.destino,
       vt.instrucciones,
       vt.salida_patio,
       vt.cita_carga,
       vt.salida_carga,
       vt.descarga_programada,
       'sintetico',
       vt.created_at,
       vt.updated_at
  FROM viaje_tramos vt
  JOIN viajes v ON v.id = vt.viaje_id
 WHERE vt.id > 100000;

-- ── 6. Un seguimiento por viaje (el de su primer tramo) ────────────────────
INSERT INTO seguimiento_despacho
  (id, cliente_id, despacho_id, folio, unidad, fecha_programada, operador_monitoreo,
   real_carga, real_salida, real_descarga, real_vacio, cita_carga, cita_salida,
   cita_descarga, estatus, observaciones, created_at, updated_at)
SELECT v.id,
       d.cliente_id,
       d.id,
       d.folio,
       u.economico,
       d.fecha_programada,
       vt.operador_monitoreo,
       vt.cita_carga_real,
       vt.salida_carga_real,
       vt.descarga_real,
       vt.vacio_real,
       vt.cita_carga,
       vt.salida_carga,
       vt.descarga_programada,
       IF(v.estado = 'completado', 'Entregado', 'En seguimiento'),
       'Seguimiento sintético',
       vt.created_at,
       vt.updated_at
  FROM viajes v
  JOIN viaje_tramos vt ON vt.viaje_id = v.id AND vt.tramo_numero = 1
  JOIN despachos d ON d.id = vt.id
  JOIN unidades u ON u.id = v.unidad_id
 WHERE v.id > 100000;

-- ── 7. Una incidencia cada 10 viajes, en su primer tramo ───────────────────
INSERT INTO viaje_incidencias
  (id, viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, creado_por, created_at)
SELECT v.id,
       v.id,
       vt.id,
       ELT(1 + (v.id DIV 10) MOD 3, 'Tráfico intenso', 'Revisión en caseta', 'Falla mecánica'),
       ELT(1 + (v.id DIV 10) MOD 3, 'baja', 'media', 'alta'),
       vt.salida_patio + INTERVAL 90 MINUTE,
       CONCAT('Carretera 57 km ', (v.id DIV 10) MOD 300),
       'Incidencia sintética',
       1,
       vt.salida_patio + INTERVAL 95 MINUTE
  FROM viajes v
  JOIN viaje_tramos vt ON vt.viaje_id = v.id AND vt.tramo_numero = 1
 WHERE v.id > 100000 AND (v.id - 100000) MOD 10 = 0;

SET FOREIGN_KEY_CHECKS = 1;
