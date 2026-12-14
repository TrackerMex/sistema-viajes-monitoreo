-- ============================================================================
-- Escenario de las fotografías de paridad (specs/migracion-inventario-legacy)
--
-- Se carga después de 01_schema.sql, 02_seed.sql y planificador.sql, con el
-- reloj de MariaDB fijo en la fecha ancla: 2026-12-11 12:00:00 -06:00
-- (SET time_zone = '-06:00'; SET timestamp = 1797012000). Así CURDATE() es
-- 2026-12-11 y NOW() es el mediodía de ese día, al cargar y al grabar.
--
-- Usuarios que suma (las contraseñas son las de desarrollo del seed; los
-- hashes se copian de los usuarios del seed, no se escriben aquí):
--   lector.bajio@bitacora.local  / lector123  lector  cliente 2        lector-un-cliente
--   editor.bajio@bitacora.local  / editor123  editor  cliente 2        editor-un-cliente
--   sin.clientes@bitacora.local  / lector123  lector  sin clientes     lector-sin-clientes
--   inactivo@bitacora.local      / lector123  lector  cliente 1, activo = 0  usuario-inactivo
--
-- Solo correos de dominios reservados (.local y example.com).
-- Los viajes que no deben salir como notificación llevan
-- created_by_usuario_id = 1 (admin), como los del seed.
-- ============================================================================

SET NAMES utf8mb4;

SET @hoy    = CURDATE();
SET @ayer   = CURDATE() - INTERVAL 1 DAY;
SET @hace2  = CURDATE() - INTERVAL 2 DAY;
SET @manana = CURDATE() + INTERVAL 1 DAY;
SET @en3    = CURDATE() + INTERVAL 3 DAY;

-- ── Clientes ────────────────────────────────────────────────────────────────
-- Un cliente inactivo, sin usuarios: no debe salir en ningún listado.
INSERT INTO clientes (id, nombre, slug, activo) VALUES
  (3, 'Transportes Sierra Gorda', 'transportes-sierra-gorda', 0);

-- ── Operadores y unidades del cliente 2 ─────────────────────────────────────
INSERT INTO operadores (id, cliente_id, nombre, telefonos, activo) VALUES
  (3, 2, 'Alberto Nava Ruiz',     NULL,         1),
  (4, 2, 'Operador Dado de Baja', '4770000000', 0);

INSERT INTO unidades (id, cliente_id, economico, placas, operador, telefonos, equipos, activo,
operador_id) VALUES
  (4, 2, 'LB-202', 'GTO2026', 'Alberto Nava Ruiz',     NULL,         'GPS-77121', 1, 3),
  (5, 2, 'LB-209', 'GTO2099', 'Operador Dado de Baja', '4770000000', 'GPS-77129', 0, 4);

-- ── Usuarios ────────────────────────────────────────────────────────────────
INSERT INTO usuarios (id, email, password_hash, nombre, role, activo)
SELECT 4, 'lector.bajio@bitacora.local', password_hash, 'Lector Bajío', 'lector', 1
  FROM usuarios WHERE id = 3;
INSERT INTO usuarios (id, email, password_hash, nombre, role, activo)
SELECT 5, 'editor.bajio@bitacora.local', password_hash, 'Editor Bajío', 'editor', 1
  FROM usuarios WHERE id = 2;
INSERT INTO usuarios (id, email, password_hash, nombre, role, activo)
SELECT 6, 'sin.clientes@bitacora.local', password_hash, 'Lector Sin Clientes', 'lector', 1
  FROM usuarios WHERE id = 3;
INSERT INTO usuarios (id, email, password_hash, nombre, role, activo)
SELECT 7, 'inactivo@bitacora.local', password_hash, 'Lector Inactivo', 'lector', 0
  FROM usuarios WHERE id = 3;

INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES
  (4, 2),
  (5, 2),
  (7, 1);

INSERT INTO usuario_tabs (usuario_id, tab_index) VALUES
  (4, 3), (4, 5);

