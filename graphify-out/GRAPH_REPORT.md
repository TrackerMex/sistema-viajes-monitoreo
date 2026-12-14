# Graph Report - bitacora y planificador  (2026-12-14)

## Corpus Check
- 277 files · ~270,578 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 7, .toml 5, .example 1)

## Summary
- 1401 nodes · 3218 edges · 66 communities (44 shown, 22 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 226 edges (avg confidence: 0.83)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `9fc5e668`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- esquema_paridad.rs
- tests/salud.rs
- init.sh script
- db
- calidad.rs
- with
- AppError
- tests/config.rs
- web/package.json
- compilerOptions
- src/config.rs
- main.tsx
- routeTree.gen.ts
- package.json
- vitest
- scripts
- .oxfmtrc.json
- aplicar-migraciones.sh
- migraciones-al-dia.sh
- pnpm-workspace.yaml
- tracker-api
- updates
- importador_conversion.rs
- environment
- verificacion.rs
- importador_cli.rs
- importador/mod.rs
- BaseMaria
- reporte.rs
- importador_verificacion.rs
- correr_bien
- plan.rs
- destino.rs
- importador_modos.rs
- filas
- legacy_inventario.rs
- Codigo
- environment
- grabar-fixtures.mjs
- legacy_grabacion.rs
- inventario.rs
- legacy.rs
- legacy_fotografias.rs
- Inventario
- origen.rs
- comprobar_base.rs
- main.rs
- medir_importador.rs
- entorno_dev.rs
- AppState
- ligar_cursor

## God Nodes (most connected - your core abstractions)
1. `correr_bien()` - 48 edges
2. `Reporte` - 39 edges
3. `Inventario` - 34 edges
4. `BaseMaria` - 34 edges
5. `leer()` - 26 edges
6. `ejecutar()` - 25 edges
7. `correr()` - 25 edges
8. `Modo` - 24 edges
9. `filas()` - 21 edges
10. `TablaPlan` - 20 edges

## Surprising Connections (you probably didn't know these)
- `marcas_de()` --references--> `FilaIndice`  [INFERRED]
  api/tests/legacy_inventario.rs → api/tests/comun/inventario.rs
- `problemas_fotografias()` --references--> `FilaIndice`  [INFERRED]
  api/tests/legacy_inventario.rs → api/tests/comun/inventario.rs
- `r24_el_escenario_con_la_fecha_ancla_se_importa_completo()` --calls--> `filas()`  [INFERRED]
  api/tests/legacy_fotografias.rs → api/tests/comun/inventario.rs
- `json_de_paridad()` --calls--> `recorrer()`  [INFERRED]
  api/tests/legacy_fotografias.rs → api/tests/comun/legacy.rs
- `opciones_admin()` --calls--> `variable()`  [INFERRED]
  api/tests/comun/maria.rs → api/tests/comun/mod.rs

## Import Cycles
- 2-file cycle: `api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/mod.rs`
- 2-file cycle: `api/src/importador/mod.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs`
- 2-file cycle: `api/src/importador/destino.rs -> api/src/importador/mod.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/destino.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/destino.rs -> api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs`
- 4-file cycle: `api/src/importador/destino.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/destino.rs`

## Communities (66 total, 22 thin omitted)

### Community 0 - "esquema_paridad.rs"
Cohesion: 0.08
Nodes (58): ColumnaMaria, ColumnaPg, columnas_maria(), columnas_pg(), es_de_infraestructura(), FilaColumnaPg, foraneas_maria(), foraneas_pg() (+50 more)

### Community 2 - "tests/salud.rs"
Cohesion: 0.13
Nodes (11): CUERPO_503, pedir_salud(), pool_hacia_puerto_cerrado(), pool_hacia_servidor_mudo(), Proceso, r10_salud_responde_503_si_postgres_no_contesta_en_2_segundos(), r10_salud_responde_503_sin_detalles_si_postgres_rechaza_la_conexion(), r9_el_binario_sirve_la_salud_en_api_addr() (+3 more)

### Community 3 - "init.sh script"
Cohesion: 0.06
Nodes (32): concurrency, cancel-in-progress, group, defaults, run, env, CARGO_AUDIT_VERSION, CARGO_DENY_VERSION (+24 more)

### Community 4 - "db"
Cohesion: 0.07
Nodes (34): build, environment, healthcheck, image, ports, post_start, volumes, MARIADB_DATABASE (+26 more)

### Community 5 - "calidad.rs"
Cohesion: 0.12
Nodes (41): AuditoresFalsos, AUDITORIA_DE_INIT_SH, ci_cargo_deny_bloquea_si_encuentra_algo(), ci_cargo_deny_revisa_api_con_su_deny_toml_y_version_fijada(), ci_gitleaks_bloquea_si_encuentra_un_secreto(), ci_gitleaks_fija_la_version_y_el_sha256_sin_la_accion_de_pago(), ci_gitleaks_no_ejecuta_un_binario_con_otro_sha256(), ci_gitleaks_revisa_todo_el_historial_con_el_binario_verificado() (+33 more)

### Community 6 - "with"
Cohesion: 0.08
Nodes (28): if, name, runs-on, steps, timeout-minutes, AUDIT_LEVEL, if, name (+20 more)

### Community 7 - "AppError"
Cohesion: 0.20
Nodes (6): AppError, BaseNoDisponible, Cuerpo, Detalle, Salud, salud()

### Community 8 - "tests/config.rs"
Cohesion: 0.27
Nodes (8): arrancar_con(), entorno(), r11_config_api_addr_invalida_nombra_la_variable(), r11_config_completa_usa_127_0_0_1_8080_si_no_hay_api_addr(), r11_config_sin_database_url_devuelve_el_error_con_el_nombre(), r11_database_url_que_no_es_de_postgres_falla_y_nombra_la_variable(), r11_database_url_vacia_cuenta_como_faltante(), r11_sin_database_url_el_binario_termina_con_error_que_nombra_la_variable()

### Community 10 - "web/package.json"
Cohesion: 0.12
Nodes (22): oxlint, tailwindcss, @tailwindcss/vite, @tanstack/router-plugin, @types/react, @types/react-dom, typescript, vite (+14 more)

### Community 12 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, exactOptionalPropertyTypes, isolatedModules, jsx, lib, module, moduleResolution, noEmit (+11 more)

### Community 13 - "src/config.rs"
Cohesion: 0.15
Nodes (11): clave_de_url(), conexion_mariadb(), conexion_postgres(), Config, ConfigImportador, decodificar_porcentajes(), DIRECCION_POR_DEFECTO, ErrorConfig (+3 more)

### Community 15 - "main.tsx"
Cohesion: 0.14
Nodes (15): react, react-dom, @tanstack/react-query, @tanstack/react-router, dependencies, react@19.3.1, react-dom@19.3.1, @tanstack/react-query@5.108.7 (+7 more)

### Community 16 - "routeTree.gen.ts"
Cohesion: 0.15
Nodes (12): Route, ContextoDeRutas, Route, FileRoutesByFullPath, FileRoutesById, FileRoutesByTo, FileRouteTypes, IndexRoute (+4 more)

### Community 17 - "package.json"
Cohesion: 0.22
Nodes (9): description, devDependencies, oxfmt@0.82.0, engines, node, name, packageManager, private (+1 more)

### Community 19 - "vitest"
Cohesion: 0.29
Nodes (5): vitest, vitest@5.1.2, formatearFechaHora(), formatoFechaHora, ZONA_HORARIA

### Community 20 - "scripts"
Cohesion: 0.29
Nodes (7): scripts, build, dev, lint, test, test:e2e, typecheck

### Community 33 - "updates"
Cohesion: 0.12
Nodes (16): patterns, update-types, default-days, acciones, cargo-menores, web-menores, interval, updates (+8 more)

### Community 34 - "importador_conversion.rs"
Cohesion: 0.07
Nodes (41): convertir(), convertir_texto(), decimal_cabe(), DESFASE_ORIGEN, dias_del_mes(), entre(), fecha_invalida(), fecha_valida() (+33 more)

### Community 35 - "environment"
Cohesion: 0.07
Nodes (48): build, depends_on, environment, healthcheck, image, ports, pull_policy, context (+40 more)

### Community 36 - "verificacion.rs"
Cohesion: 0.14
Nodes (20): ColumnaPlan, PadreConNulo, TablaPlan, expr_maria(), expr_pg(), Falla, Ambas, Destino (+12 more)

### Community 37 - "importador_cli.rs"
Cohesion: 0.18
Nodes (25): CLAVE_BLOQUEO, binario(), todo(), url(), url_postgres_de(), CLAVE_MARCADA, falla_por_variable(), LIMITE (+17 more)

### Community 38 - "importador/mod.rs"
Cohesion: 0.14
Nodes (29): registrar_corrida(), ajustar_identidades(), Base, Destino, Origen, buscar_duplicados(), buscar_huerfanas(), cargar_paso() (+21 more)

### Community 39 - "BaseMaria"
Cohesion: 0.09
Nodes (18): BaseMaria, CON_ESCENARIO, CON_SEED, CONTADOR, ESCENARIO, ESQUEMA, FECHA_ANCLA, opciones_admin() (+10 more)

### Community 40 - "reporte.rs"
Cohesion: 0.07
Nodes (26): Regla, BooleanoDistintoDe0Y1, EspaciosFinales, FechaInvalidaANulo, HuerfanaANulo, ahora_rfc3339(), AvisoEsquema, Clave (+18 more)

### Community 41 - "importador_verificacion.rs"
Cohesion: 0.20
Nodes (22): Modo, Completo, Incremental, Huella, correr(), identidades(), mover_identidades(), opciones() (+14 more)

### Community 42 - "correr_bien"
Cohesion: 0.19
Nodes (20): caso(), casos(), clientes_pg(), conteos(), CORREGIBLES, duplicadas(), fechas_maria(), fechas_pg() (+12 more)

### Community 43 - "plan.rs"
Cohesion: 0.11
Nodes (24): COLUMNA_SONDEO, CON_BORRADO_FISICO, es_excluida(), esta_en_catalogo(), Estrategia, estrategia(), PorUpdatedAt, Recarga (+16 more)

### Community 44 - "destino.rs"
Cohesion: 0.26
Nodes (18): ajustar_identidad(), borrar_ausentes(), contar(), copiar_de_paso(), duplicados(), ident(), insertar_lote(), leer_esquema() (+10 more)

### Community 45 - "importador_modos.rs"
Cohesion: 0.26
Nodes (18): ResumenTabla, correr_bien(), base_antigua(), foto_pg(), hora_origen(), ids(), igual_al_origen(), movimientos() (+10 more)

### Community 46 - "filas"
Cohesion: 0.38
Nodes (13): filas(), avisos(), foto(), r4_basta_una_cuenta_con_solo_select_y_el_origen_queda_igual(), r5_columna_del_origen_que_no_existe_en_postgres_termina_con_2(), r5_las_tablas_migracion_backup_se_ignoran(), r5_tabla_del_origen_fuera_del_catalogo_termina_con_2_sin_escribir(), r6_columna_not_null_sin_default_que_falta_en_el_origen_termina_con_2() (+5 more)

### Community 47 - "legacy_inventario.rs"
Cohesion: 0.09
Nodes (57): celda(), desde_texto(), leer(), raiz(), ArchivoPhp, archivos_php(), esquema(), recorrer() (+49 more)

### Community 48 - "Codigo"
Cohesion: 0.22
Nodes (6): Codigo, Confirmada, EnCurso, Error, NoCuadra, RequiereDecision

### Community 50 - "environment"
Cohesion: 0.06
Nodes (55): build, depends_on, environment, healthcheck, image, ports, pull_policy, context (+47 more)

### Community 52 - "grabar-fixtures.mjs"
Cohesion: 0.07
Nodes (45): apagar(), APPS, cambiadas(), canonico(), carpeta(), CLAVES, coincide(), comparar() (+37 more)

### Community 53 - "legacy_grabacion.rs"
Cohesion: 0.14
Nodes (25): casos_de_planificaciones(), compose_fixtures(), con_el_script(), correr(), DOCKER, DockerFalso, grabar(), huellas_de() (+17 more)

### Community 54 - "inventario.rs"
Cohesion: 0.09
Nodes (31): CAMPOS, celdas(), columnas_entre_parentesis(), detalles(), es_nombre(), es_separador(), es_valor(), escribe() (+23 more)

### Community 55 - "legacy.rs"
Cohesion: 0.12
Nodes (27): APPS, capturas(), cita_valida(), citas(), cors_abierto(), ESQUEMA, hosts(), hosts_de_webhooks() (+19 more)

### Community 56 - "legacy_fotografias.rs"
Cohesion: 0.15
Nodes (29): carpeta_de(), casos(), con_fotografias(), endpoints_de_casos(), ESCENARIO, foto(), fotografias_de(), json_de_paridad() (+21 more)

### Community 57 - "Inventario"
Cohesion: 0.16
Nodes (20): columnas_de(), Detalle, Escritura, FilaArchivo, FilaIndice, FilaIntegracion, FilaLiteral, Inventario (+12 more)

### Community 58 - "origen.rs"
Cohesion: 0.30
Nodes (9): abrir_snapshot(), ColumnaOrigen, EsquemaOrigen, huerfanas(), ident(), leer_esquema(), sql_filas(), sql_pagina() (+1 more)

### Community 59 - "comprobar_base.rs"
Cohesion: 0.22
Nodes (4): comprobar_base(), LIMITE, MIGRATOR, ping()

### Community 60 - "main.rs"
Cohesion: 0.29
Nodes (4): importar(), main(), senal_de_apagado(), servidor()

### Community 61 - "medir_importador.rs"
Cohesion: 0.31
Nodes (3): main(), medir(), uso()

### Community 62 - "entorno_dev.rs"
Cohesion: 0.28
Nodes (3): r8_mariadb_es_11_8_6_con_el_esquema_y_el_seed_de_bitacora(), r8_postgres_es_18_con_postgis_3_7_y_las_migraciones_de_db_migrations(), variable()

## Knowledge Gaps
- **53 isolated node(s):** `tracker-api`, `Borra`, `Invalida`, `CaracterNul`, `DecimalFueraDeRango` (+48 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 359 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **22 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `correr_bien()` connect `importador_modos.rs` to `importador_conversion.rs`, `importador_cli.rs`, `importador/mod.rs`, `BaseMaria`, `importador_verificacion.rs`, `correr_bien`, `filas`, `legacy_fotografias.rs`?**
  _High betweenness centrality (0.024) - this node is a cross-community bridge._
- **Are the 34 inferred relationships involving `correr_bien()` (e.g. with `r3_consulta_que_falla_a_media_corrida_revierte_todo_y_termina_con_1()` and `r8_datetime_timestamp_y_date_llegan_como_el_mismo_instante()`) actually correct?**
  _`correr_bien()` has 34 INFERRED edges - model-reasoned connections that need verification._
- **What connects `tracker-api`, `Borra`, `Invalida` to the rest of the system?**
  _53 weakly-connected nodes found - possible missing edges._
- **Should `esquema_paridad.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08186341022161918 - nodes in this community are weakly interconnected._
- **Why does `Reporte` connect `importador/mod.rs` to `verificacion.rs`, `reporte.rs`, `importador_verificacion.rs`, `plan.rs`, `destino.rs`, `importador_modos.rs`, `filas`, `Codigo`?**
  _High betweenness centrality (0.023) - this node is a cross-community bridge._
- **Should `project-maps` be split into smaller, more focused modules?**
  _Cohesion score 0.13658536585365855 - nodes in this community are weakly interconnected._
- **Why does `BaseMaria` connect `BaseMaria` to `importador_conversion.rs`, `importador_cli.rs`, `importador_verificacion.rs`, `correr_bien`, `importador_modos.rs`, `filas`, `legacy_fotografias.rs`?**
  _High betweenness centrality (0.017) - this node is a cross-community bridge._