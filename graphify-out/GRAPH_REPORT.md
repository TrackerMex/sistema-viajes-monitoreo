# Graph Report - bitacora y planificador  (2026-12-13)

## Corpus Check
- 51 files · ~107,510 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 7, .toml 5, .example 1)

## Summary
- 598 nodes · 1116 edges · 34 communities (17 shown, 17 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 48 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `c74061dd`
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

## God Nodes (most connected - your core abstractions)
1. `compilerOptions` - 18 edges
2. `job()` - 14 edges
3. `legacy()` - 13 edges
4. `columnas_pg()` - 12 edges
5. `run_del_paso()` - 11 edges
6. `AppError` - 11 edges
7. `with` - 10 edges
8. `init.sh script` - 10 edges
9. `raiz()` - 9 edges
10. `AuditoresFalsos` - 9 edges

## Surprising Connections (you probably didn't know these)
- `salud()` --references--> `AppState`  [EXTRACTED]
  api/src/routes/salud.rs → api/src/routes/mod.rs
- `r1_cada_tabla_tiene_las_mismas_columnas()` --calls--> `columnas_maria()`  [INFERRED]
  api/tests/esquema_paridad.rs → api/tests/comun/mod.rs
- `r2_cada_columna_tiene_el_tipo_traducido_su_nulidad_y_su_default()` --calls--> `columnas_maria()`  [INFERRED]
  api/tests/esquema_paridad.rs → api/tests/comun/mod.rs
- `r2_las_tablas_aceptan_todas_las_filas_del_seed_legacy()` --calls--> `columnas_maria()`  [INFERRED]
  api/tests/esquema_paridad.rs → api/tests/comun/mod.rs
- `r2_los_enum_tienen_los_mismos_valores_en_el_mismo_orden()` --calls--> `columnas_maria()`  [INFERRED]
  api/tests/esquema_paridad.rs → api/tests/comun/mod.rs

## Import Cycles
- None detected.

## Communities (34 total, 17 thin omitted)

### Community 0 - "esquema_paridad.rs"
Cohesion: 0.08
Nodes (58): ColumnaMaria, ColumnaPg, columnas_maria(), columnas_pg(), es_de_infraestructura(), FilaColumnaPg, foraneas_maria(), foraneas_pg() (+50 more)

### Community 2 - "tests/salud.rs"
Cohesion: 0.08
Nodes (15): main(), senal_de_apagado(), AppState, router(), CUERPO_503, pedir_salud(), pool_hacia_puerto_cerrado(), pool_hacia_servidor_mudo() (+7 more)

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
Cohesion: 0.13
Nodes (9): comprobar_base(), LIMITE, ping(), AppError, BaseNoDisponible, Cuerpo, Detalle, Salud (+1 more)

### Community 8 - "tests/config.rs"
Cohesion: 0.11
Nodes (12): MIGRATOR, arrancar_con(), entorno(), r11_config_api_addr_invalida_nombra_la_variable(), r11_config_completa_usa_127_0_0_1_8080_si_no_hay_api_addr(), r11_config_sin_database_url_devuelve_el_error_con_el_nombre(), r11_database_url_que_no_es_de_postgres_falla_y_nombra_la_variable(), r11_database_url_vacia_cuenta_como_faltante() (+4 more)

### Community 10 - "web/package.json"
Cohesion: 0.12
Nodes (24): oxlint, tailwindcss, @tailwindcss/vite, @tanstack/router-plugin, @types/react, @types/react-dom, typescript, vite (+16 more)

### Community 12 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, exactOptionalPropertyTypes, isolatedModules, jsx, lib, module, moduleResolution, noEmit (+11 more)

### Community 13 - "src/config.rs"
Cohesion: 0.19
Nodes (7): conexion_postgres(), Config, DIRECCION_POR_DEFECTO, ErrorConfig, Falta, Invalida, valor()

### Community 15 - "main.tsx"
Cohesion: 0.15
Nodes (13): react, react-dom, @tanstack/react-query, dependencies, react@19.3.1, react-dom@19.3.1, @tanstack/react-query@5.108.7, queryClient (+5 more)

### Community 16 - "routeTree.gen.ts"
Cohesion: 0.14
Nodes (14): @tanstack/react-router, @tanstack/react-router@1.171.0, Route, ContextoDeRutas, Route, FileRoutesByFullPath, FileRoutesById, FileRoutesByTo (+6 more)

### Community 17 - "package.json"
Cohesion: 0.22
Nodes (9): description, devDependencies, oxfmt@0.82.0, engines, node, name, packageManager, private (+1 more)

### Community 19 - "vitest"
Cohesion: 0.40
Nodes (3): formatearFechaHora(), formatoFechaHora, ZONA_HORARIA

### Community 20 - "scripts"
Cohesion: 0.29
Nodes (7): scripts, build, dev, lint, test, test:e2e, typecheck

### Community 33 - "updates"
Cohesion: 0.12
Nodes (16): patterns, update-types, default-days, acciones, cargo-menores, web-menores, interval, updates (+8 more)

## Knowledge Gaps
- **3 isolated node(s):** `Invalida`, `tracker-api`, `BaseNoDisponible`
  These have ≤1 connection - possible missing edges. (Counts symbols only; 179 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **17 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppState` connect `tests/salud.rs` to `AppError`?**
  _High betweenness centrality (0.016) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `legacy()` (e.g. with `r1_cada_tabla_tiene_las_mismas_columnas()` and `r1_las_migraciones_crean_las_mismas_tablas_que_01_schema()`) actually correct?**
  _`legacy()` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Invalida`, `tracker-api`, `BaseNoDisponible` to the rest of the system?**
  _3 weakly-connected nodes found - possible missing edges._
- **Should `esquema_paridad.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07701863354037267 - nodes in this community are weakly interconnected._
- **Why does `init.sh script` connect `init.sh script` to `skills-lock`?**
  _High betweenness centrality (0.011) - this node is a cross-community bridge._
- **Should `project-maps` be split into smaller, more focused modules?**
  _Cohesion score 0.13658536585365855 - nodes in this community are weakly interconnected._
- **Should `tests/salud.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08205128205128205 - nodes in this community are weakly interconnected._