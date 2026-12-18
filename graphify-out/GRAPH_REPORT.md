# Graph Report - bitacora y planificador  (2026-12-18)

## Corpus Check
- 1121 files · ~1,872,761 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 16 file(s) not represented in the graph (top: (none) 9, .toml 5, .example 1)

## Summary
- 13825 nodes · 37572 edges · 468 communities (420 shown, 48 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 2957 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7958824c`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- esquema_paridad.rs
- vitest
- db
- calidad.rs
- with
- routes/seguimiento_publico.rs
- Trazabilidad — [[migracion-convivencia-lectura]]
- web/package.json
- compilerOptions
- web.rs
- auth_rls.rs
- cn
- administracion.tsx
- package.json
- json
- parametros.rs
- .oxfmtrc.json
- aplicar-migraciones.sh
- migraciones-al-dia.sh
- pnpm-workspace.yaml
- routeTree.gen.ts
- Boton
- src/alertas.rs
- tracker-api
- updates
- conversion.rs
- environment
- mapa_gps.rs
- produccion_volcado.rs
- importador/mod.rs
- maria.rs
- reporte.rs
- db/viajes.rs
- importador_produccion.rs
- EscrituraNativa
- destino.rs
- auth_token.rs
- legacy_inventario.rs
- cli/accesos.rs
- environment
- grabar-fixtures.mjs
- legacy_grabacion.rs
- inventario.rs
- legacy.rs
- legacy_fotografias.rs
- Hallazgos
- origen.rs
- comun/clerk.rs
- main.rs
- todo
- ClienteClerk
- fechas.ts
- corregir_programacion.rs
- entorno.tsx
- comun/mod.rs
- auth_usuario.rs
- produccion_esquema.rs
- Linea
- notificaciones-mensajes.ts
- http.rs
- monitoreo_escritura.rs
- cli/clerk.rs
- importador_modos.rs
- lucide-react
- Boton.tsx
- portal_cliente_paridad.rs
- escenario
- TransaccionDeUsuario
- Modo
- Resultado
- routes/despachos.rs
- importador_cli.rs
- Linea
- medir_lectura.rs
- FormularioViaje.tsx
- ImportarExcel.tsx
- limite.rs
- enlaces_acceso.rs
- AppState
- vite-env.d.ts
- src/config.rs
- comun/administracion.rs
- db/programacion.rs
- Rol
- db/mod.rs
- db/eventos.rs
- mapa_en_vivo.rs
- casos/incidencias.rs
- components.json
- valores-sueltos.test.ts
- transaccion_de_lectura
- montar
- tokens.test.ts
- Paginacion
- mensajes_viaje.rs
- Tarjeta.tsx
- columnas_maria
- accesos_cli.rs
- Requisitos — [[pantalla-bitacora]]
- columnas_pg
- harness.yml
- portal_cliente_concurrencia.rs
- 4. Pantallas
- routes/seguimiento.rs
- audit
- init.sh script
- despacho.tsx
- esquema_indices.rs
- env
- on
- cn
- Decisiones técnicas
- scripts
- EstadoDeViaje
- operador.rs
- TipoAviso
- api-sintetica.ts
- Rol
- MapaTracker.test.tsx
- Tareas — [[migracion-preparacion]]
- Tareas — [[migracion-lectura-viajes]]
- AGENTS.md — Mapa de navegación para agentes de IA
- instalarApiSintetica
- Avatar.tsx
- Tareas — [[migracion-convivencia-lectura]]
- Seguridad — tracker
- mapa_ingesta.rs
- Modo
- localizaciones-stub.ts
- EstadoDeTramo
- review: migracion-auth-roles
- Tareas — [[migracion-importador]]
- Tareas — [[motor-reglas]]
- entorno_dev.rs
- Decisiones técnicas
- Tareas — [[migracion-inventario-legacy]]
- review: migracion-preparacion
- misViajes.test.tsx
- AlertaCiclo
- escenario
- portal_cliente_catalogos.rs
- viajes_listado.rs
- grabar
- Implementación — migracion-importador
- Tareas — [[pantalla-detalle-viaje]]
- Tareas — [[pantalla-inicio]]
- revision.rs
- Trazabilidad — [[migracion-preparacion]]
- _template/requirements.md
- Tareas — [[enlace-publico-seguimiento]]
- Revisión de pantalla-despacho
- Tabla
- Contrato HTTP y pruebas
- Decisiones técnicas
- Requisitos funcionales
- Tareas — [[pantalla-mis-viajes]]
- Decisiones técnicas
- Despliegue — app nueva en convivencia de solo lectura
- Plan: unir Bitácora + Planificador con el estilo del video
- Requisitos — [[migracion-administracion]]
- Decisiones técnicas
- fase
- Dirección visual — tracker
- Implementación — migracion-auth-roles
- impl: migracion-inventario-legacy
- review: migracion-inventario-legacy
- Requisitos funcionales
- Decisiones técnicas
- Tareas — [[pantalla-bitacora]]
- Tareas — [[pantalla-despacho]]
- 0001_base.sql
- Revisión de migracion-lectura-viajes
- De negocio (se aceptan en bloque con la recomendación salvo que digas otra cosa)
- Requisitos funcionales
- Tareas — [[migracion-esquema-produccion]]
- Decisiones técnicas
- Requisitos funcionales
- casos/monitoreo.rs
- routes/informes.rs
- Base (los construye `sistema-de-diseno`)
- notificaciones_planificaciones.rs
- review: pantalla-inicio
- review: sistema-de-diseno
- Tareas — [[mapa-en-vivo]]
- Tareas — [[mensajes-viaje]]
- Decisiones técnicas
- Decisiones técnicas
- Requisitos funcionales
- Prompts para Claude Code, fase por fase
- Decisión de stack — tracker
- Resumen de spec — `pantalla-mis-viajes`
- Requisitos — [[motor-reglas]]
- Requisitos funcionales
- convivencia_rol_api.rs
- guardados.rs
- Conventions — tracker
- Historial de sesiones
- impl: herramientas-seguridad (cargo-deny, gitleaks y zizmor en el CI)
- Implementación — migracion-esquema-produccion (id 22)
- Implementación — migracion-preparacion
- routes/programacion.rs
- Requisitos — [[migracion-auth-roles]]
- Decisiones técnicas
- Requisitos funcionales
- envio.rs
- MapaTracker.tsx
- aplicacion.tsx
- CHECKPOINTS — Evaluación del estado final
- services
- Producto — tracker
- db/alertas.rs
- Decisiones técnicas
- Requisitos funcionales
- Requisitos — [[migracion-esquema-produccion]]
- Requisitos — [[migracion-notificaciones]]
- Revisión de archify para instalarla fijada a un commit
- Requisitos — [[mapa-en-vivo]]
- Resumen de spec — `migracion-convivencia-lectura`
- Requisitos funcionales
- SalidaFase
- mapa_funciones.rs
- environment
- API v2 · Lectura de viajes
- clerk-local.tsx
- imagen
- Exploración — `migracion-portal-cliente` (15): escrituras del Planificador y paridad
- explore: migracion-preparacion (R4)
- Revisión cruzada de API — 5, 11–19 y 23
- Requisitos — [[enlace-publico-seguimiento]]
- Requisitos — [[mensajes-viaje]]
- Tareas — [[migracion-limpieza]]
- importador_datos.rs
- pruebas.rs
- domain/refresco.rs
- duration
- Diseño — [[pantalla-bitacora]]
- clerk_operador.rs
- Skills candidatas para el stack destino — investigación
- compose.ensayo.yml
- postgres
- healthcheck
- jwks
- Inventario de los endpoints PHP legacy
- transaccion_de_lectura
- explore: pantalla-inicio
- Spec de migracion-administracion
- identidad.ts
- Revisión cruzada de specs — 12, 14, 5, 6, 7, 8, 9, 10, 13, 19, 23, 24, 20
- Resumen de spec — `enlace-publico-seguimiento`
- Resumen de spec — `mensajes-viaje`
- Revisión de pantalla-mis-viajes
- Resumen de spec — `pantalla-inicio`
- despacho.spec.ts
- mensajes-viaje.spec.ts
- Requisitos — [[migracion-limpieza]]
- Diseño — [[migracion-lectura-viajes]]
- Rol obligatorio: leader
- explore: migracion-notificaciones (12) y migracion-administracion (14)
- AccionesEstadoViaje.tsx
- routes/enlaces.rs
- RevisarSolicitudes.tsx
- plan.rs
- Rechazo
- EDITOR_BAJIO
- analisis.rs
- Architecture — tracker
- captura.test.tsx
- transaccion_de_usuario
- Resumen de spec — `migracion-limpieza`
- paquete.rs
- Detalle de viaje
- Diseño — [[migracion-limpieza]]
- portal_cliente_cobertura.rs
- Diseño — [[mensajes-viaje]]
- Resumen de spec — `migracion-notificaciones`
- Diseño — [[pantalla-inicio]]
- mensajes_campana.rs
- MockMap
- Instrucciones para Gemini — tracker
- Sesión activa
- esquemas.rs
- localizaciones-stub.ts
- CodigoDeError
- portal_cliente_permisos.rs
- celdas.rs
- solicitudes.spec.ts
- db/enlaces.rs
- react
- cli/gps.rs
- verificar.mjs
- acciones.rs
- informes_paridad.rs
- domain/programacion.rs
- administracion_usuarios.rs
- enlaces_publico.rs
- routes/viajes.rs
- services
- Destino
- Avatar.tsx
- excel/mod.rs
- Mis viajes
- localizaciones.ts
- Última sesión
- routes/eventos.rs
- bitacora_global.rs
- notificaciones.ts
- confirmar_escritura
- routes/mensajes.rs
- API: orden de implementación y dueño de cada pieza compartida
- Resumen de spec — `pantalla-detalle-viaje`
- ref_node_fs
- clerk-stub.tsx
- Tareas — [[migracion-administracion]]
- Resumen de spec — `mapa-en-vivo`
- Resumen de spec — `motor-reglas`
- Resumen de spec — `pantalla-despacho`
- importaciones_vista_previa.rs
- Instante
- Feature 17 · migracion-corte
- Resumen de spec — `pantalla-bitacora`
- administracion_paridad.rs
- Diseño — [[pantalla-mis-viajes]]
- tests/informes_guardados.rs
- domain/informes.rs
- Diseño — [[mapa-en-vivo]]
- domain/mapa.rs
- ErrorDeLaApi
- pdf.rs
- importaciones_excel_huecos.rs
- administracion_base.rs
- administracion.spec.ts
- AppError
- importaciones_envio.rs
- domain/mod.rs
- portal_cliente_contrato.rs
- portal-catalogos.spec.ts
- domain/corte.rs
- routes/gps.rs
- Rechazo
- columnas.rs
- verificacion.rs
- importaciones_paridad.rs
- Implementación de pantalla-inicio
- routes/ubicaciones.rs
- portal_cliente_aislamiento.rs
- importaciones_archivo.rs
- reglas_rutas.rs
- importaciones_guardas.rs
- Muestra.tsx
- lectura_comun.rs
- grabar-fixtures.test.mjs
- domain/mensajes.rs
- informes_huecos.rs
- verificar-solicitudes.mjs
- ver_publico.rs
- informes_archivos.rs
- domain/gps.rs
- MisSolicitudes.tsx
- DestinoDeImportacion
- importador_esquema.rs
- monitoreo_papelera.rs
- excel/lectura.rs
- enlaces_limite.rs
- comprobar
- importaciones_rls.rs
- gps_equipos.rs
- informes_heredados.rs
- hijo.rs
- catalogos/mod.rs
- routes/solicitudes.rs
- convivencia_escritura.rs
- Inventario
- gps/mod.rs
- verificar-incidencias.mjs
- correr_bien
- lectura_openapi.rs
- Usuario
- reglas_aislamiento.rs
- Checkpoints
- eta.rs
- Tareas — [[migracion-notificaciones]]
- InstanciaMapa
- monitoreo_paridad.rs
- LimitePublico
- Lugar
- Trazabilidad — [[migracion-escritura-monitoreo]]
- importador_conversion.rs
- cli/reversa.rs
- domain/mod.rs
- montarConFallo
- mapa_ubicaciones.rs
- sistema-de-diseno v2: prototipo nuevo y shadcn/ui (2026-12-15)
- seguimiento-integracion.spec.ts
- csp.spec.ts
- cabeceras.rs
- Libro
- proceso.rs
- Modo
- apiFalsa
- db/monitoreo.rs
- ErrorAsignar
- grisesDelEstiloMapa.ts
- Api
- horarios.rs
- Implementación de sistema-de-diseno
- ErrorReversa
- openapi.rs
- fechas.rs
- archivos.rs
- normalizar
- reglas_evaluacion.rs
- Requisitos — [[migracion-inventario-legacy]]
- corte/reversa.rs
- aplicar
- review: migracion-convivencia-lectura
- retencion.rs
- convertir
- EtapaVentana
- Problema
- Verification — Cómo demostrar que una feature funciona
- db/seguimiento_publico.rs
- TipoDeParada
- Regla
- scripts
- Revisión 2
- corte_captura.rs
- RolEfectivo
- corte_reversa.rs
- Por requisito: prueba, rojo y commit
- Corrida real contra producción (aislada)

## God Nodes (most connected - your core abstractions)
1. `AppError` - 643 edges
2. `TransaccionDeUsuario` - 339 edges
3. `Usuario` - 254 edges
4. `AppState` - 216 edges
5. `escenario()` - 153 edges
6. `vitest` - 132 edges
7. `cn()` - 131 edges
8. `montar()` - 131 edges
9. `react` - 129 edges
10. `Boton()` - 126 edges

## Surprising Connections (you probably didn't know these)
- `1. gitleaks` --references--> `paths`  [INFERRED]
  progress/impl_migracion-inventario-legacy.md → web/src/lib/api/tipos.ts
- ``.gitleaks.toml`: las 3 entradas permitidas son exactas` --references--> `paths`  [INFERRED]
  progress/review_migracion-inventario-legacy.md → web/src/lib/api/tipos.ts
- `7. importante · R2 · La prueba permite consultar PostgreSQL antes del 400` --references--> `leer()`  [INFERRED]
  progress/revision-temprana_migracion-lectura-viajes.md → web/src/styles/prueba/documento.ts
- `Decisiones técnicas` --references--> `Campo()`  [INFERRED]
  specs/mensajes-viaje/design.md → web/src/lib/ui/Campo.tsx
- `Para que el leader actualice `docs/conventions.md` (l. 64)` --references--> `Button()`  [INFERRED]
  progress/spec_sistema-de-diseno-v2.md → web/src/lib/ui/shadcn/button.tsx

## Import Cycles
- 1-file cycle: `api/src/domain/estados.rs -> api/src/domain/estados.rs`
- 1-file cycle: `api/src/routes/viajes.rs -> api/src/routes/viajes.rs`
- 1-file cycle: `api/tests/importaciones_alta.rs -> api/tests/importaciones_alta.rs`
- 1-file cycle: `api/src/domain/reglas/mod.rs -> api/src/domain/reglas/mod.rs`
- 1-file cycle: `api/src/domain/fechas.rs -> api/src/domain/fechas.rs`
- 2-file cycle: `api/src/importador/destino.rs -> api/src/importador/mod.rs -> api/src/importador/destino.rs`
- 2-file cycle: `api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/mod.rs`
- 2-file cycle: `api/src/importador/mod.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs`
- 2-file cycle: `api/src/casos/reglas/evaluar_reglas.rs -> api/src/casos/reglas/mod.rs -> api/src/casos/reglas/evaluar_reglas.rs`
- 2-file cycle: `api/src/domain/reglas/citas_empalmadas.rs -> api/src/domain/reglas/evaluar.rs -> api/src/domain/reglas/citas_empalmadas.rs`
- 2-file cycle: `api/src/domain/reglas/evaluar.rs -> api/src/domain/reglas/mod.rs -> api/src/domain/reglas/evaluar.rs`
- 2-file cycle: `api/src/domain/reglas/evaluar.rs -> api/src/domain/reglas/monitorista_saturado.rs -> api/src/domain/reglas/evaluar.rs`
- 2-file cycle: `api/src/domain/reglas/evaluar.rs -> api/src/domain/reglas/retraso_acumulado.rs -> api/src/domain/reglas/evaluar.rs`
- 2-file cycle: `api/src/domain/reglas/evaluar.rs -> api/src/domain/reglas/salida_tarde.rs -> api/src/domain/reglas/evaluar.rs`
- 2-file cycle: `api/src/routes/envio.rs -> api/src/routes/mod.rs -> api/src/routes/envio.rs`
- 2-file cycle: `api/src/excel/hijo.rs -> api/src/excel/proceso.rs -> api/src/excel/hijo.rs`
- 2-file cycle: `api/src/casos/notificaciones/marcar_lectura.rs -> api/src/casos/notificaciones/mod.rs -> api/src/casos/notificaciones/marcar_lectura.rs`
- 3-file cycle: `api/src/importador/destino.rs -> api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs`
- 3-file cycle: `api/src/importador/destino.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs -> api/src/importador/destino.rs`

## Communities (468 total, 48 thin omitted)

### Community 0 - "esquema_paridad.rs"
Cohesion: 0.07
Nodes (66): r14_migrar_varias_bases_en_paralelo_no_falla_por_los_roles(), ColumnaMaria, ColumnaPg, columnas_maria(), columnas_pg(), es_de_infraestructura(), FilaColumnaPg, Indice (+58 more)

### Community 2 - "vitest"
Cohesion: 0.02
Nodes (128): @testing-library/react, @testing-library/user-event, vitest, OpenAPI y tipos (R26–R28), crearCliente(), perder(), CuerpoDeError, ErrorDeApi (+120 more)

### Community 4 - "db"
Cohesion: 0.07
Nodes (35): build, environment, healthcheck, image, init, ports, post_start, volumes (+27 more)

### Community 5 - "calidad.rs"
Cohesion: 0.12
Nodes (41): AuditoresFalsos, AUDITORIA_DE_INIT_SH, ci_cargo_deny_bloquea_si_encuentra_algo(), ci_cargo_deny_revisa_api_con_su_deny_toml_y_version_fijada(), ci_gitleaks_bloquea_si_encuentra_un_secreto(), ci_gitleaks_fija_la_version_y_el_sha256_sin_la_accion_de_pago(), ci_gitleaks_no_ejecuta_un_binario_con_otro_sha256(), ci_gitleaks_revisa_todo_el_historial_con_el_binario_verificado() (+33 more)

### Community 6 - "with"
Cohesion: 0.10
Nodes (25): steps, AUDIT_LEVEL, GITHUB_TOKEN, IMAGEN, IMAGEN_REPOSITORIO, TRACKER_VERSION, USUARIO, VITE_CLERK_PUBLISHABLE_KEY (+17 more)

### Community 7 - "routes/seguimiento_publico.rs"
Cohesion: 0.14
Nodes (12): MapaPublico, cabeceras_publicas(), formato_valido(), Horarios, huella(), MapaDelEnlace, PosicionDelEnlace, rutas() (+4 more)

### Community 8 - "Trazabilidad — [[migracion-convivencia-lectura]]"
Cohesion: 0.13
Nodes (19): clave_secreta_de_prueba(), ClerkFalso, comprobar_conciliacion(), corte_disponible(), HASH, preparar_clerk(), Proceso, r14_valida_antes_de_conectar_y_no_repite_valores() (+11 more)

### Community 10 - "web/package.json"
Cohesion: 0.05
Nodes (35): happy-dom, oxlint, shadcn, tailwindcss, @tailwindcss/vite, @tanstack/router-plugin, @testing-library/dom, @types/react (+27 more)

### Community 12 - "compilerOptions"
Cohesion: 0.10
Nodes (20): compilerOptions, exactOptionalPropertyTypes, isolatedModules, jsx, lib, module, moduleResolution, noEmit (+12 more)

### Community 13 - "web.rs"
Cohesion: 0.08
Nodes (18): CambioDeEnlace, EnlaceNuevo, r1_el_token_tiene_32_bytes_es_distinto_cada_vez_y_no_sale_en_debug(), r5_solo_hay_tres_vigencias_en_horas_exactas(), Vigencia, SieteDias, TreintaDias, UnDia (+10 more)

### Community 14 - "auth_rls.rs"
Cohesion: 0.08
Nodes (55): actualizar_importando(), assert_cobertura(), cliente_1(), CLIENTE_A, CLIENTE_B, CLIENTE_INACTIVO, codigo(), columna_de_usuario() (+47 more)

### Community 15 - "cn"
Cohesion: 0.03
Nodes (120): ActorAdmin, ClaveEstadoDeAcceso, ClienteAsignado, ClienteParaAsignar, CuentaAdmin, esDeOperador(), esRolCliente(), EstadoDeAcceso (+112 more)

### Community 16 - "administracion.tsx"
Cohesion: 0.05
Nodes (45): AltaClienteUsuario, AltaClienteUsuarioEntrada, CLAVE_ADMIN, ClienteAdmin, ClienteAsignado, ClienteRecienteAdmin, ListaClientesAdmin, ListaCuentasAdmin (+37 more)

### Community 17 - "package.json"
Cohesion: 0.12
Nodes (15): description, devDependencies, openapi-typescript@7.13.0, oxfmt@0.82.0, typescript@5.9.3, engines, node, typescript (+7 more)

### Community 19 - "json"
Cohesion: 0.11
Nodes (37): config(), evaluar_citas_empalmadas(), lugar_normalizado(), par(), r6_citas_empalmadas_debajo_igual_y_encima_del_limite(), r6_citas_empalmadas_exige_lugar_dia_y_viajes_distintos(), evaluar(), AHORA (+29 more)

### Community 20 - "parametros.rs"
Cohesion: 0.02
Nodes (116): Mapa, SesionClerk, Parada, LIMITE, PAGINA, LIMITE, PAGINA, usuario_de_la_sesion() (+108 more)

### Community 28 - "routeTree.gen.ts"
Cohesion: 0.02
Nodes (154): Manejo de errores, 7e. Código existente que tocan estos tokens (no se cambió nada), Web (`web/src/lib/auth/*.test.tsx`, `web/src/variables.test.ts`), @clerk/react, clsx, @fontsource-variable/inter, openapi-fetch, react-dom (+146 more)

### Community 30 - "Boton"
Cohesion: 0.03
Nodes (175): Decisiones (2026-12-16), Decisiones técnicas tomadas en `design.md` (para la aprobación delegada), Dependencias con otras features (dueños de `progress/orden-api.md`), Huecos de API, Preguntas para el humano (decididas el 2026-12-16 con la recomendación; ver «Decisiones (2026-12-16)»), Resumen de spec — `migracion-portal-cliente`, Revisión (cruzada API), Archivos afectados (+167 more)

### Community 31 - "src/alertas.rs"
Cohesion: 0.05
Nodes (60): Alerta, Atraso, Ciclo, Peticion, Emisor, emisor_con_memoria(), EMISOR, emitir_ciclo() (+52 more)

### Community 33 - "updates"
Cohesion: 0.12
Nodes (16): patterns, update-types, default-days, acciones, cargo-menores, web-menores, interval, updates (+8 more)

### Community 34 - "conversion.rs"
Cohesion: 0.22
Nodes (16): CENTINELA_NUNCA, convertir(), convertir_texto(), decimal_cabe(), DESFASE_ORIGEN, dias_del_mes(), fecha_implausible(), fecha_invalida() (+8 more)

### Community 35 - "environment"
Cohesion: 0.07
Nodes (48): build, depends_on, environment, healthcheck, image, ports, pull_policy, context (+40 more)

### Community 36 - "mapa_gps.rs"
Cohesion: 0.17
Nodes (35): router(), ahora_bd(), confirmar(), el_cliente_b_declara(), estado(), guardadas(), hace(), post_gps() (+27 more)

### Community 37 - "produccion_volcado.rs"
Cohesion: 0.16
Nodes (27): carpeta(), correo_permitido(), correos(), es_fecha(), fixture(), FIXTURES, MARCADOR, r1_solo_saca_create_table_y_alter_table_sin_valores_en_ninguna_salida() (+19 more)

### Community 38 - "importador/mod.rs"
Cohesion: 0.07
Nodes (54): AlBorrar, Cascada, Defecto, Nulo, Restringir, SinAccion, ForaneaPg, ajustar_identidades() (+46 more)

### Community 39 - "maria.rs"
Cohesion: 0.08
Nodes (20): BaseMaria, CON_ESCENARIO, CON_SEED, CONTADOR, ESCENARIO, ESQUEMA, FECHA_ANCLA, opciones_admin() (+12 more)

### Community 40 - "reporte.rs"
Cohesion: 0.15
Nodes (14): ahora_rfc3339(), Clave, conteo_correcciones(), conteo_observaciones(), conteo_problemas(), Correccion, GrupoObservacion, Observacion (+6 more)

### Community 41 - "db/viajes.rs"
Cohesion: 0.04
Nodes (71): kpis_de_hoy(), KpisDeHoy, leer(), ListaDeViajes, listar_viajes(), armar(), TramoLeido, ViajeLeido (+63 more)

### Community 42 - "importador_produccion.rs"
Cohesion: 0.11
Nodes (29): avisos(), BASE_PRODUCCION, CADENA_CASCADE, CON_EXCLUIDAS, correcciones(), DE_PRODUCCION, DE_R4, DE_R6 (+21 more)

### Community 43 - "EscrituraNativa"
Cohesion: 0.04
Nodes (79): del_editor(), numeros_de_tramos(), RUTA_FRECUENTE_MIN_USOS, UsuarioEditor, HASTA_150, HASTA_2000, HASTA_255, Objeto (+71 more)

### Community 44 - "destino.rs"
Cohesion: 0.19
Nodes (24): ajustar_identidad(), borrar_ausentes(), ColumnaPg, contar(), copiar_de_paso(), duplicados(), EsquemaPg, ident() (+16 more)

### Community 46 - "auth_token.rs"
Cohesion: 0.11
Nodes (36): app(), BASE, bearer(), Cabeceras, cabeceras_con(), config_con(), CUERPO_401, CUERPO_503 (+28 more)

### Community 47 - "legacy_inventario.rs"
Cohesion: 0.09
Nodes (51): leer(), raiz(), archivos_php(), recorrer(), sha256_hex(), accion(), archivos_del_indice(), archivos_nombrados() (+43 more)

### Community 48 - "cli/accesos.rs"
Cohesion: 0.16
Nodes (24): listar_accesos(), correr(), describir(), error_de_base(), estado(), leer_argumentos(), leer_asignacion(), leer_estado() (+16 more)

### Community 50 - "environment"
Cohesion: 0.06
Nodes (55): build, depends_on, environment, healthcheck, image, ports, pull_policy, context (+47 more)

### Community 52 - "grabar-fixtures.mjs"
Cohesion: 0.09
Nodes (35): Desviaciones y decisiones que no estaban en la spec, APPS, CLAVES, coincide(), COMPOSE, conClaveTemporal(), credenciales(), CREDENCIALES_EXTRA (+27 more)

### Community 53 - "legacy_grabacion.rs"
Cohesion: 0.13
Nodes (27): casos_de_planificaciones(), compose_fixtures(), con_el_script(), correr(), DOCKER, DockerFalso, grabar(), huellas_de() (+19 more)

### Community 54 - "inventario.rs"
Cohesion: 0.10
Nodes (34): CAMPOS, celda(), celdas(), columnas_de(), columnas_entre_parentesis(), desde_texto(), detalles(), es_nombre() (+26 more)

### Community 55 - "legacy.rs"
Cohesion: 0.16
Nodes (28): APPS, ArchivoPhp, capturas(), cita_valida(), citas(), cors_abierto(), esquema(), ESQUEMA (+20 more)

### Community 56 - "legacy_fotografias.rs"
Cohesion: 0.17
Nodes (30): carpeta_de(), casos(), con_fotografias(), endpoints_de_casos(), ESCENARIO, foto(), fotografias_de(), json_de_paridad() (+22 more)

### Community 57 - "Hallazgos"
Cohesion: 0.50
Nodes (3): En resumen, Lo que sí cuadra (verificado por lectura), Revisión temprana — `sistema-de-diseno` (feature 6)

### Community 58 - "origen.rs"
Cohesion: 0.21
Nodes (13): abrir_snapshot(), claves_de(), ColumnaOrigen, dependientes(), en_claves(), EsquemaOrigen, huerfanas(), ident() (+5 more)

### Community 59 - "comun/clerk.rs"
Cohesion: 0.05
Nodes (29): atender(), DatosClerk, error_clerk(), estado(), EstadoJwks, Falla, InvitacionFalsa, json_de_invitacion() (+21 more)

### Community 60 - "main.rs"
Cohesion: 0.11
Nodes (9): accesos(), clerk(), gps(), importar(), iniciar(), main(), reversa_cmd(), senal_de_apagado() (+1 more)

### Community 61 - "todo"
Cohesion: 0.25
Nodes (33): clerk(), FilaVinculo, HASH_A, HASH_B, preparar_r20(), r19_con_simular_no_cambia_clerk_ni_la_base(), r19_importar_crea_el_usuario_con_external_id_correo_y_digest_y_lo_vincula(), r19_real_importa_un_usuario_y_su_contrasena_entra() (+25 more)

### Community 62 - "ClienteClerk"
Cohesion: 0.11
Nodes (16): ClienteClerk, codigo_de_error(), CorreoJson, ErrorClerk, NoResponde, Respuesta, espera_de_retry_after(), ESPERA_MAXIMA_429 (+8 more)

### Community 63 - "fechas.ts"
Cohesion: 0.03
Nodes (147): Entradas externas, lucide-react, EstadoFase, UnidadSeguimientoVivo, esperaDeLimite(), esSeguimiento(), HorariosPublicos, obtenerSeguimiento() (+139 more)

### Community 64 - "corregir_programacion.rs"
Cohesion: 0.06
Nodes (69): comprobar_version(), confirmar(), agregar_tramo(), DEMASIADOS_TRAMOS, intentar(), CambioDeTramo, campos_editados(), comprobar_dia() (+61 more)

### Community 66 - "entorno.tsx"
Cohesion: 0.11
Nodes (35): @clerk/localizations, proveedorDeClerk(), TABLA, abrirBorrador(), peticiones(), clases(), controlesSinFocoNiTamano(), esPantallaDePaso() (+27 more)

### Community 67 - "comun/mod.rs"
Cohesion: 0.05
Nodes (57): UsuarioMonitoreo, AnulacionIncidencia, anular(), AvanceIncidencia, avanzar(), Destino, EstadoIncidencia, Abierta (+49 more)

### Community 68 - "auth_usuario.rs"
Cohesion: 0.12
Nodes (18): r5_sin_las_variables_de_clerk_el_servidor_no_arranca_y_las_nombra(), Api, DIFERENCIAS_CON_PHP, DOBLE_FACTOR, foto(), r11_monitoreo_sin_segundo_factor_recibe_403_en_toda_ruta_con_sesion(), r12_cada_guarda_deja_pasar_solo_a_sus_roles(), r13_el_escenario_importado_entra_como_dice_la_tabla() (+10 more)

### Community 69 - "produccion_esquema.rs"
Cohesion: 0.11
Nodes (35): foraneas_maria(), foraneas_pg(), indices_maria(), LlaveForanea, tablas_maria(), COLUMNAS_DE_PRODUCCION, columnas_por_nombre(), defecto() (+27 more)

### Community 70 - "Linea"
Cohesion: 0.07
Nodes (42): Importacion, Hecha, NoImportable, importar_usuario(), NoImportable, Inactivo, NoExiste, YaVinculado (+34 more)

### Community 71 - "notificaciones-mensajes.ts"
Cohesion: 0.08
Nodes (33): AccionFallida, actualizarVistos(), claveMensajes(), entradaVistos(), INTERVALO_SONDEO_MENSAJES_MS, leerPermisoEscritorio(), MarcaDeConversacion, marcarMensajeLeido() (+25 more)

### Community 72 - "http.rs"
Cohesion: 0.11
Nodes (8): ClienteHttp, Cuerpo, error_con_causas(), ErrorHttp, Demasiado, Tiempo, Transporte, RespuestaHttp

### Community 73 - "monitoreo_escritura.rs"
Cohesion: 0.19
Nodes (42): cantidades(), CON_OPERADOR, conflicto(), detalle(), efecto(), ejecutar(), enviar(), error() (+34 more)

### Community 74 - "cli/clerk.rs"
Cohesion: 0.14
Nodes (27): normalizar_correo(), Accion, Correo, Invitar, Reconciliar, Vincular, correr(), correr_heredada() (+19 more)

### Community 75 - "importador_modos.rs"
Cohesion: 0.18
Nodes (23): api(), cuerpo(), EMISOR, ICONO, MARCADOR, obtener(), peticion(), r5_archivos_con_cache_segun_ruta_y_navegacion_sin_cache() (+15 more)

### Community 76 - "lucide-react"
Cohesion: 0.07
Nodes (34): CabeceraJws, edad(), ENTRE_KID_DESCONOCIDOS, ErrorDeVerificacion, Invalido, NoDisponible, ESPERA_TRAS_FALLA, LIMITE_JWKS (+26 more)

### Community 77 - "Boton.tsx"
Cohesion: 0.12
Nodes (15): C10 — Formato, C11 — Producto, diseño y accesibilidad, C1 — Arnés, C2 — Estado, C3 — Arquitectura, C4 — Pruebas por requisito, C5 — Trazabilidad, C6 — Aprobación (+7 more)

### Community 78 - "portal_cliente_paridad.rs"
Cohesion: 0.08
Nodes (81): ACTUALIZAR_OPERADOR, ACTUALIZAR_UNIDAD, AGREGAR_TRAMO, ANCLA, cambio_de_unidad(), casos(), codigo(), CONFLICTOS (+73 more)

### Community 79 - "escenario"
Cohesion: 0.17
Nodes (33): completar(), comprobar_campos_de_cliente(), comun_bitacora(), desempatar(), despacho(), DESPACHOS, diferencia(), error() (+25 more)

### Community 80 - "TransaccionDeUsuario"
Cohesion: 0.04
Nodes (83): exigir_cliente(), exigir_acceso(), actualizar(), CambioDeUbicacion, diferencia(), exigir_monitoreo(), listar(), motivo_de_la_ausencia() (+75 more)

### Community 81 - "Modo"
Cohesion: 0.27
Nodes (17): identidades(), mover_identidades(), r13_con_codigo_2_las_identidades_quedan_como_antes(), con_identidades_movidas(), crear_trigger(), foto(), medir(), r16_cada_tabla_cuadra_en_conteo_y_huella_antes_de_confirmar() (+9 more)

### Community 82 - "Resultado"
Cohesion: 0.15
Nodes (11): Resultado, Baneado, ClaveActualizada, CorreoActualizado, Creado, Error, InvitacionPendiente, Invitado (+3 more)

### Community 83 - "routes/despachos.rs"
Cohesion: 0.02
Nodes (85): `DELETE planificador:src/api/viajes.php?action=eliminar_despacho`, `DELETE planificador:src/api/viajes.php?action=eliminar_incidencia`, `DELETE planificador:src/api/viajes.php?action=eliminar_operador`, `DELETE planificador:src/api/viajes.php?action=eliminar_registro`, `DELETE planificador:src/api/viajes.php?action=eliminar_tramo`, `DELETE planificador:src/api/viajes.php?action=eliminar_viaje`, `DELETE planificador:src/api/viajes.php?action=ocultar_ruta_historial`, Endpoints (+77 more)

### Community 84 - "importador_cli.rs"
Cohesion: 0.17
Nodes (26): r8_argumentos_invalidos_terminan_con_1_y_el_uso_sin_conectarse(), binario(), url(), url_postgres_de(), r13_el_corte_espera_al_importador_y_a_los_dos_comandos_de_clerk(), r13_todos_los_comandos_rechazan_el_corte_antes_de_tocar_clerk_y_maria(), r14_fuera_de_local_se_exige_tls_y_no_se_acepta_degradar_la_conexion(), r2_argumentos_de_gps_invalidos_terminan_con_1_y_el_uso_sin_conectarse() (+18 more)

### Community 85 - "Linea"
Cohesion: 0.03
Nodes (68): R10 — Bloqueos de `db/programacion.rs` en el orden de la 13: solo se confirma la primera de dos que se empalman, R11 — `POST /api/v2/viajes`: viaje planificado, tramos pendientes, despachos, catálogo, eventos y 201, R12 — Campos obligatorios al programar, R13 — Horarios de cada tramo en orden estricto, R14 — Cada tramo sale después de la descarga del anterior; viajes de varios días, R15 — Regreso a origen programado: opcional y posterior a la descarga; sin hora, la ocupación termina en la descarga, R16 — Fecha mínima hoy solo en altas y horarios reprogramados; los que no cambian no se revisan, R17 — Empalme por unidad o por operador: 409 `empalme` (+60 more)

### Community 86 - "medir_lectura.rs"
Cohesion: 0.15
Nodes (22): BASE_PERMITIDA, base_permitida(), Firmador, ids_del_dia(), instante_del_dia(), main(), MAX_CUERPO, medir() (+14 more)

### Community 87 - "FormularioViaje.tsx"
Cohesion: 0.03
Nodes (140): aRfc3339(), esFechaValida(), esHoraValida(), sumarDias(), ZONA_HORARIA, CampoDeHorario, CampoGeneral, CAMPOS_DE_HORARIO (+132 more)

### Community 88 - "ImportarExcel.tsx"
Cohesion: 0.03
Nodes (131): ClienteDeImportaciones, ConfirmacionImportacion, confirmarVistaPrevia(), consultarPeriodo(), crearVistaPrevia(), descargarErroresCsv(), descargarInforme(), descargarPeriodo() (+123 more)

### Community 89 - "limite.rs"
Cohesion: 0.13
Nodes (23): entradas_invalidas(), ip(), leer_proxies(), MAX_DIRECCIONES, MAXIMO_POR_MINUTO, r9_cabecera_mal_formada_se_ignora_entera(), r9_con_proxy_manda_la_derecha_no_confiable(), r9_entradas_invalidas_de_proxies_se_cuentan_sin_valores() (+15 more)

### Community 90 - "enlaces_acceso.rs"
Cohesion: 0.09
Nodes (55): abrir(), acciones(), crear(), DE_BAJIO, DEL_NORTE, delete(), envejecer(), eventos() (+47 more)

### Community 91 - "AppState"
Cohesion: 0.05
Nodes (59): asignar_clientes(), clientes(), crear_cliente(), crear_cliente_usuario(), crear_usuario(), editar_cliente(), editar_usuario(), id_de_ruta() (+51 more)

### Community 97 - "src/config.rs"
Cohesion: 0.12
Nodes (20): base_de_operador(), clave_de_url(), conexion_mariadb(), conexion_postgres(), Config, ConfigClerk, ConfigGps, ConfigImportador (+12 more)

### Community 98 - "comun/administracion.rs"
Cohesion: 0.08
Nodes (40): r13_desactivar_un_cliente_quita_el_alcance_sin_borrar_nada_y_reactivarlo_lo_devuelve(), r15_una_entrada_invalida_no_escribe_ni_repite_lo_que_llego(), r16_si_falla_la_auditoria_no_queda_el_cambio(), r5_dos_altas_a_la_vez_del_mismo_nombre_crean_un_cliente(), r5_r16_el_alta_crea_un_cliente_activo_y_repetir_la_clave_no_lo_duplica(), r5_un_nombre_repetido_da_409_y_un_slug_repetido_lleva_sufijo(), r6_de_dos_ediciones_con_la_misma_version_gana_una(), r6_renombrar_conserva_slug_y_estado_y_un_nombre_ajeno_da_409() (+32 more)

### Community 99 - "db/programacion.rs"
Cohesion: 0.06
Nodes (56): version(), clave(), claves(), contexto(), contexto_bloqueado(), Dato, despachos(), ECONOMICO (+48 more)

### Community 100 - "Rol"
Cohesion: 0.16
Nodes (7): Rol, Admin, ClienteEditor, ClienteLector, Monitorista, .TODOS, RolDesconocido

### Community 101 - "db/mod.rs"
Cohesion: 0.09
Nodes (45): AltaDeOperador, bloquear_nombre(), cambiar(), CambioDeOperador, crear(), dar_de_baja(), leer(), listar() (+37 more)

### Community 102 - "db/eventos.rs"
Cohesion: 0.08
Nodes (26): ListaBitacora, listar_bitacora(), Cambio, Efecto, ejecutar(), nota(), Resultado, argumentos() (+18 more)

### Community 104 - "mapa_en_vivo.rs"
Cohesion: 0.12
Nodes (36): ANCLA, AVISO, COMPLETADO, economicos(), ejecutar(), en(), EN_CURSO, EN_LA_PAPELERA (+28 more)

### Community 105 - "casos/incidencias.rs"
Cohesion: 0.15
Nodes (19): alta(), Cambio, campos(), guardar(), listar(), numero(), opcional(), alta() (+11 more)

### Community 106 - "components.json"
Cohesion: 0.10
Nodes (20): aliases, components, hooks, lib, ui, utils, iconLibrary, menuAccent (+12 more)

### Community 107 - "valores-sueltos.test.ts"
Cohesion: 0.13
Nodes (17): buscarLima(), buscarValoresSueltos(), Contexto, ESCALA_DE_ESPACIADO, ESPACIADO, FIN, FIN_DE_CLASE, INICIO (+9 more)

### Community 108 - "transaccion_de_lectura"
Cohesion: 0.05
Nodes (41): Resumen, resumen(), Consulta, consultar_empalmes(), consultar_fase(), Fase, EnVivo, leer() (+33 more)

### Community 109 - "montar"
Cohesion: 0.12
Nodes (69): con(), al_tope(), api_a_las(), escapado(), heredado(), jornada(), montar(), relleno() (+61 more)

### Community 110 - "tokens.test.ts"
Cohesion: 0.10
Nodes (38): Contraste (R26), COLORES, RADIOS, SOMBRAS, TAMANOS_DE_TEXTO, BloqueCss, bloquesDeCss(), Contenido (+30 more)

### Community 111 - "Paginacion"
Cohesion: 0.07
Nodes (33): listar_despachos(), PeticionDeDespachos, listar_origen_destino(), listar_seguimiento(), PeticionDeSeguimiento, SeguimientoLeido, Bitacora, leer_detalle() (+25 more)

### Community 112 - "mensajes_viaje.rs"
Cohesion: 0.08
Nodes (61): AvisoDeRegla, publicar_aviso_regla(), texto(), texto_valido(), alta(), aviso_de_regla(), avisos(), CAMPANA (+53 more)

### Community 113 - "Tarjeta.tsx"
Cohesion: 0.13
Nodes (14): R10 — Componente `ConversacionViaje` en detalle del viaje y en Mis viajes, R11 — Diálogo «Avisar al operador por WhatsApp» en monitoreo con apertura de `wa.me`, R12 — Campana de mensajes en `_cliente` y en `_monitoreo`, R13 — Estados cargando, vacío, error, texto largo, 44×44 y Playwright + axe, R1 — Validación de sesión, segundo factor y `no-store` en rutas de mensajes, R2 — Lectura de conversación por viaje con aislamiento y RLS, R3 — Envío de mensaje por monitoreo o cliente (incluido `cliente_lector`) + evento en bitácora, R4 — Inmutabilidad de mensajes (sin edición ni borrado en API ni en PostgreSQL) (+6 more)

### Community 114 - "columnas_maria"
Cohesion: 0.05
Nodes (39): Comprobaciones reales que siguen abiertas, Convivencia en modo de lectura, Entrega local con las cinco pantallas, Evidencia local inicial, Ensayo reproducible, Escritura de monitoreo en local, Evidencia de regresiones, Revisión visual (+31 more)

### Community 115 - "accesos_cli.rs"
Cohesion: 0.14
Nodes (38): Acceso, acceso(), accesos(), caso(), CASOS_R8, con_dos_admin(), Decision, decisiones() (+30 more)

### Community 116 - "Requisitos — [[pantalla-bitacora]]"
Cohesion: 0.20
Nodes (10): API `GET /api/v2/bitacora` y autorización, Aprobación, Decisiones (2026-12-16), Estados de pantalla, texto largo, rendimiento y verificación, Fuera de alcance, Navegación, encabezado y filtros en la web (`/_monitoreo/bitacora`), Requisitos funcionales, Requisitos — [[pantalla-bitacora]] (+2 more)

### Community 117 - "columnas_pg"
Cohesion: 0.04
Nodes (36): Cuándo se actualiza traceability.md, Cómo se crea la spec de una feature nueva, Estados de una feature, Notación EARS (Easy Approach to Requirements Syntax), Quién escribe qué, Relación con Obsidian, Schema de una entrada en feature_list.json, Specs — El proceso SDD completo (+28 more)

### Community 118 - "harness.yml"
Cohesion: 0.10
Nodes (16): concurrency, cancel-in-progress, group, defaults, run, env, CARGO_AUDIT_VERSION, CARGO_DENY_VERSION (+8 more)

### Community 119 - "portal_cliente_concurrencia.rs"
Cohesion: 0.10
Nodes (51): opciones(), esperar(), a_la_vez(), AHORA, ANA, BASE, con(), conexion_aparte() (+43 more)

### Community 121 - "4. Pantallas"
Cohesion: 0.05
Nodes (43): 1.1 Variables de `:root`, 1.2 Colores por función (todos los literales del CSS y de `mapa.js`), 1.3 Tipografía, 1.4 Radios, 1.5 Espaciado, 1.6 Sombras, 1.7 Movimiento, 1.8 Breakpoints (+35 more)

### Community 122 - "routes/seguimiento.rs"
Cohesion: 0.04
Nodes (45): R10 — Reales y operador de monitoreo, R11 — Estado por reales, R12 — Validación GPS, R13 — Transiciones del tramo, R14 — Estado agregado, R15 — Cambio del viaje, R16 — Reapertura, R17 — Incidencias importadas (+37 more)

### Community 123 - "audit"
Cohesion: 0.18
Nodes (11): if, name, runs-on, timeout-minutes, if, name, runs-on, timeout-minutes (+3 more)

### Community 124 - "init.sh script"
Cohesion: 0.36
Nodes (7): check_env(), fail(), frontmatter_value(), ok(), require_human_approval(), init.sh script, warn()

### Community 125 - "despacho.tsx"
Cohesion: 0.22
Nodes (9): Desviaciones, Alternativas descartadas, Archivos afectados, Decisiones técnicas, Diseño — [[enlace-publico-seguimiento]], Fase: escritura nativa y por qué el corte no la bloquea, Huecos de API, Extractor `Usuario` y guardas (R6, R7, R11, R12) (+1 more)

### Community 126 - "esquema_indices.rs"
Cohesion: 0.38
Nodes (8): foraneas_sin_indice(), INDICES_DE_PRODUCCION, r19_el_folio_normalizado_se_busca_por_su_indice(), r23_la_lista_de_informes_sale_de_su_indice(), r24_las_4_de_0003_llevan_el_nombre_de_produccion(), r24_no_queda_el_indice_que_repite_a_uq_viaje_tramo(), r24_r25_el_intervalo_del_dia_usa_el_fin_de_viajes_vigentes(), r24_toda_clave_foranea_tiene_un_indice_que_empieza_por_su_columna()

### Community 127 - "env"
Cohesion: 0.05
Nodes (44): R10 — `Boton` cargando: conserva el foco y no repite la acción, R11 — `Boton` solo con ícono: nombre accesible obligatorio y 44 × 44, R12 — `EnlaceBoton`: enlace de TanStack Router con el aspecto de `Boton`, R13 — `Campo` sobre el `Field` de shadcn: cinco tipos, etiqueta y borde `borde-control`, R14 — Ayuda del `Campo` enlazada con `aria-describedby`, R15 — Error del `Campo` junto al control, con ícono y texto, R16 — `Campo` obligatorio con «(obligatorio)» y `required`, R17 — `Campo` de búsqueda con lupa en `input-group` (+36 more)

### Community 128 - "on"
Cohesion: 0.29
Nodes (7): on, pull_request, push, schedule, workflow_dispatch, branches, cron

### Community 129 - "cn"
Cohesion: 0.03
Nodes (126): Hallazgos, @base-ui/react, class-variance-authority, Alternativas descartadas, Archivos afectados, Cómo queda la pantalla sin los botones futuros (R14), Decisiones técnicas, Diseño — [[pantalla-detalle-viaje]] (+118 more)

### Community 131 - "Decisiones técnicas"
Cohesion: 0.10
Nodes (20): 10. Web (R50–R67), 1. Fase, guarda y orden de evaluación (R1–R5, R42), 2. Contrato de escritura (R5, R8, R9, R11, R25, R35, R39), 3. Reglas de dominio puras (R12–R17, R22, R27, R28), 4. Empalmes, despachos vinculados y concurrencia (R10, R17, R18, R20, R26–R28, R37, R43), 5. Escritura en la base (R4, R7, R47, R48), 6. Despachos, catálogo y fechas (R20–R22, R25, R29, R30), 7. Lecturas (R28, R31, R36, R38, R41, R43) (+12 more)

### Community 132 - "scripts"
Cohesion: 0.05
Nodes (42): R10 — Correspondencias y fecha, R11 — Normalización por fila, R12 — Reglas del portal, R13 — Duplicados y papelera, R14 — Vista previa y diagnósticos, R15 — Confirmación concurrente, R16 — Alta atómica de programación, R17 — KPI de periodo (+34 more)

### Community 133 - "EstadoDeViaje"
Cohesion: 0.05
Nodes (41): external, API_PROXIES_DE_CONFIANZA, CLERK_AUTHORIZED_PARTIES, CLERK_ISSUER, CLERK_SECRET_KEY, DATABASE_URL, GPS_INGESTA_SECRETO, GPS_PROVEEDOR (+33 more)

### Community 139 - "operador.rs"
Cohesion: 0.08
Nodes (33): Asignacion, asignar_rol(), Cambio, cambiar_estado(), CambioDeEstado, ErrorEstado, Base, Fase (+25 more)

### Community 140 - "TipoAviso"
Cohesion: 0.05
Nodes (38): R10 — Ensayo completo, R11 — Señales de freno, R12 — Restauración previa, R13 — Ejecución única y reanudación, R14 — Drenaje, R15 — Cierre efectivo de los dos PHP, R16 — Punto de retorno, R17 — Última corrida (+30 more)

### Community 141 - "api-sintetica.ts"
Cohesion: 0.06
Nodes (36): R10 — `tracker-api accesos asignar` guarda la decisión con el rol legacy del momento, R11 — Monitoreo sin segundo factor en `fva`: 403 `doble_factor_requerido`, R12 — Guardas de monitoreo, administración y cliente: 403 `sin_permiso`, R13 — Paridad de `GET /api/v2/auth/yo` con los usuarios del escenario, R14 — Roles `tracker_app` y `tracker_importador` con solo los permisos de la lista, R15 — Transacción de usuario: `SET LOCAL ROLE tracker_app` y `tracker.usuario_id`, que no sobreviven a la transacción, R16 — RLS en las 26 tablas, y ninguna tabla con cliente o con permisos de `tracker_app` fuera de la lista, R17 — Una consulta sin filtro no devuelve filas de otro cliente (+28 more)

### Community 142 - "Rol"
Cohesion: 0.09
Nodes (22): Checklist C10 — Formato del código, Checklist C11 — Producto y diseño propios, Checklist C2 — Estado coherente, Checklist C3 — Arquitectura, Checklist C4 — TDD, Checklist C5 — Trazabilidad, Checklist C6 — Spec aprobada, Checklist C7 — Sin código huérfano (+14 more)

### Community 143 - "MapaTracker.test.tsx"
Cohesion: 0.07
Nodes (16): addLayerMock, addSourceMock, capasEstiloMock, fitBoundsMock, flyToMock, getZoomMock, MARCADORES, markerRemoveMock (+8 more)

### Community 144 - "Tareas — [[migracion-preparacion]]"
Cohesion: 0.06
Nodes (29): Alternativas descartadas, Archivos afectados, Decisiones técnicas, Diseño — [[migracion-preparacion]], API, Aprobación, Calidad y CI, Entorno de desarrollo (+21 more)

### Community 145 - "Tareas — [[migracion-lectura-viajes]]"
Cohesion: 0.06
Nodes (33): E1 — Aislamiento por encima de la equivalencia con el PHP (enmienda), E2 — Vínculos inconsistentes: `despacho_id` nulo y unidad del mismo cliente (enmienda), E3 — Campos internos fuera del JSON de los roles cliente (enmienda), E4 — Paridad sin los campos internos para los roles cliente (enmienda), R10 — Retraso e incidencias con el reloj de la API, en un solo lugar, R11 — `incluir_resumen`: resumen y facetas de unidades sobre todo lo filtrado, R12 — Tramo: campos, `despacho_id`, catálogo de tramos e incidencias, R13 — `GET /api/v2/viajes/{id}`: detalle con todos los tramos, o 404 igual para todo lo demás (+25 more)

### Community 146 - "AGENTS.md — Mapa de navegación para agentes de IA"
Cohesion: 0.11
Nodes (17): 0. Multi-IA, 1. Antes de empezar (obligatorio), 2. Mapa del repositorio, 3. Estados de una feature (ciclo SDD), 4. Reglas duras (no negociables), 5. Arquitectura del proyecto, 6. Cómo elegir una tarea, 7. Cierre de sesión (lifecycle) (+9 more)

### Community 147 - "instalarApiSintetica"
Cohesion: 0.06
Nodes (52): @axe-core/playwright, @playwright/test, cumpleFiltros(), Escenario, hoyEnCdmx(), INCIDENCIAS_HOY, instalarApiSintetica(), instante() (+44 more)

### Community 148 - "Avatar.tsx"
Cohesion: 0.07
Nodes (23): Casos de uso por rol, Cómo leerlo, Convivencia en solo lectura, Estados del viaje, del tramo y de la solicitud de edición, Papelera (aparte del estado), Solicitud de edición de tramo, Tramo, Viaje (+15 more)

### Community 149 - "Tareas — [[migracion-convivencia-lectura]]"
Cohesion: 0.06
Nodes (32): Avance local del 16 de diciembre, R10 — La web pasa el nonce a Clerk y a Base UI, sin violaciones de CSP (Playwright), R11 — Capacidad de escritura nativa apagada, `tracker_cambiar_fase` y bloqueo de fase, R12 — Guarda común 503 `solo_lectura` con mensaje neutro y relectura en la transacción, R13 — Comandos heredados con bloqueo de fase: códigos 1, 4 y 5, R14 — `tracker-api refrescar`: argumentos, entorno y TLS, R15 — Arranque del refresco: migraciones y cuenta de MariaDB de solo `SELECT`, R16 — Ciclo: incremental, completo ante 2, Clerk y limpieza (+24 more)

### Community 150 - "Seguridad — tracker"
Cohesion: 0.20
Nodes (10): Configuración de Clerk, Controles en el CI, Controles mínimos, Dependencias de legacy/, Exposición, Fallas encontradas en el PHP de producción (2026-12-14), Fuera de este repo, Perfiles locales de prueba (+2 more)

### Community 151 - "mapa_ingesta.rs"
Cohesion: 0.31
Nodes (10): posicion(), r1_columnas_geograficas_indices_y_clave_de_deduplicacion(), r1_las_funciones_dejan_pg_temp_al_final_y_solo_las_ejecuta_quien_debe(), r1_nadie_con_sesion_escribe_posiciones_y_un_cliente_no_cambia_ubicaciones(), r1_un_cliente_solo_ve_sus_posiciones_y_ninguna_ubicacion_aun_con_sql_directo(), r1_un_lugar_se_reconoce_sin_importar_acentos_mayusculas_ni_espacios(), ubicacion(), UNIDAD_BAJIO (+2 more)

### Community 152 - "Modo"
Cohesion: 0.07
Nodes (29): A. Las que bloquean al importador (R5, código 2), B. Hoy no bloquean, pero PostgreSQL es más estrecho que el origen (riesgo de R12), C. NULL en el origen y `NOT NULL` en PostgreSQL (riesgo de R12, `nulo_en_columna_obligatoria`): hoy hay 0 NULL, Calidad de datos (conteos), Comprobaciones posteriores en PostgreSQL (conteos), Conclusiones para la feature de alineación del esquema, Corrida 1: `importar completo` contra el volcado tal cual (PostgreSQL con `0001` y `0002`), Corrida 2: con lo de A resuelto (exclusiones y columnas) (+21 more)

### Community 153 - "localizaciones-stub.ts"
Cohesion: 0.07
Nodes (27): Bloqueante 1 — R18 y R3: identidades tras una corrida que no se confirma, Bloqueante 2 — R13 en modo incremental, Bloqueantes (el implementer las corrige; después, nueva revisión), C4 — Las correcciones se hicieron con la prueba primero, Checklist C10 — Formato del código, Checklist C11 — Producto y diseño propios, Checklist C2 — Estado coherente, Checklist C3 — Arquitectura (+19 more)

### Community 154 - "EstadoDeTramo"
Cohesion: 0.11
Nodes (18): Alternativas descartadas, Archivos afectados, Cambios a specs y documentos aprobados, Decisiones técnicas, Diseño — [[migracion-auth-roles]], Importación y sincronización con Clerk (R19–R25), Lo que dice Clerk (consultado el 2026-12-14), Modelo de datos (migración `db/migrations/0004_auth_roles.sql`) (+10 more)

### Community 155 - "review: migracion-auth-roles"
Cohesion: 0.07
Nodes (27): Checklist C10 — Formato del código, Checklist C11 — Producto y diseño propios, Checklist C2 — Estado coherente, Checklist C3 — Arquitectura, Checklist C4 — TDD, Checklist C5 — Trazabilidad, Checklist C6 — Spec aprobada, Checklist C7 — Sin código huérfano (+19 more)

### Community 156 - "Tareas — [[migracion-importador]]"
Cohesion: 0.07
Nodes (27): Entregables (sin R-id, los revisa el reviewer), R10 — Mismas claves primarias e identidades ajustadas, R11 — `created_at` y `updated_at` del origen se conservan, R12 — Valores que no caben: código 2 con todos los casos, R13 — Huérfanas CASCADE/RESTRICT y duplicados: código 2 con todos los casos, R14 — Las cuatro correcciones, reportadas, R15 — Ningún valor de columna en reporte, salida ni trazas, R16 — Conteo y huella por tabla antes de confirmar (+19 more)

### Community 157 - "Tareas — [[motor-reglas]]"
Cohesion: 0.07
Nodes (27): R10 — GET /api/v2/alertas: filtro activa por omisión, paginado, R11 — GET /api/v2/alertas/resumen?viajes=: activas y en_riesgo por viaje, R12 — Aprobar con Idempotency-Key: revalida, ejecuta escritura reusada + evento, sin duplicar, R13 — Editar parámetros por tipo con If-Match: valida, sigue pendiente, evento, R14 — Descartar con motivo opcional e If-Match: cierra alerta y registra evento, R15 — Doble aprobación: una sola ejecuta, la otra 409 sin duplicar, R16 — En riesgo: alerta activa sin retraso; Con retraso gana, R17 — GET /api/v2/eventos: SSE con Bearer, sin URL, tipos y latido, sin reenvío (+19 more)

### Community 158 - "entorno_dev.rs"
Cohesion: 0.20
Nodes (10): imagenes_mariadb(), r15_legacy_db_corre_la_version_de_produccion(), r15_ningun_compose_ni_workflow_usa_otra_imagen_de_mariadb(), r15_separa_imagenes_de_servicios_volumenes_y_urls(), r8_compose_reporta_sanas_db_y_legacy_db(), r8_las_bases_solo_se_publican_en_127_0_0_1(), r8_mariadb_es_12_3_4_con_el_esquema_y_el_seed_de_bitacora(), r8_postgres_es_18_con_postgis_3_7_y_las_migraciones_de_db_migrations() (+2 more)

### Community 159 - "Decisiones técnicas"
Cohesion: 0.07
Nodes (29): 10. Alertas y Sentry (R17, R21), 11. Roles de PostgreSQL e identidad fuera de sesión (R25), 13. Pruebas sin producción (R26, R27), 14. Imagen en el CI (R29), 15. Volver atrás (R28) y pausar el refresco, 16. Seguridad: entradas, controles y riesgos (para `docs/security.md`), 1. Un subdominio propio, sin proxy por ruta (R4, R28; decisión 1), 2. La imagen (R1, R2, R3) (+21 more)

### Community 160 - "Tareas — [[migracion-inventario-legacy]]"
Cohesion: 0.08
Nodes (26): R10 — `duplicada` en las acciones con el mismo nombre en los dos repos, y siempre simétrica, R11 — `sin-filtro-cliente` si y solo si un rol de cliente entra sin filtro (`ninguno` o `parcial`), R12 — `regla-de-oro` si y solo si un `editor` o `lector` puede escribir una columna de monitoreo, R13 — `sin-sesion`, `cors-abierto`, `diagnostico` y `escala-privilegios` según sus reglas, R14 — Ni hashes, ni JWT, ni secretos, ni webhooks, ni claves de Google en inventario, casos o fotografías, R15 — Grabación con MariaDB propio, apps sin cambios, escenario nuevo y reloj fijo en la fecha ancla, R16 — El script no admite otro destino; una opción desconocida sale con 1 sin llamar a `docker`, R17 — Casos mínimos por endpoint de lectura (y por login), una fotografía por caso (+18 more)

### Community 161 - "review: migracion-preparacion"
Cohesion: 0.08
Nodes (24): Bloqueante 1 (R14): corregida, Bloqueante 2 (C8): corregida, Bloqueantes (el implementer las corrige; después, nueva revisión), Checklist C10 — Formato del código, Checklist C11 — Producto y diseño propios, Checklist C1 — Harness (primera feature), Checklist C2 — Estado coherente, Checklist C3 — Arquitectura (+16 more)

### Community 162 - "misViajes.test.tsx"
Cohesion: 0.06
Nodes (30): tabla(), segundo, viaje, cuerpoMapaDetalle, MarcadorStub, ok, viaje, activo (+22 more)

### Community 163 - "AlertaCiclo"
Cohesion: 0.07
Nodes (28): ciclo(), Falso, Pasos, r16_r17_reintenta_solo_el_2_y_sincroniza_solo_despues_de_un_exito(), Refresco, SesionDeCiclo, aumentos(), comprobar_permisos() (+20 more)

### Community 164 - "escenario"
Cohesion: 0.13
Nodes (38): escenario(), AHORA, ids_de(), ids_mezclados(), ids_por_rls(), lector(), ORIGEN_DESTINO_CON_DOS_DUENOS, ORIGEN_DESTINO_POR_UNIDAD_AJENA (+30 more)

### Community 166 - "portal_cliente_catalogos.rs"
Cohesion: 0.09
Nodes (41): con_id(), Envio, Envio<'a>, eventos(), mandar(), mandar_texto(), preparar(), rechazo() (+33 more)

### Community 167 - "viajes_listado.rs"
Cohesion: 0.25
Nodes (19): assert_ordenes(), CAMPOS_DEL_VIAJE, con_retraso(), conjunto_de(), ids(), ids_de(), llaves(), ordenadas() (+11 more)

### Community 168 - "grabar"
Cohesion: 0.12
Nodes (21): 1. Mapa de escrituras (26 entradas de `docs/api-legacy.md` y requisitos de la 13), 2. Paridad de escrituras (`scripts/grabar-fixtures.mjs` y `compose.fixtures.yml`), 3. Datos del escenario (`api/tests/fixtures/paridad/escenario.sql`), 4. Riesgos y propuestas para el implementer, Endpoints PHP asignados a la 13, explore: migracion-escritura-monitoreo (13), Requisitos de la 13 sin endpoint PHP equivalente (nuevos en v2), 2. Paridad de escrituras: qué falta para grabar (+13 more)

### Community 169 - "Implementación — migracion-importador"
Cohesion: 0.14
Nodes (13): Archivos creados, Archivos modificados, Commits (más antiguo primero), Decisiones de diseño, Dependencias añadidas y por qué, Desviaciones de la spec o del diseño, Implementación — migracion-importador, Línea base medida (+5 more)

### Community 170 - "Tareas — [[pantalla-detalle-viaje]]"
Cohesion: 0.09
Nodes (21): R10 — Programado y real distinguibles sin color, sin celdas vacías, R11 — Tramo cancelado con chip neutro, sin esconderlo, R12 — BitacoraViaje en solo lectura (incidencias del detalle), sin estados, R13 — Sin incidencias: texto sin ícono de éxito, sin pedir más, R14 — Sin botones futuros; slots reservados para 13, 18, 19 y 23, R15 — Cliente solo sus viajes (404 sin oráculo); monitoreo todos, R16 — Rol cliente en URL de monitoreo: aviso sin permiso sin pedir el detalle, R17 — Responsive 1440/390: apilado, tabla con scroll, 44 px en celular (+13 more)

### Community 171 - "Tareas — [[pantalla-inicio]]"
Cohesion: 0.09
Nodes (22): R10 — `CronogramaOperadores` con título y enlace configurables, tres viajes en 06:00–18:00, «ahora» y etiquetas en texto, R11 — Sin mapa «Red en vivo» hasta `mapa-en-vivo`, R12 — `Vacio` (sobre `empty`): «No hay viajes programados para hoy…» con «Abrir despacho», R13 — `Esqueleto` (sobre `skeleton`): reserva sin saltos ni texto inventado, R14 — Error junto a donde ocurrió con «Reintentar» que repite la consulta, R15 — Sesión vencida o sin permiso: aviso con camino de vuelta, R16 — Texto largo se parte, no se trunca ni desborda, R17 — Sin GPS: último reporte con antigüedad en `neutro`, nunca hueco (+14 more)

### Community 172 - "revision.rs"
Cohesion: 0.10
Nodes (24): Clave, ClaveDeDespacho, Contexto, Estado, ConErrores, Nueva, Omitida, FilaRevisada (+16 more)

### Community 173 - "Trazabilidad — [[migracion-preparacion]]"
Cohesion: 0.27
Nodes (8): arrancar_con(), entorno(), r11_config_api_addr_invalida_nombra_la_variable(), r11_config_completa_usa_127_0_0_1_8080_si_no_hay_api_addr(), r11_config_sin_database_url_devuelve_el_error_con_el_nombre(), r11_database_url_que_no_es_de_postgres_falla_y_nombra_la_variable(), r11_database_url_vacia_cuenta_como_faltante(), r11_sin_database_url_el_binario_termina_con_error_que_nombra_la_variable()

### Community 174 - "_template/requirements.md"
Cohesion: 0.11
Nodes (16): Convención de wikilinks en este harness, Obsidian — usar este proyecto como vault, Qué NO se incluye, Qué obtienes, Alternativas descartadas, Archivos afectados, Decisiones técnicas, Diseño — [[<feature-name>]] (+8 more)

### Community 175 - "Tareas — [[enlace-publico-seguimiento]]"
Cohesion: 0.10
Nodes (20): R10 — Interino sin mapa (Cita + `Vacio`); mapa y ETA con la 20, R11 — Diálogo sobre `Dialogo`: enlace, permisos, vigencia, aviso, tres acciones, R12 — `Toast` (de la 13) de creado, guardado, copiado y desactivado; alternativa sin portapapeles, R13 — `Interruptor` sobre Base UI para la 18 (`Casilla` y `Toast` son de la 13), R14 — Contrato con cualquier pantalla huésped (9, 10, ficha de la 20): botón único y diálogo con el viaje, R15 — Teclado, foco, 44 × 44, texto + ícono y `prefers-reduced-motion`, R16 — Errores junto a donde ocurrieron; vista vencida con `Vacio`, R17 — Playwright de estructura + axe contra las dos capturas, artefactos (+12 more)

### Community 176 - "Revisión de pantalla-despacho"
Cohesion: 0.13
Nodes (14): C10 — Formato, C11 — Producto y revisión visual, C1 — Arnés, C2 — Estado, C3 — Arquitectura, C4 — Pruebas por requisito, C5 — Trazabilidad, C6 — Spec aprobada (+6 more)

### Community 177 - "Tabla"
Cohesion: 0.20
Nodes (10): Acceso, navegación y encabezados, Aprobación, Cola de viajes y vista Despacho (`/despacho`), Decisiones (2026-12-16), Estados de pantalla, texto largo y responsive, Fuera de alcance, Listado paginado de viajes (`/viajes`), Requisitos funcionales (+2 more)

### Community 178 - "Contrato HTTP y pruebas"
Cohesion: 0.11
Nodes (18): 10. menor · R3 · Falta cubrir el pool cerrado, 11. menor · R4 · Las aserciones de null aceptan claves ausentes, 12. importante · R6 y R10 · Falta probar la regla compartida en KPI y la bandera de incidencias, 13. menor · C4 y C5 · El historial no demuestra el rojo previo de R6, R7 y R10, 1. bloquea · R21, R18–R20 · Un despacho puede dar acceso a un origen y destino de otro cliente, 2. bloquea · R17, R19–R21 · Seguimiento conserva el id de un despacho invisible, 3. importante · R19–R20 en curso · Cuatro consultas secundarias solo reciben ids, 4. importante · R5, R16, R18–R20 en curso · La unidad se une solo por id (+10 more)

### Community 179 - "Decisiones técnicas"
Cohesion: 0.11
Nodes (19): Alternativas descartadas, Archivos afectados, Cómo detecta la prueba lo que hay en legacy (R1–R4, R7, R9), Cómo recorrer legacy (guía para el implementer), Decisiones técnicas, Dependencias, Diseño — [[migracion-inventario-legacy]], Escenario y fecha ancla (R15, R22, R24) (+11 more)

### Community 180 - "Requisitos funcionales"
Cohesion: 0.10
Nodes (20): Aislamiento por cliente, Aprobación, Despachos, seguimiento y origen-destino, Detalle de un viaje, Enmienda del 2026-12-16 (decisión del leader con la aprobación general del humano), Entregables sin requisito EARS (los revisa el reviewer), Fuera de alcance, KPIs del día (+12 more)

### Community 181 - "Tareas — [[pantalla-mis-viajes]]"
Cohesion: 0.11
Nodes (18): R10 — Mapeo de estado de viaje y tramo a ChipEstado con ícono y texto, R11 — Aviso de solo lectura para incidencias del tramo, R12 — Estado cargando con Esqueleto sin saltos de layout, R13 — Estados vacíos (sin viajes y sin coincidencias de filtro), R14 — Estado de error con Aviso y botón Reintentar, R15 — Ajuste de textos largos sin truncar y scroll interno en tabla, R16 — Diseño responsive en celular (carrusel, 44×44, prefers-reduced-motion), R17 — Verificación estructural Playwright + axe y capturas para C11 (+10 more)

### Community 182 - "Decisiones técnicas"
Cohesion: 0.09
Nodes (22): Alternativas descartadas, Archivos afectados, Clerk: apariencia (R29), Coordinación con `migracion-lectura-viajes`, Cómo se prueba, Decisiones técnicas, Dependencias nuevas de `web/`, Diseño — [[sistema-de-diseno]] (+14 more)

### Community 183 - "Despliegue — app nueva en convivencia de solo lectura"
Cohesion: 0.11
Nodes (18): 1. El subdominio y su DNS, 2. La instancia de producción de Clerk, 3. MariaDB en Hostinger, 4. PostgreSQL en Dokploy y roles de producción, Alertas: qué hacer con cada una, Comprobar, Datos que solo el humano tiene (pendientes antes del despliegue), Desplegar (+10 more)

### Community 184 - "Plan: unir Bitácora + Planificador con el estilo del video"
Cohesion: 0.11
Nodes (18): 1. Qué hay hoy, 2. Recomendación: una sola app con dos espacios, 3. Stack: ligero, rápido, bonito y seguro, 4. Migración por fases (sin apagar nada de golpe), 5. Datos para el mapa, 6. Motor de reglas (en lugar de los «agentes de IA» del video), 7. Seguridad (lista de verificación), 8. Cómo trabajarlo con Claude Code (+10 more)

### Community 185 - "Requisitos — [[migracion-administracion]]"
Cohesion: 0.22
Nodes (9): Acceso y lecturas, Administración en la web, Aprobación, Clientes y usuarios, Fuera de alcance, Preguntas para el humano, Requisitos — [[migracion-administracion]], Respuestas (2026-12-15) (+1 more)

### Community 186 - "Decisiones técnicas"
Cohesion: 0.11
Nodes (18): Alternativas descartadas, Archivos afectados, Cambios a specs aprobadas, Decisiones técnicas, Diseño — [[migracion-esquema-produccion]], Excepciones de R5 aceptadas, Exclusiones (R9), Fechas implausibles (R12) (+10 more)

### Community 187 - "fase"
Cohesion: 0.07
Nodes (27): 1. Puntos de enganche en el código actual (`main` y rama de la 5), 2. Roles de PostgreSQL y pruebas afectadas, 3. Despliegue: qué existe vs. qué se prueba en local, 4. Choques con la feature 5 (`feat/migracion-lectura-viajes`), 5. Riesgos y propuestas para el implementer, explore: migracion-convivencia-lectura (11), Alternativas descartadas, Archivos afectados al implementar (+19 more)

### Community 188 - "Dirección visual — tracker"
Cohesion: 0.12
Nodes (17): 10. Aprobación, 1. Concepto, 2. Direcciones consideradas, 3. Tokens, 4. Layout y responsive, 5. Componentes base, 6. Estados que cubre toda pantalla, 7. Textos de la interfaz (+9 more)

### Community 189 - "Implementación — migracion-auth-roles"
Cohesion: 0.17
Nodes (11): Commits de la rama (desde `acea9b8 chore: abre migracion-auth-roles`), Corrección tras la revisión 1, Dependencias nuevas, Documentación actualizada, Implementación — migracion-auth-roles, Lo que el humano tiene que configurar en Clerk, Pendiente de Clerk real, Preguntas para el humano (+3 more)

### Community 190 - "impl: migracion-inventario-legacy"
Cohesion: 0.12
Nodes (16): 1. gitleaks, 2. `docs/security.md`, «Dos son Altas», 3. `POST bitacora:src/admin/usuarios.php` con un `clienteIds` inexistente, 4. Verificación, Archivos modificados, Commits de esta corrección, Conteos, Corrección tras la revisión 1 (+8 more)

### Community 191 - "review: migracion-inventario-legacy"
Cohesion: 0.08
Nodes (23): Al terminar, Checkpoints que cambian respecto a la revisión 1, Comando, Conclusión, `.gitleaks.toml`: las 3 entradas permitidas son exactas, gitleaks y R14, Las 3 correcciones, Las 3 fallas conocidas de `docs/security.md`, en el inventario (+15 more)

### Community 192 - "Requisitos funcionales"
Cohesion: 0.12
Nodes (17): Aprobación, Conversión, Datos que no se pueden importar tal cual, Enmienda del 2026-12-16 (la implementa migracion-convivencia-lectura), Entregables sin requisito EARS (los revisa el reviewer), Esquema y catálogo, Fuera de alcance, Idempotencia y concurrencia (+9 more)

### Community 193 - "Decisiones técnicas"
Cohesion: 0.12
Nodes (17): Alternativas descartadas, Archivos afectados, Cambios a documentos y pruebas aprobados, Consultas (SQLx en tiempo de ejecución), Decisiones técnicas, Diseño — [[migracion-lectura-viajes]], Errores, Medición (R25) (+9 more)

### Community 194 - "Tareas — [[pantalla-bitacora]]"
Cohesion: 0.12
Nodes (16): R10 — Estado cargando con Esqueleto sin saltos de layout, R11 — Estados vacíos (sin eventos y sin coincidencias de filtros), R12 — Estado de error con Aviso y botón Reintentar, R13 — Ajuste de textos largos y scroll interno de Tabla en celular, R14 — Índices sobre `bitacora_eventos` y documentación con EXPLAIN, R15 — Verificación estructural Playwright + axe y capturas para C11, R1 — Autorización de `GET /api/v2/bitacora` (401, 403 cliente, RLS, 405), R2 — Validación de parámetros de URL (400 `datos_invalidos`) (+8 more)

### Community 195 - "Tareas — [[pantalla-despacho]]"
Cohesion: 0.12
Nodes (16): R10 — Estado cargando con Esqueleto sin saltos de layout, R11 — Estados vacíos (sin viajes y sin coincidencias de filtro), R12 — Estado de error con Aviso y botón Reintentar, R13 — Ajuste de textos largos y scroll interno de Tabla, R14 — Responsive en celular (apilado, carrusel, 44×44, prefers-reduced-motion), R15 — Verificación Playwright, contraste AA, tokens y capturas, R1 — Guarda de monitoreo, destinos en MarcoApp y cliente tipado, R2 — EncabezadoPagina sin Nuevo viaje ni selector de rol (+8 more)

### Community 196 - "0001_base.sql"
Cohesion: 0.12
Nodes (15): 0001_base.sql, 0002_importador.sql, 0003_esquema_produccion.sql, 0004_auth_roles.sql, 0005_lectura_viajes.sql, 0006_convivencia.sql, Comparación sin mayúsculas ni acentos (R7), db/migrations — esquema de PostgreSQL (+7 more)

### Community 197 - "Revisión de migracion-lectura-viajes"
Cohesion: 0.14
Nodes (13): C10 — Formato, C11 — Producto, C1 — Arnés, C2 — Estado, C3 — Arquitectura, C4 — Pruebas, C5 — Trazabilidad, C6 — Aprobación (+5 more)

### Community 198 - "De negocio (se aceptan en bloque con la recomendación salvo que digas otra cosa)"
Cohesion: 0.12
Nodes (16): Convivencia (app nueva en solo lectura), De negocio (se aceptan en bloque con la recomendación salvo que digas otra cosa), Después del corte, El día del corte, Enlace público, Excel e informes, GPS y mapa, Incidencias y papelera (+8 more)

### Community 199 - "Requisitos funcionales"
Cohesion: 0.12
Nodes (17): Aprobación, Cabeceras de seguridad, Datos pendientes antes del despliegue, Decisiones (2026-12-16), El refresco, Entrega local prioritaria del 2026-12-16, Entregables sin requisito EARS (los revisa el reviewer), Estado de fase y hora del último refresco (+9 more)

### Community 200 - "Tareas — [[migracion-esquema-produccion]]"
Cohesion: 0.12
Nodes (16): R10 — Huérfana de una FK `CASCADE`: se omite con sus dependientes y se reporta, R11 — Choque en una única parcial: código 2; única de expresión: aviso que bloquea, R12 — Fecha implausible: se copia tal cual y se observa, R13 — La estructura de producción con datos sintéticos importa con código 0, R14 — El origen de desarrollo sigue importando con código 0, R15 — `legacy-db` con `mariadb:12.3.4` en desarrollo y en el CI, R1 — `scripts/estructura-produccion` saca solo la estructura, sin valores en ninguna salida, R2 — `db/dev/produccion/estructura.sql`: solo `CREATE TABLE` y `ALTER TABLE`, carga en 12.3.4 sin filas (+8 more)

### Community 201 - "Decisiones técnicas"
Cohesion: 0.12
Nodes (16): Alternativas descartadas, Archivos afectados, Catálogo (R5, R6, R7, R20), Conversión (R8, R9, R12, R14), Decisiones técnicas, Dependencias, Diseño — [[migracion-importador]], Escritura en PostgreSQL (R7, R10, R11, R19, R20, R24) (+8 more)

### Community 202 - "Requisitos funcionales"
Cohesion: 0.12
Nodes (16): Agregar un tramo, Aprobación, Catálogos del cliente, Corregir la programación el día de captura, Decisiones (2026-12-16), Entregables sin requisito EARS (los revisa el reviewer), Fuera de alcance, Lecturas para planificar: empalmes y rutas frecuentes (+8 more)

### Community 203 - "casos/monitoreo.rs"
Cohesion: 0.06
Nodes (58): aplicar(), campos(), capturar(), estado(), evento_tramo(), fallo(), GPS, gps() (+50 more)

### Community 204 - "routes/informes.rs"
Cohesion: 0.08
Nodes (43): ahora_unix(), archivo_resp(), ArchivoPdf, cargar_archivo(), csv(), detalle_de(), DetalleDeInforme, ErroresDeDescarga (+35 more)

### Community 205 - "Base (los construye `sistema-de-diseno`)"
Cohesion: 0.13
Nodes (15): Avatar (`Avatar`) — base `avatar`, Aviso (`Aviso`) — base `alert`, Base (los construye `sistema-de-diseno`), Botón (`Boton`, `EnlaceBoton`) — base `button`, `spinner`, Campo (`Campo`) — base `field`, `input`, `native-select`, `input-group` — capturas `14-cliente-planificar`, `09-registrar-incidencia`, Chip de estado (`ChipEstado`) — base `badge` — capturas `06-viajes`, `02-despacho`, Compuestos del dominio (llegan con su pantalla), Cómo se construye (+7 more)

### Community 206 - "notificaciones_planificaciones.rs"
Cohesion: 0.21
Nodes (29): concursos(), detectar_planificaciones(), pasada_periodica(), ahora(), cantidad(), corte(), denegado(), lotes() (+21 more)

### Community 207 - "review: pantalla-inicio"
Cohesion: 0.13
Nodes (14): C10 — Formato, C11 — Producto e interfaz, C1 — Arnés, C2 — Estado, C3 — Arquitectura, C4 — Pruebas por requisito, C5 — Trazabilidad, C6 — Especificación (+6 more)

### Community 208 - "review: sistema-de-diseno"
Cohesion: 0.13
Nodes (14): C10 — Formato, C11 — Producto, apariencia y accesibilidad, C1 — Arnés, C2 — Estado, C3 — Arquitectura, C4 — Pruebas por requisito, C5 — Trazabilidad, C6 — Aprobación (+6 more)

### Community 209 - "Tareas — [[mapa-en-vivo]]"
Cohesion: 0.13
Nodes (14): R10 — `FichaUnidad` flotante/fija con cierre por Esc y enlace a viaje/compartir, R11 — Pantalla `/seguimiento` con modos Mapa · Mixta · Lista y lista equivalente, R12 — Activación de mapas y ETA en Inicio, Despacho, Detalle, Mis viajes y `/s/$token`, R13 — Estados cargando, vacío, error, 44×44 y Playwright + axe (1440 y 390 px), R1 — Migración PostGIS (`ubicaciones`, `posiciones_gps`, índices GIST y RLS), R2 — Adaptador `ProveedorGps`, validación de rangos e ingesta idempotente, R3 — Tarea de retención y purga de `posiciones_gps`, R4 — Cálculo de `km_restantes`, `avance_pct`, `velocidad`, `detenido` y `eta` (+6 more)

### Community 210 - "Tareas — [[mensajes-viaje]]"
Cohesion: 0.10
Nodes (39): Accion, Aplicar, Crear, Revisar, BandejaSolicitudes, CAMPOS, comprobar_cuerpo(), disponibilidad() (+31 more)

### Community 211 - "Decisiones técnicas"
Cohesion: 0.13
Nodes (15): 10. Pantallas (R29–R39), 11. Verificación de paridad (R40–R41), 1. Sesión, fase y aislamiento (R1–R6, R21, R31, R36), 2. Inventario y contrato propuesto (R6–R9, R14–R16, R21–R27, R40–R41), 3. Lecturas y huecos de API (R4, R7, R17–R27, R29–R31), 4. Entrada externa y correspondencias de Excel (R7–R11, R28–R29, P1–P3), 5. De la fila al viaje (R11–R16, P2–P5), 6. Confirmación y bitácora (R3–R5, R15–R16, R22, R25) (+7 more)

### Community 212 - "Decisiones técnicas"
Cohesion: 0.13
Nodes (15): Alternativas descartadas, Aprobar ejecuta escrituras ajenas sin duplicarlas (R12), Archivos afectados, Cambios a documentos y pruebas aprobados, Condiciones exactas de las 4 reglas iniciales (decisión N43, 2026-12-16), Decisiones técnicas, Diseño — [[motor-reglas]], Diálogo, panel y admin (web) (+7 more)

### Community 213 - "Requisitos funcionales"
Cohesion: 0.13
Nodes (15): Accesibilidad, Aprobación, Clerk, Componentes base (`web/src/lib/ui/`), Entregables sin requisito EARS (los revisa el reviewer), Fuera de alcance, Inter servida desde la salida del build, Marco de la app y pantallas de paso (+7 more)

### Community 214 - "Prompts para Claude Code, fase por fase"
Cohesion: 0.13
Nodes (14): Fase 0 · `migracion-importador`, Fase 0 · `migracion-inventario-legacy`, Fase 0 · `migracion-preparacion`, Fase 1 · `migracion-auth-roles`, Fase 2 · `migracion-convivencia-lectura`, Fase 2 · `migracion-lectura-viajes`, Fase 2 · `sistema-de-diseno` y pantallas (una feature por pantalla), Fase 3 · `migracion-escritura-monitoreo` y `migracion-administracion` (+6 more)

### Community 215 - "Decisión de stack — tracker"
Cohesion: 0.14
Nodes (14): 1. Contexto, 2. Stack actual, 3. Diagnóstico, 4. Opciones evaluadas, 5. Decisión propuesta, 6.1 Equivalencias, 6.2 Estrategia, 6.3 Red de seguridad y línea base (+6 more)

### Community 216 - "Resumen de spec — `pantalla-mis-viajes`"
Cohesion: 0.25
Nodes (7): Decisiones (2026-12-16), Dependencias con otras features, Huecos de API detectados (documentados en `design.md`), Preguntas para el humano (con recomendación), Resumen de spec — `pantalla-mis-viajes`, Revisión 1, Revisión 2

### Community 217 - "Requisitos — [[motor-reglas]]"
Cohesion: 0.14
Nodes (14): Alertas y acciones (solo monitoreo), Aprobación, Dato pendiente antes del despliegue (no bloquea esta spec), Decisiones (2026-12-16), Entregables sin requisito EARS (los revisa el reviewer), Evaluación periódica (job cada minuto), Fuera de alcance, Reglas (solo `admin`) (+6 more)

### Community 218 - "Requisitos funcionales"
Cohesion: 0.07
Nodes (28): Alcance de solo lectura (lo que esta pantalla NO trae), Aprobación, Bitácora del viaje (solo lectura), Cabecera y tarjeta del viaje, Carga y datos (solo lectura), Decisiones (2026-12-16), Entregables sin requisito EARS (los revisa el reviewer), Estados de pantalla, responsive y accesibilidad (+20 more)

### Community 219 - "convivencia_rol_api.rs"
Cohesion: 0.20
Nodes (15): codigo(), r11_fila_unica_apagada_y_cambio_auditado_solo_por_el_dueno(), r11_r12_el_corte_espera_al_commit_o_rollback_y_el_escritor_relee(), r12_la_tarea_en_cola_lee_la_fase_confirmada_despues_de_la_espera(), r20_r25_solo_la_marca_del_ultimo_exito_por_inicio(), ARRANQUE, comprobar_permisos(), comprobar_rutas() (+7 more)

### Community 220 - "guardados.rs"
Cohesion: 0.12
Nodes (41): nueva_operacion(), categoria_texto(), contiene(), detalle_interno(), detalle_monitoreo(), detalle_proyeccion(), DetalleReconocido, en_conflicto() (+33 more)

### Community 221 - "Conventions — tracker"
Cohesion: 0.15
Nodes (13): Commits, Conventions — tracker, DTOs / validación de entrada, Estilos de la web, Fase de escritura y roles de PostgreSQL, Fechas, Formato del código, Gestor de paquetes y dependencias (+5 more)

### Community 222 - "Historial de sesiones"
Cohesion: 0.11
Nodes (18): 2026-12-16 · Lectura de viajes (5), 2026-12-16 · migracion-convivencia-lectura (11), 2026-12-16 · migracion-escritura-monitoreo (13), 2026-12-16 · pantalla-despacho (8), 2026-12-16 · pantalla-detalle-viaje (9), 2026-12-16 · pantalla-inicio (7), 2026-12-16 · pantalla-mis-viajes (10), 2026-12-16 · Sistema de diseño (6) (+10 more)

### Community 223 - "impl: herramientas-seguridad (cargo-deny, gitleaks y zizmor en el CI)"
Cohesion: 0.15
Nodes (12): Archivos creados, Archivos modificados, cargo-deny: lo que encontró, Commits (más antiguo primero), Decisiones de diseño, gitleaks: configuración y hallazgos, impl: herramientas-seguridad (cargo-deny, gitleaks y zizmor en el CI), Lo que reportó zizmor y cómo se corrigió (+4 more)

### Community 224 - "Implementación — migracion-esquema-produccion (id 22)"
Cohesion: 0.15
Nodes (12): Commits de la corrección, Commits (`main..HEAD`, del más viejo al más nuevo), Corrección tras la revisión 1, Datos de producción, Dudas para el humano, Implementación — migracion-esquema-produccion (id 22), Observaciones menores, Pruebas aprobadas que cambiaron (+4 more)

### Community 225 - "Implementación — migracion-preparacion"
Cohesion: 0.14
Nodes (13): Archivos creados, Archivos modificados, Commits (más antiguo primero), Correcciones tras la revisión 1, Decisiones de diseño, Dependencias añadidas y por qué, Desviaciones de la spec o del diseño, Implementación — migracion-preparacion (+5 more)

### Community 226 - "routes/programacion.rs"
Cohesion: 0.05
Nodes (26): BANDERA, Campo, CONTROL, DESCONOCIDO, HASTA_100, HASTA_190, HASTA_500, ID (+18 more)

### Community 227 - "Requisitos — [[migracion-auth-roles]]"
Cohesion: 0.14
Nodes (14): El token viaja en la cabecera (R2, R27), Aislamiento por cliente con RLS, Aprobación, Del usuario de Clerk al de PostgreSQL, Enmienda del 2026-12-16 (la implementa migracion-convivencia-lectura), Entregables sin requisito EARS (los revisa el reviewer), Fuera de alcance, Importación y sincronización de usuarios a Clerk (+6 more)

### Community 228 - "Decisiones técnicas"
Cohesion: 0.15
Nodes (13): 1. Una sola fase, una sola autoridad de escritura (R1–R5, R34), 2. Paridad y decisiones entre los PHP (R2, R10–R29, R43), 3. Lecturas y huecos de API (R8–R9, R17–R29, R30–R34), 4. Contrato de escritura y validación (R1–R7, R10–R29, R44), 5. Atomicidad, permisos y auditoría (R4–R9), 6. Seguimiento e incidencias sin pérdida de historial (R10–R21), 7. Papelera, vínculo de despacho y solicitudes (R22–R29), 8. Integración visual (R30–R42) (+5 more)

### Community 229 - "Requisitos funcionales"
Cohesion: 0.15
Nodes (13): Acceso y marco, Aprobación, Decisiones (2026-12-16), Estados de la pantalla, Fila de KPIs (solo datos de `GET /api/v2/kpis/hoy`), Fuera de alcance, Panel operativo provisional y cronograma (sin motor ni mapa), Precisión aprobada el 2026-12-16 tras integrar la lectura de viajes (+5 more)

### Community 230 - "envio.rs"
Cohesion: 0.10
Nodes (18): cabeceras(), Campo, clave(), contenido(), cuerpo(), cuerpo_invalido(), decimal(), exigir_json() (+10 more)

### Community 231 - "MapaTracker.tsx"
Cohesion: 0.09
Nodes (28): maplibre-gl, maplibre-gl@6.22.0, cabeEnLienzo(), elegirLado(), LadoEtiqueta, ORDEN_LADOS, Rect, seEnciman() (+20 more)

### Community 232 - "aplicacion.tsx"
Cohesion: 0.12
Nodes (23): Carga aparte de Clerk (R30, R31), Aplicacion(), cargarClerk(), montar(), rutasPedidas, VIAJE, LIMITE_DE_CARGA_DE_CLERK, ModuloClerk (+15 more)

### Community 233 - "CHECKPOINTS — Evaluación del estado final"
Cohesion: 0.17
Nodes (12): C10 — Formato del código, C11 — Producto y diseño propios, C1 — El arnés está completo, C2 — El estado es coherente, C3 — El código respeta la arquitectura, C4 — TDD: toda feature done tiene tests que nombran sus R-ids, C5 — Trazabilidad: R → test → commit, C6 — Specs: toda feature done tiene spec aprobada (+4 more)

### Community 234 - "services"
Cohesion: 0.18
Nodes (12): mariadb, postgres, condition, condition, depends_on, extra_hosts, services, refresco (+4 more)

### Community 235 - "Producto — tracker"
Cohesion: 0.17
Nodes (12): 10. Restricciones, 11. Aprobación, 1. Para quién, 2. Problema y alternativa actual, 3. Qué lo hace distinto, 4. Tareas clave, 5. Vocabulario del dominio, 6. Reglas del negocio (+4 more)

### Community 236 - "db/alertas.rs"
Cohesion: 0.13
Nodes (29): CLAVE_MOTOR, evaluar_reglas(), pasada_periodica(), activas(), AlertaActiva, aplicar_disparos(), COLUMNAS_ACCION, DESDE_ACCIONES (+21 more)

### Community 237 - "Decisiones técnicas"
Cohesion: 0.17
Nodes (12): 1. Matriz de equivalencias y retiros (R1–R7), 2. Autoridad de escritura y puntos de entrada (R4, R13–R15, R23–R26, R29), 3. Lista de verificación y reloj de la ventana (R8–R17, R20–R29, R34–R37), 4. Ensayo, respaldos y congelación efectiva (R6–R16), 5. Importación final, conciliación y acceso (R5, R16–R22, R24–R26), 6. Script de reversa y protección de cada confirmación (R10, R13, R24, R28–R35), 7. Qué vuelve y cómo se prueba (R29–R36), 8. Lecturas, comprobaciones y cierre (R4, R21–R27, R34–R37) (+4 more)

### Community 238 - "Requisitos funcionales"
Cohesion: 0.17
Nodes (12): Aprobación, Decisiones del 2026-12-16, Fuera de alcance, Incidencias, Interfaz de monitoreo y solicitudes, Papelera, Paridad y contrato, Requisitos funcionales (+4 more)

### Community 239 - "Requisitos — [[migracion-esquema-produccion]]"
Cohesion: 0.17
Nodes (12): Aprobación, Entregables sin requisito EARS (los revisa el reviewer), Fuera de alcance, Importador, La estructura de producción en el repo, Migración `0003`: PostgreSQL con la forma de producción, Preguntas para el humano, Pruebas contra producción y contra el origen de desarrollo (+4 more)

### Community 240 - "Requisitos — [[migracion-notificaciones]]"
Cohesion: 0.17
Nodes (12): Aprobación, Convivencia y corte, Detección periódica de planificaciones registradas (API), Fuera de alcance, Interfaz web (barra superior de monitoreo), Listado y marcado de lectura (API), Preguntas para el humano, Requisitos funcionales (+4 more)

### Community 241 - "Revisión de archify para instalarla fijada a un commit"
Cohesion: 0.18
Nodes (10): 1. Commit elegido, 2. Licencia, 3. Qué se revisó, 4. Hallazgos de seguridad (criterios de `harness-stack-skills/sources.md`), 5. Puntuación (tabla de `sources.md`), 6. Veredicto, 7. Recomendaciones al instalar, 8. Qué hay en esta máquina (+2 more)

### Community 242 - "Requisitos — [[mapa-en-vivo]]"
Cohesion: 0.18
Nodes (11): Aprobación, Componente `MapaTracker`, marcadores fuera de React y `FichaUnidad`, Cálculo de ETA, avance, velocidad y APIs de mapa, Dato pendiente antes del despliegue (no bloquea la spec), Decisiones (2026-12-16) y datos pendientes, Esquema PostGIS, adaptador GPS y retención, Fuera de alcance, Pantalla Seguimiento en vivo (`/_monitoreo/seguimiento`) e integración en otras vistas (+3 more)

### Community 243 - "Resumen de spec — `migracion-convivencia-lectura`"
Cohesion: 0.29
Nodes (6): Correcciones de la revisión cruzada aplicadas (mensaje del leader), Decisiones del 2026-12-16 (Revisión 1), Dependencias con otras features, Huecos de API, Qué entrega, Resumen de spec — `migracion-convivencia-lectura`

### Community 244 - "Requisitos funcionales"
Cohesion: 0.18
Nodes (11): Aprobación, Decisiones del 2026-12-16, Fuera de alcance, Informes guardados y archivos de salida, KPI del periodo e informe ejecutivo, Pantallas y estados, Paridad y contrato, Programación desde Excel (+3 more)

### Community 245 - "SalidaFase"
Cohesion: 0.17
Nodes (7): GuardaComando, SalidaFase, Cambio, Conexion, Corte, Desconocida, tomar_para_comando()

### Community 246 - "mapa_funciones.rs"
Cohesion: 0.13
Nodes (29): CLI_A, enlace(), LECTOR_A, MON, r12_enlace_mapa_matriz_de_visibilidad(), r2_registrar_coordenadas_en_el_borde_y_no_finitas(), r2_registrar_guardada_repetida_ambigua_y_sin_unidad(), r2_registrar_identificador_recortado_y_vacio() (+21 more)

### Community 247 - "environment"
Cohesion: 0.20
Nodes (10): MARIADB_DATABASE, MARIADB_PASSWORD, MARIADB_ROOT_PASSWORD, MARIADB_USER, TZ, environment, image, networks (+2 more)

### Community 248 - "API v2 · Lectura de viajes"
Cohesion: 0.13
Nodes (15): API v2 · Lectura de viajes, Campos y normalización por recurso, Contrato común, Contrato común de escritura v2, Despachos y seguimiento, Diferencias intencionales y evidencia, Equivalencias con PHP, Errores en todas las rutas (+7 more)

### Community 249 - "clerk-local.tsx"
Cohesion: 0.13
Nodes (18): Web (R26–R35), ClerkProvider(), Contexto, ContextoLocal, guardarPerfil(), leerPerfil(), olvidarToken(), pedirToken() (+10 more)

### Community 250 - "imagen"
Cohesion: 0.20
Nodes (10): if, name, needs, permissions, runs-on, timeout-minutes, imagen, permissions (+2 more)

### Community 251 - "Exploración — `migracion-portal-cliente` (15): escrituras del Planificador y paridad"
Cohesion: 0.20
Nodes (9): 1.1 `viajes.php` (alta y programación de viajes), 1.2 `planificador.php` y contactos de Bitácora, 1.3 Cobertura R ↔ endpoint y huecos, 1.4 Lo que la 15 cambia a propósito (decisiones 2026-12-16 y R46), 1. Mapa de escrituras del Planificador, 3. Datos del escenario (`api/tests/fixtures/paridad/escenario.sql`), 4. Formulario de Planificar: PHP hoy vs. la 15, 5. Riesgos y propuestas para el implementer (+1 more)

### Community 252 - "explore: migracion-preparacion (R4)"
Cohesion: 0.20
Nodes (9): Columnas del esquema que ningún PHP usa (dato, breve), Cómo se verificó, explore: migracion-preparacion (R4), Hallazgos, Otras diferencias (no son columnas faltantes, pero tocan R1 y R2), Recomendación (sin implementarla), Resumen, Riesgos / dudas abiertas (+1 more)

### Community 253 - "Revisión cruzada de API — 5, 11–19 y 23"
Cohesion: 0.20
Nodes (10): 1. Orden de implementación propuesto después de la 5, 2. Dueños únicos, 3. Contratos compartidos y contradicciones técnicas, 4. Programación, solicitudes y papelera, 5. Notificaciones, reglas y contratos de acceso, 6. Retiros y paridad de endpoints, 7. Contraste con [producto §6](../docs/product.md#6-reglas-del-negocio), 8. Preguntas repetidas, contradictorias o ya resueltas (+2 more)

### Community 256 - "Requisitos — [[enlace-publico-seguimiento]]"
Cohesion: 0.20
Nodes (10): Aprobación, Crear, ver, actualizar y revocar (con sesión), Decisiones (2026-12-16), Diálogo «Compartir seguimiento» (reusa `Dialogo` de la 7), Estados, accesibilidad y verificación visual, Fuera de alcance, Requisitos — [[enlace-publico-seguimiento]], Requisitos funcionales (+2 more)

### Community 257 - "Requisitos — [[mensajes-viaje]]"
Cohesion: 0.20
Nodes (10): Aprobación, Aviso al operador por WhatsApp (`wa.me`), Campana de avisos y punto de extensión para `motor-reglas`, Conversación por viaje: lectura y escritura (API), Decisiones (2026-12-16), Fuera de alcance, Interfaz web en Detalle del viaje, Mis viajes y campana, Requisitos funcionales (+2 more)

### Community 258 - "Tareas — [[migracion-limpieza]]"
Cohesion: 0.20
Nodes (9): R1 — Verificación de precondiciones (`migracion-corte`, estabilidad y `api-legacy.md`), R2 — Respaldo verificado de MariaDB y etiqueta git pre-limpieza, R3 — Apagado de PHP y retiro de sincronización periódica y `LEGACY_DATABASE_URL`, R4 — Eliminación de `legacy/`, `api/src/importador/`, `sqlx/mysql` y scripts legacy, R5 — Tests de paridad en verde sobre PostgreSQL sin MariaDB ni `legacy/`, R6 — Medición de métricas finales y actualización de `docs/stack.md` §6.3, R7 — Higiene de stack, `cargo deny`, `./init.sh` y documentación limpia, R8 — Cierre a `mode: normal`, skills y regeneración de mapas (+1 more)

### Community 259 - "importador_datos.rs"
Cohesion: 0.13
Nodes (31): caso(), casos(), clientes_pg(), conteos(), CORREGIBLES, duplicadas(), fechas_maria(), fechas_pg() (+23 more)

### Community 260 - "pruebas.rs"
Cohesion: 0.21
Nodes (33): segundos_de(), ANA, clave(), con(), contexto(), dia(), errores(), estados() (+25 more)

### Community 261 - "domain/refresco.rs"
Cohesion: 0.24
Nodes (12): CUERPO_503, estado(), pedir_salud(), pool_hacia_puerto_cerrado(), pool_hacia_servidor_mudo(), Proceso, r10_salud_responde_503_si_postgres_no_contesta_en_2_segundos(), r10_salud_responde_503_sin_detalles_si_postgres_rechaza_la_conexion() (+4 more)

### Community 262 - "duration"
Cohesion: 0.33
Nodes (6): Comprobaciones, Decisiones (2026-12-16), Dependencias, Feature 16 · migracion-importar-informes, Huecos de API, Revisión (cruzada API)

### Community 263 - "Diseño — [[pantalla-bitacora]]"
Cohesion: 0.40
Nodes (5): Alternativas descartadas, Archivos afectados, Decisiones técnicas, Diseño — [[pantalla-bitacora]], Huecos de API detectados

### Community 264 - "clerk_operador.rs"
Cohesion: 0.18
Nodes (40): es_id_de_usuario(), activar_13(), cambios_en_clerk(), cliente(), con_cambio_a_la_mitad(), correo_de(), eventos(), fase() (+32 more)

### Community 265 - "Skills candidatas para el stack destino — investigación"
Cohesion: 0.22
Nodes (8): Herramientas recomendables (no son skills; no ocupan contexto), Propuestas (≥ 60, dentro del presupuesto), Re-verificación de las candidatas de referencia (`sources.md`, revisadas el 2026-12-10), Rechazadas, Reserva (≥ 60, fuera de este presupuesto), Servidores MCP oficiales relevantes (solo del proveedor), Sin skill adecuada, Skills candidatas para el stack destino — investigación

### Community 266 - "compose.ensayo.yml"
Cohesion: 0.25
Nodes (7): driver, external, networks, dokploy-network, volumes, ensayo_datos_mariadb, ensayo_datos_pg

### Community 267 - "postgres"
Cohesion: 0.25
Nodes (8): POSTGRES_DB, POSTGRES_PASSWORD, POSTGRES_USER, environment, image, networks, volumes, postgres

### Community 268 - "healthcheck"
Cohesion: 0.46
Nodes (8): interval, retries, start_period, test, timeout, healthcheck, healthcheck, healthcheck

### Community 269 - "jwks"
Cohesion: 0.25
Nodes (8): cap_drop, command, image, network_mode, read_only, security_opt, user, jwks

### Community 270 - "Inventario de los endpoints PHP legacy"
Cohesion: 0.25
Nodes (8): Archivos, Cómo leer este inventario, Integraciones, Inventario de los endpoints PHP legacy, Literales que no son selectores, Llamadas del frontend sin endpoint, Resumen de seguridad, Índice

### Community 271 - "transaccion_de_lectura"
Cohesion: 0.14
Nodes (28): aplicar(), cambiar(), CambioDeContacto, correo_valido(), crear(), dar_de_baja(), diferencias(), leer() (+20 more)

### Community 272 - "explore: pantalla-inicio"
Cohesion: 0.25
Nodes (7): 1. Dependencias de las features 5 y 6 (estado actual), 2. Playwright y axe, 3. Componentes de shadcn que agrega la 7 (`base-maia`), 4. Riesgos y dudas para el implementer (con propuesta), De la feature 5 (`migracion-lectura-viajes`, worktree `.claude/worktrees/agent-a4af3c2366888aa7a`), De la feature 6 (`sistema-de-diseno`, worktree `.claude/worktrees/agent-aed3332a928241dbd`), explore: pantalla-inicio

### Community 273 - "Spec de migracion-administracion"
Cohesion: 0.50
Nodes (4): Preguntas para el humano, Revisión (cruzada API, 2026-12-16), Spec de migracion-administracion, Verificación

### Community 274 - "identidad.ts"
Cohesion: 0.09
Nodes (30): codificar(), crearEmisor(), firmar(), identidadLocal(), leerPerfil(), responder(), cabeceras, iniciar() (+22 more)

### Community 275 - "Revisión cruzada de specs — 12, 14, 5, 6, 7, 8, 9, 10, 13, 19, 23, 24, 20"
Cohesion: 0.25
Nodes (7): 1. Mecanismo de fase (capacidad de escritura nativa), 2. `bitacora_eventos` (columnas, tipos de evento, quién escribe), 3. Piezas compartidas (`progress/pantallas-componentes.md`), 4. Rutas y URLs (web y API), 5. Reglas de negocio (`docs/product.md` §6 + decisiones 2026-12-15), 6. Preguntas al humano repetidas o contradictorias, Revisión cruzada de specs — 12, 14, 5, 6, 7, 8, 9, 10, 13, 19, 23, 24, 20

### Community 276 - "Resumen de spec — `enlace-publico-seguimiento`"
Cohesion: 0.25
Nodes (7): Decisiones (2026-12-16), Dependencias con otras features, Huecos de API (de `design.md`, sin datos de mentira), Preguntas para el humano (con recomendación), Resumen de spec — `enlace-publico-seguimiento`, Revisión 1, Revisión (cruzada API)

### Community 277 - "Resumen de spec — `mensajes-viaje`"
Cohesion: 0.25
Nodes (7): Decisiones (2026-12-16), Dependencias con otras features, Huecos de API detectados (documentados en `design.md`), Preguntas para el humano (con recomendación), Resumen de spec — `mensajes-viaje`, Revisión 1, Revisión (cruzada API)

### Community 278 - "Revisión de pantalla-mis-viajes"
Cohesion: 0.12
Nodes (15): C10 — Formato, C11 — Producto, diseño y accesibilidad, C1 — Arnés, C2 — Estado, C3 — Arquitectura, C4 — Pruebas por requisito, C5 — Trazabilidad, C6 — Spec (+7 more)

### Community 279 - "Resumen de spec — `pantalla-inicio`"
Cohesion: 0.25
Nodes (7): Decisiones (2026-12-16), Dependencias con otras features, Huecos de API (de `design.md`, sin datos de mentira), Preguntas para el humano (con recomendación), Resumen de spec — `pantalla-inicio`, Revisión 1, Revisión 2

### Community 280 - "despacho.spec.ts"
Cohesion: 0.18
Nodes (8): Alternativas descartadas, Archivos afectados, Decisiones técnicas, Diseño — [[pantalla-despacho]], Huecos de API detectados, ESTILO_MINIMO, region(), tarjeta()

### Community 281 - "mensajes-viaje.spec.ts"
Cohesion: 0.28
Nodes (4): instalarMensajes(), MensajeFake, mensajesIniciales(), PALABRA_LARGA

### Community 282 - "Requisitos — [[migracion-limpieza]]"
Cohesion: 0.25
Nodes (8): Apagado de PHP y retiro de sincronización, `legacy/` e importador, Aprobación, Decisiones (2026-12-16), Fuera de alcance, Precondiciones, respaldo verificado y etiqueta git, Regresión de paridad, métricas, higiene y modo normal, Requisitos funcionales, Requisitos — [[migracion-limpieza]]

### Community 283 - "Diseño — [[migracion-lectura-viajes]]"
Cohesion: 0.50
Nodes (4): Dueño de cada pieza, Otras features con interfaz, Pantallas 7–10: orden y dueño de cada pieza compartida, Reglas para las cuatro specs

### Community 284 - "Rol obligatorio: leader"
Cohesion: 0.29
Nodes (6): Cuándo NO aplica este rol, Instrucciones para Claude Code — tracker, Protocolo de arranque (al recibir la primera tarea), Regla anti-teléfono-descompuesto, Reglas duras, Rol obligatorio: leader

### Community 285 - "explore: migracion-notificaciones (12) y migracion-administracion (14)"
Cohesion: 0.29
Nodes (6): 1. Migraciones, 2. Archivos compartidos (`5`, `12` y `14`), 3. Capacidad de escritura nativa (12 vs. 14 y `progress/revision-cruzada-api.md`), 4. Lo que la 12 y la 14 necesitan de la 5 (estado en `feat/migracion-lectura-viajes`), 5. Riesgos para los implementers (con propuesta), explore: migracion-notificaciones (12) y migracion-administracion (14)

### Community 286 - "AccionesEstadoViaje.tsx"
Cohesion: 0.05
Nodes (46): ALIAS_GPS, CLAVES_CONOCIDAS, CLAVES_GPS, esClaveGps(), esJsonGpsReconocido(), estadoDe(), EstadoGps, gpsDe() (+38 more)

### Community 287 - "routes/enlaces.rs"
Cohesion: 0.14
Nodes (21): actualizar(), CambioDeEnlace, crear(), EnlaceDelViaje, EnlaceNuevo, Id, id_de_ruta(), leer_cambio() (+13 more)

### Community 288 - "RevisarSolicitudes.tsx"
Cohesion: 0.07
Nodes (37): ColaIncidencias(), alConfirmarAnulacion(), cerrarAnulacion(), EstadoIncidencia, ESTADOS, FiltroEstadoIncidencia, FILTROS_DE_ESTADO, IncidenciaEnCola (+29 more)

### Community 289 - "plan.rs"
Cohesion: 0.13
Nodes (16): COLUMNA_SONDEO, COLUMNAS_NATIVAS, CON_BORRADO_FISICO, es_excluida(), Estrategia, estrategia(), PorUpdatedAt, Recarga (+8 more)

### Community 290 - "Rechazo"
Cohesion: 0.13
Nodes (19): cambiar_correo(), vinculada(), invitar_ficha(), reconciliar_baneo(), VUELTAS, comprobar_instancia(), exigir_correo(), Falla (+11 more)

### Community 291 - "EDITOR_BAJIO"
Cohesion: 0.05
Nodes (48): ADMIN, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_DOS_CLIENTES, LECTOR_NORTE, MONITORISTA, SIN_CLIENTES, r20_fase_pide_sesion_no_se_cachea_y_distingue_copia_atrasada_y_desconocida() (+40 more)

### Community 292 - "analisis.rs"
Cohesion: 0.04
Nodes (69): Analisis, analizar(), comprobar(), huella(), Importacion, PlantillaUsada, revalidar(), Revisado (+61 more)

### Community 293 - "Architecture — tracker"
Cohesion: 0.33
Nodes (6): API (`api/`, crate binario), Architecture — tracker, Decisiones de arquitectura, Estructura de módulo en Rust (Axum + SQLx) + React (Vite + TanStack) + PostgreSQL, Patrón base: Clean Architecture, Web (`web/`, SPA estática)

### Community 294 - "captura.test.tsx"
Cohesion: 0.11
Nodes (23): abrirCrear(), abrirViaje(), bien(), campos(), capturarTramoNuevo(), comprobarTramoNuevo(), escribir(), escribirHoras() (+15 more)

### Community 295 - "transaccion_de_usuario"
Cohesion: 0.04
Nodes (66): sesion_actual(), SesionActual, campos(), con_otros_datos(), Envio, Huella, actualizar_regla(), EdicionRegla (+58 more)

### Community 296 - "Resumen de spec — `migracion-limpieza`"
Cohesion: 0.33
Nodes (5): Decisiones (2026-12-16), Dependencias con otras features, Huecos de API detectados, Preguntas para el humano (con recomendación), Resumen de spec — `migracion-limpieza`

### Community 297 - "paquete.rs"
Cohesion: 0.08
Nodes (49): celda(), activo(), acumular_cotado(), atributo(), con_macros(), con_objetos(), con_vinculos(), contar_registros() (+41 more)

### Community 299 - "Detalle de viaje"
Cohesion: 0.40
Nodes (4): Comparación con las referencias 07 y 17, Detalle de viaje, Implementación, Verificación

### Community 300 - "Diseño — [[migracion-limpieza]]"
Cohesion: 0.33
Nodes (5): Alternativas descartadas, Archivos afectados, Decisiones técnicas, Diseño — [[migracion-limpieza]], Huecos de API detectados

### Community 301 - "portal_cliente_cobertura.rs"
Cohesion: 0.10
Nodes (26): agregar(), como(), conexion_aparte(), crudo(), error_de(), esperando(), fase_apagada_mientras(), intentar() (+18 more)

### Community 302 - "Diseño — [[mensajes-viaje]]"
Cohesion: 0.40
Nodes (5): Alternativas descartadas, Archivos afectados, Decisiones técnicas, Diseño — [[mensajes-viaje]], Huecos de API detectados

### Community 303 - "Resumen de spec — `migracion-notificaciones`"
Cohesion: 0.40
Nodes (4): Preguntas para el humano, Resumen de spec — `migracion-notificaciones`, Revisión 1, Revisión (cruzada API, 2026-12-16)

### Community 304 - "Diseño — [[pantalla-inicio]]"
Cohesion: 0.40
Nodes (5): Alternativas descartadas, Decisiones técnicas, Diseño — [[pantalla-inicio]], Huecos de API (lo que la lectura aprobada no da), Qué muestra la pantalla mientras las features 18 y 20 no existen

### Community 305 - "mensajes_campana.rs"
Cohesion: 0.21
Nodes (22): a26_la_base_no_deja_leer_ni_mover_las_marcas_de_otra_persona(), a32_si_la_fase_se_apaga_a_media_peticion_el_503_es_el_de_las_marcas(), CAMPANA, campos(), escribir(), fase(), marcar(), MARCAR_LEIDA (+14 more)

### Community 306 - "MockMap"
Cohesion: 0.07
Nodes (9): capasAgregadas, DefCapa, fuentes, MARCADORES, MockMap, MockMarker, movidos, PROGRAMADO (+1 more)

### Community 307 - "Instrucciones para Gemini — tracker"
Cohesion: 0.50
Nodes (3): Instrucciones para Gemini — tracker, Lo mínimo que no puedes saltarte, Roles

### Community 309 - "esquemas.rs"
Cohesion: 0.08
Nodes (26): AltaCombinada, AltaClienteUsuario, AsignacionDeClientes, CambioDeCliente, CambioDeCuenta, ClienteNuevo, ClienteReciente, ClienteYUsuarioNuevos (+18 more)

### Community 311 - "CodigoDeError"
Cohesion: 0.06
Nodes (36): CodigoDeError, ArchivoInvalido, AutenticacionNoDisponible, BaseNoDisponible, ClienteInactivo, ClienteYaExiste, Conflicto, CorreoYaRegistrado (+28 more)

### Community 312 - "portal_cliente_permisos.rs"
Cohesion: 0.19
Nodes (25): clave_nueva(), a_ciegas(), como(), con_un_viaje(), dato(), DE_MONITOREO, DIRECTAS, en_crudo() (+17 more)

### Community 313 - "celdas.rs"
Cohesion: 0.10
Nodes (48): Fecha, fecha_local_cdmx(), inicio_del_dia_cdmx(), Celda, Booleano, Error, Fecha, Numero (+40 more)

### Community 314 - "solicitudes.spec.ts"
Cohesion: 0.12
Nodes (13): BANDEJA, Despacho, DESPACHOS, EscrituraCapturada, instalarSolicitudes(), PROPIAS, responder(), Rol (+5 more)

### Community 315 - "db/enlaces.rs"
Cohesion: 0.08
Nodes (17): actualizar_enlace(), diferencia(), crear_enlace(), apagar(), Envio, exigir_viaje(), revocar_enlace(), ver_enlace() (+9 more)

### Community 316 - "react"
Cohesion: 0.02
Nodes (111): react, Detalle, CambioEnlace, CuerpoEnlace, EnlaceDeViaje, FalloDeEnlace, MetodoEnlace, nuevaClave() (+103 more)

### Community 317 - "cli/gps.rs"
Cohesion: 0.19
Nodes (23): correr(), de_base(), desvincular(), leer_argumentos(), leer_equipo(), leer_opciones(), leer_por(), leer_unidad() (+15 more)

### Community 318 - "verificar.mjs"
Cohesion: 0.44
Nodes (9): boton(), enlace(), entrar(), fallos, region(), respuestaDe(), salir(), verificarCliente() (+1 more)

### Community 319 - "acciones.rs"
Cohesion: 0.09
Nodes (29): emitir(), AccionFila, Accion, aprobar(), avisar(), cuerpo_json(), descartar(), DescartarAccion (+21 more)

### Community 320 - "informes_paridad.rs"
Cohesion: 0.20
Nodes (12): MONITORISTA, r40_paridad_informes_y_calculos(), r40_sheet_descargar_no_existe(), sembrar(), EDITOR, MONITORISTA, r17_facetas_clientes_y_aislamiento(), r17_kpi_cruza_el_periodo_y_excluye_papelera() (+4 more)

### Community 321 - "domain/programacion.rs"
Cohesion: 0.12
Nodes (26): CITA_ANTES, Correccion, correccion(), Cerrado, Directa, OtroDia, SinDespacho, DESCARGA_ANTES (+18 more)

### Community 322 - "administracion_usuarios.rs"
Cohesion: 0.13
Nodes (41): ficha(), acciones(), alta(), cuenta(), r10_r15_r16_un_fallo_a_la_mitad_revierte_todo_y_no_expone_lo_capturado(), r10_r16_el_alta_combinada_crea_o_elige_el_cliente_en_una_operacion(), r10_un_rechazo_revierte_tambien_el_cliente_nuevo(), r11_de_dos_reemplazos_con_la_misma_version_gana_uno() (+33 more)

### Community 323 - "enlaces_publico.rs"
Cohesion: 0.10
Nodes (38): comprobar(), ejecutar(), afirmar_cabeceras_publicas(), claves(), CON_MAPA, GPS, HORARIOS, MAPA (+30 more)

### Community 324 - "routes/viajes.rs"
Cohesion: 0.05
Nodes (42): Plaza, r9_caben_dos_trabajos_uno_por_usuario_y_soltarlos_hace_lugar(), REINTENTAR_EN_SEGUNDOS, Reserva, TRABAJOS, ESTADO, EstadoDeTramo, Cancelado (+34 more)

### Community 325 - "services"
Cohesion: 0.25
Nodes (7): environment, ports, POSTGRES_DB, ports, services, db, legacy-db

### Community 326 - "Destino"
Cohesion: 0.05
Nodes (35): Destino, CitaCarga, DescargaProgramada, Destino, FechaFin, FechaInicio, Folio, IdEquipos (+27 more)

### Community 327 - "Avatar.tsx"
Cohesion: 0.18
Nodes (11): Aprobación, Cierre, Congelación e importación final, Decisiones del 2026-12-16, Equivalencia antes de la ventana, Fuera de alcance, Preparación y ensayo, Requisitos funcionales (+3 more)

### Community 328 - "excel/mod.rs"
Cohesion: 0.06
Nodes (32): FallaDeMapeo, Ausente, ColumnaDistinta, Desconocido, DosVeces, Largo, Repetido, Reservado (+24 more)

### Community 331 - "Mis viajes"
Cohesion: 0.50
Nodes (3): Diseño y comprobaciones, Entrega y permisos, Mis viajes

### Community 333 - "Última sesión"
Cohesion: 0.17
Nodes (12): Cómo arrancar, Entrega anterior a la convivencia, Entrega anterior a Mis viajes, Entrega anterior a Pantalla de detalle, Entrega anterior de convivencia, Estado actual, Inicio, Qué es este proyecto (+4 more)

### Community 334 - "routes/eventos.rs"
Cohesion: 0.10
Nodes (16): CanalEventos, CLAVES_CON_CREDENCIAL, EstadoFlujo, EventoMotor, eventos(), LATIDO, relevar(), RespuestasEventos (+8 more)

### Community 335 - "bitacora_global.rs"
Cohesion: 0.11
Nodes (18): con_sesion(), insertar_eventos_de_borde_cdmx(), r14_indices_de_orden_filtros_y_folio(), r1_metodos_y_cabeceras(), r1_r3_roles_rls_y_fallo_de_consulta(), r2_parametros_invalidos_antes_de_la_base(), r2_r3_limites_validos_y_base_cerrada(), r2_tipo_rechaza_mas_de_80_caracteres_antes_que_otros_parametros() (+10 more)

### Community 336 - "notificaciones.ts"
Cohesion: 0.10
Nodes (19): AccionFallida, actualizarVistos(), claveNotificaciones(), entradaVistos(), INTERVALO_SONDEO_MS, leerPermisoEscritorio(), marcarPlanificacionLeida(), marcarTodasPlanificacionesLeidas() (+11 more)

### Community 337 - "confirmar_escritura"
Cohesion: 0.16
Nodes (23): CLAVE_FASE, comprobar_escritura(), confirmar_escritura(), desconocida(), exigir_encendida(), TransaccionDeEscritura, TransaccionDeUsuario, Transaction<'_, Postgres> (+15 more)

### Community 338 - "routes/mensajes.rs"
Cohesion: 0.04
Nodes (61): enviar_mensaje(), leer(), Pagina, Mensaje, calcular_viajes_nuevos(), creador(), Json, Campo<DECIMALES> (+53 more)

### Community 339 - "API: orden de implementación y dueño de cada pieza compartida"
Cohesion: 0.50
Nodes (4): API: orden de implementación y dueño de cada pieza compartida, Dueños, Migraciones, Orden

### Community 340 - "Resumen de spec — `pantalla-detalle-viaje`"
Cohesion: 0.25
Nodes (7): Decisiones (2026-12-16), Dependencias con otras features, Huecos de API (van en `design.md`, ninguno se inventa en el cliente), Preguntas para el humano (con mi recomendación), Resumen de spec — `pantalla-detalle-viaje`, Revisión 1 (2026-12-16, reparto `progress/pantallas-componentes.md`), Validaciones (revisión 1)

### Community 341 - "ref_node_fs"
Cohesion: 0.07
Nodes (21): ENCABEZADOS, instalarFeature(), OpcionesFeature, PERIODO_OK, ENCABEZADOS, instalarFeature(), PERIODO_OK, CLASE_SEMANTICA (+13 more)

### Community 342 - "clerk-stub.tsx"
Cohesion: 0.36
Nodes (5): Props, sinNada(), tokenE2e(), useAuth(), useClerk()

### Community 343 - "Tareas — [[migracion-administracion]]"
Cohesion: 0.08
Nodes (25): R10 — Alta combinada, R11 — Reemplazo de asignaciones, R12 — Baja y reactivación de usuario, R13 — Baja y reactivación de cliente, R14 — Protección del último admin, R15 — Validación y respuestas seguras, R16 — Auditoría transaccional, R17 — Capacidad de escritura (+17 more)

### Community 344 - "Resumen de spec — `mapa-en-vivo`"
Cohesion: 0.29
Nodes (6): Decisiones (2026-12-16), Dependencias con otras features, Huecos de API detectados (resueltos por esta feature), Preguntas para el humano (con recomendación), Resumen de spec — `mapa-en-vivo`, Revisión 1

### Community 345 - "Resumen de spec — `motor-reglas`"
Cohesion: 0.29
Nodes (6): Decisiones (2026-12-16), Dependencias con otras features (`progress/orden-api.md`), Huecos de API (van en `design.md`, ninguno se inventa en el cliente), Preguntas para el humano (con mi recomendación; §§4 y 8 del informe no se deciden aquí), Resumen de spec — `motor-reglas`, Revisión (cruzada API, 2026-12-16)

### Community 346 - "Resumen de spec — `pantalla-despacho`"
Cohesion: 0.29
Nodes (6): Decisiones (2026-12-16), Dependencias con otras features, Huecos de API detectados (documentados en `design.md`), Preguntas para el humano (con recomendación), Resumen de spec — `pantalla-despacho`, Revisión 1

### Community 347 - "importaciones_vista_previa.rs"
Cohesion: 0.15
Nodes (41): C, F, N, Nada, T, Xml, de_ana(), encabezados() (+33 more)

### Community 348 - "Instante"
Cohesion: 0.11
Nodes (27): recalcular(), totales_de(), calcular_periodo(), FilaCalculada, FiltrosDePeriodo, InformeCalculado, interno_json(), VERSION_ALGORITMO (+19 more)

### Community 349 - "Feature 17 · migracion-corte"
Cohesion: 0.33
Nodes (6): Decisiones (2026-12-16), Dependencias y comprobaciones cruzadas, Feature 17 · migracion-corte, Huecos de API, Revisión (cruzada API), Validación del borrador

### Community 350 - "Resumen de spec — `pantalla-bitacora`"
Cohesion: 0.33
Nodes (5): Decisiones (2026-12-16), Dependencias con otras features, Huecos de API detectados (documentados en `design.md`), Preguntas para el humano (con recomendación), Resumen de spec — `pantalla-bitacora`

### Community 351 - "administracion_paridad.rs"
Cohesion: 0.20
Nodes (18): activo(), Efecto, Igual, Ninguno, foto(), instante(), r2_r3_r4_los_tres_get_coinciden_con_sus_fotografias(), r5_r6_r7_r10_r12_las_tres_escrituras_dejan_lo_del_php_o_su_diferencia_declarada() (+10 more)

### Community 352 - "Diseño — [[pantalla-mis-viajes]]"
Cohesion: 0.33
Nodes (6): Alternativas descartadas, Archivos afectados, Decisiones técnicas, Dependencias y reutilización, Diseño — [[pantalla-mis-viajes]], Huecos de API detectados

### Community 353 - "tests/informes_guardados.rs"
Cohesion: 0.17
Nodes (37): AUTOR_SECRETO, campos(), clave_uuid(), cuerpo_guardar(), fase(), fecha_mas_dias(), fila_interna(), fila_visible() (+29 more)

### Community 354 - "domain/informes.rs"
Cohesion: 0.14
Nodes (20): AHORA, clasificar_gps(), clave_tipo(), CONCEPTOS_GPS, estado_de_viaje_valido(), estado_valido(), etiqueta_tipo_incidencia(), normalizar_clave_gps() (+12 more)

### Community 355 - "Diseño — [[mapa-en-vivo]]"
Cohesion: 0.40
Nodes (5): Alternativas descartadas, Archivos afectados, Decisiones técnicas, Diseño — [[mapa-en-vivo]], Huecos de API detectados

### Community 356 - "domain/mapa.rs"
Cohesion: 0.14
Nodes (23): UMBRAL_SIN_GPS_SEG, ADELANTO_DEL_GPS_SEG, AHORA, AVISO_SIN_GEORREFERENCIAR, LEON, Lugar, lugar(), lugares() (+15 more)

### Community 357 - "ErrorDeLaApi"
Cohesion: 0.03
Nodes (69): FiltrosDeAlertas, listar_alertas(), AlertaFila, listar_alertas(), Alerta, ListaAlertas, listar(), RespuestasAlertas (+61 more)

### Community 358 - "pdf.rs"
Cohesion: 0.05
Nodes (51): ALTO_LINEA_MM, ALTO_PAGINA_MM, ANCHO_PAGINA_MM, AVISO_SUSTITUCIONES, AyudanteFuente, AyudanteFuente<'a>, dibujar_linea(), dibujar_rect() (+43 more)

### Community 359 - "importaciones_excel_huecos.rs"
Cohesion: 0.13
Nodes (31): hoja_con(), bueno(), buscar(), con_compartidas(), con_entradas(), con_grafico(), con_nombres(), DATOS (+23 more)

### Community 360 - "administracion_base.rs"
Cohesion: 0.32
Nodes (14): como(), encendida(), r14_el_ultimo_admin_cuenta_rol_estado_vinculo_y_baneo(), r16_admin_y_monitorista_leen_los_eventos_administrativos_y_ningun_cliente_los_ve(), r16_el_evento_del_operador_lleva_su_identidad_y_no_admite_datos_de_identidad(), r18_el_rol_de_las_operaciones_no_entra_ni_salta_rls_y_sus_funciones_estan_cerradas(), r18_importar_completo_e_incremental_siguen_y_sus_filas_son_legacy(), r18_la_sincronizacion_heredada_no_ve_las_fichas_nativas() (+6 more)

### Community 361 - "administracion.spec.ts"
Cohesion: 0.17
Nodes (11): DIR_CAPTURAS, EscrituraCapturada, EstadoAdmin, estadoInicial(), instalarAdministracion(), responder(), slugDe(), VERSION_A (+3 more)

### Community 362 - "AppError"
Cohesion: 0.03
Nodes (76): comprobar_base(), LIMITE, cerrar(), CONJUNTOS, consulta(), Fila, fila(), listar() (+68 more)

### Community 363 - "importaciones_envio.rs"
Cohesion: 0.09
Nodes (49): Api, confirmar(), confirmar_como(), cuerpo_multipart(), LIMITE, NS, Parte, partes() (+41 more)

### Community 364 - "domain/mod.rs"
Cohesion: 0.17
Nodes (13): CambioDeCliente, Activo, Nombre, CambioDeCuenta, Activo, Ficha, correo(), CORREO_MAXIMO (+5 more)

### Community 365 - "portal_cliente_contrato.rs"
Cohesion: 0.21
Nodes (11): CON_CLAVE, CON_CLAVE_Y_VERSION, contrato(), ERRORES_DE_ESCRITURA, ERRORES_DE_LECTURA, Escritura, ESCRITURAS, Lectura (+3 more)

### Community 366 - "portal-catalogos.spec.ts"
Cohesion: 0.17
Nodes (8): CADENA_LARGA, CATALOGOS, CONTACTO, instalarPortal(), OPERADOR, PeticionRegistrada, responder(), UNIDAD

### Community 367 - "domain/corte.rs"
Cohesion: 0.07
Nodes (28): APERTURA_DESDE_T, APLICAR_DESDE_F, conciliar(), cotejar_inventario(), CotejoInventario, decidir(), DECISION_DESDE_F, DECISION_DESDE_T (+20 more)

### Community 368 - "routes/gps.rs"
Cohesion: 0.15
Nodes (12): mapear_error(), registrar(), ResultadoIngesta, Aceptado, CABECERA_DEL_SECRETO, cuerpo_invalido(), exigir_json(), MAX_BYTES_CUERPO (+4 more)

### Community 369 - "Rechazo"
Cohesion: 0.11
Nodes (17): Rechazo, Clerk, ControlNoCoincide, ControlSinVinculo, CorreoConCuenta, CorreoDeOtraFicha, CorreoDistinto, CorreoSinVerificar (+9 more)

### Community 370 - "columnas.rs"
Cohesion: 0.13
Nodes (28): Coincidencia, coincidencia(), Exacta, Parcial, Columna, columnas(), completo(), contiene_palabras() (+20 more)

### Community 371 - "verificacion.rs"
Cohesion: 0.13
Nodes (23): Omitidas, ColumnaPlan, PadreConNulo, TablaPlan, expr_maria(), expr_pg(), Falla, Ambas (+15 more)

### Community 372 - "importaciones_paridad.rs"
Cohesion: 0.17
Nodes (22): comparar(), contrato_cli(), DESTINOS, encender_escritura(), enviar_json(), enviar_multipart(), filas_del_libro(), foto_de_escritura() (+14 more)

### Community 373 - "Implementación de pantalla-inicio"
Cohesion: 0.25
Nodes (8): Archivos creados, Archivos modificados, Decisiones de diseño, Evidencia visual, Implementación de pantalla-inicio, Notas para el reviewer, Requisitos cubiertos, Verificación de la entrega

### Community 374 - "routes/ubicaciones.rs"
Cohesion: 0.16
Nodes (11): actualizar(), listar(), MAXIMO_DEL_CUERPO, metodo_no_permitido_coleccion(), metodo_no_permitido_recurso(), METODOS_COLECCION, METODOS_RECURSO, PeticionActualizarUbicacion (+3 more)

### Community 375 - "portal_cliente_aislamiento.rs"
Cohesion: 0.15
Nodes (11): BAJIO, NORTE, como_editor(), huella_del_norte(), r47_cada_lectura_con_todos_solo_da_lo_de_sus_clientes(), r47_sin_filtro_no_escribe_catalogos_de_otro_cliente(), r47_sin_filtro_no_lee_ni_cuenta_nada_de_otro_cliente(), r47_sin_filtro_no_programa_viajes_de_otro_cliente() (+3 more)

### Community 377 - "importaciones_archivo.rs"
Cohesion: 0.16
Nodes (27): celda(), coordenada(), hoja(), hoja_numerada(), usar_el_lector(), bueno(), ENCABEZADOS, fila_buena() (+19 more)

### Community 378 - "reglas_rutas.rs"
Cohesion: 0.26
Nodes (12): ahora(), AHORA, encender(), enviar(), r10_r9_alertas_y_acciones_solo_monitoreo(), r11_r16_resumen_y_filtro_en_riesgo(), r1_solo_admin_lista_las_reglas_con_su_umbral(), r2_editar_regla_valida_guarda_y_deja_su_evento() (+4 more)

### Community 379 - "importaciones_guardas.rs"
Cohesion: 0.17
Nodes (21): carrera(), Caso, caso_de(), CLAVE_FASE, cuerpo_invalido(), cuerpo_valido(), ENCABEZADOS_DEL_LIBRO, enviar() (+13 more)

### Community 380 - "Muestra.tsx"
Cohesion: 0.10
Nodes (25): DESTINOS_DE_MUESTRA, BOTONES, CLIENTE_LARGO, Fila(), Muestra(), Seccion(), BOTONES, ESTADOS (+17 more)

### Community 381 - "lectura_comun.rs"
Cohesion: 0.16
Nodes (30): pool_sin_base(), assert_error(), assert_sin_detalles(), casos_comunes(), casos_por_ruta(), DETALLES_DE_LA_BASE, formato_bandera(), formato_fechas() (+22 more)

### Community 382 - "grabar-fixtures.test.mjs"
Cohesion: 0.13
Nodes (15): comprobarSumas(), grabarEscritura(), marcarCapturadoHoy(), normalizarCapturadoHoy(), normalizarEtiquetaOculta(), normalizarHoraGps(), anonimo, casoAlta (+7 more)

### Community 383 - "domain/mensajes.rs"
Cohesion: 0.12
Nodes (16): avisar_operador(), leer(), AVISO_MAXIMO, EN_LA_CONSULTA, enlace_de_whatsapp(), LIMITE_MAXIMO, LIMITE_POR_OMISION, MENSAJE_MAXIMO (+8 more)

### Community 384 - "informes_huecos.rs"
Cohesion: 0.19
Nodes (20): como(), enviar(), enviar_json(), fecha_de_prueba(), fila_interna(), fila_visible(), informe_de_muchas_filas(), interno() (+12 more)

### Community 385 - "verificar-solicitudes.mjs"
Cohesion: 0.38
Nodes (10): boton(), entrar(), escrituras, esperadas, fallos, permitir(), respuestaDe(), salir() (+2 more)

### Community 386 - "ver_publico.rs"
Cohesion: 0.22
Nodes (18): armar(), dias_desde_epoch(), fila(), horario(), HorariosPublicos, lleva_mapa(), r12_el_mapa_se_busca_solo_con_permiso_y_en_curso(), r12_el_permiso_del_mapa_no_cambia_al_armar_la_vista() (+10 more)

### Community 387 - "informes_archivos.rs"
Cohesion: 0.26
Nodes (16): EDITOR, guardar_ejecutivo(), MONITORISTA, pedir_bytes(), r22_estado_invalido_al_guardar_es_400_no_500(), r26_nombre_de_archivo_con_tipo_y_fechas_sin_id(), r26_pdf_completo_sin_parciales(), r26_pdf_con_sustituciones_avisa_al_final_y_sin_ellas_no() (+8 more)

### Community 388 - "domain/gps.rs"
Cohesion: 0.14
Nodes (17): AHORA, ANTIGUEDAD_PERMITIDA_SEG, crudo(), dias_desde_civil(), ErrorReporteGps, Identificador, Instante, Latitud (+9 more)

### Community 389 - "MisSolicitudes.tsx"
Cohesion: 0.14
Nodes (23): CAMPOS_FECHA, combinar(), DespachoSolicitable, ESTADOS, etiquetaDe(), ETIQUETAS, FechaYHora, legible() (+15 more)

### Community 390 - "DestinoDeImportacion"
Cohesion: 0.10
Nodes (21): DestinoDeImportacion, CitaCarga, DescargaProgramada, Destino, FechaFin, FechaInicio, Folio, IdEquipos (+13 more)

### Community 391 - "importador_esquema.rs"
Cohesion: 0.15
Nodes (23): TipoAviso, ColumnaAusente, ColumnaAusenteObligatoria, ColumnaDesconocida, ForaneaAjena, TablaAusente, TablaDesconocida, TablaExcluida (+15 more)

### Community 392 - "monitoreo_papelera.rs"
Cohesion: 0.36
Nodes (20): borrar(), detalle(), enviar(), fila(), LISTA, MOTIVO, ok(), preparar() (+12 more)

### Community 393 - "excel/lectura.rs"
Cohesion: 0.14
Nodes (21): buscar(), CeldasDeFila, convertir(), encabezados(), Inspeccion, inspeccionar(), leer(), Libro (+13 more)

### Community 394 - "enlaces_limite.rs"
Cohesion: 0.30
Nodes (14): app_con_limite(), ip(), pedir(), pedir_con_xff(), pedir_token(), r9_a_las_121_peticiones_responde_429_con_retry_after(), r9_dos_cabeceras_xff_cuentan_una_sola_direccion(), r9_ipv6_misma_64_comparte_el_limite() (+6 more)

### Community 395 - "comprobar"
Cohesion: 0.31
Nodes (20): BANDEJA, comprobar(), CREAR, despacho(), enviar(), preparar(), PROPIAS, propuesta() (+12 more)

### Community 396 - "importaciones_rls.rs"
Cohesion: 0.29
Nodes (10): ADMIN_OTRO, como(), enviar_json(), instalar_fallo_auditoria(), r4_escrituras_directas_prohibidas_para_tracker_app(), r4_rls_sola_aisla_plantillas_lotes_diagnosticos_e_informes_por_rol_cliente_y_autor(), r5_rollback_si_falla_auditoria_en_plantilla_informe_retiro_y_recibo(), sembrar_informe_nativo() (+2 more)

### Community 397 - "gps_equipos.rs"
Cohesion: 0.37
Nodes (16): desvincular(), equipos(), Evento, eventos(), exigir(), gps(), r2_dos_operadores_a_la_vez_dejan_el_equipo_en_una_sola_unidad(), r2_el_evento_de_un_equipo_solo_lo_ve_monitoreo_y_nadie_lo_inventa() (+8 more)

### Community 398 - "informes_heredados.rs"
Cohesion: 0.35
Nodes (12): entero(), Fechas, fechas_de(), fila_desde(), FilaHeredada, incidencias_de(), interpretar(), MAXIMO_COPIA (+4 more)

### Community 399 - "hijo.rs"
Cohesion: 0.18
Nodes (7): MAXIMO_DE_BYTES, CODIGO_SIN_PLAZO, ejecutar(), leer(), MARGEN_DE_TIEMPO, MODO, Medidor<'_, R>

### Community 400 - "catalogos/mod.rs"
Cohesion: 0.06
Nodes (35): abrir(), Cambio, Diferencias, Envio, exigir_una(), r7_sin_cambios_no_hay_evento(), r7_un_evento_dice_que_cambiaron_telefonos_y_correos_sin_su_valor(), repetido() (+27 more)

### Community 401 - "routes/solicitudes.rs"
Cohesion: 0.20
Nodes (13): AplicacionEdicion, aplicar(), crear(), DecisionEdicion, Editor, guardar(), listar(), ProgramaSolicitado (+5 more)

### Community 402 - "convivencia_escritura.rs"
Cohesion: 0.28
Nodes (9): escribir(), marcar(), MARCAS, NEUTRO, pedir(), preparar(), r12_sesion_rol_fase_json_y_relectura_antes_de_escribir(), r12_todas_las_escrituras_de_openapi_rechazan_sin_tocar_filas() (+1 more)

### Community 403 - "Inventario"
Cohesion: 0.14
Nodes (19): Detalle, FilaArchivo, FilaIndice, FilaIntegracion, FilaLiteral, Inventario, Marca, marcas() (+11 more)

### Community 404 - "gps/mod.rs"
Cohesion: 0.09
Nodes (15): ModoProveedorGps, Apagado, Falso, Http, ReporteGps, ConfigGpsRuntime, MAX_FALLOS_POR_MINUTO, MAX_INTENTOS_POR_MINUTO (+7 more)

### Community 405 - "verificar-incidencias.mjs"
Cohesion: 0.33
Nodes (12): boton(), entrar(), escrituras, fallos, guardar(), hoyEnCdmx(), leerDetalle(), marca (+4 more)

### Community 406 - "correr_bien"
Cohesion: 0.26
Nodes (19): ResumenTabla, correr_bien(), base_antigua(), foto_pg(), hora_origen(), ids(), igual_al_origen(), movimientos() (+11 more)

### Community 407 - "lectura_openapi.rs"
Cohesion: 0.28
Nodes (10): contrato_cli(), r15_administracion_publica_cada_mutacion_con_su_cabecera_y_sus_errores(), r1_r8_el_enlace_publica_sus_cinco_rutas_y_solo_la_publica_va_sin_sesion(), r26_cli_sin_entorno_y_http_con_sesion_entregan_el_mismo_documento(), r26_e3_campos_de_incidencia_omitidos_para_clientes_y_nulos_para_monitoreo(), r26_openapi_31_con_operaciones_unicas_sesion_parametros_y_errores(), r27_el_contrato_de_la_web_esta_al_dia(), r2_el_receptor_de_gps_pide_su_secreto_y_ninguna_operacion_se_repite() (+2 more)

### Community 408 - "Usuario"
Cohesion: 0.04
Nodes (69): asignar_clientes(), crear_cliente(), crear_cliente_usuario(), crear_usuario(), editar_cliente(), editar_usuario(), listar_clientes(), listar_usuarios() (+61 more)

### Community 409 - "reglas_aislamiento.rs"
Cohesion: 0.47
Nodes (10): AHORA, como(), contar_como(), preparar(), r26_avisar_cliente_solo_desde_monitoreo_y_solo_pendiente(), r26_el_servicio_sin_sesion_no_escribe_directo(), r26_sin_usuario_no_se_ve_ninguna_fila(), r26_solo_admin_efectivo_escribe_reglas() (+2 more)

### Community 410 - "Checkpoints"
Cohesion: 0.17
Nodes (12): C10 — Formato, C11 — Producto y diseño propios, C2 — Estado coherente, C3 — Arquitectura, C4 — TDD, C5 — Trazabilidad, C6 — Spec aprobada, C7 — Sin código huérfano (+4 more)

### Community 411 - "eta.rs"
Cohesion: 0.20
Nodes (15): AHORA, calcular_eta(), EntradaEta, es_finito_no_negativo(), FACTOR_SINUOSIDAD, r4_borde_antiguedad_exactamente_30_minutos_y_mas_de_30(), r4_borde_detenido_exactamente_2_kmh(), r4_borde_exactamente_10_kmh_usa_velocidad_operativa_60() (+7 more)

### Community 412 - "Tareas — [[migracion-notificaciones]]"
Cohesion: 0.12
Nodes (16): R10 — Autorización por rol (monitoreo 200, cliente 403 `sin_permiso`, sin sesión 401, sin 2FA 403), R11 — Permisos y políticas RLS de escritura en `notificacion_lecturas`, R12 — Paridad con las fotografías PHP de `planificaciones.php`, R13 — Campana con badge en la barra superior de monitoreo (oculta para clientes), R14 — Panel desplegable de planificaciones y sus estados (incluyendo solo lectura), R15 — Navegación a `/despacho` con filtros al hacer clic en una notificación, R16 — Refresco periódico (30 s), toast discreto y avisos de escritorio opcionales, R1 — Detección periódica de viajes nuevos en lotes por cliente, creador y día (+8 more)

### Community 414 - "monitoreo_paridad.rs"
Cohesion: 0.20
Nodes (20): BANDEJA, CONTAR, diferencia(), fecha(), fila_bandeja(), fila_propia(), foto(), leer() (+12 more)

### Community 415 - "LimitePublico"
Cohesion: 0.19
Nodes (11): Clave, clave_de(), V4, V6, Decision, Denegado, Permitido, Estado (+3 more)

### Community 416 - "Lugar"
Cohesion: 0.40
Nodes (5): Lugar, Celda, Datos, Fila, Fuera

### Community 417 - "Trazabilidad — [[migracion-escritura-monitoreo]]"
Cohesion: 0.27
Nodes (15): ALTA, COLA, DETALLE, guardar(), preparar(), r17_importar_dos_veces_sin_materializar_ni_inventar_historial(), r18_alta_valida_fecha_autor_y_tramo_abierto_sin_duplicar(), r18_un_tramo_heredado_abierto_no_admite_altas_si_cerro_el_viaje() (+7 more)

### Community 418 - "importador_conversion.rs"
Cohesion: 0.13
Nodes (15): TipoDestino, Booleano, Decimal, Entero, Fecha, Instante, Texto, BASE_MINIMA (+7 more)

### Community 419 - "cli/reversa.rs"
Cohesion: 0.20
Nodes (14): correr(), leer_argumentos(), leer_opciones(), leer_paquete(), Orden, Aplicar, Exportar, Inspeccionar (+6 more)

### Community 423 - "domain/mod.rs"
Cohesion: 0.16
Nodes (9): LIMITE_MAXIMO, LIMITE_POR_OMISION, PAGINA_MAXIMA, Aviso, Atraso, Recuperada, r21_atraso_inicial_recordatorio_recuperacion_y_corte(), UMBRAL_ATRASO (+1 more)

### Community 424 - "montarConFallo"
Cohesion: 0.25
Nodes (5): lote(), montarConFallo(), montarConMarcaPendiente(), json(), respuesta()

### Community 425 - "mapa_ubicaciones.rs"
Cohesion: 0.32
Nodes (9): insertar_ubicacion(), patch_json(), r6_get_ubicaciones_no_verificadas_primero_con_no_store(), r6_los_rechazos_de_los_extractores_son_json_del_proyecto(), r6_patch_ubicaciones_actualiza_y_registra_evento_en_misma_tx(), r6_patch_ubicaciones_funciona_durante_convivencia(), r6_perder_el_rol_a_media_peticion_da_403(), r6_solo_monitoreo_401_403_mfa_403_clientes_y_perdida_de_rol_y_405() (+1 more)

### Community 426 - "sistema-de-diseno v2: prototipo nuevo y shadcn/ui (2026-12-15)"
Cohesion: 0.20
Nodes (9): Base de shadcn: Base UI, Cambio en una prueba de `migracion-auth-roles`, Decisiones de negocio o de alcance que no tomé, Decisiones técnicas que van más allá de la lista del encargo, Para que el leader actualice `docs/conventions.md` (l. 64), Qué cambió en cada documento, R-ids, sistema-de-diseno v2: prototipo nuevo y shadcn/ui (2026-12-15) (+1 more)

### Community 427 - "seguimiento-integracion.spec.ts"
Cohesion: 0.19
Nodes (8): centroDe(), centroDelMarcadorEnLaCoordenada(), cuerpoMapa(), ESTILO_MINIMO, instalarMapa(), mercX(), mercY(), SEGUIMIENTO_VIVO

### Community 428 - "csp.spec.ts"
Cohesion: 0.18
Nodes (3): RFC-3339, ViolacionCsp, Window

### Community 429 - "cabeceras.rs"
Cohesion: 0.20
Nodes (3): aplicar(), comprimible(), CSP_DEL_WORKER

### Community 430 - "Libro"
Cohesion: 0.24
Nodes (3): crc32(), escapar(), Libro

### Community 431 - "proceso.rs"
Cohesion: 0.16
Nodes (9): conversar(), filas(), interno(), leer(), Limites, .COMUNES, MAXIMO_DE_RESPUESTA, PROGRAMA (+1 more)

### Community 432 - "Modo"
Cohesion: 0.18
Nodes (9): main(), medir(), uso(), Modo, Completo, Incremental, correr(), filas() (+1 more)

### Community 433 - "apiFalsa"
Cohesion: 0.40
Nodes (4): apiFalsa(), handler(), listaDe(), mensaje()

### Community 434 - "db/monitoreo.rs"
Cohesion: 0.22
Nodes (13): Captura, capturar(), estado_tramo(), estado_viaje(), gps(), marcar_cierre(), reales(), reapertura() (+5 more)

### Community 435 - "ErrorAsignar"
Cohesion: 0.33
Nodes (6): ErrorAsignar, Base, Inactivo, NoExiste, SinClientes, UltimoAdmin

### Community 436 - "grisesDelEstiloMapa.ts"
Cohesion: 0.44
Nodes (7): aGrisRgb(), alfaAHex(), desaturarValor(), grisesDeCapas(), hexDe(), PROPIEDADES_POR_TIPO, valorAGris()

### Community 437 - "Api"
Cohesion: 0.12
Nodes (5): es_valor(), Id, id(), Api, Respuesta

### Community 438 - "horarios.rs"
Cohesion: 0.13
Nodes (29): civil_desde_dias(), DESFASE_CDMX, dias_completos_cubre_del_inicio_al_fin_del_dia_local(), dias_desde_civil(), fechas_del_viaje_se_expresan_en_hora_de_cdmx(), hora_cdmx(), instante(), MotivoConflicto (+21 more)

### Community 439 - "Implementación de sistema-de-diseno"
Cohesion: 0.40
Nodes (5): Cambios, Hallazgos resueltos y notas para revisión, Implementación de sistema-de-diseno, Verificación de entrega, Verificación visual y de teclado

### Community 440 - "ErrorReversa"
Cohesion: 0.27
Nodes (11): aplicar_en_maria(), columnas_de(), ErrorReversa, Base, DestinoDistinto, HuellaNoCuadra, ReciboDeOtroPaquete, primaria_de() (+3 more)

### Community 441 - "openapi.rs"
Cohesion: 0.07
Nodes (9): ApiDoc, documento(), documento_en_json(), SEGURIDAD, SEGURIDAD_GPS, SesionDeClerk, SIN_SESION, r1_r2_r3_r4_contrato_de_lectura() (+1 more)

### Community 442 - "fechas.rs"
Cohesion: 0.53
Nodes (4): dias_del_mes(), es_bisiesto(), r2_acepta_solo_dias_que_existen_en_aaaa_mm_dd(), r2_las_fechas_se_ordenan_por_dia()

### Community 443 - "archivos.rs"
Cohesion: 0.22
Nodes (13): encabezados(), fecha_de_archivo(), hora_texto(), modelo_archivo(), modelo_de_guardado(), texto_fecha(), DetalleGuardado, fila_heredada_a_guardada() (+5 more)

### Community 444 - "normalizar"
Cohesion: 0.21
Nodes (12): Archivos creados, TDD: las dos desviaciones declaradas, canonico(), carpeta(), comparar(), enRuta(), jsonDe(), normalizar() (+4 more)

### Community 445 - "reglas_evaluacion.rs"
Cohesion: 0.47
Nodes (11): ahora(), AHORA, contar(), encender(), preparar(), r4_dos_pasadas_simultaneas_no_duplican(), r4_sin_el_lock_la_pasada_omite_sin_error(), r5_un_disparo_crea_alerta_accion_y_evento_y_no_duplica() (+3 more)

### Community 446 - "Requisitos — [[migracion-inventario-legacy]]"
Cohesion: 0.15
Nodes (11): Aprobación, Completitud del inventario, Contenido de cada endpoint, Entregables sin requisito EARS (los revisa el reviewer), Fotografías, Fuera de alcance, Marcas, Preguntas para el humano (+3 more)

### Community 447 - "corte/reversa.rs"
Cohesion: 0.39
Nodes (8): AnexoReversa, BajaReversa, exportar(), huella_de(), inspeccionar(), OperacionReversa, PaqueteReversa, texto_clave()

### Community 448 - "aplicar"
Cohesion: 0.29
Nodes (8): aplicar(), ResumenAplicacion, cambiar_estado(), Captura, capturas(), crear_ventana(), guardar_recibo(), recibo()

### Community 449 - "review: migracion-convivencia-lectura"
Cohesion: 0.17
Nodes (12): C10 — Formato, C11 — Producto, diseño e interacción, C1 y C2 — Arnés y estado, C3 — Arquitectura, C4 y C5 — Pruebas y trazabilidad, C6 y C7 — Especificación y sustituciones, C8 — Seguridad, C9 — Stack y dependencias (+4 more)

### Community 450 - "retencion.rs"
Cohesion: 0.25
Nodes (5): lanzar(), LLAVE_ADVISORY, LOTE_POR_DEFECTO, pasada(), purgar_lotes()

### Community 451 - "convertir"
Cohesion: 0.25
Nodes (8): convertir(), enlazar(), pares_destino(), ValorMaria, Entero, Nulo, Real, Texto

### Community 452 - "EtapaVentana"
Cohesion: 0.22
Nodes (8): EtapaVentana, Apertura, ContingenciaAplicar, ContingenciaDecidir, ContingenciaRecuperar, ContingenciaSimular, Decision, Observacion

### Community 453 - "Problema"
Cohesion: 0.20
Nodes (9): Problema, CaracterNul, DecimalFueraDeRango, EnteroFueraDeRango, EnumInvalido, FechaInvalida, JsonInvalido, NuloEnColumnaObligatoria (+1 more)

### Community 454 - "Verification — Cómo demostrar que una feature funciona"
Cohesion: 0.20
Nodes (10): Disciplina TDD, Ensayo y verificación de la convivencia, Feature 1 — migracion-preparacion, Lectura con usuarios locales, Notas para el implementer, Paridad con PHP, Qué ejecutar en cada momento, Verificaciones propias de este proyecto (+2 more)

### Community 455 - "db/seguimiento_publico.rs"
Cohesion: 0.36
Nodes (3): FilaMapaPublico, mapa_por_huella(), transaccion()

### Community 456 - "TipoDeParada"
Cohesion: 0.25
Nodes (8): TipoDeParada, Destino, Origen, Parada, TipoDeParadaDelMapa, Destino, Origen, Parada

### Community 457 - "Regla"
Cohesion: 0.25
Nodes (6): Regla, BooleanoDistintoDe0Y1, EspaciosFinales, FechaInvalidaANulo, HuerfanaANulo, HuerfanaOmitida

### Community 458 - "scripts"
Cohesion: 0.25
Nodes (8): scripts, build, dev, generar:api, lint, test, test:e2e, typecheck

### Community 459 - "Revisión 2"
Cohesion: 0.29
Nodes (7): `bdff21c` no cambia comportamiento sin prueba, Checklists tras la revisión 2, Corrección 1 (R10 a cualquier profundidad): resuelta, Observaciones de la revisión 1 (estado), Observación 8: no bloquea, Revisión 2, Verificación independiente

### Community 460 - "corte_captura.rs"
Cohesion: 0.73
Nodes (4): cliente(), r31_sin_ventana_no_captura_y_con_ventana_captura_la_secuencia(), r31_toda_tabla_mutable_esta_clasificada(), ventana_activa()

### Community 461 - "RolEfectivo"
Cohesion: 0.40
Nodes (5): RolEfectivo, Admin, ClienteEditor, ClienteLector, Monitorista

### Community 462 - "corte_reversa.rs"
Cohesion: 0.80
Nodes (3): escribir_nativo(), r32_r34_simular_aplicar_dos_veces_y_verificar(), url_root()

### Community 463 - "Por requisito: prueba, rojo y commit"
Cohesion: 0.40
Nodes (5): Base, roles y RLS (`api/tests/auth_rls.rs`, `api/tests/accesos_cli.rs`), Extractor, guardas y `/auth/yo` (`api/tests/auth_usuario.rs`), Por requisito: prueba, rojo y commit, Token de Clerk (`api/tests/auth_token.rs`), `tracker-api clerk` (`api/tests/clerk_cli.rs`)

### Community 465 - "Corrida real contra producción (aislada)"
Cohesion: 0.50
Nodes (4): Corrida real contra producción (aislada), Cómo se pasaron las URL, Montaje, Resultados

## Knowledge Gaps
- **608 isolated node(s):** `HuellaNoCuadra`, `DestinoDistinto`, `ReciboDeOtroPaquete`, `Nulo`, `Inspeccionar` (+603 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 4814 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **48 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Trazabilidad — [[migracion-escritura-monitoreo]]` connect `Trazabilidad — [[migracion-escritura-monitoreo]]` to `corregir_programacion.rs`, `verificar-solicitudes.mjs`, `EDITOR_BAJIO`, `escenario`, `transaccion_de_usuario`, `monitoreo_papelera.rs`, `monitoreo_escritura.rs`, `casos/monitoreo.rs`, `comprobar`, `confirmar_escritura`, `columnas_maria`, `convivencia_escritura.rs`, `identidad.ts`, `verificar-incidencias.mjs`, `horarios.rs`, `lectura_openapi.rs`, `monitoreo_paridad.rs`, `src/alertas.rs`?**
  _High betweenness centrality (0.174) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `AppState` (e.g. with `ConfigGpsRuntime` and `CanalEventos`) actually correct?**
  _`AppState` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `HuellaNoCuadra`, `DestinoDistinto`, `ReciboDeOtroPaquete` to the rest of the system?**
  _608 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `esquema_paridad.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06811263318112633 - nodes in this community are weakly interconnected._
- **Why does `Decisiones técnicas` connect `Decisiones técnicas` to `vitest`, `comun/clerk.rs`?**
  _High betweenness centrality (0.102) - this node is a cross-community bridge._
- **Are the 150 inferred relationships involving `escenario()` (e.g. with `encendida()` and `r18_la_sincronizacion_heredada_no_ve_las_fichas_nativas()`) actually correct?**
  _`escenario()` has 150 INFERRED edges - model-reasoned connections that need verification._
- **Should `project-maps` be split into smaller, more focused modules?**
  _Cohesion score 0.13658536585365855 - nodes in this community are weakly interconnected._