-- ── Viajes ──────────────────────────────────────────────────────────────────
--  5: cliente 2, LB-201, hoy, en curso, capturado por editor.bajio a las 09:00
--  6: cliente 2, LB-202, hoy a mañana, planificado, capturado por editor.bajio a
--     las 10:00; un tramo cancelado y otro en la papelera
--  7: cliente 2, LB-201, ayer, en la papelera (borrado por admin)
--  8: cliente 1, TN-102, mañana, en la papelera (sin usuario que lo borró)
--  9: cliente 1, TN-101, en tres días, sin usuario creador
-- 10: cliente 1, TN-102, ayer, con created_at y updated_at guardados en UTC
-- 11: cliente 2, LB-209 (unidad inactiva), ayer
INSERT INTO viajes
  (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas,
   created_by_usuario_id, created_at, updated_at,
   eliminado_at, eliminado_por_usuario_id, eliminado_motivo)
VALUES
  (5, 2, 3, 'LB-0202', @hoy, @hoy, 'en_curso', 'Traslado León - Querétaro',
   5, NOW() - INTERVAL 3 HOUR, NOW() - INTERVAL 3 HOUR, NULL, NULL, NULL),
  (6, 2, 4, 'LB-0203', @hoy, @manana, 'planificado', NULL,
   5, NOW() - INTERVAL 2 HOUR, NOW() - INTERVAL 2 HOUR, NULL, NULL, NULL),
  (7, 2, 3, 'LB-0290', @ayer, @ayer, 'planificado', 'Capturado dos veces',
   1, NOW() - INTERVAL 30 HOUR, NOW() - INTERVAL 1 DAY,
   NOW() - INTERVAL 1 DAY, 1, 'Viaje capturado dos veces'),
  (8, 1, 2, 'TN-0103', @manana, @manana, 'planificado', NULL,
   1, NOW() - INTERVAL 5 HOUR, NOW() - INTERVAL 2 HOUR,
   NOW() - INTERVAL 2 HOUR, NULL, 'Cliente canceló la carga'),
  (9, 1, 1, 'TN-0104', @en3, @en3, 'planificado', 'Capturado sin usuario',
   NULL, NOW() - INTERVAL 4 HOUR, NOW() - INTERVAL 4 HOUR, NULL, NULL, NULL),
  (10, 1, 2, 'TN-0105', @ayer, @ayer, 'completado', 'Guardado con hora UTC',
   1, NOW() + INTERVAL 6 HOUR, NOW() + INTERVAL 6 HOUR, NULL, NULL, NULL),
  (11, 2, 5, 'LB-0204', @ayer, @ayer, 'completado', NULL,
   1, NOW() - INTERVAL 26 HOUR, NOW() - INTERVAL 26 HOUR, NULL, NULL, NULL);

-- ── Tramos ──────────────────────────────────────────────────────────────────
INSERT INTO viaje_tramos
  (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones,
   operador_monitoreo,
   salida_patio, cita_carga, salida_carga, descarga_programada,
   salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real,
   requiere_regreso_origen, regreso_origen_programado, regreso_origen_real,
   gps_estado, gps_timestamp, estado,
   eliminado_at, eliminado_por_usuario_id, eliminado_motivo)
