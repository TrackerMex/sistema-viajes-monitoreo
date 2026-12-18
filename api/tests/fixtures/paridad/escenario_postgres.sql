-- Escenario de las fotografías de paridad sembrado directo en PostgreSQL (migracion-limpieza, R5).
-- Generado del escenario importado (misma siembra que escenario.sql sobre MariaDB) con pg_dump --data-only --column-inserts; las tablas que siembran las migraciones (capacidad_escritura, reglas) no van aquí.
--
-- PostgreSQL database dump
--


-- Dumped from database version 18.7 (Debian 18.7-1.pgdg13+5)
-- Dumped by pg_dump version 18.7 (Debian 18.7-1.pgdg13+5)


--
-- Data for Name: clientes; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.clientes (id, nombre, slug, activo, created_at, updated_at, permite_viajes_simultaneos) VALUES (1, 'Transportes del Norte', 'transportes-del-norte', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', false);
INSERT INTO public.clientes (id, nombre, slug, activo, created_at, updated_at, permite_viajes_simultaneos) VALUES (2, 'Logística Bajío', 'logistica-bajio', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', false);
INSERT INTO public.clientes (id, nombre, slug, activo, created_at, updated_at, permite_viajes_simultaneos) VALUES (3, 'Transportes Sierra Gorda', 'transportes-sierra-gorda', false, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', false);


--
-- Data for Name: decisiones_rol; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por, decidido_at, nota) VALUES (1, 'admin', 'admin', 'Prueba de lectura', '2026-12-18 07:57:53.947473+00', NULL);
INSERT INTO public.decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por, decidido_at, nota) VALUES (2, 'monitorista', 'editor', 'Prueba de lectura', '2026-12-18 07:57:53.947473+00', NULL);
INSERT INTO public.decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por, decidido_at, nota) VALUES (5, 'cliente_editor', 'editor', 'Prueba de lectura', '2026-12-18 07:57:53.947473+00', NULL);


