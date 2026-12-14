-- Datos INVENTADOS con la forma de producción (migracion-esquema-produccion,
-- R13). Se cargan sobre db/dev/produccion/estructura.sql. Ningún valor sale
-- de un volcado real: los correos son de example.com y los textos largos se
-- arman con REPEAT.
--
-- Cubre lo que pide R13 y nada más:
-- - al menos una fila en cada una de las 30 tablas, también en las excluidas;
-- - un valor en cada una de las 7 columnas de R4;
-- - en cada columna que ensancha R5, un valor con la longitud máxima que
--   admite producción (más de 255 caracteres en las que pasan a text).
-- Las huérfanas y las fechas implausibles van en las pruebas de R10 y R12.

SET NAMES utf8mb4;
SET time_zone = '-06:00';

INSERT INTO clientes (id, nombre, slug, activo, permite_viajes_simultaneos)
VALUES (1, 'Transportes Sintéticos', CONCAT('transportes-', REPEAT('s', 148)), 1, 0);

INSERT INTO usuarios (id, email, password_hash, nombre, role, activo)
VALUES (1, 'monitorista@example.com', 'hash-inventado', 'Monitorista Uno', 'lector', 1);

INSERT INTO usuario_clientes (usuario_id, cliente_id, created_at)
VALUES (1, 1, '2026-12-01 09:00:00');

-- R4: usuario_tabs.created_at. R5: tab_index llega a INT(11).
INSERT INTO usuario_tabs (usuario_id, tab_index, created_at)
VALUES (1, 2147483647, '2026-12-01 09:00:00');

INSERT INTO operadores (id, cliente_id, nombre, telefonos, activo)
VALUES (1, 1, 'Operador Uno', 'sin teléfono', 1);

-- R5: economico y placas de 100; telefonos y equipos de más de 255.
INSERT INTO unidades
    (id, cliente_id, economico, placas, operador, operador_id, telefonos, equipos, activo)
VALUES (
    1, 1,
    CONCAT('ECO-', REPEAT('1', 96)),
    CONCAT('PLA-', REPEAT('A', 96)),
    'Operador Uno', 1,
    CONCAT('tel ', REPEAT('t', 296)),
    CONCAT('equipo ', REPEAT('e', 293)),
    1
);

INSERT INTO viajes
    (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas,
     created_by_usuario_id, created_at, updated_at)
VALUES (1, 1, 1, 'SINT-0001', '2026-12-01', '2026-12-02', 'en_curso', 'Viaje inventado',
        1, '2026-12-01 08:00:00', '2026-12-01 08:00:00');

INSERT INTO viaje_tramos
    (id, viaje_id, tramo_numero, origen, lugar_carga, destino, ruta, salida_patio,
     cita_carga, salida_carga, descarga_programada, salida_patio_real, estado,
     created_at, updated_at)
VALUES (1, 1, 1, 'Origen inventado', 'Andén 1', 'Destino inventado', 'Ruta inventada',
        '2026-12-01 09:00:00', '2026-12-01 10:00:00', '2026-12-01 12:00:00',
        '2026-12-01 18:00:00', '2026-12-01 09:05:00', 'en_curso',
        '2026-12-01 08:00:00', '2026-12-01 09:05:00');

INSERT INTO viaje_incidencias
    (id, viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, creado_por, created_at)
VALUES (1, 1, 1, 'retraso', 'media', '2026-12-01 11:00:00', 'Km 10', 'Nota inventada', 1,
        '2026-12-01 11:00:00');

INSERT INTO viaje_reaperturas
    (id, viaje_id, usuario_id, estado_previo, motivo, tramo_ids, created_at)
VALUES (1, 1, 1, 'completado', 'Reapertura inventada', '[1]', '2026-12-02 08:00:00');

-- R4: despachos.created_by. R5: ruta de 150; origen, lugar_carga y destino de
-- más de 255.
INSERT INTO despachos
    (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen,
     lugar_carga, destino, source_system, legacy_key, created_by)
VALUES (
    1, 1, 1, 'SINT-0001', '2026-12-01', 1,
    CONCAT('ruta ', REPEAT('r', 145)),
    CONCAT('origen ', REPEAT('o', 293)),
    CONCAT('carga ', REPEAT('c', 294)),
    CONCAT('destino ', REPEAT('d', 292)),
    'planificador', 'despacho-sintetico-1', 1
);

INSERT INTO despacho_lectores (despacho_id, usuario_id, created_at)
VALUES (1, 1, '2026-12-01 09:00:00');

-- R4: cliente_id y despacho_id. R5: unidad de 100; origen y destino de más
-- de 255.
INSERT INTO despacho_origen_destino
    (id, cliente_id, despacho_id, folio, unidad, fecha_programada, origen, destino)
VALUES (
    1, 1, 1, 'SINT-0001',
    CONCAT('ECO-', REPEAT('1', 96)),
    '2026-12-01',
    CONCAT('origen ', REPEAT('o', 293)),
    CONCAT('destino ', REPEAT('d', 292))
);