VALUES
  -- Viaje 5 (en curso): el tramo 1 tiene reales y GPS; el 2 queda sin despacho
  (12, 5, 1, 'LEO-QRO', 'Patio León', 'Planta Silao', 'Patio Querétaro',
   'Entregar en andén 2.', 'GEO-02',
   TIMESTAMP(@hoy, '08:00:00'), TIMESTAMP(@hoy, '09:00:00'), TIMESTAMP(@hoy, '10:00:00'),
   TIMESTAMP(@hoy, '18:00:00'),
   TIMESTAMP(@hoy, '08:05:00'), TIMESTAMP(@hoy, '09:10:00'), TIMESTAMP(@hoy, '10:20:00'), NULL,
   NULL,
   0, NULL, NULL, 'Carr. 45D km 120, Gto.', TIMESTAMP(@hoy, '11:45:00'), 'en_curso',
   NULL, NULL, NULL),
  (13, 5, 2, 'QRO-LEO', 'Patio Querétaro', 'Patio Querétaro', 'Patio León',
   NULL, NULL,
   TIMESTAMP(@hoy, '19:00:00'), TIMESTAMP(@hoy, '19:30:00'), TIMESTAMP(@hoy, '20:00:00'),
   TIMESTAMP(@hoy, '23:30:00'),
   NULL, NULL, NULL, NULL, NULL,
   0, NULL, NULL, NULL, NULL, 'pendiente',
   NULL, NULL, NULL),
  -- Viaje 6 (planificado): pendiente, cancelado y uno en la papelera
  (14, 6, 1, 'LEO-AGS', 'Patio León', 'Planta Silao', 'Almacén Aguascalientes',
   'Cita confirmada con almacén.', NULL,
   TIMESTAMP(@hoy, '20:00:00'), TIMESTAMP(@hoy, '21:00:00'), TIMESTAMP(@hoy, '22:00:00'),
   TIMESTAMP(@manana, '02:00:00'),
   NULL, NULL, NULL, NULL, NULL,
   1, TIMESTAMP(@manana, '06:00:00'), NULL, NULL, NULL, 'pendiente',
   NULL, NULL, NULL),
  (15, 6, 2, 'AGS-ZAC', 'Almacén Aguascalientes', 'Almacén Aguascalientes', 'Bodega Zacatecas',
   NULL, NULL,
   TIMESTAMP(@manana, '08:00:00'), TIMESTAMP(@manana, '08:30:00'), TIMESTAMP(@manana, '09:00:00'),
   TIMESTAMP(@manana, '12:00:00'),
   NULL, NULL, NULL, NULL, NULL,
   0, NULL, NULL, NULL, NULL, 'cancelado',
   NULL, NULL, NULL),
  (16, 6, 3, 'ZAC-LEO', 'Bodega Zacatecas', 'Bodega Zacatecas', 'Patio León',
   NULL, NULL,
   TIMESTAMP(@manana, '14:00:00'), TIMESTAMP(@manana, '14:30:00'), TIMESTAMP(@manana, '15:00:00'),
   TIMESTAMP(@manana, '19:00:00'),
   NULL, NULL, NULL, NULL, NULL,
   0, NULL, NULL, NULL, NULL, 'pendiente',
   NOW() - INTERVAL 1 HOUR, 1, 'Tramo capturado por error'),
  -- Viaje 7 (papelera)
  (17, 7, 1, 'LEO-AGS', 'Patio León', 'Planta Silao', 'Almacén Aguascalientes',
   NULL, NULL,
   TIMESTAMP(@ayer, '06:00:00'), TIMESTAMP(@ayer, '07:00:00'), TIMESTAMP(@ayer, '08:00:00'),
   TIMESTAMP(@ayer, '12:00:00'),
   NULL, NULL, NULL, NULL, NULL,
   0, NULL, NULL, NULL, NULL, 'pendiente',
   NULL, NULL, NULL),
  -- Viaje 8 (papelera)
  (18, 8, 1, 'QRO-CEL', 'Patio Querétaro', 'Almacén El Marqués', 'Bodega Celaya',
   NULL, NULL,
   TIMESTAMP(@manana, '05:00:00'), TIMESTAMP(@manana, '06:00:00'), TIMESTAMP(@manana, '07:00:00'),
   TIMESTAMP(@manana, '10:00:00'),
   NULL, NULL, NULL, NULL, NULL,
   0, NULL, NULL, NULL, NULL, 'pendiente',
   NULL, NULL, NULL),
  -- Viaje 9 (sin usuario creador)
  (19, 9, 1, 'QRO-SLP', 'Patio Querétaro', 'Planta San Juan del Río', 'Almacén San Luis Potosí',
   NULL, NULL,
   TIMESTAMP(@en3, '05:00:00'), TIMESTAMP(@en3, '06:30:00'), TIMESTAMP(@en3, '08:00:00'),
   TIMESTAMP(@en3, '12:00:00'),
   NULL, NULL, NULL, NULL, NULL,
   0, NULL, NULL, NULL, NULL, 'pendiente',
   NULL, NULL, NULL),
  -- Viaje 10 (completado, guardado en UTC)
  (20, 10, 1, 'QRO-CEL', 'Patio Querétaro', 'Almacén El Marqués', 'Bodega Celaya',
   NULL, 'GEO-01',
   TIMESTAMP(@ayer, '05:00:00'), TIMESTAMP(@ayer, '06:30:00'), TIMESTAMP(@ayer, '08:00:00'),
   TIMESTAMP(@ayer, '11:00:00'),
   TIMESTAMP(@ayer, '05:10:00'), TIMESTAMP(@ayer, '06:45:00'), TIMESTAMP(@ayer, '08:20:00'),
   TIMESTAMP(@ayer, '11:15:00'), TIMESTAMP(@ayer, '11:50:00'),
   0, NULL, NULL, NULL, NULL, 'completado',
   NULL, NULL, NULL),
  -- Viaje 11 (unidad inactiva)
  (21, 11, 1, 'LEO-AGS', 'Patio León', 'Planta Silao', 'Almacén Aguascalientes',
   NULL, 'GEO-02',
   TIMESTAMP(@ayer, '06:00:00'), TIMESTAMP(@ayer, '07:00:00'), TIMESTAMP(@ayer, '08:00:00'),
   TIMESTAMP(@ayer, '12:00:00'),
   TIMESTAMP(@ayer, '06:00:00'), TIMESTAMP(@ayer, '07:05:00'), TIMESTAMP(@ayer, '08:10:00'),
   TIMESTAMP(@ayer, '12:10:00'), TIMESTAMP(@ayer, '12:40:00'),
   0, NULL, NULL, NULL, NULL, 'completado',
   NULL, NULL, NULL);