--
-- Data for Name: operadores; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.operadores (id, cliente_id, nombre, telefonos, activo, created_at, updated_at) VALUES (1, 1, 'Juan Pérez Martínez', '4421234567', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00');
INSERT INTO public.operadores (id, cliente_id, nombre, telefonos, activo, created_at, updated_at) VALUES (2, 2, 'Carlos Ramírez Vega', '4775550101', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00');
INSERT INTO public.operadores (id, cliente_id, nombre, telefonos, activo, created_at, updated_at) VALUES (3, 2, 'Alberto Nava Ruiz', NULL, true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00');
INSERT INTO public.operadores (id, cliente_id, nombre, telefonos, activo, created_at, updated_at) VALUES (4, 2, 'Operador Dado de Baja', '4770000000', false, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00');


--
-- Data for Name: unidades; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.unidades (id, cliente_id, economico, placas, operador, telefonos, equipos, activo, created_at, updated_at, operador_id) VALUES (1, 1, 'TN-101', 'QRT1012', 'Juan Pérez Martínez', '4421234567', 'GPS-88910', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 1);
INSERT INTO public.unidades (id, cliente_id, economico, placas, operador, telefonos, equipos, activo, created_at, updated_at, operador_id) VALUES (2, 1, 'TN-102', 'QRT1023', 'Luis Hernández Soto', '4427654321, 4421112233', 'GPS-88911', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL);
INSERT INTO public.unidades (id, cliente_id, economico, placas, operador, telefonos, equipos, activo, created_at, updated_at, operador_id) VALUES (3, 2, 'LB-201', 'GTO2015', 'Carlos Ramírez Vega', '4775550101', 'GPS-77120', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 2);
INSERT INTO public.unidades (id, cliente_id, economico, placas, operador, telefonos, equipos, activo, created_at, updated_at, operador_id) VALUES (4, 2, 'LB-202', 'GTO2026', 'Alberto Nava Ruiz', NULL, 'GPS-77121', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 3);
INSERT INTO public.unidades (id, cliente_id, economico, placas, operador, telefonos, equipos, activo, created_at, updated_at, operador_id) VALUES (5, 2, 'LB-209', 'GTO2099', 'Operador Dado de Baja', '4770000000', 'GPS-77129', false, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 4);


--
-- Data for Name: usuarios; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.usuarios (id, email, password_hash, nombre, role, activo, created_at, updated_at, origen) VALUES (1, 'admin@bitacora.local', '$2y$10$8zeJRnJM3yX3w6epTxDK.OYCPXk4B255BxQZqBk.EnsnEjhUKvG3S', 'Administrador', 'admin', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 'legacy');
INSERT INTO public.usuarios (id, email, password_hash, nombre, role, activo, created_at, updated_at, origen) VALUES (2, 'editor@bitacora.local', '$2y$10$bk.SfzFa.C.E4NXRlX/Xr.d0s4EjVa21gxoa5ws5sqUT0rPCqjdFy', 'Editor Monitoreo', 'editor', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 'legacy');
INSERT INTO public.usuarios (id, email, password_hash, nombre, role, activo, created_at, updated_at, origen) VALUES (3, 'lector@bitacora.local', '$2y$10$HclfkJGb85bDe2CfN3hl0.X0O2ZwIfKejCmirmnKaFPBYJSC.zZTC', 'Lector Cliente', 'lector', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 'legacy');
INSERT INTO public.usuarios (id, email, password_hash, nombre, role, activo, created_at, updated_at, origen) VALUES (4, 'lector.bajio@bitacora.local', '$2y$10$HclfkJGb85bDe2CfN3hl0.X0O2ZwIfKejCmirmnKaFPBYJSC.zZTC', 'Lector Bajío', 'lector', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 'legacy');
INSERT INTO public.usuarios (id, email, password_hash, nombre, role, activo, created_at, updated_at, origen) VALUES (5, 'editor.bajio@bitacora.local', '$2y$10$bk.SfzFa.C.E4NXRlX/Xr.d0s4EjVa21gxoa5ws5sqUT0rPCqjdFy', 'Editor Bajío', 'editor', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 'legacy');
INSERT INTO public.usuarios (id, email, password_hash, nombre, role, activo, created_at, updated_at, origen) VALUES (6, 'sin.clientes@bitacora.local', '$2y$10$HclfkJGb85bDe2CfN3hl0.X0O2ZwIfKejCmirmnKaFPBYJSC.zZTC', 'Lector Sin Clientes', 'lector', true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 'legacy');
INSERT INTO public.usuarios (id, email, password_hash, nombre, role, activo, created_at, updated_at, origen) VALUES (7, 'inactivo@bitacora.local', '$2y$10$HclfkJGb85bDe2CfN3hl0.X0O2ZwIfKejCmirmnKaFPBYJSC.zZTC', 'Lector Inactivo', 'lector', false, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 'legacy');
INSERT INTO public.usuarios (id, email, password_hash, nombre, role, activo, created_at, updated_at, origen) VALUES (8, 'lector.norte@bitacora.local', '$2y$10$HclfkJGb85bDe2CfN3hl0.X0O2ZwIfKejCmirmnKaFPBYJSC.zZTC', 'Lector Norte', 'lector', true, '2026-12-18 07:57:53.9172+00', '2026-12-18 07:57:53.9172+00', 'legacy');


--
-- Data for Name: despachos; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (1, 1, 1, 'TN-0101', '2026-12-12', 1, 'QRO-MTY', 'Patio Querétaro', 'Parque Industrial Benito Juárez, Qro', 'CEDIS Monterrey', 'Cargar 22 tarimas. Sellos en caja.', '2026-12-12 12:00:00+00', '2026-12-12 14:00:00+00', '2026-12-12 16:00:00+00', '2026-12-13 02:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (2, 1, 1, 'TN-0101', '2026-12-12', 2, 'MTY-QRO', 'CEDIS Monterrey', 'CEDIS Monterrey', 'Patio Querétaro', 'Retorno con tarimas vacías.', '2026-12-13 04:00:00+00', '2026-12-13 04:30:00+00', '2026-12-13 05:30:00+00', '2026-12-13 16:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (3, 1, 2, 'TN-0102', '2026-12-11', 1, 'QRO-CEL', 'Patio Querétaro', 'Almacén El Marqués', 'Bodega Celaya', NULL, '2026-12-11 11:00:00+00', '2026-12-11 12:30:00+00', '2026-12-11 14:00:00+00', '2026-12-11 17:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (4, 1, 2, 'TN-0102', '2026-12-11', 2, 'CEL-IRA', 'Bodega Celaya', 'Bodega Celaya', 'Centro de Distribución Irapuato', 'Entregar en andén 4.', '2026-12-11 18:00:00+00', '2026-12-11 19:00:00+00', '2026-12-11 20:00:00+00', '2026-12-12 00:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (5, 1, 2, 'TN-0102', '2026-12-11', 3, 'IRA-QRO', 'Centro de Distribución Irapuato', 'Centro de Distribución Irapuato', 'Patio Querétaro', NULL, '2026-12-12 01:00:00+00', '2026-12-12 01:30:00+00', '2026-12-12 02:00:00+00', '2026-12-12 05:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (6, 2, 3, 'LB-0201', '2026-12-09', 1, 'LEO-AGS', 'Patio León', 'Planta Silao', 'Almacén Aguascalientes', NULL, '2026-12-09 12:00:00+00', '2026-12-09 13:00:00+00', '2026-12-09 14:30:00+00', '2026-12-09 18:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (7, 2, 3, 'LB-0201', '2026-12-09', 2, 'AGS-LEO', 'Almacén Aguascalientes', 'Almacén Aguascalientes', 'Patio León', NULL, '2026-12-09 20:00:00+00', '2026-12-09 20:30:00+00', '2026-12-09 21:00:00+00', '2026-12-10 00:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (8, 1, 1, 'TN-0099', '2026-12-08', 1, 'QRO-SLP', 'Patio Querétaro', 'Planta San Juan del Río', 'Almacén San Luis Potosí', NULL, '2026-12-08 11:00:00+00', '2026-12-08 12:30:00+00', '2026-12-08 14:00:00+00', '2026-12-08 18:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (9, 1, 1, 'TN-0099', '2026-12-08', 2, 'SLP-ZAC', 'Almacén San Luis Potosí', 'Almacén San Luis Potosí', 'Bodega Zacatecas', NULL, '2026-12-08 20:00:00+00', '2026-12-08 20:30:00+00', '2026-12-08 21:00:00+00', '2026-12-09 01:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (10, 1, 1, 'TN-0099', '2026-12-09', 3, 'ZAC-AGS', 'Bodega Zacatecas', 'Bodega Zacatecas', 'Almacén Aguascalientes', NULL, '2026-12-09 12:00:00+00', '2026-12-09 12:30:00+00', '2026-12-09 13:00:00+00', '2026-12-09 16:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (11, 1, 1, 'TN-0099', '2026-12-09', 4, 'AGS-QRO', 'Almacén Aguascalientes', 'Almacén Aguascalientes', 'Patio Querétaro', NULL, '2026-12-09 18:00:00+00', '2026-12-09 18:30:00+00', '2026-12-09 19:00:00+00', '2026-12-09 23:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (12, 2, 3, 'LB-0202', '2026-12-11', 1, 'LEO-QRO', 'Patio León', 'Planta Silao', 'Patio Querétaro', 'Entregar en andén 2.', '2026-12-11 14:00:00+00', '2026-12-11 15:00:00+00', '2026-12-11 16:00:00+00', '2026-12-12 00:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (14, 2, 4, 'LB-0203', '2026-12-11', 1, 'LEO-AGS', 'Patio León', 'Planta Silao', 'Almacén Aguascalientes', 'Cita confirmada con almacén.', '2026-12-12 02:00:00+00', '2026-12-12 03:00:00+00', '2026-12-12 04:00:00+00', '2026-12-12 08:00:00+00', 'planificador', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, '2026-12-11 16:00:00+00', '2026-12-11 17:00:00+00', 5, '["cita_carga","instrucciones"]', NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (15, 2, 4, 'LB-0203', '2026-12-12', 2, 'AGS-ZAC', 'Almacén Aguascalientes', 'Almacén Aguascalientes', 'Bodega Zacatecas', NULL, '2026-12-12 14:00:00+00', '2026-12-12 14:30:00+00', '2026-12-12 15:00:00+00', '2026-12-12 18:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (16, 2, 4, 'LB-0203', '2026-12-12', 3, 'ZAC-LEO', 'Bodega Zacatecas', 'Bodega Zacatecas', 'Patio León', NULL, '2026-12-12 20:00:00+00', '2026-12-12 20:30:00+00', '2026-12-12 21:00:00+00', '2026-12-13 01:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', '2026-12-11 17:00:00+00', NULL, NULL, NULL, NULL, 1, 'Tramo capturado por error', NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (17, 2, 3, 'LB-0290', '2026-12-10', 1, 'LEO-AGS', 'Patio León', 'Planta Silao', 'Almacén Aguascalientes', NULL, '2026-12-10 12:00:00+00', '2026-12-10 13:00:00+00', '2026-12-10 14:00:00+00', '2026-12-10 18:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', '2026-12-10 18:00:00+00', NULL, NULL, NULL, NULL, 1, 'Viaje capturado dos veces', NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (18, 1, 2, 'TN-0103', '2026-12-12', 1, 'QRO-CEL', 'Patio Querétaro', 'Almacén El Marqués', 'Bodega Celaya', NULL, '2026-12-12 11:00:00+00', '2026-12-12 12:00:00+00', '2026-12-12 13:00:00+00', '2026-12-12 16:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', '2026-12-11 16:00:00+00', NULL, NULL, NULL, NULL, NULL, 'Cliente canceló la carga', NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (19, 1, 1, 'TN-0104', '2026-12-14', 1, 'QRO-SLP', 'Patio Querétaro', 'Planta San Juan del Río', 'Almacén San Luis Potosí', NULL, '2026-12-14 11:00:00+00', '2026-12-14 12:30:00+00', '2026-12-14 14:00:00+00', '2026-12-14 18:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (20, 1, 2, 'TN-0105', '2026-12-10', 1, 'QRO-CEL', 'Patio Querétaro', 'Almacén El Marqués', 'Bodega Celaya', NULL, '2026-12-10 11:00:00+00', '2026-12-10 12:30:00+00', '2026-12-10 14:00:00+00', '2026-12-10 17:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO public.despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, created_at, updated_at, eliminado_at, planificador_creado_at, planificador_editado_at, planificador_editado_por_usuario_id, planificador_campos_editados, eliminado_por_usuario_id, eliminado_motivo, created_by) VALUES (21, 2, 5, 'LB-0204', '2026-12-10', 1, 'LEO-AGS', 'Patio León', 'Planta Silao', 'Almacén Aguascalientes', NULL, '2026-12-10 12:00:00+00', '2026-12-10 13:00:00+00', '2026-12-10 14:00:00+00', '2026-12-10 18:00:00+00', 'seed', NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);


--
-- Data for Name: despacho_lectores; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.despacho_lectores (despacho_id, usuario_id, created_at) VALUES (3, 3, '2026-12-11 18:00:00+00');
INSERT INTO public.despacho_lectores (despacho_id, usuario_id, created_at) VALUES (4, 3, '2026-12-11 18:00:00+00');
INSERT INTO public.despacho_lectores (despacho_id, usuario_id, created_at) VALUES (6, 4, '2026-12-11 18:00:00+00');


--
-- Data for Name: despacho_origen_destino; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.despacho_origen_destino (id, folio, unidad, fecha_programada, origen, lugar_carga, destino, created_at, updated_at, cliente_id, despacho_id) VALUES (1, 'TN-0102', 'TN-102', '2026-12-11', 'Patio Querétaro', 'Almacén El Marqués', 'Bodega Celaya', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL);
INSERT INTO public.despacho_origen_destino (id, folio, unidad, fecha_programada, origen, lugar_carga, destino, created_at, updated_at, cliente_id, despacho_id) VALUES (2, 'LB-0201', 'LB-201', '2026-12-09', 'Patio León', NULL, 'Almacén Aguascalientes', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL);
INSERT INTO public.despacho_origen_destino (id, folio, unidad, fecha_programada, origen, lugar_carga, destino, created_at, updated_at, cliente_id, despacho_id) VALUES (3, 'ZZ-0001', 'ZZ-001', '2026-12-10', 'Patio Querétaro', 'Patio Querétaro', 'Bodega Celaya', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL);


--
-- Data for Name: directorio_monitoreo; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.directorio_monitoreo (id, cliente_id, nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones, activo, created_at, updated_at, legacy_key) VALUES (1, 1, 'Ana López', 'Coordinadora de tráfico', 'Operaciones', 'Alta', '4421000001, 4421000002', 'trafico@example.com', 'Avisar retrasos > 30 min', NULL, true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL);
INSERT INTO public.directorio_monitoreo (id, cliente_id, nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones, activo, created_at, updated_at, legacy_key) VALUES (2, 2, 'Roberto García', 'Jefe de almacén', 'Almacén', 'Normal', '4775000003', 'almacen@example.com', 'Confirmar arribos', NULL, true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL);
INSERT INTO public.directorio_monitoreo (id, cliente_id, nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones, activo, created_at, updated_at, legacy_key) VALUES (3, 2, 'Mariana Torres', 'Coordinadora de embarques', 'Logística', 'Alta', '4775000010; 4775000011 / 4775000012, 4775000013', 'embarques@example.com', 'Avisar cambios de cita', NULL, true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL);
INSERT INTO public.directorio_monitoreo (id, cliente_id, nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones, activo, created_at, updated_at, legacy_key) VALUES (4, 2, 'Contacto Dado de Baja', 'Supervisor', 'Almacén', 'Normal', '4775000099', 'baja@example.com', NULL, 'Ya no trabaja con el cliente', false, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL);


--
-- Data for Name: import_lotes; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.import_lotes (id, cliente_id, plantilla_id, usuario_id, archivo_nombre, hoja_nombre, total_filas, filas_validas, filas_error, filas_duplicadas, viajes_creados, tramos_creados, estado, resumen_json, created_at) VALUES (1, 2, 1, 1, 'programacion-noviembre.xlsx', 'Hoja1', 3, 2, 1, 0, 2, 2, 'importado', '{"filas": 3, "errores": 1, "validas": 2}', '2026-12-04 18:00:00+00');


--
-- Data for Name: import_plantillas_excel; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.import_plantillas_excel (id, cliente_id, nombre, mapeo_json, encabezados_json, activo, created_by_usuario_id, created_at, updated_at) VALUES (1, 2, 'Plantilla principal', '{"origen": "Origen", "unidad": "Económico", "destino": "Destino", "fecha_inicio": "Fecha"}', '["Económico", "Fecha", "Origen", "Destino"]', true, 1, '2026-12-01 18:00:00+00', '2026-12-09 18:00:00+00');
INSERT INTO public.import_plantillas_excel (id, cliente_id, nombre, mapeo_json, encabezados_json, activo, created_by_usuario_id, created_at, updated_at) VALUES (2, 2, 'Plantilla diciembre', '{"ruta": "Ruta", "folio": "Folio", "unidad": "Unidad", "fecha_inicio": "Fecha de salida"}', '["Unidad", "Folio", "Fecha de salida", "Ruta"]', true, 1, '2026-12-06 18:00:00+00', '2026-12-10 18:00:00+00');
INSERT INTO public.import_plantillas_excel (id, cliente_id, nombre, mapeo_json, encabezados_json, activo, created_by_usuario_id, created_at, updated_at) VALUES (3, 2, 'Plantilla vieja', '{"unidad": "Eco"}', '["Eco"]', false, 1, '2026-11-01 18:00:00+00', '2026-11-11 18:00:00+00');
INSERT INTO public.import_plantillas_excel (id, cliente_id, nombre, mapeo_json, encabezados_json, activo, created_by_usuario_id, created_at, updated_at) VALUES (4, 1, 'Plantilla principal', '{"unidad": "Unidad", "fecha_inicio": "Fecha"}', '["Unidad", "Fecha"]', true, 1, '2026-11-21 18:00:00+00', '2026-12-08 18:00:00+00');


--
-- Data for Name: informes_guardados; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.informes_guardados (id, cliente_id, created_by_usuario_id, titulo, fecha_creacion, fecha_despacho, total_despachos, a_tiempo, con_retraso, en_ruta, programados, total_incidencias, datos_informe, operador_monitoreo, created_at) VALUES (1, 1, 1, 'Informe Transportes del Norte', '2026-12-11 15:00:00+00', '2026-12-11', 3, 1, 0, 1, 1, 1, '[{"folio": "TN-0102", "estado": "a_tiempo"}]', 'GEO-01', '2026-12-18 07:57:42.076354+00');
INSERT INTO public.informes_guardados (id, cliente_id, created_by_usuario_id, titulo, fecha_creacion, fecha_despacho, total_despachos, a_tiempo, con_retraso, en_ruta, programados, total_incidencias, datos_informe, operador_monitoreo, created_at) VALUES (2, 2, 1, 'Informe Logística Bajío', '2026-12-11 00:00:00+00', '2026-12-10', 1, 0, 1, 0, 0, 0, '[{"folio": "LB-0290", "estado": "con_retraso"}]', 'GEO-02', '2026-12-18 07:57:42.076354+00');
INSERT INTO public.informes_guardados (id, cliente_id, created_by_usuario_id, titulo, fecha_creacion, fecha_despacho, total_despachos, a_tiempo, con_retraso, en_ruta, programados, total_incidencias, datos_informe, operador_monitoreo, created_at) VALUES (3, 2, 4, 'Informe del lector Bajío', '2026-12-11 16:00:00+00', '2026-12-11', 2, 1, 0, 1, 0, 1, '[{"folio": "LB-0202", "estado": "en_ruta"}]', NULL, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.informes_guardados (id, cliente_id, created_by_usuario_id, titulo, fecha_creacion, fecha_despacho, total_despachos, a_tiempo, con_retraso, en_ruta, programados, total_incidencias, datos_informe, operador_monitoreo, created_at) VALUES (4, NULL, 1, 'Informe sin cliente', '2026-12-09 14:00:00+00', '2026-12-09', 0, 0, 0, 0, 0, 0, '[]', NULL, '2026-12-18 07:57:42.076354+00');


--
-- Data for Name: notificaciones_estado; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.notificaciones_estado (clave, valor, updated_at) VALUES ('planificacion_baseline_viaje_id', 0, '2026-12-11 18:00:00+00');


--
-- Data for Name: numeros_emergencia_estado; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.numeros_emergencia_estado (id, estado, municipio, numero) VALUES (1, 'Querétaro', 'Querétaro', '911');
INSERT INTO public.numeros_emergencia_estado (id, estado, municipio, numero) VALUES (2, 'Guanajuato', 'Celaya', '911');
INSERT INTO public.numeros_emergencia_estado (id, estado, municipio, numero) VALUES (3, 'Nuevo León', 'Monterrey', '911');
INSERT INTO public.numeros_emergencia_estado (id, estado, municipio, numero) VALUES (4, 'jalisco', 'guadalajara', ' 33 3668 1800 ');
INSERT INTO public.numeros_emergencia_estado (id, estado, municipio, numero) VALUES (5, NULL, NULL, NULL);


--
-- Data for Name: seguimiento_despacho; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.seguimiento_despacho (id, cliente_id, despacho_id, folio, unidad, fecha_programada, operador_monitoreo, gps_estado, gps_timestamp, real_salida_unidad, real_carga, real_salida, real_descarga, real_vacio, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, cita_salida_unidad, cita_carga, cita_salida, cita_descarga, confirmacion_entrega, estatus, estatus_especial, observaciones, created_at, updated_at) VALUES (1, 1, 3, 'TN-0102', 'TN-102', '2026-12-11', 'GEO-01', NULL, NULL, NULL, '2026-12-11 12:40:00+00', '2026-12-11 14:10:00+00', '2026-12-11 16:55:00+00', '2026-12-11 17:40:00+00', false, NULL, NULL, NULL, '2026-12-11 12:30:00+00', '2026-12-11 14:00:00+00', '2026-12-11 17:00:00+00', 'Recibido por almacén', 'Despacho realizado', NULL, 'Sin novedades', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00');
INSERT INTO public.seguimiento_despacho (id, cliente_id, despacho_id, folio, unidad, fecha_programada, operador_monitoreo, gps_estado, gps_timestamp, real_salida_unidad, real_carga, real_salida, real_descarga, real_vacio, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, cita_salida_unidad, cita_carga, cita_salida, cita_descarga, confirmacion_entrega, estatus, estatus_especial, observaciones, created_at, updated_at) VALUES (2, 2, 6, 'LB-0201', 'LB-201', '2026-12-09', 'GEO-02', 'Llegó a destino', '2026-12-09 18:15:00+00', '2026-12-09 12:00:00+00', '2026-12-09 13:10:00+00', '2026-12-09 14:45:00+00', '2026-12-09 18:20:00+00', '2026-12-09 19:00:00+00', true, '2026-12-10 01:00:00+00', '2026-12-10 01:20:00+00', '2026-12-09 12:00:00+00', '2026-12-09 13:00:00+00', '2026-12-09 14:30:00+00', '2026-12-09 18:00:00+00', 'Recibido por almacén', 'Despacho realizado', 'Regreso a origen', 'Sin novedades', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00');
INSERT INTO public.seguimiento_despacho (id, cliente_id, despacho_id, folio, unidad, fecha_programada, operador_monitoreo, gps_estado, gps_timestamp, real_salida_unidad, real_carga, real_salida, real_descarga, real_vacio, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, cita_salida_unidad, cita_carga, cita_salida, cita_descarga, confirmacion_entrega, estatus, estatus_especial, observaciones, created_at, updated_at) VALUES (3, NULL, 12, 'LB-0202', 'LB-201', '2026-12-11', 'GEO-02', 'En ruta', '2026-12-11 17:45:00+00', '2026-12-11 14:05:00+00', '2026-12-11 15:10:00+00', '2026-12-11 16:20:00+00', NULL, NULL, false, NULL, NULL, '2026-12-11 14:00:00+00', '2026-12-11 15:00:00+00', '2026-12-11 16:00:00+00', '2026-12-12 00:00:00+00', NULL, 'En tránsito', NULL, NULL, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00');
INSERT INTO public.seguimiento_despacho (id, cliente_id, despacho_id, folio, unidad, fecha_programada, operador_monitoreo, gps_estado, gps_timestamp, real_salida_unidad, real_carga, real_salida, real_descarga, real_vacio, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, cita_salida_unidad, cita_carga, cita_salida, cita_descarga, confirmacion_entrega, estatus, estatus_especial, observaciones, created_at, updated_at) VALUES (4, NULL, NULL, 'ZZ-0001', 'ZZ-001', '2026-12-10', 'GEO-03', NULL, NULL, NULL, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, NULL, NULL, NULL, NULL, 'Programado', NULL, 'Registro histórico sin despacho', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00');


--
-- Data for Name: seguimiento_incidencias; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.seguimiento_incidencias (id, seguimiento_id, tipo, severidad, fecha, direccion, created_at) VALUES (1, 1, 'Tráfico intenso', 'media', '2026-12-11 13:30:00+00', 'Carr. 57 km 15, Qro.', '2026-12-11 18:00:00+00');
INSERT INTO public.seguimiento_incidencias (id, seguimiento_id, tipo, severidad, fecha, direccion, created_at) VALUES (2, 2, 'Retén de revisión', 'baja', '2026-12-09 22:00:00+00', 'Carr. 45 km 80, Ags.', '2026-12-11 18:00:00+00');


--
-- Data for Name: solicitudes_edicion_tramo; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.solicitudes_edicion_tramo (id, despacho_id, cliente_id, solicitado_por_usuario_id, estado, motivo, campos_solicitados, valores_actuales, valores_aplicados, comentario_admin, revisado_por_usuario_id, created_at, reviewed_at, applied_at, cancelled_at) VALUES (1, 6, 2, 5, 'pendiente', 'La planta movió la cita', '{"cita_carga": "2026-12-09 07:30:00"}', '{"cita_carga": "2026-12-09 07:00:00"}', NULL, NULL, NULL, '2026-12-11 17:00:00+00', NULL, NULL, NULL);
INSERT INTO public.solicitudes_edicion_tramo (id, despacho_id, cliente_id, solicitado_por_usuario_id, estado, motivo, campos_solicitados, valores_actuales, valores_aplicados, comentario_admin, revisado_por_usuario_id, created_at, reviewed_at, applied_at, cancelled_at) VALUES (2, 12, 2, 5, 'pendiente', 'Cambio de destino', '{"destino": "Patio Querétaro Norte", "campo_desconocido": "se ignora"}', '{"destino": "Patio Querétaro Centro"}', NULL, NULL, NULL, '2026-12-11 16:00:00+00', NULL, NULL, NULL);
INSERT INTO public.solicitudes_edicion_tramo (id, despacho_id, cliente_id, solicitado_por_usuario_id, estado, motivo, campos_solicitados, valores_actuales, valores_aplicados, comentario_admin, revisado_por_usuario_id, created_at, reviewed_at, applied_at, cancelled_at) VALUES (3, 3, 1, 1, 'pendiente', 'Agregar instrucciones', '{"instrucciones": "Llamar antes de llegar"}', '{"instrucciones": null}', NULL, NULL, NULL, '2026-12-11 15:00:00+00', NULL, NULL, NULL);
INSERT INTO public.solicitudes_edicion_tramo (id, despacho_id, cliente_id, solicitado_por_usuario_id, estado, motivo, campos_solicitados, valores_actuales, valores_aplicados, comentario_admin, revisado_por_usuario_id, created_at, reviewed_at, applied_at, cancelled_at) VALUES (4, 17, 2, NULL, 'pendiente', 'Solicitud de un usuario dado de baja', '{"ruta": "LEO-AGS-2"}', '{"ruta": "LEO-AGS"}', NULL, NULL, NULL, '2026-12-11 14:00:00+00', NULL, NULL, NULL);
INSERT INTO public.solicitudes_edicion_tramo (id, despacho_id, cliente_id, solicitado_por_usuario_id, estado, motivo, campos_solicitados, valores_actuales, valores_aplicados, comentario_admin, revisado_por_usuario_id, created_at, reviewed_at, applied_at, cancelled_at) VALUES (5, 4, 1, 2, 'en_revision', 'Ajustar la salida de carga', '{"salida_carga_programada": "2026-12-11 14:30:00"}', '{"salida_carga_programada": "2026-12-11 14:00:00"}', NULL, NULL, NULL, '2026-12-11 13:00:00+00', NULL, NULL, NULL);
INSERT INTO public.solicitudes_edicion_tramo (id, despacho_id, cliente_id, solicitado_por_usuario_id, estado, motivo, campos_solicitados, valores_actuales, valores_aplicados, comentario_admin, revisado_por_usuario_id, created_at, reviewed_at, applied_at, cancelled_at) VALUES (6, 14, 2, 5, 'en_revision', 'Cambiar lugar de carga', '{"lugar_carga": "Planta Silao 2"}', '{"lugar_carga": "Planta Silao"}', NULL, NULL, NULL, '2026-12-11 12:00:00+00', NULL, NULL, NULL);
INSERT INTO public.solicitudes_edicion_tramo (id, despacho_id, cliente_id, solicitado_por_usuario_id, estado, motivo, campos_solicitados, valores_actuales, valores_aplicados, comentario_admin, revisado_por_usuario_id, created_at, reviewed_at, applied_at, cancelled_at) VALUES (7, 7, 2, 5, 'aplicada', 'Corregir la descarga', '{"descarga_programada": "2026-12-09 18:30:00"}', '{"descarga_programada": "2026-12-09 18:00:00"}', '{"descarga_programada": "2026-12-09 18:30:00"}', 'Aplicada', 1, '2026-12-09 18:00:00+00', '2026-12-10 11:00:00+00', '2026-12-10 12:00:00+00', NULL);
INSERT INTO public.solicitudes_edicion_tramo (id, despacho_id, cliente_id, solicitado_por_usuario_id, estado, motivo, campos_solicitados, valores_actuales, valores_aplicados, comentario_admin, revisado_por_usuario_id, created_at, reviewed_at, applied_at, cancelled_at) VALUES (8, 6, 2, 5, 'rechazada', 'Cambiar origen', '{"origen": "Patio Irapuato"}', '{"origen": "Patio León"}', NULL, 'El origen no cambia en este viaje', 1, '2026-12-08 18:00:00+00', '2026-12-09 16:00:00+00', NULL, NULL);
INSERT INTO public.solicitudes_edicion_tramo (id, despacho_id, cliente_id, solicitado_por_usuario_id, estado, motivo, campos_solicitados, valores_actuales, valores_aplicados, comentario_admin, revisado_por_usuario_id, created_at, reviewed_at, applied_at, cancelled_at) VALUES (9, 5, 1, 2, 'cancelada', 'Ya no hace falta', '{"cita_carga": "2026-12-11 19:45:00"}', '{"cita_carga": "2026-12-11 19:30:00"}', NULL, NULL, NULL, '2026-12-07 18:00:00+00', NULL, NULL, '2026-12-08 20:00:00+00');


--
-- Data for Name: tramos_catalogo; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.tramos_catalogo (id, cliente_id, etiqueta, ruta, origen, lugar_carga, destino, firma_ruta, instrucciones, duracion_estimada_horas, veces_usada, es_favorito, activo, created_at, updated_at, origen_tipo, ultima_vez_usada) VALUES (1, 1, 'QRO-MTY', 'QRO-MTY', 'Patio Querétaro', 'Parque Industrial Benito Juárez, Qro', 'CEDIS Monterrey', 'patio querétaro|parque industrial benito juárez, qro|cedis monterrey', NULL, NULL, 6, true, true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 'manual', NULL);
INSERT INTO public.tramos_catalogo (id, cliente_id, etiqueta, ruta, origen, lugar_carga, destino, firma_ruta, instrucciones, duracion_estimada_horas, veces_usada, es_favorito, activo, created_at, updated_at, origen_tipo, ultima_vez_usada) VALUES (2, 2, 'LEO-QRO', 'LEO-QRO', 'Patio León', 'Planta Silao', 'Patio Querétaro', 'patio león|planta silao|patio querétaro', NULL, NULL, 5, true, true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 'manual', '2026-12-10 15:00:00+00');
INSERT INTO public.tramos_catalogo (id, cliente_id, etiqueta, ruta, origen, lugar_carga, destino, firma_ruta, instrucciones, duracion_estimada_horas, veces_usada, es_favorito, activo, created_at, updated_at, origen_tipo, ultima_vez_usada) VALUES (3, 2, 'AGS-LEO (oculta)', 'AGS-LEO', 'Almacén Aguascalientes', 'Almacén Aguascalientes', 'Patio León', 'almacén aguascalientes|almacén aguascalientes|patio león', NULL, NULL, 2, false, false, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 'manual', '2026-12-09 20:00:00+00');
INSERT INTO public.tramos_catalogo (id, cliente_id, etiqueta, ruta, origen, lugar_carga, destino, firma_ruta, instrucciones, duracion_estimada_horas, veces_usada, es_favorito, activo, created_at, updated_at, origen_tipo, ultima_vez_usada) VALUES (4, 2, 'QRO-LEO', 'QRO-LEO', 'Patio Querétaro', 'Patio Querétaro', 'Patio León', 'patio querétaro|patio querétaro|patio león', NULL, NULL, 2, false, true, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', 'historial', '2026-12-09 01:00:00+00');


--
-- Data for Name: usuario_clientes; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.usuario_clientes (usuario_id, cliente_id, created_at) VALUES (2, 1, '2026-12-11 18:00:00+00');
INSERT INTO public.usuario_clientes (usuario_id, cliente_id, created_at) VALUES (3, 1, '2026-12-11 18:00:00+00');
INSERT INTO public.usuario_clientes (usuario_id, cliente_id, created_at) VALUES (3, 2, '2026-12-11 18:00:00+00');
INSERT INTO public.usuario_clientes (usuario_id, cliente_id, created_at) VALUES (4, 2, '2026-12-11 18:00:00+00');
INSERT INTO public.usuario_clientes (usuario_id, cliente_id, created_at) VALUES (5, 2, '2026-12-11 18:00:00+00');
INSERT INTO public.usuario_clientes (usuario_id, cliente_id, created_at) VALUES (7, 1, '2026-12-11 18:00:00+00');
INSERT INTO public.usuario_clientes (usuario_id, cliente_id, created_at) VALUES (8, 1, '2026-12-18 07:57:53.943818+00');


--
-- Data for Name: usuario_tabs; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (1, 0, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (1, 1, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (1, 2, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (1, 3, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (1, 4, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (1, 5, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (1, 6, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (1, 7, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (2, 0, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (2, 1, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (2, 2, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (2, 3, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (2, 4, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (4, 3, '2026-12-18 07:57:42.076354+00');
INSERT INTO public.usuario_tabs (usuario_id, tab_index, created_at) VALUES (4, 5, '2026-12-18 07:57:42.076354+00');


--
-- Data for Name: viajes; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (1, 1, 1, 'TN-0101', '2026-12-12', '2026-12-13', 'planificado', 'Viaje redondo QRO-MTY-QRO', 1, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (2, 1, 2, 'TN-0102', '2026-12-11', '2026-12-11', 'en_curso', 'Reparto local en tres tramos', 1, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (3, 2, 3, 'LB-0201', '2026-12-09', '2026-12-09', 'completado', NULL, 1, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (4, 1, 1, 'TN-0099', '2026-12-08', '2026-12-09', 'cancelado', 'Cancelado por error tras completarse (caso bug)', 1, '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (5, 2, 3, 'LB-0202', '2026-12-11', '2026-12-11', 'en_curso', 'Traslado León - Querétaro', 5, '2026-12-11 15:00:00+00', '2026-12-11 15:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (6, 2, 4, 'LB-0203', '2026-12-11', '2026-12-12', 'planificado', NULL, 5, '2026-12-11 16:00:00+00', '2026-12-11 16:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (7, 2, 3, 'LB-0290', '2026-12-10', '2026-12-10', 'planificado', 'Capturado dos veces', 1, '2026-12-10 12:00:00+00', '2026-12-10 18:00:00+00', '2026-12-10 18:00:00+00', 1, 'Viaje capturado dos veces');
INSERT INTO public.viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (8, 1, 2, 'TN-0103', '2026-12-12', '2026-12-12', 'planificado', NULL, 1, '2026-12-11 13:00:00+00', '2026-12-11 16:00:00+00', '2026-12-11 16:00:00+00', NULL, 'Cliente canceló la carga');
INSERT INTO public.viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (9, 1, 1, 'TN-0104', '2026-12-14', '2026-12-14', 'planificado', 'Capturado sin usuario', NULL, '2026-12-11 14:00:00+00', '2026-12-11 14:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (10, 1, 2, 'TN-0105', '2026-12-10', '2026-12-10', 'completado', 'Guardado con hora UTC', 1, '2026-12-12 00:00:00+00', '2026-12-12 00:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (11, 2, 5, 'LB-0204', '2026-12-10', '2026-12-10', 'completado', NULL, 1, '2026-12-10 16:00:00+00', '2026-12-10 16:00:00+00', NULL, NULL, NULL);


--
-- Data for Name: viaje_tramos; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (1, 1, 1, 'QRO-MTY', 'Patio Querétaro', 'Parque Industrial Benito Juárez, Qro', 'CEDIS Monterrey', 'Cargar 22 tarimas. Sellos en caja.', NULL, '2026-12-12 12:00:00+00', '2026-12-12 14:00:00+00', '2026-12-12 16:00:00+00', '2026-12-13 02:00:00+00', NULL, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, NULL, 'pendiente', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (2, 1, 2, 'MTY-QRO', 'CEDIS Monterrey', 'CEDIS Monterrey', 'Patio Querétaro', 'Retorno con tarimas vacías.', NULL, '2026-12-13 04:00:00+00', '2026-12-13 04:30:00+00', '2026-12-13 05:30:00+00', '2026-12-13 16:00:00+00', NULL, NULL, NULL, NULL, NULL, true, '2026-12-13 17:00:00+00', NULL, NULL, NULL, 'pendiente', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (3, 2, 1, 'QRO-CEL', 'Patio Querétaro', 'Almacén El Marqués', 'Bodega Celaya', NULL, 'GEO-01', '2026-12-11 11:00:00+00', '2026-12-11 12:30:00+00', '2026-12-11 14:00:00+00', '2026-12-11 17:00:00+00', '2026-12-11 11:05:00+00', '2026-12-11 12:40:00+00', '2026-12-11 14:10:00+00', '2026-12-11 16:55:00+00', '2026-12-11 17:40:00+00', false, NULL, NULL, NULL, NULL, 'completado', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (4, 2, 2, 'CEL-IRA', 'Bodega Celaya', 'Bodega Celaya', 'Centro de Distribución Irapuato', 'Entregar en andén 4.', 'GEO-01', '2026-12-11 18:00:00+00', '2026-12-11 19:00:00+00', '2026-12-11 20:00:00+00', '2026-12-12 00:00:00+00', '2026-12-11 18:10:00+00', '2026-12-11 19:05:00+00', NULL, NULL, NULL, false, NULL, NULL, NULL, NULL, 'en_curso', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (5, 2, 3, 'IRA-QRO', 'Centro de Distribución Irapuato', 'Centro de Distribución Irapuato', 'Patio Querétaro', NULL, NULL, '2026-12-12 01:00:00+00', '2026-12-12 01:30:00+00', '2026-12-12 02:00:00+00', '2026-12-12 05:00:00+00', NULL, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, NULL, 'pendiente', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (6, 3, 1, 'LEO-AGS', 'Patio León', 'Planta Silao', 'Almacén Aguascalientes', NULL, 'GEO-02', '2026-12-09 12:00:00+00', '2026-12-09 13:00:00+00', '2026-12-09 14:30:00+00', '2026-12-09 18:00:00+00', '2026-12-09 12:00:00+00', '2026-12-09 13:10:00+00', '2026-12-09 14:45:00+00', '2026-12-09 18:20:00+00', '2026-12-09 19:00:00+00', false, NULL, NULL, NULL, NULL, 'completado', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (7, 3, 2, 'AGS-LEO', 'Almacén Aguascalientes', 'Almacén Aguascalientes', 'Patio León', NULL, 'GEO-02', '2026-12-09 20:00:00+00', '2026-12-09 20:30:00+00', '2026-12-09 21:00:00+00', '2026-12-10 00:00:00+00', '2026-12-09 20:05:00+00', '2026-12-09 20:35:00+00', '2026-12-09 21:10:00+00', '2026-12-09 23:50:00+00', '2026-12-10 00:20:00+00', false, NULL, NULL, NULL, NULL, 'completado', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (8, 4, 1, 'QRO-SLP', 'Patio Querétaro', 'Planta San Juan del Río', 'Almacén San Luis Potosí', NULL, 'GEO-03', '2026-12-08 11:00:00+00', '2026-12-08 12:30:00+00', '2026-12-08 14:00:00+00', '2026-12-08 18:00:00+00', '2026-12-08 11:00:00+00', '2026-12-08 12:35:00+00', '2026-12-08 14:05:00+00', '2026-12-08 17:50:00+00', '2026-12-08 18:30:00+00', false, NULL, NULL, NULL, NULL, 'completado', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (9, 4, 2, 'SLP-ZAC', 'Almacén San Luis Potosí', 'Almacén San Luis Potosí', 'Bodega Zacatecas', NULL, 'GEO-03', '2026-12-08 20:00:00+00', '2026-12-08 20:30:00+00', '2026-12-08 21:00:00+00', '2026-12-09 01:00:00+00', '2026-12-08 20:00:00+00', '2026-12-08 20:40:00+00', '2026-12-08 21:20:00+00', '2026-12-09 01:10:00+00', '2026-12-09 01:45:00+00', false, NULL, NULL, NULL, NULL, 'completado', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (10, 4, 3, 'ZAC-AGS', 'Bodega Zacatecas', 'Bodega Zacatecas', 'Almacén Aguascalientes', NULL, 'GEO-03', '2026-12-09 12:00:00+00', '2026-12-09 12:30:00+00', '2026-12-09 13:00:00+00', '2026-12-09 16:00:00+00', '2026-12-09 12:10:00+00', '2026-12-09 12:35:00+00', '2026-12-09 13:05:00+00', '2026-12-09 15:55:00+00', '2026-12-09 16:30:00+00', false, NULL, NULL, NULL, NULL, 'completado', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (11, 4, 4, 'AGS-QRO', 'Almacén Aguascalientes', 'Almacén Aguascalientes', 'Patio Querétaro', NULL, 'GEO-03', '2026-12-09 18:00:00+00', '2026-12-09 18:30:00+00', '2026-12-09 19:00:00+00', '2026-12-09 23:00:00+00', '2026-12-09 18:00:00+00', '2026-12-09 18:30:00+00', '2026-12-09 19:10:00+00', '2026-12-09 23:05:00+00', '2026-12-09 23:30:00+00', false, NULL, NULL, NULL, NULL, 'completado', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (12, 5, 1, 'LEO-QRO', 'Patio León', 'Planta Silao', 'Patio Querétaro', 'Entregar en andén 2.', 'GEO-02', '2026-12-11 14:00:00+00', '2026-12-11 15:00:00+00', '2026-12-11 16:00:00+00', '2026-12-12 00:00:00+00', '2026-12-11 14:05:00+00', '2026-12-11 15:10:00+00', '2026-12-11 16:20:00+00', NULL, NULL, false, NULL, NULL, 'Carr. 45D km 120, Gto.', '2026-12-11 17:45:00+00', 'en_curso', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (13, 5, 2, 'QRO-LEO', 'Patio Querétaro', 'Patio Querétaro', 'Patio León', NULL, NULL, '2026-12-12 01:00:00+00', '2026-12-12 01:30:00+00', '2026-12-12 02:00:00+00', '2026-12-12 05:30:00+00', NULL, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, NULL, 'pendiente', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (14, 6, 1, 'LEO-AGS', 'Patio León', 'Planta Silao', 'Almacén Aguascalientes', 'Cita confirmada con almacén.', NULL, '2026-12-12 02:00:00+00', '2026-12-12 03:00:00+00', '2026-12-12 04:00:00+00', '2026-12-12 08:00:00+00', NULL, NULL, NULL, NULL, NULL, true, '2026-12-12 12:00:00+00', NULL, NULL, NULL, 'pendiente', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (15, 6, 2, 'AGS-ZAC', 'Almacén Aguascalientes', 'Almacén Aguascalientes', 'Bodega Zacatecas', NULL, NULL, '2026-12-12 14:00:00+00', '2026-12-12 14:30:00+00', '2026-12-12 15:00:00+00', '2026-12-12 18:00:00+00', NULL, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, NULL, 'cancelado', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (16, 6, 3, 'ZAC-LEO', 'Bodega Zacatecas', 'Bodega Zacatecas', 'Patio León', NULL, NULL, '2026-12-12 20:00:00+00', '2026-12-12 20:30:00+00', '2026-12-12 21:00:00+00', '2026-12-13 01:00:00+00', NULL, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, NULL, 'pendiente', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', '2026-12-11 17:00:00+00', 1, 'Tramo capturado por error');
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (17, 7, 1, 'LEO-AGS', 'Patio León', 'Planta Silao', 'Almacén Aguascalientes', NULL, NULL, '2026-12-10 12:00:00+00', '2026-12-10 13:00:00+00', '2026-12-10 14:00:00+00', '2026-12-10 18:00:00+00', NULL, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, NULL, 'pendiente', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (18, 8, 1, 'QRO-CEL', 'Patio Querétaro', 'Almacén El Marqués', 'Bodega Celaya', NULL, NULL, '2026-12-12 11:00:00+00', '2026-12-12 12:00:00+00', '2026-12-12 13:00:00+00', '2026-12-12 16:00:00+00', NULL, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, NULL, 'pendiente', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (19, 9, 1, 'QRO-SLP', 'Patio Querétaro', 'Planta San Juan del Río', 'Almacén San Luis Potosí', NULL, NULL, '2026-12-14 11:00:00+00', '2026-12-14 12:30:00+00', '2026-12-14 14:00:00+00', '2026-12-14 18:00:00+00', NULL, NULL, NULL, NULL, NULL, false, NULL, NULL, NULL, NULL, 'pendiente', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (20, 10, 1, 'QRO-CEL', 'Patio Querétaro', 'Almacén El Marqués', 'Bodega Celaya', NULL, 'GEO-01', '2026-12-10 11:00:00+00', '2026-12-10 12:30:00+00', '2026-12-10 14:00:00+00', '2026-12-10 17:00:00+00', '2026-12-10 11:10:00+00', '2026-12-10 12:45:00+00', '2026-12-10 14:20:00+00', '2026-12-10 17:15:00+00', '2026-12-10 17:50:00+00', false, NULL, NULL, NULL, NULL, 'completado', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);
INSERT INTO public.viaje_tramos (id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, salida_patio, cita_carga, salida_carga, descarga_programada, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, gps_estado, gps_timestamp, estado, created_at, updated_at, eliminado_at, eliminado_por_usuario_id, eliminado_motivo) VALUES (21, 11, 1, 'LEO-AGS', 'Patio León', 'Planta Silao', 'Almacén Aguascalientes', NULL, 'GEO-02', '2026-12-10 12:00:00+00', '2026-12-10 13:00:00+00', '2026-12-10 14:00:00+00', '2026-12-10 18:00:00+00', '2026-12-10 12:00:00+00', '2026-12-10 13:05:00+00', '2026-12-10 14:10:00+00', '2026-12-10 18:10:00+00', '2026-12-10 18:40:00+00', false, NULL, NULL, NULL, NULL, 'completado', '2026-12-11 18:00:00+00', '2026-12-11 18:00:00+00', NULL, NULL, NULL);


--
-- Data for Name: viaje_incidencias; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.viaje_incidencias (id, viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, creado_por, created_at) VALUES (1, 2, 4, 'Tráfico intenso', 'media', '2026-12-11 18:40:00+00', 'Carr. 45 km 32, Celaya, Gto.', 'Retraso estimado 20 min', 1, '2026-12-11 18:00:00+00');
INSERT INTO public.viaje_incidencias (id, viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, creado_por, created_at) VALUES (2, 3, 7, 'Retén de revisión', 'baja', '2026-12-09 22:00:00+00', 'Carr. 45 km 80, Ags.', 'Revisión de rutina, 15 min', 1, '2026-12-11 18:00:00+00');
INSERT INTO public.viaje_incidencias (id, viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, creado_por, created_at) VALUES (3, 5, 12, 'Falla mecánica', 'alta', '2026-12-11 15:30:00+00', 'Carr. 45D km 110, Gto.', 'Cambio de llanta', 1, '2026-12-11 18:00:00+00');


--
-- Data for Name: viaje_reaperturas; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.viaje_reaperturas (id, viaje_id, usuario_id, estado_previo, motivo, tramo_ids, created_at) VALUES (1, 3, 1, 'completado', 'Se corrigió la hora de descarga del tramo 2', '[7]', '2026-12-10 18:00:00+00');


--
-- Data for Name: vinculos_clerk; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.vinculos_clerk (usuario_id, clerk_user_id, correo_enviado, huella_clave, baneado, sincronizado_at, created_at) VALUES (1, 'user_escenario1', NULL, NULL, false, NULL, '2026-12-18 07:57:53.945693+00');
INSERT INTO public.vinculos_clerk (usuario_id, clerk_user_id, correo_enviado, huella_clave, baneado, sincronizado_at, created_at) VALUES (2, 'user_escenario2', NULL, NULL, false, NULL, '2026-12-18 07:57:53.945693+00');
INSERT INTO public.vinculos_clerk (usuario_id, clerk_user_id, correo_enviado, huella_clave, baneado, sincronizado_at, created_at) VALUES (3, 'user_escenario3', NULL, NULL, false, NULL, '2026-12-18 07:57:53.945693+00');
INSERT INTO public.vinculos_clerk (usuario_id, clerk_user_id, correo_enviado, huella_clave, baneado, sincronizado_at, created_at) VALUES (4, 'user_escenario4', NULL, NULL, false, NULL, '2026-12-18 07:57:53.945693+00');
INSERT INTO public.vinculos_clerk (usuario_id, clerk_user_id, correo_enviado, huella_clave, baneado, sincronizado_at, created_at) VALUES (5, 'user_escenario5', NULL, NULL, false, NULL, '2026-12-18 07:57:53.945693+00');
INSERT INTO public.vinculos_clerk (usuario_id, clerk_user_id, correo_enviado, huella_clave, baneado, sincronizado_at, created_at) VALUES (6, 'user_escenario6', NULL, NULL, false, NULL, '2026-12-18 07:57:53.945693+00');
INSERT INTO public.vinculos_clerk (usuario_id, clerk_user_id, correo_enviado, huella_clave, baneado, sincronizado_at, created_at) VALUES (8, 'user_escenario8', NULL, NULL, false, NULL, '2026-12-18 07:57:53.945693+00');


--
-- Name: clientes_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.clientes_id_seq', 4, false);


--
-- Name: despacho_origen_destino_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.despacho_origen_destino_id_seq', 4, false);


--
-- Name: despachos_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.despachos_id_seq', 22, false);


--
-- Name: directorio_monitoreo_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.directorio_monitoreo_id_seq', 5, false);


--
-- Name: import_lotes_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.import_lotes_id_seq', 2, false);


--
-- Name: import_plantillas_excel_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.import_plantillas_excel_id_seq', 5, false);


--
-- Name: informes_guardados_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.informes_guardados_id_seq', 5, false);


--
-- Name: numeros_emergencia_estado_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.numeros_emergencia_estado_id_seq', 6, false);


--
-- Name: operadores_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.operadores_id_seq', 5, false);


--
-- Name: seguimiento_despacho_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.seguimiento_despacho_id_seq', 5, false);


--
-- Name: seguimiento_incidencias_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.seguimiento_incidencias_id_seq', 3, false);


--
-- Name: solicitudes_edicion_tramo_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.solicitudes_edicion_tramo_id_seq', 10, false);


--
-- Name: tramos_catalogo_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.tramos_catalogo_id_seq', 5, false);


--
-- Name: unidades_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.unidades_id_seq', 6, false);


--
-- Name: usuarios_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.usuarios_id_seq', 8, false);


--
-- Name: viaje_incidencias_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.viaje_incidencias_id_seq', 4, false);


--
-- Name: viaje_reaperturas_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.viaje_reaperturas_id_seq', 2, false);


--
-- Name: viaje_tramos_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.viaje_tramos_id_seq', 22, false);


--
-- Name: viajes_id_seq; Type: SEQUENCE SET; Schema: public; Owner: -
--

SELECT pg_catalog.setval('public.viajes_id_seq', 12, false);


--
-- PostgreSQL database dump complete
--


