# Graph Report - bitacora y planificador  (2026-12-16)

## Corpus Check
- 505 files · ~661,588 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 7, .toml 5, .example 1)

## Summary
- 3434 nodes · 8964 edges · 152 communities (115 shown, 37 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 593 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `581757fc`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- esquema_paridad.rs
- variables.test.ts
- db
- calidad.rs
- with
- auth.rs
- clerk_cli.rs
- web/package.json
- compilerOptions
- src/config.rs
- auth_rls.rs
- cn
- Muestra.tsx
- Verificador
- despacho.tsx
- parametros.rs
- .oxfmtrc.json
- aplicar-migraciones.sh
- migraciones-al-dia.sh
- pnpm-workspace.yaml
- domain/viajes.rs
- tracker-api
- updates
- importador_conversion.rs
- environment
- verificacion.rs
- produccion_volcado.rs
- importador/mod.rs
- maria.rs
- reporte.rs
- db/viajes.rs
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
- tests/salud.rs
- MarcoApp.tsx
- ClienteClerk
- routeTree.gen.ts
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
- verificador.rs
- contraste.test.ts
- RelojDePrueba
- escenario
- Motivo
- lectura_comun.rs
- Resultado
- routes/despachos.rs
- vinculos.rs
- Linea
- medir_lectura.rs
- AppError
- tipos.ts
- TransaccionDeUsuario
- listar_viajes.rs
- ligar_cursor
- vite-env.d.ts
- importador.rs
- comprobar_base.rs
- viajes.spec.ts
- Fecha
- lectura.rs
- routes/viajes.rs
- respuestas.rs
- components.json
- valores-sueltos.test.ts
- openapi.rs
- salida-del-build.test.ts
- tokens.test.ts
- db/seguimiento.rs
- @tanstack/react-router
- Paginacion
- limites-shadcn.test.ts
- tokens.ts
- CodigoDeError
- columnas_pg
- harness.yml
- listar_unidades
- kpis.rs
- dependencies
- routes/seguimiento.rs
- audit
- init.sh script
- BuscadorViajes.tsx
- esquema_indices.rs
- env
- on
- OrdenDeViajes
- RolEfectivo
- scripts
- EstadoDeViaje
- routes/mod.rs
- plan.rs
- api-sintetica.ts
- Tarjeta.tsx
- Aviso.tsx
- SesionClerk
- routes/salud.rs
- utils.test.ts
- columnas_maria
- Avatar.tsx
- clerk-stub.tsx
- Modo
- localizaciones-stub.ts

## God Nodes (most connected - your core abstractions)
1. `cn()` - 82 edges
2. `correr_bien()` - 64 edges
3. `escenario()` - 53 edges
4. `AppError` - 52 edges
5. `Reporte` - 49 edges
6. `vitest` - 48 edges
7. `todo()` - 42 edges
8. `BaseMaria` - 41 edges
9. `AppState` - 40 edges
10. `TransaccionDeUsuario` - 38 edges

## Surprising Connections (you probably didn't know these)
- `TableFooter()` --calls--> `cn()`  [EXTRACTED]
  web/src/lib/ui/shadcn/table.tsx → web/src/lib/utils.ts
- `TableCaption()` --calls--> `cn()`  [EXTRACTED]
  web/src/lib/ui/shadcn/table.tsx → web/src/lib/utils.ts
- `DropdownMenuSeparator()` --calls--> `cn()`  [EXTRACTED]
  web/src/lib/ui/shadcn/dropdown-menu.tsx → web/src/lib/utils.ts
- `PARAMETROS` --references--> `Parametro`  [EXTRACTED]
  api/src/routes/kpis.rs → api/src/routes/parametros.rs
- `escrituras()` --references--> `Escritura`  [INFERRED]
  api/tests/legacy_inventario.rs → api/tests/comun/inventario.rs

## Import Cycles
- 1-file cycle: `api/src/domain/fechas.rs -> api/src/domain/fechas.rs`
- 1-file cycle: `api/src/routes/viajes.rs -> api/src/routes/viajes.rs`
- 2-file cycle: `api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/mod.rs`
- 2-file cycle: `api/src/importador/mod.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs`
- 2-file cycle: `api/src/importador/destino.rs -> api/src/importador/mod.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/destino.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/destino.rs -> api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs`
- 4-file cycle: `api/src/importador/destino.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/destino.rs`

## Communities (152 total, 37 thin omitted)

### Community 0 - "esquema_paridad.rs"
Cohesion: 0.09
Nodes (35): tablas_maria(), tablas_pg(), cliente_de_2020(), COLUMNAS_BUSCADAS, COLUMNAS_DE_PRODUCCION, COLUMNAS_EXTRA, copiar_tabla(), FORANEAS_DE_PRODUCCION (+27 more)

### Community 2 - "variables.test.ts"
Cohesion: 0.12
Nodes (12): @tailwindcss/vite, @tanstack/router-plugin, vite, @vitejs/plugin-react, aliasBase, @tailwindcss/vite@4.3.5, @tanstack/router-plugin@1.170.1, vite@8.4.2 (+4 more)

### Community 4 - "db"
Cohesion: 0.07
Nodes (34): build, environment, healthcheck, image, ports, post_start, volumes, MARIADB_DATABASE (+26 more)

### Community 5 - "calidad.rs"
Cohesion: 0.09
Nodes (49): AuditoresFalsos, AUDITORIA_DE_INIT_SH, ci_cargo_deny_bloquea_si_encuentra_algo(), ci_cargo_deny_revisa_api_con_su_deny_toml_y_version_fijada(), ci_gitleaks_bloquea_si_encuentra_un_secreto(), ci_gitleaks_fija_la_version_y_el_sha256_sin_la_accion_de_pago(), ci_gitleaks_no_ejecuta_un_binario_con_otro_sha256(), ci_gitleaks_revisa_todo_el_historial_con_el_binario_verificado() (+41 more)

### Community 6 - "with"
Cohesion: 0.14
Nodes (17): steps, AUDIT_LEVEL, steps, env, if, name, run, uses (+9 more)

### Community 7 - "auth.rs"
Cohesion: 0.25
Nodes (12): ClienteDeSesion, con_guarda(), SesionClerk, Usuario, usuario_de_la_sesion(), UsuarioAdmin, UsuarioCliente, UsuarioDeSesion (+4 more)

### Community 8 - "clerk_cli.rs"
Cohesion: 0.09
Nodes (73): CLAVE_BLOQUEO, Acceso, accesos(), caso(), CASOS_R8, Decision, decisiones(), filas_de() (+65 more)

### Community 10 - "web/package.json"
Cohesion: 0.11
Nodes (23): happy-dom, oxlint, shadcn, tailwindcss, @testing-library/dom, @types/react, @types/react-dom, devDependencies (+15 more)

### Community 12 - "compilerOptions"
Cohesion: 0.10
Nodes (20): compilerOptions, exactOptionalPropertyTypes, isolatedModules, jsx, lib, module, moduleResolution, noEmit (+12 more)

### Community 13 - "src/config.rs"
Cohesion: 0.07
Nodes (30): base_de_operador(), clave_de_url(), conexion_mariadb(), conexion_postgres(), Config, ConfigClerk, ConfigClerkCli, ConfigImportador (+22 more)

### Community 14 - "auth_rls.rs"
Cohesion: 0.09
Nodes (47): actualizar_importando(), assert_cobertura(), cliente_1(), CLIENTE_A, CLIENTE_B, CLIENTE_INACTIVO, codigo(), columna_de_usuario() (+39 more)

### Community 15 - "cn"
Cohesion: 0.08
Nodes (42): @base-ui/react, class-variance-authority, react, Campo(), Comunes, DeBusqueda, DeSeleccion, DeTexto (+34 more)

### Community 16 - "Muestra.tsx"
Cohesion: 0.09
Nodes (24): @testing-library/user-event, EncabezadoPagina(), PropsDeEncabezadoPagina, Logo(), PropsDeLogo, Destino, MarcoApp(), montarMarco() (+16 more)

### Community 17 - "Verificador"
Cohesion: 0.26
Nodes (4): edad(), Llaves, llaves_del_jwks(), Verificador

### Community 19 - "despacho.tsx"
Cohesion: 0.09
Nodes (57): estados, estadoTramo(), estadoViaje(), antiguedad(), encabezadoDeHoy(), fechaCorta, fechaDeInicio(), fechaLarga (+49 more)

### Community 20 - "parametros.rs"
Cohesion: 0.06
Nodes (40): entero(), error(), Formato, Bandera, Correo, Entero, Fecha, Id (+32 more)

### Community 30 - "domain/viajes.rs"
Cohesion: 0.07
Nodes (22): LIMITE_MAXIMO, LIMITE_POR_OMISION, PAGINA_MAXIMA, Desconocido, e3_solo_monitoreo_ve_los_campos_internos(), EstadoViaje, Cancelado, Completado (+14 more)

### Community 33 - "updates"
Cohesion: 0.12
Nodes (16): patterns, update-types, default-days, acciones, cargo-menores, web-menores, interval, updates (+8 more)

### Community 34 - "importador_conversion.rs"
Cohesion: 0.06
Nodes (40): CENTINELA_NUNCA, convertir(), convertir_texto(), decimal_cabe(), DESFASE_ORIGEN, dias_del_mes(), fecha_implausible(), fecha_invalida() (+32 more)

### Community 35 - "environment"
Cohesion: 0.07
Nodes (48): build, depends_on, environment, healthcheck, image, ports, pull_policy, context (+40 more)

### Community 36 - "verificacion.rs"
Cohesion: 0.15
Nodes (20): Omitidas, Plan, TablaPlan, expr_maria(), Falla, Ambas, Destino, Origen (+12 more)

### Community 37 - "produccion_volcado.rs"
Cohesion: 0.15
Nodes (27): carpeta(), correo_permitido(), correos(), es_fecha(), fixture(), FIXTURES, MARCADOR, r1_solo_saca_create_table_y_alter_table_sin_valores_en_ninguna_salida() (+19 more)

### Community 38 - "importador/mod.rs"
Cohesion: 0.14
Nodes (32): registrar_corrida(), ajustar_identidades(), Base, Destino, Origen, buscar_duplicados(), buscar_huerfanas(), cargar_paso() (+24 more)

### Community 39 - "maria.rs"
Cohesion: 0.08
Nodes (20): BaseMaria, CON_ESCENARIO, CON_SEED, CONTADOR, ESCENARIO, ESQUEMA, FECHA_ANCLA, opciones_admin() (+12 more)

### Community 40 - "reporte.rs"
Cohesion: 0.09
Nodes (20): Codigo, Confirmada, EnCurso, Error, NoCuadra, RequiereDecision, ahora_rfc3339(), Clave (+12 more)

### Community 41 - "db/viajes.rs"
Cohesion: 0.17
Nodes (31): armar(), TramoLeido, ViajeLeido, con_reloj(), conteos_del_dia(), de_incidencias_visibles(), de_los_clientes(), DESDE_VIAJES (+23 more)

### Community 42 - "importador_produccion.rs"
Cohesion: 0.11
Nodes (29): avisos(), BASE_PRODUCCION, CADENA_CASCADE, CON_EXCLUIDAS, correcciones(), DE_PRODUCCION, DE_R4, DE_R6 (+21 more)

### Community 43 - "plan.rs"
Cohesion: 0.16
Nodes (17): COLUMNA_SONDEO, CON_BORRADO_FISICO, es_excluida(), esta_en_catalogo(), Estrategia, estrategia(), PorUpdatedAt, Recarga (+9 more)

### Community 44 - "destino.rs"
Cohesion: 0.19
Nodes (22): ajustar_identidad(), borrar_ausentes(), ColumnaPg, contar(), copiar_de_paso(), duplicados(), EsquemaPg, ident() (+14 more)

### Community 46 - "auth_token.rs"
Cohesion: 0.11
Nodes (36): app(), BASE, bearer(), Cabeceras, cabeceras_con(), con(), config_con(), CUERPO_401 (+28 more)

### Community 47 - "legacy_inventario.rs"
Cohesion: 0.13
Nodes (40): leer(), raiz(), ArchivoPhp, archivos_php(), sha256_hex(), archivos_r14(), CLASES, features() (+32 more)

### Community 48 - "cli/accesos.rs"
Cohesion: 0.10
Nodes (30): Asignacion, asignar_rol(), Cambio, ErrorAsignar, Base, Inactivo, NoExiste, SinClientes (+22 more)

### Community 50 - "environment"
Cohesion: 0.06
Nodes (55): build, depends_on, environment, healthcheck, image, ports, pull_policy, context (+47 more)

### Community 52 - "grabar-fixtures.mjs"
Cohesion: 0.05
Nodes (60): description, devDependencies, openapi-typescript@7.13.0, oxfmt@0.82.0, typescript@5.9.3, engines, node, typescript (+52 more)

### Community 53 - "legacy_grabacion.rs"
Cohesion: 0.14
Nodes (25): casos_de_planificaciones(), compose_fixtures(), con_el_script(), correr(), DOCKER, DockerFalso, grabar(), huellas_de() (+17 more)

### Community 54 - "inventario.rs"
Cohesion: 0.07
Nodes (41): CAMPOS, celda(), celdas(), columnas_de(), columnas_entre_parentesis(), desde_texto(), Detalle, detalles() (+33 more)

### Community 55 - "legacy.rs"
Cohesion: 0.12
Nodes (34): APPS, capturas(), cita_valida(), citas(), cors_abierto(), esquema(), ESQUEMA, hosts() (+26 more)

### Community 56 - "legacy_fotografias.rs"
Cohesion: 0.17
Nodes (29): carpeta_de(), casos(), con_fotografias(), endpoints_de_casos(), ESCENARIO, foto(), fotografias_de(), json_de_paridad() (+21 more)

### Community 57 - "FilaIndice"
Cohesion: 0.20
Nodes (20): FilaIndice, Inventario, Marca, marcas(), roles(), tiene_marca(), escrituras(), fila_de_prueba() (+12 more)

### Community 58 - "origen.rs"
Cohesion: 0.21
Nodes (13): abrir_snapshot(), claves_de(), ColumnaOrigen, dependientes(), en_claves(), EsquemaOrigen, huerfanas(), ident() (+5 more)

### Community 59 - "comun/clerk.rs"
Cohesion: 0.06
Nodes (18): atender(), ClerkFalso, DatosClerk, error_clerk(), estado(), EstadoJwks, Falla, json_de_usuario() (+10 more)

### Community 60 - "tests/salud.rs"
Cohesion: 0.09
Nodes (16): accesos(), clerk(), importar(), main(), senal_de_apagado(), servidor(), CUERPO_503, pedir_salud() (+8 more)

### Community 61 - "MarcoApp.tsx"
Cohesion: 0.20
Nodes (20): EnlaceDestino(), MenuMas(), nombreDe(), PropsDeMarcoApp, textoDelContador(), MenuCuenta(), PropsDeMenuCuenta, DropdownMenu() (+12 more)

### Community 62 - "ClienteClerk"
Cohesion: 0.13
Nodes (14): ClienteClerk, codigo_de_error(), CorreoJson, ErrorClerk, NoResponde, Respuesta, espera_de_retry_after(), ESPERA_MAXIMA_429 (+6 more)

### Community 63 - "routeTree.gen.ts"
Cohesion: 0.06
Nodes (39): esRutaPropia(), Boton(), Dialogo(), PropsDeDialogo, PantallaDePaso(), DialogContent(), DialogTitle(), DobleFactor() (+31 more)

### Community 64 - "importador_verificacion.rs"
Cohesion: 0.27
Nodes (18): Huella, identidades(), mover_identidades(), r13_con_codigo_2_las_identidades_quedan_como_antes(), con_identidades_movidas(), crear_trigger(), foto(), medir() (+10 more)

### Community 66 - "entorno.tsx"
Cohesion: 0.07
Nodes (56): @clerk/localizations, @tanstack/react-query, @testing-library/react, vitest, sesion(), proveedorDeClerk(), TABLA, crearClienteApi() (+48 more)

### Community 67 - "comun/mod.rs"
Cohesion: 0.14
Nodes (21): es_de_infraestructura(), FilaColumnaPg, foraneas_maria(), foraneas_pg(), Indice, indices_maria(), indices_pg(), INDICES_PG (+13 more)

### Community 68 - "auth_usuario.rs"
Cohesion: 0.14
Nodes (15): Api, DIFERENCIAS_CON_PHP, DOBLE_FACTOR, foto(), r11_monitoreo_sin_segundo_factor_recibe_403_en_toda_ruta_con_sesion(), r12_cada_guarda_deja_pasar_solo_a_sus_roles(), r13_el_escenario_importado_entra_como_dice_la_tabla(), r1_yo_devuelve_nombre_correo_rol_y_clientes_sin_cache() (+7 more)

### Community 69 - "produccion_esquema.rs"
Cohesion: 0.15
Nodes (26): COLUMNAS_DE_PRODUCCION, columnas_por_nombre(), defecto(), enums_pg(), estrechez(), EXCEPCIONES_DE_ANCHO, FilaUnica, FORANEAS_SOLO_EN_POSTGRES (+18 more)

### Community 70 - "reconciliar.rs"
Cohesion: 0.17
Nodes (19): Detencion, Base, ClerkNoResponde, actualizar(), alta(), baja(), cambiar_correo(), clave_no_importable() (+11 more)

### Community 71 - "correr_bien"
Cohesion: 0.17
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
Cohesion: 0.25
Nodes (17): ResumenTabla, base_antigua(), foto_pg(), hora_origen(), ids(), igual_al_origen(), movimientos(), r19_completo_deja_exactamente_las_filas_del_snapshot() (+9 more)

### Community 76 - "verificador.rs"
Cohesion: 0.13
Nodes (8): CabeceraJws, ENTRE_KID_DESCONOCIDOS, ESPERA_TRAS_FALLA, LIMITE_JWKS, MAXIMO_JWKS, TOLERANCIA, VIDA_MAXIMA, VIGENCIA

### Community 77 - "contraste.test.ts"
Cohesion: 0.08
Nodes (30): lucide-react, Comunes, ConTexto, Nativas, PropsDeBoton, SoloIcono, TABLA, VARIANTES (+22 more)

### Community 78 - "RelojDePrueba"
Cohesion: 0.18
Nodes (7): Llave, RespuestaJwks, Estado, Llaves, Redirige, Tarda, Texto

### Community 79 - "escenario"
Cohesion: 0.05
Nodes (98): ADMIN, EDITOR_BAJIO, escenario(), LECTOR_BAJIO, AHORA, ids_de(), ids_mezclados(), ids_por_rls() (+90 more)

### Community 80 - "Motivo"
Cohesion: 0.13
Nodes (15): ErrorDeVerificacion, Invalido, NoDisponible, Motivo, Algoritmo, AunNoValido, Azp, Emisor (+7 more)

### Community 81 - "lectura_comun.rs"
Cohesion: 0.14
Nodes (33): router(), r4_la_salud_no_pide_sesion_ni_depende_de_clerk(), pool_sin_base(), assert_error(), assert_sin_detalles(), casos_comunes(), casos_por_ruta(), DETALLES_DE_LA_BASE (+25 more)

### Community 82 - "Resultado"
Cohesion: 0.17
Nodes (9): Resultado, Baneado, ClaveActualizada, CorreoActualizado, Creado, Error, Reactivado, SinCambios (+1 more)

### Community 83 - "routes/despachos.rs"
Cohesion: 0.11
Nodes (20): ListadoDeDespachos, listar(), PARAMETROS, ParametrosDeDespachos, ListadoDeOrigenDestino, listar(), PARAMETROS, ParametrosDeOrigenDestino (+12 more)

### Community 84 - "vinculos.rs"
Cohesion: 0.33
Nodes (8): CLAVE_DEL_BLOQUEO, Fila, hay_vinculos(), para_sincronizar(), SELECCION, tomar_bloqueo(), uno(), UsuarioParaClerk

### Community 85 - "Linea"
Cohesion: 0.38
Nodes (7): Linea, reconciliar(), Sincronizacion, Detenida, Hecha, SinVinculos, sincronizar_usuarios()

### Community 86 - "medir_lectura.rs"
Cohesion: 0.15
Nodes (22): BASE_PERMITIDA, base_permitida(), Firmador, ids_del_dia(), instante_del_dia(), main(), MAX_CUERPO, medir() (+14 more)

### Community 87 - "AppError"
Cohesion: 0.10
Nodes (14): AppError, AutenticacionNoDisponible, BaseNoDisponible, DobleFactorRequerido, Interno, Invalido, MetodoNoPermitido, NoEncontrado (+6 more)

### Community 88 - "tipos.ts"
Cohesion: 0.33
Nodes (5): RFC-3339, $defs, operations, paths, webhooks

### Community 89 - "TransaccionDeUsuario"
Cohesion: 0.14
Nodes (14): sesion_actual(), SesionActual, nombres(), acceso_por_clerk(), AccesoClerk, iniciar_lectura(), transaccion_de_detalle(), transaccion_de_lectura() (+6 more)

### Community 90 - "listar_viajes.rs"
Cohesion: 0.13
Nodes (17): kpis_de_hoy(), KpisDeHoy, ListaDeViajes, listar_viajes(), obtener_viaje(), fecha(), patron_que_contiene(), r10_ahora_viaja_como_segundos_unix() (+9 more)

### Community 98 - "importador.rs"
Cohesion: 0.10
Nodes (13): main(), medir(), uso(), correr(), filas(), opciones(), imagenes_mariadb(), r15_legacy_db_corre_la_version_de_produccion() (+5 more)

### Community 99 - "comprobar_base.rs"
Cohesion: 0.38
Nodes (3): comprobar_base(), LIMITE, ping()

### Community 100 - "viajes.spec.ts"
Cohesion: 0.18
Nodes (8): @axe-core/playwright, @playwright/test, RESUMEN_HOY, REGIONES, FILTROS, TODOS, @axe-core/playwright@4.14.1, @playwright/test@1.66.0

### Community 101 - "Fecha"
Cohesion: 0.21
Nodes (10): listar_despachos(), PeticionDeDespachos, DESDE_DESPACHOS, FilaDespacho, filtrar(), FiltrosDeDespachos, pagina(), total() (+2 more)

### Community 102 - "lectura.rs"
Cohesion: 0.08
Nodes (10): JwksLocal, RelojDePrueba, Api, BAJIO, LECTOR_DOS_CLIENTES, LECTOR_NORTE, MONITORISTA, NORTE (+2 more)

### Community 104 - "routes/viajes.rs"
Cohesion: 0.12
Nodes (21): ve_campos_internos(), DetalleDeViaje, EstadoDeTramo, Cancelado, Completado, EnCurso, Pendiente, FacetasDeViajes (+13 more)

### Community 105 - "respuestas.rs"
Cohesion: 0.11
Nodes (15): DetalleDelError, ErrorDeLaApi, ErroresConSesion, Interno, NoDisponible, SinAcceso, SinSesion, ErroresDeLectura (+7 more)

### Community 106 - "components.json"
Cohesion: 0.10
Nodes (20): aliases, components, hooks, lib, ui, utils, iconLibrary, menuAccent (+12 more)

### Community 107 - "valores-sueltos.test.ts"
Cohesion: 0.13
Nodes (17): buscarLima(), buscarValoresSueltos(), Contexto, ESCALA_DE_ESPACIADO, ESPACIADO, FIN, FIN_DE_CLASE, INICIO (+9 more)

### Community 108 - "openapi.rs"
Cohesion: 0.12
Nodes (11): SesionClerk, ApiDoc, documento(), documento_en_json(), r26_si_falla_la_serializacion_no_sale_un_documento_de_error_como_exito(), SEGURIDAD, serializar(), SesionDeClerk (+3 more)

### Community 109 - "salida-del-build.test.ts"
Cohesion: 0.19
Nodes (13): archivos(), bundlePrincipal(), cssDeLaSalida(), PROPIEDAD(), revisarInter(), revisarPresupuesto(), Trozo, trozos (+5 more)

### Community 110 - "tokens.test.ts"
Cohesion: 0.23
Nodes (18): paresDeLaSpec(), codigos(), leer(), pares(), stylesCss(), tablaCon(), visualDirection(), bloque() (+10 more)

### Community 111 - "db/seguimiento.rs"
Cohesion: 0.27
Nodes (12): listar_seguimiento(), PeticionDeSeguimiento, SeguimientoLeido, instante(), despacho_id(), FilaIncidenciaDeSeguimiento, FilaSeguimiento, filtrar() (+4 more)

### Community 112 - "@tanstack/react-router"
Cohesion: 0.10
Nodes (31): @tanstack/react-router, crearCliente(), perder(), CuerpoDeError, ErrorDeApi, OpcionesDelCliente, ClienteApi, RutaDeApi (+23 more)

### Community 113 - "Paginacion"
Cohesion: 0.26
Nodes (7): listar_origen_destino(), FilaOrigenDestino, filtrar(), pagina(), total(), Paginacion, OrigenDestino

### Community 114 - "limites-shadcn.test.ts"
Cohesion: 0.22
Nodes (4): CLASE_SEMANTICA, SHADCN, SRC, UI

### Community 115 - "tokens.ts"
Cohesion: 0.25
Nodes (8): aparienciaDeClerk(), BloqueCss, bloquesDeCss(), Contenido, leerContenido(), RAICES, sinComentarios(), valorDeToken()

### Community 116 - "CodigoDeError"
Cohesion: 0.18
Nodes (11): CodigoDeError, AutenticacionNoDisponible, BaseNoDisponible, DatosInvalidos, DobleFactorRequerido, ErrorInterno, MetodoNoPermitido, NoEncontrado (+3 more)

### Community 117 - "columnas_pg"
Cohesion: 0.33
Nodes (7): ColumnaPg, columnas_pg(), columnas_de_texto_en_claves_unicas(), es_columna_extra(), r1_cada_tabla_tiene_las_mismas_columnas(), r5_operadores_tiene_sus_columnas_y_activo_es_verdadero_por_defecto(), r7_las_columnas_unicas_o_buscadas_por_texto_usan_ci_ai()

### Community 118 - "harness.yml"
Cohesion: 0.17
Nodes (10): concurrency, cancel-in-progress, group, defaults, run, name, permissions, contents (+2 more)

### Community 119 - "listar_unidades"
Cohesion: 0.27
Nodes (4): listar_unidades(), activas_del_cliente(), FilaUnidad, Unidad

### Community 120 - "kpis.rs"
Cohesion: 0.33
Nodes (6): de_hoy(), IncidenciasDeHoy, KpisDeHoy, PARAMETROS, ParametrosDeKpis, ResumenDeViajes

### Community 121 - "dependencies"
Cohesion: 0.09
Nodes (21): @clerk/react, clsx, @fontsource-variable/inter, openapi-fetch, react-dom, tailwind-merge, dependencies, @base-ui/react@1.9.0 (+13 more)

### Community 122 - "routes/seguimiento.rs"
Cohesion: 0.33
Nodes (5): IncidenciaDeSeguimiento, ListadoDeSeguimiento, listar(), ParametrosDeSeguimiento, Seguimiento

### Community 123 - "audit"
Cohesion: 0.18
Nodes (11): if, name, runs-on, timeout-minutes, if, name, runs-on, timeout-minutes (+3 more)

### Community 124 - "init.sh script"
Cohesion: 0.36
Nodes (7): check_env(), fail(), frontmatter_value(), ok(), require_human_approval(), init.sh script, warn()

### Community 125 - "BuscadorViajes.tsx"
Cohesion: 0.11
Nodes (29): sinDuplicados(), useViajesPaginados(), alCambiarFiltro(), BusquedaViajes, clientesValidos(), esFecha(), esId(), Filtro (+21 more)

### Community 126 - "esquema_indices.rs"
Cohesion: 0.46
Nodes (6): foraneas_sin_indice(), INDICES_DE_PRODUCCION, r24_las_4_de_0003_llevan_el_nombre_de_produccion(), r24_no_queda_el_indice_que_repite_a_uq_viaje_tramo(), r24_r25_el_intervalo_del_dia_usa_el_fin_de_viajes_vigentes(), r24_toda_clave_foranea_tiene_un_indice_que_empieza_por_su_columna()

### Community 127 - "env"
Cohesion: 0.25
Nodes (8): env, CARGO_AUDIT_VERSION, CARGO_DENY_VERSION, CARGO_TERM_COLOR, GITLEAKS_SHA256, GITLEAKS_VERSION, SQLX_OFFLINE, ZIZMOR_VERSION

### Community 128 - "on"
Cohesion: 0.29
Nodes (7): on, pull_request, push, schedule, workflow_dispatch, branches, cron

### Community 129 - "OrdenDeViajes"
Cohesion: 0.33
Nodes (6): OrdenDeViajes, Estado, Incidencias, Reciente, SalidaAsc, SalidaDesc

### Community 131 - "RolEfectivo"
Cohesion: 0.40
Nodes (5): RolEfectivo, Admin, ClienteEditor, ClienteLector, Monitorista

### Community 132 - "scripts"
Cohesion: 0.25
Nodes (8): scripts, build, dev, generar:api, lint, test, test:e2e, typecheck

### Community 133 - "EstadoDeViaje"
Cohesion: 0.40
Nodes (5): EstadoDeViaje, Cancelado, Completado, EnCurso, Planificado

### Community 140 - "plan.rs"
Cohesion: 0.07
Nodes (33): entre(), TipoDestino, Booleano, Decimal, Entero, Enum, Fecha, Instante (+25 more)

### Community 141 - "api-sintetica.ts"
Cohesion: 0.20
Nodes (17): cumpleFiltros(), Escenario, hoyEnCdmx(), INCIDENCIAS_HOY, instalarApiSintetica(), instante(), responder(), Tramo (+9 more)

### Community 142 - "Tarjeta.tsx"
Cohesion: 0.33
Nodes (4): ELEMENTOS, PropsDeTarjeta, TONOS_TARJETA, TonoTarjeta

### Community 143 - "Aviso.tsx"
Cohesion: 0.28
Nodes (9): Aviso(), PropsDeAviso, Tono, TonoAviso, TONOS_AVISO, Alert(), AlertDescription(), AlertTitle() (+1 more)

### Community 144 - "SesionClerk"
Cohesion: 0.27
Nodes (6): Rechazo, Invalido, NoDisponible, Reclamos, segundos_unix(), token_de()

### Community 146 - "utils.test.ts"
Cohesion: 0.27
Nodes (10): COLORES, RADIOS, SOMBRAS, TAMANOS_DE_TEXTO, leerTokens(), nombresConPrefijo(), colores(), resolver() (+2 more)

### Community 147 - "columnas_maria"
Cohesion: 0.47
Nodes (6): ColumnaMaria, columnas_maria(), defecto_esperado(), r2_cada_columna_tiene_el_tipo_traducido_su_nulidad_y_su_default(), r2_los_enum_tienen_los_mismos_valores_en_el_mismo_orden(), tipo_esperado()

### Community 148 - "Avatar.tsx"
Cohesion: 0.39
Nodes (4): PropsDeAvatar, iniciales(), Avatar(), AvatarFallback()

### Community 150 - "clerk-stub.tsx"
Cohesion: 0.36
Nodes (5): Props, sinNada(), tokenE2e(), useAuth(), useClerk()

### Community 152 - "Modo"
Cohesion: 0.33
Nodes (5): leer_argumentos(), Modo, Completo, Incremental, Orden

## Knowledge Gaps
- **173 isolated node(s):** `ColumnaAusente`, `ColumnaAusenteObligatoria`, `ColumnaDesconocida`, `ForaneaAjena`, `TablaAusente` (+168 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 886 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **37 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppState` connect `auth.rs` to `routes/viajes.rs`, `routes/mod.rs`, `openapi.rs`, `Verificador`, `lectura_comun.rs`, `routes/despachos.rs`, `routes/salud.rs`, `kpis.rs`, `routes/seguimiento.rs`, `comun/clerk.rs`, `tests/salud.rs`?**
  _High betweenness centrality (0.019) - this node is a cross-community bridge._
- **Are the 45 inferred relationships involving `correr_bien()` (e.g. with `preparar_dos_clientes()` and `r18_el_importador_termina_con_codigo_0_con_rls_activado()`) actually correct?**
  _`correr_bien()` has 45 INFERRED edges - model-reasoned connections that need verification._
- **What connects `ColumnaAusente`, `ColumnaAusenteObligatoria`, `ColumnaDesconocida` to the rest of the system?**
  _173 weakly-connected nodes found - possible missing edges._
- **Should `esquema_paridad.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08780487804878048 - nodes in this community are weakly interconnected._
- **Why does `escenario()` connect `escenario` to `lectura_comun.rs`, `importador_esquema.rs`, `lectura.rs`, `maria.rs`?**
  _High betweenness centrality (0.017) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `escenario()` (e.g. with `correr_bien()` and `.drop()`) actually correct?**
  _`escenario()` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `project-maps` be split into smaller, more focused modules?**
  _Cohesion score 0.13658536585365855 - nodes in this community are weakly interconnected._