INSERT INTO solicitudes_edicion_tramo
    (id, despacho_id, cliente_id, solicitado_por_usuario_id, estado, motivo,
     campos_solicitados, valores_actuales, created_at)
VALUES (1, 1, 1, 1, 'pendiente', 'Cambio inventado', '["cita_carga"]', '{"cita_carga": null}',
        '2026-12-01 09:30:00');

INSERT INTO seguimiento_despacho
    (id, cliente_id, despacho_id, folio, unidad, fecha_programada, operador_monitoreo,
     estatus, cita_carga)
VALUES (1, 1, 1, 'SINT-0001', 'ECO-1', '2026-12-01', 'GEO-01', 'En ruta',
        '2026-12-01 10:00:00');

-- R5: tipo de 255 y direccion de más de 255.
INSERT INTO seguimiento_incidencias (id, seguimiento_id, tipo, severidad, fecha, direccion)
VALUES (
    1, 1,
    CONCAT('tipo ', REPEAT('i', 250)),
    'media', '2026-12-01 11:00:00',
    CONCAT('direccion ', REPEAT('k', 290))
);

INSERT INTO tramos_catalogo
    (id, cliente_id, etiqueta, ruta, origen, destino, origen_tipo, firma_ruta,
     veces_usada, ultima_vez_usada, es_favorito, activo)
VALUES (1, 1, 'SINT-RUTA', 'Ruta inventada', 'Origen inventado', 'Destino inventado',
        'manual', 'firma-sintetica-1', 1, '2026-12-01 18:00:00', 1, 1);

-- R5: prioridad de 190.
INSERT INTO directorio_monitoreo
    (id, cliente_id, nombre, cargo, area, prioridad, telefonos, correos, activo, legacy_key)
VALUES (1, 1, 'Contacto de monitoreo', 'Jefe de tráfico', 'Tráfico',
        CONCAT('prioridad ', REPEAT('p', 180)), 'sin teléfono', 'trafico@example.com', 1,
        'directorio-sintetico-1');

-- R4: contactos.departamento.
INSERT INTO contactos (id, cliente_id, nombre, cargo, departamento)
VALUES (1, 1, 'Contacto Uno', 'Coordinador', 'Logística');

INSERT INTO contacto_correos (id, contacto_id, correo)
VALUES (1, 1, 'contacto@example.com');

INSERT INTO contacto_telefonos (id, contacto_id, telefono)
VALUES (1, 1, 'sin-numero');

INSERT INTO import_plantillas_excel
    (id, cliente_id, nombre, mapeo_json, encabezados_json, activo, created_by_usuario_id)
VALUES (1, 1, 'Plantilla inventada', '{"folio": "A"}', '["Folio"]', 1, 1);

INSERT INTO import_lotes
    (id, cliente_id, plantilla_id, usuario_id, archivo_nombre, total_filas, filas_validas,
     estado, resumen_json)
VALUES (1, 1, 1, 1, 'viajes-inventados.xlsx', 1, 1, 'aplicado', '{"filas": 1}');

-- Excluida (R9): no se lee y queda vacía en PostgreSQL.
INSERT INTO import_lote_errores (id, lote_id, fila, campo, mensaje, severidad)
VALUES (1, 1, 1, 'folio', 'Error inventado', 'error');

-- R4: informes_guardados.created_at. Los totales admiten NULL en producción,
-- pero no tienen ninguno, y en PostgreSQL son NOT NULL (el análisis, C).
INSERT INTO informes_guardados
    (id, cliente_id, created_by_usuario_id, titulo, fecha_creacion, fecha_despacho,
     total_despachos, a_tiempo, con_retraso, en_ruta, programados, total_incidencias,
     datos_informe, created_at)
VALUES (1, 1, 1, 'Informe inventado', '2026-12-01 20:00:00', '2026-12-01',
        1, 1, 0, 0, 0, 1, '{"despachos": []}', '2026-12-01 20:00:00');

-- R4: migration_map.migrated_at.
INSERT INTO migration_map
    (id, source_system, source_cliente, source_entity, source_key, target_table, target_id,
     migrated_at)
VALUES (1, 'planificador', 'Transportes Sintéticos', 'viaje', 'clave-sintetica-1', 'viajes',
        1, '2026-12-01 07:00:00');

-- R5: estado y municipio de 255.
INSERT INTO numeros_emergencia_estado (id, estado, municipio, numero)
VALUES (1, CONCAT('estado ', REPEAT('e', 248)), CONCAT('municipio ', REPEAT('m', 245)), 911);

-- Excluidas (R9): respaldos que no se leen.
INSERT INTO backup_cierre_caida_20260930_viajes (id, cliente_id, unidad_id, folio, fecha_inicio)
VALUES (1, 1, 1, 'SINT-0001', '2026-12-01');

INSERT INTO backup_cierre_caida_20260930_tramos (id, viaje_id, tramo_numero)
VALUES (1, 1, 1);

INSERT INTO migracion_backup_corp_oj011_20260826 (tabla, registro_id, unidad_id_original)
VALUES ('viajes', 1, 1);