-- ── Despachos ───────────────────────────────────────────────────────────────
-- Uno por tramo nuevo, con la llave del LEFT JOIN de obtener_viajes.php,
-- salvo el tramo 13: su despacho_id queda nulo.
INSERT INTO despachos
  (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga,
   destino,
   instrucciones, salida_patio_programada, cita_carga, salida_carga_programada,
   descarga_programada, source_system)
SELECT vt.id, v.cliente_id, v.unidad_id, v.folio,
       DATE(COALESCE(vt.salida_patio, v.fecha_inicio)), vt.tramo_numero,
       vt.ruta, vt.origen, vt.lugar_carga, vt.destino, vt.instrucciones,
       vt.salida_patio, vt.cita_carga, vt.salida_carga, vt.descarga_programada, 'seed'
  FROM viaje_tramos vt
  INNER JOIN viajes v ON v.id = vt.viaje_id
 WHERE vt.id >= 12 AND vt.id <> 13
 ORDER BY vt.id;

-- Despachos en la papelera: el del tramo 16 y los de los viajes 7 y 8.
UPDATE despachos d
  JOIN viaje_tramos vt ON vt.id = d.id
  JOIN viajes v ON v.id = vt.viaje_id
   SET d.eliminado_at = COALESCE(vt.eliminado_at, v.eliminado_at),
       d.eliminado_por_usuario_id = COALESCE(vt.eliminado_por_usuario_id,
       v.eliminado_por_usuario_id),
       d.eliminado_motivo = COALESCE(vt.eliminado_motivo, v.eliminado_motivo)
 WHERE d.id IN (16, 17, 18);

-- Un despacho capturado y editado en el Planificador.
UPDATE despachos
   SET source_system = 'planificador',
       planificador_creado_at = NOW() - INTERVAL 2 HOUR,
       planificador_editado_at = NOW() - INTERVAL 1 HOUR,
       planificador_editado_por_usuario_id = 5,
       planificador_campos_editados = '["cita_carga","instrucciones"]'
 WHERE id = 14;

-- lector.bajio lee el despacho 6 (lector_emails y lectores no salen vacíos).
INSERT INTO despacho_lectores (despacho_id, usuario_id) VALUES (6, 4);

-- ── Incidencias de viaje y reapertura ───────────────────────────────────────
INSERT INTO viaje_incidencias (viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas,
creado_por) VALUES
  (3, 7,  'Retén de revisión', 'baja',  TIMESTAMP(@hace2, '16:00:00'), 'Carr. 45 km 80, Ags.',
   'Revisión de rutina, 15 min', 1),
  (5, 12, 'Falla mecánica',    'alta',  TIMESTAMP(@hoy, '09:30:00'),   'Carr. 45D km 110, Gto.',
   'Cambio de llanta', 1);

INSERT INTO viaje_reaperturas (viaje_id, usuario_id, estado_previo, motivo, tramo_ids,
created_at) VALUES
  (3, 1, 'completado', 'Se corrigió la hora de descarga del tramo 2', '[7]',
   NOW() - INTERVAL 1 DAY);

