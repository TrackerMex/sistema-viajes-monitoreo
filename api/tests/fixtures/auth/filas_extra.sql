-- ============================================================================
-- Filas que el escenario de paridad no trae (specs/migracion-auth-roles, R16 y
-- R17). Se cargan en PostgreSQL después de importar el escenario, para que el
-- cliente A (1) y el cliente B (2) tengan al menos una fila en cada una de las
-- 26 tablas con RLS, y para tener filas con cliente_id NULL, que solo ve
-- monitoreo. Datos inventados; ids desde 900 para no chocar con el escenario.
-- ============================================================================

INSERT INTO contactos (id, cliente_id, nombre, correo) VALUES
    (900, 1, 'Contacto de A', 'contacto.a@example.com'),
    (901, 2, 'Contacto de B', 'contacto.b@example.com'),
    (902, NULL, 'Contacto sin cliente', NULL);

INSERT INTO despacho_origen_destino (id, cliente_id, folio, unidad, fecha_programada, origen,
    destino) VALUES
    (900, 1, 'TN-9900', 'TN-101', '2026-12-12', 'Querétaro', 'Monterrey'),
    (901, 2, 'LB-9901', 'LB-201', '2026-12-09', 'León', 'Celaya');

INSERT INTO import_lotes (id, cliente_id, usuario_id, archivo_nombre, estado) VALUES
    (900, 1, 1, 'programacion-a.xlsx', 'preview');

INSERT INTO import_lote_errores (lote_id, fila, campo, mensaje) VALUES
    (900, 2, 'folio', 'Folio vacío'),
    ((SELECT min(id) FROM import_lotes WHERE cliente_id = 2), 3, 'unidad', 'Unidad desconocida');

INSERT INTO notificaciones (id, tipo, cliente_id, creador_usuario_id, lote_fecha, total_viajes,
    registrado_at) VALUES
    (900, 'viajes_nuevos', 1, 2, '2026-12-11', 1, '2026-12-11 12:00:00-06'),
    (901, 'viajes_nuevos', 2, 5, '2026-12-11', 1, '2026-12-11 12:00:00-06');

INSERT INTO notificacion_viajes (viaje_id, notificacion_id) VALUES
    (1, 900),
    (3, 901);

INSERT INTO notificacion_lecturas (usuario_id, notificacion_id, viajes_leidos) VALUES
    (3, 900, 1),
    (4, 901, 1);

INSERT INTO viaje_reaperturas (id, viaje_id, usuario_id, estado_previo, motivo, tramo_ids) VALUES
    (900, 2, 1, 'completado', 'Reapertura de prueba', '[]');

INSERT INTO seguimiento_despacho (id, cliente_id, folio, unidad, fecha_programada) VALUES
    (900, NULL, 'SIN-CLIENTE', 'XX-001', '2026-12-11');

INSERT INTO informes_guardados (id, cliente_id, titulo, fecha_despacho) VALUES
    (900, NULL, 'Informe sin cliente', '2026-12-11');
