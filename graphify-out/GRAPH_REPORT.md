# Graph Report - bitacora y planificador  (2026-12-15)

## Corpus Check
- 350 files · ~393,029 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 7, .toml 5, .example 1)

## Summary
- 2266 nodes · 5449 edges · 104 communities (75 shown, 29 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 393 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `e16211f6`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- esquema_paridad.rs
- tests/salud.rs
- init.sh script
- db
- calidad.rs
- with
- auth.rs
- clerk_cli.rs
- web/package.json
- compilerOptions
- src/config.rs
- auth_rls.rs
- aplicacion.tsx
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
- importador_produccion.rs
- plan.rs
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
- FilaIndice
- origen.rs
- comun/clerk.rs
- main.rs
- entorno_dev.rs
- ClienteClerk
- guardas.tsx
- importador_verificacion.rs
- entorno.tsx
- comun/mod.rs
- auth_usuario.rs
- produccion_esquema.rs
- reconciliar.rs
- correr_bien
- http.rs
- importador_esquema.rs
- cli/clerk.rs
- importador_modos.rs
- Verificador
- Modo
- RelojDePrueba
- verificador.rs
- Motivo
- entrar.tsx
- Resultado
- Rechazo
- vinculos.rs
- Linea
- Value
- AppError
- api.ts
- ClerkFalso
- foraneas_pg
- ligar_cursor
- vite-env.d.ts
- importador.rs
- duration
- TipoAviso
- digest_bcrypt
- RelojDePrueba

## God Nodes (most connected - your core abstractions)
1. `correr_bien()` - 62 edges
2. `Reporte` - 49 edges
3. `todo()` - 42 edges
4. `BaseMaria` - 40 edges
5. `Inventario` - 34 edges
6. `correr()` - 29 edges
7. `TablaPlan` - 28 edges
8. `Modo` - 28 edges
9. `leer()` - 27 edges
10. `ClienteClerk` - 26 edges

## Surprising Connections (you probably didn't know these)
- `problemas_fotografias()` --references--> `FilaIndice`  [INFERRED]
  api/tests/legacy_inventario.rs → api/tests/comun/inventario.rs
- `produccion()` --calls--> `columnas_maria()`  [INFERRED]
  api/tests/produccion_esquema.rs → api/tests/comun/mod.rs
- `orden_por_foraneas()` --calls--> `foraneas_pg()`  [INFERRED]
  api/tests/esquema_paridad.rs → api/tests/comun/mod.rs
- `r1_cada_tabla_tiene_las_mismas_columnas()` --calls--> `columnas_pg()`  [INFERRED]
  api/tests/esquema_paridad.rs → api/tests/comun/mod.rs
- `r2_cada_columna_tiene_el_tipo_traducido_su_nulidad_y_su_default()` --calls--> `columnas_pg()`  [INFERRED]
  api/tests/esquema_paridad.rs → api/tests/comun/mod.rs

## Import Cycles
- 2-file cycle: `api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/mod.rs`
- 2-file cycle: `api/src/importador/mod.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs`
- 2-file cycle: `api/src/importador/destino.rs -> api/src/importador/mod.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs`
- 3-file cycle: `api/src/importador/destino.rs -> api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/destino.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs -> api/src/importador/destino.rs`
- 4-file cycle: `api/src/importador/destino.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/destino.rs`

## Communities (104 total, 29 thin omitted)

### Community 0 - "esquema_paridad.rs"
Cohesion: 0.10
Nodes (37): ColumnaMaria, columnas_maria(), cliente_de_2020(), COLUMNAS_BUSCADAS, COLUMNAS_DE_PRODUCCION, COLUMNAS_EXTRA, copiar_tabla(), defecto_esperado() (+29 more)

### Community 2 - "tests/salud.rs"
Cohesion: 0.15
Nodes (14): router(), r4_la_salud_no_pide_sesion_ni_depende_de_clerk(), CUERPO_503, estado(), pedir_salud(), pool_hacia_puerto_cerrado(), pool_hacia_servidor_mudo(), Proceso (+6 more)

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

### Community 7 - "auth.rs"
Cohesion: 0.21
Nodes (12): Json, ClienteDeSesion, con_guarda(), SesionClerk, Usuario, UsuarioAdmin, UsuarioCliente, UsuarioDeSesion (+4 more)

### Community 8 - "clerk_cli.rs"
Cohesion: 0.08
Nodes (75): huella(), Acceso, accesos(), caso(), CASOS_R8, Decision, decisiones(), filas_de() (+67 more)

### Community 10 - "web/package.json"
Cohesion: 0.10
Nodes (28): happy-dom, oxlint, tailwindcss, @tailwindcss/vite, @tanstack/router-plugin, @testing-library/dom, @types/react, @types/react-dom (+20 more)

### Community 12 - "compilerOptions"
Cohesion: 0.10
Nodes (19): compilerOptions, exactOptionalPropertyTypes, isolatedModules, jsx, lib, module, moduleResolution, noEmit (+11 more)

### Community 13 - "src/config.rs"
Cohesion: 0.06
Nodes (34): base_de_operador(), clave_de_url(), conexion_mariadb(), conexion_postgres(), Config, ConfigClerk, ConfigClerkCli, ConfigImportador (+26 more)

### Community 14 - "auth_rls.rs"
Cohesion: 0.06
Nodes (55): sesion_actual(), SesionActual, nombres(), acceso_por_clerk(), AccesoClerk, transaccion_de_usuario(), TransaccionDeUsuario, nombre_y_correo() (+47 more)

### Community 15 - "aplicacion.tsx"
Cohesion: 0.13
Nodes (19): react, react@19.3.1, Aplicacion(), COLOR_ACENTO, ConSesion(), LIMITE_DE_CARGA_DE_CLERK, PropsDeAplicacion, PropsDeConSesion (+11 more)

### Community 16 - "routeTree.gen.ts"
Cohesion: 0.07
Nodes (25): Route, Route, Route, Route, Route, ClienteMisViajesRoute, ClienteRoute, ClienteRouteChildren (+17 more)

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

### Community 34 - "importador_conversion.rs"
Cohesion: 0.07
Nodes (41): CENTINELA_NUNCA, convertir(), convertir_texto(), decimal_cabe(), DESFASE_ORIGEN, dias_del_mes(), entre(), fecha_invalida() (+33 more)

### Community 35 - "environment"
Cohesion: 0.07
Nodes (48): build, depends_on, environment, healthcheck, image, ports, pull_policy, context (+40 more)

### Community 36 - "verificacion.rs"
Cohesion: 0.13
Nodes (24): hija_con_foranea(), Omitidas, ColumnaPlan, PadreConNulo, Plan, TablaPlan, expr_maria(), expr_pg() (+16 more)

### Community 37 - "produccion_volcado.rs"
Cohesion: 0.14
Nodes (27): carpeta(), correo_permitido(), correos(), es_fecha(), fixture(), FIXTURES, MARCADOR, r1_solo_saca_create_table_y_alter_table_sin_valores_en_ninguna_salida() (+19 more)

### Community 38 - "importador/mod.rs"
Cohesion: 0.14
Nodes (32): registrar_corrida(), ajustar_identidades(), Base, Destino, Origen, buscar_duplicados(), buscar_huerfanas(), cargar_paso() (+24 more)

### Community 39 - "maria.rs"
Cohesion: 0.08
Nodes (20): BaseMaria, CON_ESCENARIO, CON_SEED, CONTADOR, ESCENARIO, ESQUEMA, FECHA_ANCLA, opciones_admin() (+12 more)

### Community 40 - "reporte.rs"
Cohesion: 0.07
Nodes (27): Regla, BooleanoDistintoDe0Y1, EspaciosFinales, FechaInvalidaANulo, HuerfanaANulo, HuerfanaOmitida, Codigo, Confirmada (+19 more)

### Community 41 - "leer"
Cohesion: 0.15
Nodes (23): Detalle, FilaArchivo, FilaIntegracion, FilaLiteral, Inventario, leer(), ArchivoPhp, archivos_php() (+15 more)

### Community 42 - "importador_produccion.rs"
Cohesion: 0.10
Nodes (31): fecha_implausible(), avisos(), BASE_PRODUCCION, CADENA_CASCADE, CON_EXCLUIDAS, correcciones(), DE_PRODUCCION, DE_R4 (+23 more)

### Community 43 - "plan.rs"
Cohesion: 0.09
Nodes (29): COLUMNA_SONDEO, CON_BORRADO_FISICO, es_excluida(), esta_en_catalogo(), Estrategia, estrategia(), PorUpdatedAt, Recarga (+21 more)

### Community 44 - "destino.rs"
Cohesion: 0.26
Nodes (18): ajustar_identidad(), borrar_ausentes(), contar(), copiar_de_paso(), duplicados(), ident(), insertar_lote(), leer_esquema() (+10 more)

### Community 46 - "auth_token.rs"
Cohesion: 0.12
Nodes (33): app(), BASE, bearer(), Cabeceras, cabeceras_con(), con(), config_con(), CUERPO_401 (+25 more)

### Community 47 - "legacy_inventario.rs"
Cohesion: 0.11
Nodes (35): raiz(), archivos_r14(), CLASES, Esquema, features(), fila_de_prueba(), fotografias_citadas(), GPS_BITACORA (+27 more)

### Community 48 - "cli/accesos.rs"
Cohesion: 0.10
Nodes (30): Asignacion, asignar_rol(), Cambio, ErrorAsignar, Base, Inactivo, NoExiste, SinClientes (+22 more)

### Community 50 - "environment"
Cohesion: 0.06
Nodes (55): build, depends_on, environment, healthcheck, image, ports, pull_policy, context (+47 more)

### Community 52 - "grabar-fixtures.mjs"
Cohesion: 0.06
Nodes (48): apagar(), APPS, cambiadas(), canonico(), carpeta(), CLAVES, coincide(), comparar() (+40 more)

### Community 53 - "legacy_grabacion.rs"
Cohesion: 0.14
Nodes (25): casos_de_planificaciones(), compose_fixtures(), con_el_script(), correr(), DOCKER, DockerFalso, grabar(), huellas_de() (+17 more)

### Community 54 - "inventario.rs"
Cohesion: 0.09
Nodes (33): CAMPOS, celda(), celdas(), columnas_entre_parentesis(), desde_texto(), detalles(), es_nombre(), es_separador() (+25 more)

### Community 55 - "legacy.rs"
Cohesion: 0.17
Nodes (27): APPS, capturas(), cita_valida(), citas(), cors_abierto(), esquema(), ESQUEMA, hosts() (+19 more)

### Community 56 - "legacy_fotografias.rs"
Cohesion: 0.17
Nodes (29): carpeta_de(), casos(), con_fotografias(), endpoints_de_casos(), ESCENARIO, foto(), fotografias_de(), json_de_paridad() (+21 more)

### Community 57 - "FilaIndice"
Cohesion: 0.19
Nodes (17): columnas_de(), Escritura, FilaIndice, Marca, marcas(), roles(), tiene_marca(), es_de_monitoreo() (+9 more)

### Community 58 - "origen.rs"
Cohesion: 0.21
Nodes (13): abrir_snapshot(), claves_de(), ColumnaOrigen, dependientes(), en_claves(), EsquemaOrigen, huerfanas(), ident() (+5 more)

### Community 59 - "comun/clerk.rs"
Cohesion: 0.09
Nodes (11): atender(), error_clerk(), estado(), EstadoJwks, MARCADOR_CLERK, ORIGEN_WEB, pool_sin_base(), servir_jwks() (+3 more)

### Community 60 - "main.rs"
Cohesion: 0.15
Nodes (6): accesos(), clerk(), importar(), main(), senal_de_apagado(), servidor()

### Community 61 - "entorno_dev.rs"
Cohesion: 0.21
Nodes (7): imagenes_mariadb(), r15_legacy_db_corre_la_version_de_produccion(), r15_ningun_compose_ni_workflow_usa_otra_imagen_de_mariadb(), r8_mariadb_es_12_3_4_con_el_esquema_y_el_seed_de_bitacora(), r8_postgres_es_18_con_postgis_3_7_y_las_migraciones_de_db_migrations(), variable(), VERSION_MARIADB

### Community 62 - "ClienteClerk"
Cohesion: 0.12
Nodes (15): cambiar_correo(), ClienteClerk, codigo_de_error(), CorreoJson, ErrorClerk, NoResponde, Respuesta, espera_de_retry_after() (+7 more)

### Community 63 - "guardas.tsx"
Cohesion: 0.15
Nodes (23): @tanstack/react-query, @tanstack/react-router, ClienteApi, EstadoDeAuth, AvisoDeGrupo(), ErrorDeRuta(), exigirGrupo(), Grupo (+15 more)

### Community 64 - "importador_verificacion.rs"
Cohesion: 0.31
Nodes (16): Huella, identidades(), con_identidades_movidas(), crear_trigger(), foto(), medir(), r16_cada_tabla_cuadra_en_conteo_y_huella_antes_de_confirmar(), r16_la_huella_no_depende_del_orden_y_ve_cualquier_columna() (+8 more)

### Community 66 - "entorno.tsx"
Cohesion: 0.25
Nodes (17): @testing-library/react, vitest, EstadoClerk, falso, INICIAL, moduloFalso, oyentes, error() (+9 more)

### Community 67 - "comun/mod.rs"
Cohesion: 0.13
Nodes (26): r14_migrar_varias_bases_en_paralelo_no_falla_por_los_roles(), ColumnaPg, columnas_pg(), es_de_infraestructura(), FilaColumnaPg, Indice, indices_maria(), indices_pg() (+18 more)

### Community 68 - "auth_usuario.rs"
Cohesion: 0.14
Nodes (15): Api, DIFERENCIAS_CON_PHP, DOBLE_FACTOR, foto(), r11_monitoreo_sin_segundo_factor_recibe_403_en_toda_ruta_con_sesion(), r12_cada_guarda_deja_pasar_solo_a_sus_roles(), r13_el_escenario_importado_entra_como_dice_la_tabla(), r1_yo_devuelve_nombre_correo_rol_y_clientes_sin_cache() (+7 more)

### Community 69 - "produccion_esquema.rs"
Cohesion: 0.15
Nodes (26): COLUMNAS_DE_PRODUCCION, columnas_por_nombre(), defecto(), enums_pg(), estrechez(), EXCEPCIONES_DE_ANCHO, FilaUnica, FORANEAS_SOLO_EN_POSTGRES (+18 more)

### Community 70 - "reconciliar.rs"
Cohesion: 0.23
Nodes (15): Detencion, Base, ClerkNoResponde, Linea, actualizar(), alta(), baja(), clave_no_importable() (+7 more)

### Community 71 - "correr_bien"
Cohesion: 0.19
Nodes (22): caso(), casos(), clientes_pg(), conteos(), CORREGIBLES, duplicadas(), fechas_maria(), fechas_pg() (+14 more)

### Community 72 - "http.rs"
Cohesion: 0.12
Nodes (8): ClienteHttp, Cuerpo, error_con_causas(), ErrorHttp, Demasiado, Tiempo, Transporte, RespuestaHttp

### Community 73 - "importador_esquema.rs"
Cohesion: 0.40
Nodes (13): correr_bien(), avisos(), foto(), r4_basta_una_cuenta_con_solo_select_y_el_origen_queda_igual(), r5_columna_del_origen_que_no_existe_en_postgres_termina_con_2(), r5_las_tablas_migracion_backup_se_ignoran(), r5_tabla_del_origen_fuera_del_catalogo_termina_con_2_sin_escribir(), r6_columna_not_null_sin_default_que_falta_en_el_origen_termina_con_2() (+5 more)

### Community 74 - "cli/clerk.rs"
Cohesion: 0.17
Nodes (18): Importacion, Hecha, NoImportable, importar_usuario(), NoImportable, Inactivo, NoExiste, YaVinculado (+10 more)

### Community 75 - "importador_modos.rs"
Cohesion: 0.23
Nodes (18): MARGEN_VENTANA_MINUTOS, ResumenTabla, base_antigua(), foto_pg(), hora_origen(), ids(), igual_al_origen(), movimientos() (+10 more)

### Community 76 - "Verificador"
Cohesion: 0.19
Nodes (6): edad(), Llaves, llaves_del_jwks(), Reloj, RelojDelSistema, Verificador

### Community 77 - "Modo"
Cohesion: 0.33
Nodes (5): leer_argumentos(), Modo, Completo, Incremental, Orden

### Community 78 - "RelojDePrueba"
Cohesion: 0.21
Nodes (7): JwksLocal, RespuestaJwks, Estado, Llaves, Redirige, Tarda, Texto

### Community 79 - "verificador.rs"
Cohesion: 0.12
Nodes (8): CabeceraJws, ENTRE_KID_DESCONOCIDOS, ESPERA_TRAS_FALLA, LIMITE_JWKS, MAXIMO_JWKS, TOLERANCIA, VIDA_MAXIMA, VIGENCIA

### Community 80 - "Motivo"
Cohesion: 0.13
Nodes (15): ErrorDeVerificacion, Invalido, NoDisponible, Motivo, Algoritmo, AunNoValido, Azp, Emisor (+7 more)

### Community 81 - "entrar.tsx"
Cohesion: 0.15
Nodes (12): @clerk/localizations, @clerk/react, react-dom, dependencies, @clerk/localizations@4.29.5, @clerk/react@6.22.1, react-dom@19.3.1, @tanstack/react-query@5.108.7 (+4 more)

### Community 82 - "Resultado"
Cohesion: 0.18
Nodes (9): Resultado, Baneado, ClaveActualizada, CorreoActualizado, Creado, Error, Reactivado, SinCambios (+1 more)

### Community 83 - "Rechazo"
Cohesion: 0.27
Nodes (7): Rechazo, Invalido, NoDisponible, Reclamos, segundos_unix(), SesionClerk, token_de()

### Community 84 - "vinculos.rs"
Cohesion: 0.29
Nodes (8): CLAVE_DEL_BLOQUEO, Fila, hay_vinculos(), para_sincronizar(), SELECCION, tomar_bloqueo(), uno(), UsuarioParaClerk

### Community 85 - "Linea"
Cohesion: 0.29
Nodes (6): Sincronizacion, Detenida, Hecha, SinVinculos, sincronizar_usuarios(), MIGRATOR

### Community 86 - "Value"
Cohesion: 0.31
Nodes (4): generar(), Llave, llave_ajena(), token_sin_firma()

### Community 87 - "AppError"
Cohesion: 0.14
Nodes (10): AppError, AutenticacionNoDisponible, BaseNoDisponible, DobleFactorRequerido, Interno, SinAcceso, SinPermiso, SinSesion (+2 more)

### Community 88 - "api.ts"
Cohesion: 0.32
Nodes (6): crearClienteApi(), perder(), CuerpoDeError, ErrorDeApi, OpcionesDelCliente, RutaDeApi

### Community 89 - "ClerkFalso"
Cohesion: 0.14
Nodes (6): ClerkFalso, DatosClerk, Falla, json_de_usuario(), PeticionClerk, UsuarioFalso

### Community 90 - "foraneas_pg"
Cohesion: 0.40
Nodes (5): foraneas_maria(), foraneas_pg(), LlaveForanea, r1_las_mismas_claves_foraneas_con_su_on_delete(), sin_nombre()

### Community 98 - "importador.rs"
Cohesion: 0.16
Nodes (7): main(), medir(), uso(), correr(), filas(), mover_identidades(), opciones()

### Community 99 - "duration"
Cohesion: 0.23
Nodes (5): comprobar_base(), LIMITE, ping(), Salud, salud()

### Community 100 - "TipoAviso"
Cohesion: 0.18
Nodes (11): TipoAviso, ColumnaAusente, ColumnaAusenteObligatoria, ColumnaDesconocida, ForaneaAjena, TablaAusente, TablaDesconocida, TablaExcluida (+3 more)

### Community 101 - "digest_bcrypt"
Cohesion: 0.50
Nodes (3): digest_bcrypt(), es_de_bcrypt(), r21_solo_acepta_bcrypt_2y_2a_2b_coste_04_a_15_y_53_caracteres()

## Knowledge Gaps
- **109 isolated node(s):** `Invalida`, `Admin`, `ClienteEditor`, `ClienteLector`, `Monitorista` (+104 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 597 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **29 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `correr_bien()` connect `importador_esquema.rs` to `importador_verificacion.rs`, `importador.rs`, `importador_conversion.rs`, `auth_usuario.rs`, `importador/mod.rs`, `maria.rs`, `clerk_cli.rs`, `correr_bien`, `importador_produccion.rs`, `importador_modos.rs`, `Modo`, `auth_rls.rs`, `legacy_fotografias.rs`?**
  _High betweenness centrality (0.034) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `correr_bien()` (e.g. with `preparar_dos_clientes()` and `r18_el_importador_termina_con_codigo_0_con_rls_activado()`) actually correct?**
  _`correr_bien()` has 44 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Invalida`, `Admin`, `ClienteEditor` to the rest of the system?**
  _109 weakly-connected nodes found - possible missing edges._
- **Should `esquema_paridad.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.09523809523809523 - nodes in this community are weakly interconnected._
- **Why does `Modo` connect `Modo` to `importador_verificacion.rs`, `importador.rs`, `importador_conversion.rs`, `verificacion.rs`, `auth_usuario.rs`, `importador/mod.rs`, `correr_bien`, `reporte.rs`, `importador_esquema.rs`, `clerk_cli.rs`, `plan.rs`, `importador_modos.rs`, `importador_produccion.rs`, `auth_rls.rs`, `maria.rs`, `legacy_fotografias.rs`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._
- **Are the 35 inferred relationships involving `todo()` (e.g. with `r10_argumentos_invalidos_terminan_con_1_y_el_uso_sin_conectarse()` and `r10_asignar_guarda_la_decision_con_el_rol_legacy_de_hoy()`) actually correct?**
  _`todo()` has 35 INFERRED edges - model-reasoned connections that need verification._
- **Should `project-maps` be split into smaller, more focused modules?**
  _Cohesion score 0.13658536585365855 - nodes in this community are weakly interconnected._