-- ── Seguimiento legacy ──────────────────────────────────────────────────────
INSERT INTO seguimiento_despacho
  (id, cliente_id, despacho_id, folio, unidad, fecha_programada, operador_monitoreo,
   gps_estado, gps_timestamp, real_salida_unidad, real_carga, real_salida, real_descarga,
   real_vacio,
   requiere_regreso_origen, regreso_origen_programado, regreso_origen_real,
   cita_salida_unidad, cita_carga, cita_salida, cita_descarga,
   confirmacion_entrega, estatus, estatus_especial, observaciones)
VALUES
  -- Cliente 2, despacho 6 (viaje 3, tramo 1)
  (2, 2, 6, 'LB-0201', 'LB-201', @hace2, 'GEO-02',
   'Llegó a destino', TIMESTAMP(@hace2, '12:15:00'),
   TIMESTAMP(@hace2, '06:00:00'), TIMESTAMP(@hace2, '07:10:00'), TIMESTAMP(@hace2, '08:45:00'),
   TIMESTAMP(@hace2, '12:20:00'), TIMESTAMP(@hace2, '13:00:00'),
   1, TIMESTAMP(@hace2, '19:00:00'), TIMESTAMP(@hace2, '19:20:00'),
   TIMESTAMP(@hace2, '06:00:00'), TIMESTAMP(@hace2, '07:00:00'), TIMESTAMP(@hace2, '08:30:00'),
   TIMESTAMP(@hace2, '12:00:00'),
   'Recibido por almacén', 'Despacho realizado', 'Regreso a origen', 'Sin novedades'),
  -- Sin cliente propio: lo toma del despacho 12 (cliente 2)
  (3, NULL, 12, 'LB-0202', 'LB-201', @hoy, 'GEO-02',
   'En ruta', TIMESTAMP(@hoy, '11:45:00'),
   TIMESTAMP(@hoy, '08:05:00'), TIMESTAMP(@hoy, '09:10:00'), TIMESTAMP(@hoy, '10:20:00'), NULL,
   NULL,
   0, NULL, NULL,
   TIMESTAMP(@hoy, '08:00:00'), TIMESTAMP(@hoy, '09:00:00'), TIMESTAMP(@hoy, '10:00:00'),
   TIMESTAMP(@hoy, '18:00:00'),
   NULL, 'En tránsito', NULL, NULL),
  -- Sin cliente ni despacho: solo lo ve admin
  (4, NULL, NULL, 'ZZ-0001', 'ZZ-001', @ayer, 'GEO-03',
   NULL, NULL, NULL, NULL, NULL, NULL, NULL,
   0, NULL, NULL, NULL, NULL, NULL, NULL,
   NULL, 'Programado', NULL, 'Registro histórico sin despacho');

INSERT INTO seguimiento_incidencias (seguimiento_id, tipo, severidad, fecha, direccion) VALUES
  (1, 'Tráfico intenso', 'media', TIMESTAMP(@hoy, '07:30:00'), 'Carr. 57 km 15, Qro.'),
  (2, 'Retén de revisión', 'baja', TIMESTAMP(@hace2, '16:00:00'), 'Carr. 45 km 80, Ags.');

-- ── Origen y destino de despachos ───────────────────────────────────────────
INSERT INTO despacho_origen_destino (folio, unidad, fecha_programada, origen, lugar_carga,
destino) VALUES
  ('TN-0102', 'TN-102', @hoy,   'Patio Querétaro', 'Almacén El Marqués', 'Bodega Celaya'),
  ('LB-0201', 'LB-201', @hace2, 'Patio León',      NULL,                 'Almacén Aguascalientes'),
  ('ZZ-0001', 'ZZ-001', @ayer,  'Patio Querétaro', 'Patio Querétaro',    'Bodega Celaya');

-- ── Solicitudes de edición de tramo ─────────────────────────────────────────
-- Seis por atender (4 pendiente, 2 en_revision) y tres atendidas.
INSERT INTO solicitudes_edicion_tramo
  (id, despacho_id, cliente_id, solicitado_por_usuario_id, estado, motivo,
   campos_solicitados, valores_actuales, valores_aplicados, comentario_admin,
   revisado_por_usuario_id, created_at, reviewed_at, applied_at, cancelled_at)
