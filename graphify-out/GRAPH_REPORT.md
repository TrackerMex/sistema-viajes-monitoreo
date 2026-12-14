# Graph Report - bitacora y planificador  (2026-12-14)

## Corpus Check
- 286 files · ~297,291 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 7, .toml 5, .example 1)

## Summary
- 1540 nodes · 3557 edges · 62 communities (41 shown, 21 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 259 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7c81bcac`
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
- produccion_volcado.rs
- importador/mod.rs
- maria.rs
- reporte.rs
- leer
- correr_bien
- plan.rs
- destino.rs
- legacy_inventario.rs
- environment
- grabar-fixtures.mjs
- legacy_grabacion.rs
- inventario.rs
- legacy.rs
- legacy_fotografias.rs
- Inventario
- origen.rs
- main.rs
- medir_importador.rs
- entorno_dev.rs
- AppState

## God Nodes (most connected - your core abstractions)
1. `correr_bien()` - 56 edges
2. `Reporte` - 49 edges
3. `BaseMaria` - 38 edges
4. `Inventario` - 34 edges
5. `TablaPlan` - 28 edges
6. `Modo` - 26 edges
7. `ejecutar()` - 25 edges
8. `leer()` - 22 edges
9. `correr()` - 21 edges
10. `Plan` - 18 edges

## Surprising Connections (you probably didn't know these)
- `r9_valores_que_no_caben_no_se_convierten_en_silencio()` --calls--> `convertir()`  [INFERRED]
  api/tests/importador_conversion.rs → api/src/importador/conversion.rs
- `medir()` --calls--> `huellas()`  [INFERRED]
  api/tests/importador_verificacion.rs → api/src/importador/verificacion.rs
- `foto_pg()` --calls--> `filas_canonicas()`  [INFERRED]
  api/tests/importador_modos.rs → api/src/importador/verificacion.rs
- `igual_al_origen()` --calls--> `filas_canonicas()`  [INFERRED]
  api/tests/importador_modos.rs → api/src/importador/verificacion.rs
- `r12_valores_que_postgres_no_guarda_terminan_con_2_y_se_listan_todos()` --calls--> `correr()`  [INFERRED]
  api/tests/importador_datos.rs → api/tests/legacy_grabacion.rs

## Import Cycles
- 2-file cycle: `api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/mod.rs`
- 2-file cycle: `api/src/importador/mod.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs`
- 2-file cycle: `api/src/importador/destino.rs -> api/src/importador/mod.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/destino.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/destino.rs -> api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs`
- 4-file cycle: `api/src/importador/destino.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/destino.rs`

## Communities (62 total, 21 thin omitted)

### Community 0 - "esquema_paridad.rs"
Cohesion: 0.05
Nodes (91): ColumnaMaria, ColumnaPg, columnas_maria(), columnas_pg(), es_de_infraestructura(), FilaColumnaPg, foraneas_maria(), foraneas_pg() (+83 more)

### Community 2 - "tests/salud.rs"
Cohesion: 0.13
Nodes (10): CUERPO_503, pedir_salud(), pool_hacia_puerto_cerrado(), pool_hacia_servidor_mudo(), Proceso, r10_salud_responde_503_si_postgres_no_contesta_en_2_segundos(), r10_salud_responde_503_sin_detalles_si_postgres_rechaza_la_conexion(), r9_el_binario_sirve_la_salud_en_api_addr() (+2 more)

### Community 3 - "init.sh script"
Cohesion: 0.06
Nodes (32): concurrency, cancel-in-progress, group, defaults, run, env, CARGO_AUDIT_VERSION, CARGO_DENY_VERSION (+24 more)

### Community 4 - "db"
Cohesion: 0.07
Nodes (34): build, environment, healthcheck, image, ports, post_start, volumes, MARIADB_DATABASE (+26 more)

### Community 5 - "calidad.rs"
Cohesion: 0.11
Nodes (41): AuditoresFalsos, AUDITORIA_DE_INIT_SH, ci_cargo_deny_bloquea_si_encuentra_algo(), ci_cargo_deny_revisa_api_con_su_deny_toml_y_version_fijada(), ci_gitleaks_bloquea_si_encuentra_un_secreto(), ci_gitleaks_fija_la_version_y_el_sha256_sin_la_accion_de_pago(), ci_gitleaks_no_ejecuta_un_binario_con_otro_sha256(), ci_gitleaks_revisa_todo_el_historial_con_el_binario_verificado() (+33 more)

### Community 6 - "with"
Cohesion: 0.08
Nodes (28): if, name, runs-on, steps, timeout-minutes, AUDIT_LEVEL, if, name (+20 more)

### Community 7 - "AppError"
Cohesion: 0.14
Nodes (9): comprobar_base(), LIMITE, ping(), AppError, BaseNoDisponible, Cuerpo, Detalle, Salud (+1 more)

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
Nodes (42): CENTINELA_NUNCA, convertir(), convertir_texto(), decimal_cabe(), DESFASE_ORIGEN, dias_del_mes(), entre(), fecha_invalida() (+34 more)

### Community 35 - "environment"
Cohesion: 0.07
Nodes (48): build, depends_on, environment, healthcheck, image, ports, pull_policy, context (+40 more)

### Community 36 - "verificacion.rs"
Cohesion: 0.12
Nodes (24): ligar_cursor(), Omitidas, ColumnaPlan, PadreConNulo, Plan, TablaPlan, expr_maria(), expr_pg() (+16 more)

### Community 37 - "produccion_volcado.rs"
Cohesion: 0.14
Nodes (27): carpeta(), correo_permitido(), correos(), es_fecha(), fixture(), FIXTURES, MARCADOR, r1_solo_saca_create_table_y_alter_table_sin_valores_en_ninguna_salida() (+19 more)

### Community 38 - "importador/mod.rs"
Cohesion: 0.12
Nodes (35): registrar_corrida(), ajustar_identidades(), Base, Destino, Origen, buscar_duplicados(), buscar_huerfanas(), cargar_paso() (+27 more)

### Community 39 - "maria.rs"
Cohesion: 0.05
Nodes (68): CLAVE_BLOQUEO, Modo, Completo, Incremental, Huella, binario(), correr(), filas() (+60 more)

### Community 40 - "reporte.rs"
Cohesion: 0.07
Nodes (26): Regla, BooleanoDistintoDe0Y1, EspaciosFinales, FechaInvalidaANulo, HuerfanaANulo, HuerfanaOmitida, Codigo, Confirmada (+18 more)

### Community 41 - "leer"
Cohesion: 0.19
Nodes (20): leer(), ArchivoPhp, archivos_php(), recorrer(), sha256_hex(), archivos_del_indice(), archivos_nombrados(), problemas_r1() (+12 more)

### Community 42 - "correr_bien"
Cohesion: 0.05
Nodes (84): fecha_implausible(), MARGEN_VENTANA_MINUTOS, ResumenTabla, correr_bien(), caso(), casos(), clientes_pg(), conteos() (+76 more)

### Community 43 - "plan.rs"
Cohesion: 0.06
Nodes (42): COLUMNA_SONDEO, CON_BORRADO_FISICO, es_excluida(), esta_en_catalogo(), Estrategia, estrategia(), PorUpdatedAt, Recarga (+34 more)

### Community 44 - "destino.rs"
Cohesion: 0.28
Nodes (17): ajustar_identidad(), borrar_ausentes(), contar(), copiar_de_paso(), duplicados(), ident(), insertar_lote(), leer_esquema() (+9 more)

### Community 47 - "legacy_inventario.rs"
Cohesion: 0.15
Nodes (25): raiz(), esquema(), archivos_r14(), CLASES, Esquema, features(), fotografias_citadas(), GPS_BITACORA (+17 more)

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
Nodes (31): CAMPOS, celda(), celdas(), columnas_entre_parentesis(), desde_texto(), detalles(), es_nombre(), es_separador() (+23 more)

### Community 55 - "legacy.rs"
Cohesion: 0.14
Nodes (26): APPS, capturas(), cita_valida(), citas(), cors_abierto(), ESQUEMA, hosts(), hosts_de_webhooks() (+18 more)

### Community 56 - "legacy_fotografias.rs"
Cohesion: 0.17
Nodes (29): carpeta_de(), casos(), con_fotografias(), endpoints_de_casos(), ESCENARIO, foto(), fotografias_de(), json_de_paridad() (+21 more)

### Community 57 - "Inventario"
Cohesion: 0.10
Nodes (33): columnas_de(), Detalle, Escritura, FilaArchivo, FilaIndice, FilaIntegracion, FilaLiteral, Inventario (+25 more)

### Community 58 - "origen.rs"
Cohesion: 0.22
Nodes (12): abrir_snapshot(), claves_de(), ColumnaOrigen, dependientes(), en_claves(), huerfanas(), ident(), leer_esquema() (+4 more)

### Community 60 - "main.rs"
Cohesion: 0.29
Nodes (4): importar(), main(), senal_de_apagado(), servidor()

### Community 61 - "medir_importador.rs"
Cohesion: 0.18
Nodes (4): main(), medir(), uso(), MIGRATOR

### Community 62 - "entorno_dev.rs"
Cohesion: 0.23
Nodes (7): imagenes_mariadb(), r15_legacy_db_corre_la_version_de_produccion(), r15_ningun_compose_ni_workflow_usa_otra_imagen_de_mariadb(), r8_mariadb_es_12_3_4_con_el_esquema_y_el_seed_de_bitacora(), r8_postgres_es_18_con_postgis_3_7_y_las_migraciones_de_db_migrations(), variable(), VERSION_MARIADB

### Community 63 - "AppState"
Cohesion: 0.38
Nodes (3): AppState, router(), r9_salud_solo_acepta_get()

## Knowledge Gaps
- **58 isolated node(s):** `Nombre`, `Prefijo`, `PorUpdatedAt`, `Recarga`, `Entero` (+53 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 396 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Reporte` connect `importador/mod.rs` to `verificacion.rs`, `maria.rs`, `reporte.rs`, `correr_bien`, `plan.rs`, `destino.rs`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Are the 41 inferred relationships involving `correr_bien()` (e.g. with `r3_consulta_que_falla_a_media_corrida_revierte_todo_y_termina_con_1()` and `r8_datetime_timestamp_y_date_llegan_como_el_mismo_instante()`) actually correct?**
  _`correr_bien()` has 41 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Nombre`, `Prefijo`, `PorUpdatedAt` to the rest of the system?**
  _58 weakly-connected nodes found - possible missing edges._
- **Should `esquema_paridad.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.050597460791635546 - nodes in this community are weakly interconnected._
- **Why does `BaseMaria` connect `maria.rs` to `esquema_paridad.rs`, `importador_conversion.rs`, `produccion_volcado.rs`, `correr_bien`, `legacy_fotografias.rs`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Should `project-maps` be split into smaller, more focused modules?**
  _Cohesion score 0.13658536585365855 - nodes in this community are weakly interconnected._
- **Why does `correr_bien()` connect `correr_bien` to `legacy_fotografias.rs`, `importador_conversion.rs`, `importador/mod.rs`, `maria.rs`?**
  _High betweenness centrality (0.037) - this node is a cross-community bridge._