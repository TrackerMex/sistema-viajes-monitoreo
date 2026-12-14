-- Estructura de la base de producción, sin filas
-- (specs/migracion-esquema-produccion, R1 y R2). Solo CREATE TABLE y ALTER TABLE.
-- No se edita a mano: se regenera con
--   bash scripts/estructura-produccion <volcado>
-- Generado: 2026-12-14
-- Servidor de origen: MariaDB 12.3.4

CREATE TABLE `backup_cierre_caida_20260930_tramos` (
  `id` int(10) UNSIGNED NOT NULL DEFAULT 0,
  `viaje_id` int(10) UNSIGNED NOT NULL,
  `tramo_numero` tinyint(3) UNSIGNED NOT NULL DEFAULT 1,
  `origen` varchar(255) DEFAULT NULL,
  `lugar_carga` varchar(255) DEFAULT NULL,
  `destino` varchar(255) DEFAULT NULL,
  `ruta` varchar(500) DEFAULT NULL,
  `instrucciones` text DEFAULT NULL,
  `operador_monitoreo` varchar(20) DEFAULT NULL,
  `gps_estado` text DEFAULT NULL,
  `gps_timestamp` datetime DEFAULT NULL,
  `salida_patio` datetime DEFAULT NULL,
  `salida_patio_real` datetime DEFAULT NULL,
  `cita_carga` datetime DEFAULT NULL,
  `cita_carga_real` datetime DEFAULT NULL,
  `salida_carga` datetime DEFAULT NULL,
  `salida_carga_real` datetime DEFAULT NULL,
  `descarga_programada` datetime DEFAULT NULL,
  `descarga_real` datetime DEFAULT NULL,
  `vacio_real` datetime DEFAULT NULL,
  `requiere_regreso_origen` tinyint(1) NOT NULL DEFAULT 0,
  `regreso_origen_programado` datetime DEFAULT NULL,
  `regreso_origen_real` datetime DEFAULT NULL,
  `estado` enum('pendiente','en_curso','completado','cancelado') NOT NULL DEFAULT 'pendiente',
  `created_at` datetime NOT NULL DEFAULT current_timestamp(),
  `updated_at` datetime NOT NULL DEFAULT current_timestamp() ON UPDATE current_timestamp(),
  `eliminado_at` datetime DEFAULT NULL,
  `eliminado_por_usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `eliminado_motivo` varchar(255) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `backup_cierre_caida_20260930_viajes` (
  `id` int(10) UNSIGNED NOT NULL DEFAULT 0,
  `cliente_id` int(10) UNSIGNED NOT NULL,
  `unidad_id` int(10) UNSIGNED NOT NULL,
  `folio` varchar(100) NOT NULL DEFAULT '',
  `fecha_inicio` date NOT NULL,
  `fecha_fin` date DEFAULT NULL,
  `estado` enum('planificado','en_curso','completado','cancelado') NOT NULL DEFAULT 'planificado',
  `notas` text DEFAULT NULL,
  `created_by_usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `created_at` datetime NOT NULL DEFAULT current_timestamp(),
  `updated_at` datetime NOT NULL DEFAULT current_timestamp() ON UPDATE current_timestamp(),
  `eliminado_at` datetime DEFAULT NULL,
  `eliminado_por_usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `eliminado_motivo` varchar(255) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `clientes` (
  `id` int(10) UNSIGNED NOT NULL,
  `nombre` varchar(150) NOT NULL,
  `slug` varchar(160) NOT NULL,
  `activo` tinyint(1) NOT NULL DEFAULT 1,
  `permite_viajes_simultaneos` tinyint(1) NOT NULL DEFAULT 0,
  `created_at` timestamp NULL DEFAULT current_timestamp(),
  `updated_at` timestamp NULL DEFAULT current_timestamp() ON UPDATE current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `contactos` (
  `id` int(11) NOT NULL,
  `cliente_id` int(10) UNSIGNED DEFAULT NULL,
  `nombre` varchar(150) NOT NULL,
  `cargo` varchar(150) DEFAULT NULL,
  `departamento` varchar(150) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `contacto_correos` (
  `id` int(11) NOT NULL,
  `contacto_id` int(11) NOT NULL,
  `correo` varchar(255) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `contacto_telefonos` (
  `id` int(11) NOT NULL,
  `contacto_id` int(11) NOT NULL,
  `telefono` varchar(20) NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `despachos` (
  `id` int(10) UNSIGNED NOT NULL,
  `cliente_id` int(10) UNSIGNED NOT NULL,
  `unidad_id` int(10) UNSIGNED NOT NULL,
  `folio` varchar(100) NOT NULL DEFAULT '',
  `fecha_programada` date NOT NULL,
  `tramo_numero` int(11) NOT NULL DEFAULT 1,
  `ruta` varchar(150) NOT NULL DEFAULT '',
  `origen` text DEFAULT NULL,
  `lugar_carga` text DEFAULT NULL,
  `destino` text DEFAULT NULL,
  `instrucciones` text DEFAULT NULL,
  `eliminado_at` datetime DEFAULT NULL,
  `eliminado_por_usuario_id` int(11) DEFAULT NULL,
  `eliminado_motivo` varchar(255) DEFAULT NULL,
  `salida_patio_programada` datetime DEFAULT NULL,
  `cita_carga` datetime DEFAULT NULL,
  `salida_carga_programada` datetime DEFAULT NULL,
  `descarga_programada` datetime DEFAULT NULL,
  `source_system` varchar(40) NOT NULL DEFAULT 'planificador',
  `legacy_key` varchar(190) DEFAULT NULL,
  `created_by` int(10) UNSIGNED DEFAULT NULL,
  `created_at` timestamp NULL DEFAULT current_timestamp(),
  `updated_at` timestamp NULL DEFAULT current_timestamp() ON UPDATE current_timestamp(),
  `planificador_creado_at` datetime DEFAULT NULL,
  `planificador_editado_at` datetime DEFAULT NULL,
  `planificador_editado_por_usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `planificador_campos_editados` text DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `despacho_lectores` (
  `despacho_id` int(10) UNSIGNED NOT NULL,
  `usuario_id` int(10) UNSIGNED NOT NULL,
  `created_at` timestamp NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `despacho_origen_destino` (
  `id` int(11) NOT NULL,
  `cliente_id` int(10) UNSIGNED DEFAULT NULL,
  `despacho_id` int(10) UNSIGNED DEFAULT NULL,
  `folio` varchar(100) NOT NULL,
  `unidad` varchar(100) NOT NULL,
  `fecha_programada` date NOT NULL,
  `origen` text NOT NULL DEFAULT '',
  `destino` text NOT NULL DEFAULT '',
  `updated_at` timestamp NULL DEFAULT current_timestamp() ON UPDATE current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `directorio_monitoreo` (
  `id` int(11) NOT NULL,
  `cliente_id` int(11) NOT NULL,
  `nombre` varchar(150) NOT NULL,
  `cargo` varchar(120) DEFAULT NULL,
  `area` varchar(120) DEFAULT NULL,
  `prioridad` varchar(190) DEFAULT NULL,
  `telefonos` text DEFAULT NULL,
  `correos` text DEFAULT NULL,
  `acciones` text DEFAULT NULL,
  `observaciones` text DEFAULT NULL,
  `activo` tinyint(1) NOT NULL DEFAULT 1,
  `legacy_key` varchar(190) NOT NULL,
  `created_at` timestamp NOT NULL DEFAULT current_timestamp(),
  `updated_at` timestamp NOT NULL DEFAULT current_timestamp() ON UPDATE current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `import_lotes` (
  `id` int(10) UNSIGNED NOT NULL,
  `cliente_id` int(10) UNSIGNED NOT NULL,
  `plantilla_id` int(10) UNSIGNED DEFAULT NULL,
  `usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `archivo_nombre` varchar(255) DEFAULT NULL,
  `hoja_nombre` varchar(120) DEFAULT NULL,
  `total_filas` int(10) UNSIGNED NOT NULL DEFAULT 0,
  `filas_validas` int(10) UNSIGNED NOT NULL DEFAULT 0,
  `filas_error` int(10) UNSIGNED NOT NULL DEFAULT 0,
  `filas_duplicadas` int(10) UNSIGNED NOT NULL DEFAULT 0,
  `viajes_creados` int(10) UNSIGNED NOT NULL DEFAULT 0,
  `tramos_creados` int(10) UNSIGNED NOT NULL DEFAULT 0,
  `estado` varchar(30) NOT NULL DEFAULT 'preview',
  `resumen_json` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin DEFAULT NULL CHECK (json_valid(`resumen_json`)),
  `created_at` timestamp NOT NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `import_lote_errores` (
  `id` int(10) UNSIGNED NOT NULL,
  `lote_id` int(10) UNSIGNED NOT NULL,
  `fila` int(10) UNSIGNED NOT NULL DEFAULT 0,
  `campo` varchar(80) DEFAULT NULL,
  `mensaje` varchar(255) NOT NULL,
  `valor_original` text DEFAULT NULL,
  `severidad` varchar(20) NOT NULL DEFAULT 'error',
  `created_at` timestamp NOT NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `import_plantillas_excel` (
  `id` int(10) UNSIGNED NOT NULL,
  `cliente_id` int(10) UNSIGNED NOT NULL,
  `nombre` varchar(120) NOT NULL DEFAULT 'Plantilla principal',
  `mapeo_json` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL CHECK (json_valid(`mapeo_json`)),
  `encabezados_json` longtext CHARACTER SET utf8mb4 COLLATE utf8mb4_bin DEFAULT NULL CHECK (json_valid(`encabezados_json`)),
  `activo` tinyint(1) NOT NULL DEFAULT 1,
  `created_by_usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `created_at` timestamp NOT NULL DEFAULT current_timestamp(),
  `updated_at` timestamp NOT NULL DEFAULT current_timestamp() ON UPDATE current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `informes_guardados` (
  `id` int(11) NOT NULL,
  `cliente_id` int(10) UNSIGNED DEFAULT NULL,
  `created_by_usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `titulo` varchar(255) NOT NULL,
  `fecha_creacion` datetime DEFAULT current_timestamp(),
  `fecha_despacho` date DEFAULT NULL,
  `total_despachos` int(11) DEFAULT NULL,
  `a_tiempo` int(11) DEFAULT NULL,
  `con_retraso` int(11) DEFAULT NULL,
  `en_ruta` int(11) DEFAULT NULL,
  `programados` int(11) DEFAULT NULL,
  `total_incidencias` int(11) DEFAULT NULL,
  `datos_informe` longtext NOT NULL,
  `operador_monitoreo` varchar(50) DEFAULT NULL,
  `created_at` timestamp NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `migracion_backup_corp_oj011_20260826` (
  `tabla` varchar(32) NOT NULL,
  `registro_id` int(10) UNSIGNED NOT NULL,
  `unidad_id_original` int(10) UNSIGNED NOT NULL,
  `respaldado_at` datetime NOT NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `migration_map` (
  `id` bigint(20) UNSIGNED NOT NULL,
  `source_system` varchar(40) NOT NULL,
  `source_cliente` varchar(150) NOT NULL DEFAULT '',
  `source_entity` varchar(40) NOT NULL,
  `source_key` varchar(190) NOT NULL,
  `target_table` varchar(40) NOT NULL,
  `target_id` bigint(20) UNSIGNED NOT NULL,
  `migrated_at` timestamp NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `numeros_emergencia_estado` (
  `id` int(11) NOT NULL,
  `estado` varchar(255) DEFAULT NULL,
  `municipio` varchar(255) DEFAULT NULL,
  `numero` bigint(20) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `operadores` (
  `id` int(10) UNSIGNED NOT NULL,
  `cliente_id` int(10) UNSIGNED NOT NULL COMMENT 'Cliente propietario (multi-tenant)',
  `nombre` varchar(120) NOT NULL COMMENT 'Nombre completo del operador',
  `telefonos` varchar(100) DEFAULT NULL COMMENT 'Telefono(s) de contacto',
  `activo` tinyint(1) NOT NULL DEFAULT 1 COMMENT 'Soft delete: 1=activo, 0=eliminado',
  `created_at` timestamp NULL DEFAULT current_timestamp(),
  `updated_at` timestamp NULL DEFAULT current_timestamp() ON UPDATE current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci COMMENT='Catalogo de operadores reutilizables por cliente';

CREATE TABLE `seguimiento_despacho` (
  `id` int(11) NOT NULL,
  `cliente_id` int(10) UNSIGNED DEFAULT NULL,
  `despacho_id` int(10) UNSIGNED DEFAULT NULL,
  `folio` varchar(50) DEFAULT NULL,
  `unidad` varchar(50) DEFAULT NULL,
  `fecha_programada` date DEFAULT NULL,
  `operador_monitoreo` varchar(50) DEFAULT NULL,
  `gps_estado` varchar(50) DEFAULT NULL,
  `gps_timestamp` datetime DEFAULT NULL,
  `real_salida_unidad` datetime DEFAULT NULL,
  `real_carga` datetime DEFAULT NULL,
  `real_salida` datetime DEFAULT NULL,
  `real_descarga` datetime DEFAULT NULL,
  `real_vacio` datetime DEFAULT NULL,
  `requiere_regreso_origen` tinyint(1) NOT NULL DEFAULT 0,
  `regreso_origen_programado` datetime DEFAULT NULL,
  `regreso_origen_real` datetime DEFAULT NULL,
  `cita_salida_unidad` datetime DEFAULT NULL,
  `cita_carga` datetime DEFAULT NULL,
  `cita_salida` datetime DEFAULT NULL,
  `cita_descarga` datetime DEFAULT NULL,
  `confirmacion_entrega` varchar(5) DEFAULT NULL,
  `estatus` varchar(50) DEFAULT NULL,
  `estatus_especial` varchar(50) DEFAULT NULL,
  `observaciones` text DEFAULT NULL,
  `created_at` timestamp NULL DEFAULT current_timestamp(),
  `updated_at` timestamp NULL DEFAULT current_timestamp() ON UPDATE current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `seguimiento_incidencias` (
  `id` int(11) NOT NULL,
  `seguimiento_id` int(11) DEFAULT NULL,
  `tipo` varchar(255) DEFAULT NULL,
  `severidad` varchar(20) DEFAULT NULL,
  `fecha` datetime DEFAULT NULL,
  `direccion` text DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `solicitudes_edicion_tramo` (
  `id` int(10) UNSIGNED NOT NULL,
  `despacho_id` int(10) UNSIGNED NOT NULL,
  `cliente_id` int(10) UNSIGNED NOT NULL,
  `solicitado_por_usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `estado` enum('pendiente','en_revision','aplicada','rechazada','cancelada') NOT NULL DEFAULT 'pendiente',
  `motivo` varchar(500) NOT NULL,
  `campos_solicitados` longtext NOT NULL,
  `valores_actuales` longtext NOT NULL,
  `valores_aplicados` longtext DEFAULT NULL,
  `comentario_admin` varchar(500) DEFAULT NULL,
  `revisado_por_usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `created_at` datetime NOT NULL DEFAULT current_timestamp(),
  `reviewed_at` datetime DEFAULT NULL,
  `applied_at` datetime DEFAULT NULL,
  `cancelled_at` datetime DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `tramos_catalogo` (
  `id` int(10) UNSIGNED NOT NULL,
  `cliente_id` int(10) UNSIGNED NOT NULL COMMENT 'Cliente propietario del catálogo (multi-tenant)',
  `etiqueta` varchar(100) NOT NULL COMMENT 'Identificador visual de la plantilla (ej: CDMX-PUE-EXPRESS)',
  `ruta` varchar(100) DEFAULT NULL COMMENT 'Código de ruta (ej: MEX-150D, RUTA-A1)',
  `origen` varchar(255) DEFAULT NULL COMMENT 'Punto de origen (ej: CDMX)',
  `lugar_carga` varchar(255) DEFAULT NULL COMMENT 'Bodega/CEDIS de carga (ej: Bodega Norte CDMX)',
  `destino` varchar(255) DEFAULT NULL COMMENT 'Punto de destino (ej: Puebla Centro)',
  `instrucciones` text DEFAULT NULL COMMENT 'Instrucciones predeterminadas para este tramo',
  `duracion_estimada_horas` decimal(5,2) DEFAULT NULL COMMENT 'Duración estimada en horas (ej: 4.5)',
  `origen_tipo` enum('manual','historial') NOT NULL DEFAULT 'manual' COMMENT 'manual=creada por usuario (favorito); historial=auto-generada al completar viaje',
  `firma_ruta` varchar(255) DEFAULT NULL COMMENT 'Clave normalizada origen|lugar_carga|destino para deduplicar rutas iguales',
  `veces_usada` int(10) UNSIGNED NOT NULL DEFAULT 0 COMMENT 'Nº de tramos completados que coinciden con esta firma',
  `ultima_vez_usada` datetime DEFAULT NULL COMMENT 'Fecha del último tramo completado con esta firma',
  `es_favorito` tinyint(1) NOT NULL DEFAULT 0 COMMENT 'Fijada manualmente arriba (estrella). 1 para las plantillas migradas.',
  `activo` tinyint(1) NOT NULL DEFAULT 1 COMMENT 'Soft delete: 1=activo, 0=eliminado',
  `created_at` timestamp NULL DEFAULT current_timestamp(),
  `updated_at` timestamp NULL DEFAULT current_timestamp() ON UPDATE current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci COMMENT='Catálogo de plantillas de ruta reutilizables por cliente';

CREATE TABLE `unidades` (
  `id` int(10) UNSIGNED NOT NULL,
  `cliente_id` int(10) UNSIGNED NOT NULL,
  `economico` varchar(100) NOT NULL,
  `placas` varchar(100) NOT NULL DEFAULT '',
  `operador` varchar(150) NOT NULL DEFAULT '',
  `operador_id` int(10) UNSIGNED DEFAULT NULL,
  `telefonos` text DEFAULT NULL,
  `equipos` text DEFAULT NULL,
  `activo` tinyint(1) NOT NULL DEFAULT 1,
  `created_at` timestamp NULL DEFAULT current_timestamp(),
  `updated_at` timestamp NULL DEFAULT current_timestamp() ON UPDATE current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `usuarios` (
  `id` int(10) UNSIGNED NOT NULL,
  `email` varchar(190) NOT NULL,
  `password_hash` varchar(255) NOT NULL,
  `nombre` varchar(150) NOT NULL DEFAULT '',
  `role` varchar(40) NOT NULL DEFAULT 'lector',
  `activo` tinyint(1) NOT NULL DEFAULT 1,
  `created_at` timestamp NULL DEFAULT current_timestamp(),
  `updated_at` timestamp NULL DEFAULT current_timestamp() ON UPDATE current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `usuario_clientes` (
  `usuario_id` int(10) UNSIGNED NOT NULL,
  `cliente_id` int(10) UNSIGNED NOT NULL,
  `created_at` timestamp NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `usuario_tabs` (
  `usuario_id` int(10) UNSIGNED NOT NULL,
  `tab_index` int(11) NOT NULL,
  `created_at` timestamp NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `viajes` (
  `id` int(10) UNSIGNED NOT NULL,
  `cliente_id` int(10) UNSIGNED NOT NULL,
  `unidad_id` int(10) UNSIGNED NOT NULL,
  `folio` varchar(100) NOT NULL DEFAULT '',
  `fecha_inicio` date NOT NULL,
  `fecha_fin` date DEFAULT NULL,
  `estado` enum('planificado','en_curso','completado','cancelado') NOT NULL DEFAULT 'planificado',
  `notas` text DEFAULT NULL,
  `created_by_usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `created_at` datetime NOT NULL DEFAULT current_timestamp(),
  `updated_at` datetime NOT NULL DEFAULT current_timestamp() ON UPDATE current_timestamp(),
  `eliminado_at` datetime DEFAULT NULL,
  `eliminado_por_usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `eliminado_motivo` varchar(255) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `viaje_incidencias` (
  `id` int(10) UNSIGNED NOT NULL,
  `viaje_id` int(10) UNSIGNED NOT NULL,
  `tramo_id` int(10) UNSIGNED NOT NULL,
  `tipo` varchar(120) NOT NULL,
  `severidad` enum('alta','media','baja') NOT NULL DEFAULT 'media',
  `fecha` datetime NOT NULL,
  `direccion` varchar(255) DEFAULT NULL,
  `notas` text DEFAULT NULL,
  `creado_por` int(10) UNSIGNED DEFAULT NULL,
  `created_at` datetime NOT NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `viaje_reaperturas` (
  `id` int(10) UNSIGNED NOT NULL,
  `viaje_id` int(10) UNSIGNED NOT NULL,
  `usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `estado_previo` varchar(30) NOT NULL,
  `motivo` varchar(500) NOT NULL,
  `tramo_ids` longtext NOT NULL,
  `created_at` datetime NOT NULL DEFAULT current_timestamp()
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE `viaje_tramos` (
  `id` int(10) UNSIGNED NOT NULL,
  `viaje_id` int(10) UNSIGNED NOT NULL,
  `tramo_numero` tinyint(3) UNSIGNED NOT NULL DEFAULT 1,
  `origen` varchar(255) DEFAULT NULL,
  `lugar_carga` varchar(255) DEFAULT NULL,
  `destino` varchar(255) DEFAULT NULL,
  `ruta` varchar(500) DEFAULT NULL,
  `instrucciones` text DEFAULT NULL,
  `operador_monitoreo` varchar(20) DEFAULT NULL,
  `gps_estado` text DEFAULT NULL,
  `gps_timestamp` datetime DEFAULT NULL,
  `salida_patio` datetime DEFAULT NULL,
  `salida_patio_real` datetime DEFAULT NULL,
  `cita_carga` datetime DEFAULT NULL,
  `cita_carga_real` datetime DEFAULT NULL,
  `salida_carga` datetime DEFAULT NULL,
  `salida_carga_real` datetime DEFAULT NULL,
  `descarga_programada` datetime DEFAULT NULL,
  `descarga_real` datetime DEFAULT NULL,
  `vacio_real` datetime DEFAULT NULL,
  `requiere_regreso_origen` tinyint(1) NOT NULL DEFAULT 0,
  `regreso_origen_programado` datetime DEFAULT NULL,
  `regreso_origen_real` datetime DEFAULT NULL,
  `estado` enum('pendiente','en_curso','completado','cancelado') NOT NULL DEFAULT 'pendiente',
  `created_at` datetime NOT NULL DEFAULT current_timestamp(),
  `updated_at` datetime NOT NULL DEFAULT current_timestamp() ON UPDATE current_timestamp(),
  `eliminado_at` datetime DEFAULT NULL,
  `eliminado_por_usuario_id` int(10) UNSIGNED DEFAULT NULL,
  `eliminado_motivo` varchar(255) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

ALTER TABLE `clientes`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `uk_clientes_slug` (`slug`),
  ADD KEY `idx_clientes_activo` (`activo`);

ALTER TABLE `contactos`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_contactos_cliente` (`cliente_id`);

ALTER TABLE `contacto_correos`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_contacto_correos_contacto` (`contacto_id`);

ALTER TABLE `contacto_telefonos`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_contacto_telefonos_contacto` (`contacto_id`);

ALTER TABLE `despachos`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `uk_despachos_tramo` (`cliente_id`,`folio`,`unidad_id`,`fecha_programada`,`tramo_numero`),
  ADD KEY `idx_despachos_cliente_fecha` (`cliente_id`,`fecha_programada`),
  ADD KEY `idx_despachos_unidad_fecha` (`unidad_id`,`fecha_programada`),
  ADD KEY `idx_despachos_created_by` (`created_by`),
  ADD KEY `idx_despachos_legacy_key` (`legacy_key`),
  ADD KEY `idx_despachos_eliminado_at` (`eliminado_at`),
  ADD KEY `idx_despachos_planificador_creado_at` (`planificador_creado_at`),
  ADD KEY `idx_despachos_planificador_editado_at` (`planificador_editado_at`);

ALTER TABLE `despacho_lectores`
  ADD PRIMARY KEY (`despacho_id`,`usuario_id`),
  ADD KEY `idx_despacho_lectores_usuario` (`usuario_id`);

ALTER TABLE `despacho_origen_destino`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `uk_folio_unidad_fecha` (`folio`,`unidad`,`fecha_programada`),
  ADD UNIQUE KEY `uk_origen_destino_despacho_id` (`despacho_id`),
  ADD KEY `idx_origen_destino_cliente` (`cliente_id`),
  ADD KEY `idx_origen_destino_despacho_id` (`despacho_id`);

ALTER TABLE `directorio_monitoreo`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `uq_directorio_monitoreo_legacy_key` (`legacy_key`),
  ADD KEY `idx_directorio_monitoreo_cliente_id` (`cliente_id`);

ALTER TABLE `import_lotes`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_import_lotes_cliente_fecha` (`cliente_id`,`created_at`),
  ADD KEY `idx_import_lotes_usuario` (`usuario_id`);

ALTER TABLE `import_lote_errores`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_import_lote_errores_lote` (`lote_id`);

ALTER TABLE `import_plantillas_excel`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `unique_import_plantilla_cliente_nombre` (`cliente_id`,`nombre`),
  ADD KEY `idx_import_plantillas_cliente_activo` (`cliente_id`,`activo`);

ALTER TABLE `informes_guardados`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_informes_cliente` (`cliente_id`),
  ADD KEY `idx_informes_cliente_fecha` (`cliente_id`,`fecha_despacho`),
  ADD KEY `idx_informes_cliente_id` (`cliente_id`),
  ADD KEY `idx_informes_created_by_usuario_id` (`created_by_usuario_id`);

ALTER TABLE `migracion_backup_corp_oj011_20260826`
  ADD PRIMARY KEY (`tabla`,`registro_id`);

ALTER TABLE `migration_map`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `uk_migration_map_source` (`source_system`,`source_entity`,`source_key`,`target_table`),
  ADD KEY `idx_migration_map_target` (`target_table`,`target_id`);

ALTER TABLE `numeros_emergencia_estado`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_numeros_emergencia_estado_municipio` (`estado`,`municipio`);

ALTER TABLE `operadores`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `uk_cliente_nombre` (`cliente_id`,`nombre`),
  ADD KEY `idx_cliente_activo` (`cliente_id`,`activo`);

ALTER TABLE `seguimiento_despacho`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `uk_despacho` (`folio`,`unidad`,`fecha_programada`),
  ADD UNIQUE KEY `uk_seguimiento_despacho_id` (`despacho_id`),
  ADD KEY `idx_estatus_especial` (`estatus_especial`),
  ADD KEY `idx_seguimiento_cliente` (`cliente_id`),
  ADD KEY `idx_seguimiento_despacho_id` (`despacho_id`);

ALTER TABLE `seguimiento_incidencias`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_seguimiento_incidencias_seguimiento` (`seguimiento_id`);

ALTER TABLE `solicitudes_edicion_tramo`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_solicitud_edicion_estado_fecha` (`estado`,`created_at`),
  ADD KEY `idx_solicitud_edicion_cliente` (`cliente_id`),
  ADD KEY `idx_solicitud_edicion_despacho` (`despacho_id`),
  ADD KEY `idx_solicitud_edicion_usuario` (`solicitado_por_usuario_id`),
  ADD KEY `fk_solicitud_edicion_revisor` (`revisado_por_usuario_id`);

ALTER TABLE `tramos_catalogo`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `unique_etiqueta_cliente` (`cliente_id`,`etiqueta`),
  ADD UNIQUE KEY `uniq_firma_cliente` (`cliente_id`,`firma_ruta`),
  ADD UNIQUE KEY `unique_tramos_catalogo_firma` (`cliente_id`,`firma_ruta`),
  ADD KEY `idx_cliente_activo` (`cliente_id`,`activo`),
  ADD KEY `idx_etiqueta` (`etiqueta`),
  ADD KEY `idx_orden_listado` (`cliente_id`,`activo`,`es_favorito`,`veces_usada`,`ultima_vez_usada`);

ALTER TABLE `unidades`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `uk_unidades_cliente_economico` (`cliente_id`,`economico`),
  ADD KEY `idx_unidades_cliente` (`cliente_id`),
  ADD KEY `idx_unidades_activo` (`activo`);

ALTER TABLE `usuarios`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `uk_usuarios_email` (`email`),
  ADD KEY `idx_usuarios_role` (`role`),
  ADD KEY `idx_usuarios_activo` (`activo`);

ALTER TABLE `usuario_clientes`
  ADD PRIMARY KEY (`usuario_id`,`cliente_id`),
  ADD KEY `idx_usuario_clientes_cliente` (`cliente_id`);

ALTER TABLE `usuario_tabs`
  ADD PRIMARY KEY (`usuario_id`,`tab_index`);

ALTER TABLE `viajes`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_viajes_cliente_fecha` (`cliente_id`,`fecha_inicio`,`fecha_fin`),
  ADD KEY `idx_viajes_unidad_fecha` (`unidad_id`,`fecha_inicio`,`fecha_fin`),
  ADD KEY `idx_viajes_cliente_folio` (`cliente_id`,`folio`),
  ADD KEY `idx_viajes_estado` (`estado`),
  ADD KEY `fk_viajes_created_by` (`created_by_usuario_id`);

ALTER TABLE `viaje_incidencias`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_viaje_incidencias_viaje` (`viaje_id`),
  ADD KEY `idx_viaje_incidencias_tramo` (`tramo_id`),
  ADD KEY `idx_viaje_incidencias_fecha` (`fecha`),
  ADD KEY `fk_viaje_incidencias_creado_por` (`creado_por`);

ALTER TABLE `viaje_reaperturas`
  ADD PRIMARY KEY (`id`),
  ADD KEY `idx_viaje_reaperturas_viaje` (`viaje_id`),
  ADD KEY `idx_viaje_reaperturas_usuario` (`usuario_id`),
  ADD KEY `idx_viaje_reaperturas_created` (`created_at`);

ALTER TABLE `viaje_tramos`
  ADD PRIMARY KEY (`id`),
  ADD UNIQUE KEY `uq_viaje_tramo` (`viaje_id`,`tramo_numero`),
  ADD KEY `idx_viaje_tramos_viaje` (`viaje_id`),
  ADD KEY `idx_viaje_tramos_estado` (`estado`);

ALTER TABLE `clientes`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `contactos`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT;

ALTER TABLE `contacto_correos`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT;

ALTER TABLE `contacto_telefonos`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT;

ALTER TABLE `despachos`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `despacho_origen_destino`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT;

ALTER TABLE `directorio_monitoreo`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT;

ALTER TABLE `import_lotes`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `import_lote_errores`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `import_plantillas_excel`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `informes_guardados`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT;

ALTER TABLE `migration_map`
  MODIFY `id` bigint(20) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `numeros_emergencia_estado`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT;

ALTER TABLE `operadores`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `seguimiento_despacho`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT;

ALTER TABLE `seguimiento_incidencias`
  MODIFY `id` int(11) NOT NULL AUTO_INCREMENT;

ALTER TABLE `solicitudes_edicion_tramo`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `tramos_catalogo`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `unidades`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `usuarios`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `viajes`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `viaje_incidencias`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `viaje_reaperturas`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `viaje_tramos`
  MODIFY `id` int(10) UNSIGNED NOT NULL AUTO_INCREMENT;

ALTER TABLE `contactos`
  ADD CONSTRAINT `fk_contactos_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON UPDATE CASCADE;

ALTER TABLE `contacto_correos`
  ADD CONSTRAINT `fk_contacto_correos_contacto` FOREIGN KEY (`contacto_id`) REFERENCES `contactos` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `contacto_telefonos`
  ADD CONSTRAINT `fk_contacto_telefonos_contacto` FOREIGN KEY (`contacto_id`) REFERENCES `contactos` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `despachos`
  ADD CONSTRAINT `fk_despachos_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_despachos_created_by` FOREIGN KEY (`created_by`) REFERENCES `usuarios` (`id`) ON DELETE SET NULL ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_despachos_unidad` FOREIGN KEY (`unidad_id`) REFERENCES `unidades` (`id`) ON UPDATE CASCADE;

ALTER TABLE `despacho_lectores`
  ADD CONSTRAINT `fk_despacho_lectores_despacho` FOREIGN KEY (`despacho_id`) REFERENCES `despachos` (`id`) ON DELETE CASCADE ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_despacho_lectores_usuario` FOREIGN KEY (`usuario_id`) REFERENCES `usuarios` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `despacho_origen_destino`
  ADD CONSTRAINT `fk_origen_destino_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_origen_destino_despacho` FOREIGN KEY (`despacho_id`) REFERENCES `despachos` (`id`) ON DELETE SET NULL ON UPDATE CASCADE;

ALTER TABLE `import_lotes`
  ADD CONSTRAINT `fk_import_lotes_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `import_lote_errores`
  ADD CONSTRAINT `fk_import_lote_errores_lote` FOREIGN KEY (`lote_id`) REFERENCES `import_lotes` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `import_plantillas_excel`
  ADD CONSTRAINT `fk_import_plantillas_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `informes_guardados`
  ADD CONSTRAINT `fk_informes_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_informes_created_by_usuario` FOREIGN KEY (`created_by_usuario_id`) REFERENCES `usuarios` (`id`) ON DELETE SET NULL;

ALTER TABLE `operadores`
  ADD CONSTRAINT `fk_operadores_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `seguimiento_despacho`
  ADD CONSTRAINT `fk_seguimiento_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_seguimiento_despacho` FOREIGN KEY (`despacho_id`) REFERENCES `despachos` (`id`) ON DELETE SET NULL ON UPDATE CASCADE;

ALTER TABLE `seguimiento_incidencias`
  ADD CONSTRAINT `fk_seguimiento_incidencias_seguimiento` FOREIGN KEY (`seguimiento_id`) REFERENCES `seguimiento_despacho` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `solicitudes_edicion_tramo`
  ADD CONSTRAINT `fk_solicitud_edicion_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON DELETE CASCADE ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_solicitud_edicion_despacho` FOREIGN KEY (`despacho_id`) REFERENCES `despachos` (`id`) ON DELETE CASCADE ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_solicitud_edicion_revisor` FOREIGN KEY (`revisado_por_usuario_id`) REFERENCES `usuarios` (`id`) ON DELETE SET NULL ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_solicitud_edicion_solicitante` FOREIGN KEY (`solicitado_por_usuario_id`) REFERENCES `usuarios` (`id`) ON DELETE SET NULL ON UPDATE CASCADE;

ALTER TABLE `tramos_catalogo`
  ADD CONSTRAINT `fk_tramos_catalogo_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `unidades`
  ADD CONSTRAINT `fk_unidades_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON UPDATE CASCADE;

ALTER TABLE `usuario_clientes`
  ADD CONSTRAINT `fk_usuario_clientes_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON DELETE CASCADE ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_usuario_clientes_usuario` FOREIGN KEY (`usuario_id`) REFERENCES `usuarios` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `usuario_tabs`
  ADD CONSTRAINT `fk_usuario_tabs_usuario` FOREIGN KEY (`usuario_id`) REFERENCES `usuarios` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `viajes`
  ADD CONSTRAINT `fk_viajes_cliente` FOREIGN KEY (`cliente_id`) REFERENCES `clientes` (`id`) ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_viajes_created_by` FOREIGN KEY (`created_by_usuario_id`) REFERENCES `usuarios` (`id`) ON DELETE SET NULL ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_viajes_unidad` FOREIGN KEY (`unidad_id`) REFERENCES `unidades` (`id`) ON UPDATE CASCADE;

ALTER TABLE `viaje_incidencias`
  ADD CONSTRAINT `fk_viaje_incidencias_creado_por` FOREIGN KEY (`creado_por`) REFERENCES `usuarios` (`id`) ON DELETE SET NULL ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_viaje_incidencias_tramo` FOREIGN KEY (`tramo_id`) REFERENCES `viaje_tramos` (`id`) ON DELETE CASCADE ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_viaje_incidencias_viaje` FOREIGN KEY (`viaje_id`) REFERENCES `viajes` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `viaje_reaperturas`
  ADD CONSTRAINT `fk_viaje_reaperturas_usuario` FOREIGN KEY (`usuario_id`) REFERENCES `usuarios` (`id`) ON DELETE SET NULL ON UPDATE CASCADE,
  ADD CONSTRAINT `fk_viaje_reaperturas_viaje` FOREIGN KEY (`viaje_id`) REFERENCES `viajes` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;

ALTER TABLE `viaje_tramos`
  ADD CONSTRAINT `fk_viaje_tramos_viaje` FOREIGN KEY (`viaje_id`) REFERENCES `viajes` (`id`) ON DELETE CASCADE ON UPDATE CASCADE;