VALUES
  (1, 6, 2, 5, 'pendiente', 'La planta movió la cita',
   '{"cita_carga": "2026-12-09 07:30:00"}', '{"cita_carga": "2026-12-09 07:00:00"}',
   NULL, NULL, NULL, NOW() - INTERVAL 1 HOUR, NULL, NULL, NULL),
  (2, 12, 2, 5, 'pendiente', 'Cambio de destino',
   '{"destino": "Patio Querétaro Norte", "campo_desconocido": "se ignora"}',
   '{"destino": "Patio Querétaro Centro"}',
   NULL, NULL, NULL, NOW() - INTERVAL 2 HOUR, NULL, NULL, NULL),
  (3, 3, 1, 1, 'pendiente', 'Agregar instrucciones',
   '{"instrucciones": "Llamar antes de llegar"}', '{"instrucciones": null}',
   NULL, NULL, NULL, NOW() - INTERVAL 3 HOUR, NULL, NULL, NULL),
  (4, 17, 2, NULL, 'pendiente', 'Solicitud de un usuario dado de baja',
   '{"ruta": "LEO-AGS-2"}', '{"ruta": "LEO-AGS"}',
   NULL, NULL, NULL, NOW() - INTERVAL 4 HOUR, NULL, NULL, NULL),
  (5, 4, 1, 2, 'en_revision', 'Ajustar la salida de carga',
   '{"salida_carga_programada": "2026-12-11 14:30:00"}',
   '{"salida_carga_programada": "2026-12-11 14:00:00"}',
   NULL, NULL, NULL, NOW() - INTERVAL 5 HOUR, NULL, NULL, NULL),
  (6, 14, 2, 5, 'en_revision', 'Cambiar lugar de carga',
   '{"lugar_carga": "Planta Silao 2"}', '{"lugar_carga": "Planta Silao"}',
   NULL, NULL, NULL, NOW() - INTERVAL 6 HOUR, NULL, NULL, NULL),
  (7, 7, 2, 5, 'aplicada', 'Corregir la descarga',
   '{"descarga_programada": "2026-12-09 18:30:00"}',
   '{"descarga_programada": "2026-12-09 18:00:00"}',
   '{"descarga_programada": "2026-12-09 18:30:00"}', 'Aplicada', 1,
   NOW() - INTERVAL 2 DAY, NOW() - INTERVAL 31 HOUR, NOW() - INTERVAL 30 HOUR, NULL),
  (8, 6, 2, 5, 'rechazada', 'Cambiar origen',
   '{"origen": "Patio Irapuato"}', '{"origen": "Patio León"}',
   NULL, 'El origen no cambia en este viaje', 1,
   NOW() - INTERVAL 3 DAY, NOW() - INTERVAL 50 HOUR, NULL, NULL),
  (9, 5, 1, 2, 'cancelada', 'Ya no hace falta',
   '{"cita_carga": "2026-12-11 19:45:00"}', '{"cita_carga": "2026-12-11 19:30:00"}',
   NULL, NULL, NULL,
   NOW() - INTERVAL 4 DAY, NULL, NULL, NOW() - INTERVAL 70 HOUR);

-- ── Catálogo de rutas del cliente 2 ─────────────────────────────────────────
INSERT INTO tramos_catalogo
  (cliente_id, etiqueta, ruta, origen, lugar_carga, destino, firma_ruta,
   veces_usada, es_favorito, activo, origen_tipo, ultima_vez_usada)
VALUES
  (2, 'LEO-QRO', 'LEO-QRO', 'Patio León', 'Planta Silao', 'Patio Querétaro',
   'patio león|planta silao|patio querétaro', 5, 1, 1, 'manual', '2026-12-10 09:00:00'),
  (2, 'AGS-LEO (oculta)', 'AGS-LEO', 'Almacén Aguascalientes', 'Almacén Aguascalientes',
   'Patio León',
   'almacén aguascalientes|almacén aguascalientes|patio león', 2, 0, 0, 'manual',
   '2026-12-09 14:00:00'),
  (2, 'QRO-LEO', 'QRO-LEO', 'Patio Querétaro', 'Patio Querétaro', 'Patio León',
   'patio querétaro|patio querétaro|patio león', 2, 0, 1, 'historial', '2026-12-08 19:00:00');

-- ── Importación desde Excel ─────────────────────────────────────────────────
INSERT INTO import_plantillas_excel
  (id, cliente_id, nombre, mapeo_json, encabezados_json, activo, created_by_usuario_id, created_at,
   updated_at)
VALUES
  (1, 2, 'Plantilla principal',
   '{"unidad": "Económico", "fecha_inicio": "Fecha", "origen": "Origen", "destino": "Destino"}',
   '["Económico", "Fecha", "Origen", "Destino"]', 1, 1,
   NOW() - INTERVAL 10 DAY, NOW() - INTERVAL 2 DAY),
  (2, 2, 'Plantilla diciembre',
   '{"unidad": "Unidad", "folio": "Folio", "fecha_inicio": "Fecha de salida", "ruta": "Ruta"}',
   '["Unidad", "Folio", "Fecha de salida", "Ruta"]', 1, 1,
   NOW() - INTERVAL 5 DAY, NOW() - INTERVAL 1 DAY),
  (3, 2, 'Plantilla vieja',
   '{"unidad": "Eco"}', '["Eco"]', 0, 1,
   NOW() - INTERVAL 40 DAY, NOW() - INTERVAL 30 DAY),
  (4, 1, 'Plantilla principal',
   '{"unidad": "Unidad", "fecha_inicio": "Fecha"}', '["Unidad", "Fecha"]', 1, 1,
   NOW() - INTERVAL 20 DAY, NOW() - INTERVAL 3 DAY);

INSERT INTO import_lotes
  (id, cliente_id, plantilla_id, usuario_id, archivo_nombre, hoja_nombre,
   total_filas, filas_validas, filas_error, filas_duplicadas, viajes_creados, tramos_creados,
   estado, resumen_json, created_at)
VALUES
  (1, 2, 1, 1, 'programacion-noviembre.xlsx', 'Hoja1',
   3, 2, 1, 0, 2, 2, 'importado', '{"filas": 3, "validas": 2, "errores": 1}',
   NOW() - INTERVAL 7 DAY);

INSERT INTO import_lote_errores (lote_id, fila, campo, mensaje, valor_original, severidad,
created_at) VALUES
  (1, 4, 'unidad', 'La unidad no existe en el cliente', 'LB-999', 'error', NOW() - INTERVAL 7 DAY);

-- ── Informes guardados ──────────────────────────────────────────────────────
INSERT INTO informes_guardados
  (id, cliente_id, created_by_usuario_id, titulo, fecha_creacion, fecha_despacho,
   total_despachos, a_tiempo, con_retraso, en_ruta, programados, total_incidencias,
   datos_informe, operador_monitoreo)
VALUES
  (1, 1, 1, 'Informe Transportes del Norte', TIMESTAMP(@hoy, '09:00:00'), @hoy,
   3, 1, 0, 1, 1, 1, '[{"folio": "TN-0102", "estado": "a_tiempo"}]', 'GEO-01'),
  (2, 2, 1, 'Informe Logística Bajío', TIMESTAMP(@ayer, '18:00:00'), @ayer,
   1, 0, 1, 0, 0, 0, '[{"folio": "LB-0290", "estado": "con_retraso"}]', 'GEO-02'),
  (3, 2, 4, 'Informe del lector Bajío', TIMESTAMP(@hoy, '10:00:00'), @hoy,
   2, 1, 0, 1, 0, 1, '[{"folio": "LB-0202", "estado": "en_ruta"}]', NULL),
  (4, NULL, 1, 'Informe sin cliente', TIMESTAMP(@hace2, '08:00:00'), @hace2,
   0, 0, 0, 0, 0, 0, '[]', NULL);

-- ── Directorio de monitoreo y números de emergencia ─────────────────────────
INSERT INTO directorio_monitoreo
  (cliente_id, nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones, activo)
VALUES
  (2, 'Mariana Torres', 'Coordinadora de embarques', 'Logística', 'Alta',
   '4775000010; 4775000011 / 4775000012, 4775000013', 'embarques@example.com',
   'Avisar cambios de cita', NULL, 1),
  (2, 'Contacto Dado de Baja', 'Supervisor', 'Almacén', 'Normal',
   '4775000099', 'baja@example.com', NULL, 'Ya no trabaja con el cliente', 0);

INSERT INTO numeros_emergencia_estado (estado, municipio, numero) VALUES
  ('jalisco', 'guadalajara', ' 33 3668 1800 '),
  (NULL, NULL, NULL);
