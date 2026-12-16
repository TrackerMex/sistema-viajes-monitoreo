# Graph Report - bitacora y planificador  (2026-12-16)

## Corpus Check
- 522 files · ~685,477 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 13 file(s) not represented in the graph (top: (none) 7, .toml 5, .example 1)

## Summary
- 3519 nodes · 9352 edges · 145 communities (110 shown, 35 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 598 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `ae095e18`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- esquema_paridad.rs
- vitest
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
- verificador.rs
- dominio/viajes.ts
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
- escribe
- origen.rs
- comun/clerk.rs
- main.rs
- MarcoApp.tsx
- ClienteClerk
- routeTree.gen.ts
- importador_verificacion.rs
- con-clerk.tsx
- comun/mod.rs
- auth_usuario.rs
- produccion_esquema.rs
- reconciliar.rs
- correr_bien
- http.rs
- importador_esquema.rs
- cli/clerk.rs
- importador_modos.rs
- lucide-react
- Boton.tsx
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
- Aviso
- TransaccionDeUsuario
- listar_viajes.rs
- ligar_cursor
- vite-env.d.ts
- importador.rs
- vitest
- Verificador
- Fecha
- lectura.rs
- routes/viajes.rs
- respuestas.rs
- components.json
- valores-sueltos.test.ts
- openapi.rs
- salida-del-build.test.ts
- contraste.test.ts
- db/seguimiento.rs
- Rechazo
- FiltroDeCliente
- columnas_maria
- CodigoDeError
- columnas_pg
- harness.yml
- listar_unidades
- kpis.rs
- routes/seguimiento.rs
- audit
- init.sh script
- despacho.tsx
- esquema_indices.rs
- env
- on
- OrdenDeViajes
- RolEfectivo
- scripts
- EstadoDeViaje
- TipoAviso
- api-sintetica.ts
- Rol
- Avatar.tsx
- clerk-stub.tsx
- Modo
- localizaciones-stub.ts
- EstadoDeTramo

## God Nodes (most connected - your core abstractions)
1. `cn()` - 89 edges
2. `correr_bien()` - 64 edges
3. `vitest` - 56 edges
4. `escenario()` - 53 edges
5. `AppError` - 52 edges
6. `Reporte` - 49 edges
7. `todo()` - 42 edges
8. `BaseMaria` - 41 edges
9. `AppState` - 40 edges
10. `@testing-library/react` - 40 edges

## Surprising Connections (you probably didn't know these)
- `DropdownMenuSeparator()` --calls--> `cn()`  [EXTRACTED]
  web/src/lib/ui/shadcn/dropdown-menu.tsx → web/src/lib/utils.ts
- `medir()` --references--> `RelojFijo`  [INFERRED]
  api/examples/medir_lectura.rs → api/tests/comun/clerk.rs
- `escrituras()` --references--> `Escritura`  [INFERRED]
  api/tests/legacy_inventario.rs → api/tests/comun/inventario.rs
- `la_escribe_un_cliente()` --references--> `Escritura`  [INFERRED]
  api/tests/legacy_inventario.rs → api/tests/comun/inventario.rs
- `r1_cada_tabla_tiene_las_mismas_columnas()` --calls--> `columnas_maria()`  [INFERRED]
  api/tests/esquema_paridad.rs → api/tests/comun/mod.rs

## Import Cycles
- 1-file cycle: `api/src/domain/fechas.rs -> api/src/domain/fechas.rs`
- 1-file cycle: `api/src/routes/viajes.rs -> api/src/routes/viajes.rs`
- 2-file cycle: `api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/mod.rs`
- 2-file cycle: `api/src/importador/mod.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs`
- 2-file cycle: `api/src/importador/destino.rs -> api/src/importador/mod.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs`
- 3-file cycle: `api/src/importador/destino.rs -> api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/destino.rs`
- 3-file cycle: `api/src/importador/destino.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs -> api/src/importador/destino.rs`
- 4-file cycle: `api/src/importador/destino.rs -> api/src/importador/reporte.rs -> api/src/importador/mod.rs -> api/src/importador/plan.rs -> api/src/importador/destino.rs`

## Communities (145 total, 35 thin omitted)

### Community 0 - "esquema_paridad.rs"
Cohesion: 0.09
Nodes (35): tablas_maria(), tablas_pg(), cliente_de_2020(), COLUMNAS_BUSCADAS, COLUMNAS_DE_PRODUCCION, COLUMNAS_EXTRA, copiar_tabla(), FORANEAS_DE_PRODUCCION (+27 more)

### Community 2 - "vitest"
Cohesion: 0.08
Nodes (14): @testing-library/user-event, @testing-library/user-event@14.6.15, VARIANTES_BOTON, tramoBase, VARIANTES, OPCIONES, montarMarco(), SIETE (+6 more)

### Community 4 - "db"
Cohesion: 0.07
Nodes (34): build, environment, healthcheck, image, ports, post_start, volumes, MARIADB_DATABASE (+26 more)

### Community 5 - "calidad.rs"
Cohesion: 0.12
Nodes (41): AuditoresFalsos, AUDITORIA_DE_INIT_SH, ci_cargo_deny_bloquea_si_encuentra_algo(), ci_cargo_deny_revisa_api_con_su_deny_toml_y_version_fijada(), ci_gitleaks_bloquea_si_encuentra_un_secreto(), ci_gitleaks_fija_la_version_y_el_sha256_sin_la_accion_de_pago(), ci_gitleaks_no_ejecuta_un_binario_con_otro_sha256(), ci_gitleaks_revisa_todo_el_historial_con_el_binario_verificado() (+33 more)

### Community 6 - "with"
Cohesion: 0.14
Nodes (17): steps, AUDIT_LEVEL, steps, env, if, name, run, uses (+9 more)

### Community 7 - "auth.rs"
Cohesion: 0.23
Nodes (13): Json, ClienteDeSesion, con_guarda(), SesionClerk, Usuario, usuario_de_la_sesion(), UsuarioAdmin, UsuarioCliente (+5 more)

### Community 8 - "clerk_cli.rs"
Cohesion: 0.09
Nodes (73): CLAVE_BLOQUEO, Acceso, accesos(), caso(), CASOS_R8, Decision, decisiones(), filas_de() (+65 more)

### Community 10 - "web/package.json"
Cohesion: 0.05
Nodes (54): @clerk/localizations, @clerk/react, clsx, @fontsource-variable/inter, happy-dom, openapi-fetch, oxlint, react-dom (+46 more)

### Community 12 - "compilerOptions"
Cohesion: 0.10
Nodes (20): compilerOptions, exactOptionalPropertyTypes, isolatedModules, jsx, lib, module, moduleResolution, noEmit (+12 more)

### Community 13 - "src/config.rs"
Cohesion: 0.09
Nodes (27): base_de_operador(), clave_de_url(), conexion_mariadb(), conexion_postgres(), Config, ConfigClerk, ConfigClerkCli, ConfigImportador (+19 more)

### Community 14 - "auth_rls.rs"
Cohesion: 0.09
Nodes (47): actualizar_importando(), assert_cobertura(), cliente_1(), CLIENTE_A, CLIENTE_B, CLIENTE_INACTIVO, codigo(), columna_de_usuario() (+39 more)

### Community 15 - "cn"
Cohesion: 0.07
Nodes (52): @base-ui/react, class-variance-authority, react, Campo(), Comunes, DeBusqueda, DeSeleccion, DeTexto (+44 more)

### Community 16 - "Muestra.tsx"
Cohesion: 0.21
Nodes (11): DESTINOS_DE_MUESTRA, BOTONES, CLIENTE_LARGO, Fila(), Muestra(), Seccion(), BOTONES, ESTADOS (+3 more)

### Community 17 - "verificador.rs"
Cohesion: 0.11
Nodes (10): CabeceraJws, ENTRE_KID_DESCONOCIDOS, ESPERA_TRAS_FALLA, LIMITE_JWKS, MAXIMO_JWKS, Reloj, RelojDelSistema, TOLERANCIA (+2 more)

### Community 19 - "dominio/viajes.ts"
Cohesion: 0.08
Nodes (65): estados, estadoTramo(), estadoViaje(), antiguedad(), fechaCorta, fechaDeInicio(), fechaLarga, formatearFechaHora() (+57 more)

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
Nodes (47): CENTINELA_NUNCA, convertir(), convertir_texto(), decimal_cabe(), DESFASE_ORIGEN, dias_del_mes(), entre(), fecha_invalida() (+39 more)

### Community 35 - "environment"
Cohesion: 0.07
Nodes (48): build, depends_on, environment, healthcheck, image, ports, pull_policy, context (+40 more)

### Community 36 - "verificacion.rs"
Cohesion: 0.15
Nodes (21): hija_con_foranea(), Omitidas, Plan, TablaPlan, expr_maria(), Falla, Ambas, Destino (+13 more)

### Community 37 - "produccion_volcado.rs"
Cohesion: 0.16
Nodes (27): carpeta(), correo_permitido(), correos(), es_fecha(), fixture(), FIXTURES, MARCADOR, r1_solo_saca_create_table_y_alter_table_sin_valores_en_ninguna_salida() (+19 more)

### Community 38 - "importador/mod.rs"
Cohesion: 0.14
Nodes (31): ajustar_identidades(), Base, Destino, Origen, buscar_duplicados(), buscar_huerfanas(), cargar_paso(), clave() (+23 more)

### Community 39 - "maria.rs"
Cohesion: 0.08
Nodes (20): BaseMaria, CON_ESCENARIO, CON_SEED, CONTADOR, ESCENARIO, ESQUEMA, FECHA_ANCLA, opciones_admin() (+12 more)

### Community 40 - "reporte.rs"
Cohesion: 0.10
Nodes (20): Codigo, Confirmada, EnCurso, Error, NoCuadra, RequiereDecision, ahora_rfc3339(), Clave (+12 more)

### Community 41 - "db/viajes.rs"
Cohesion: 0.16
Nodes (32): armar(), TramoLeido, ViajeLeido, con_reloj(), conteos_del_dia(), de_incidencias_visibles(), de_los_clientes(), DESDE_VIAJES (+24 more)

### Community 42 - "importador_produccion.rs"
Cohesion: 0.10
Nodes (31): fecha_implausible(), avisos(), BASE_PRODUCCION, CADENA_CASCADE, CON_EXCLUIDAS, correcciones(), DE_PRODUCCION, DE_R4 (+23 more)

### Community 43 - "plan.rs"
Cohesion: 0.09
Nodes (30): COLUMNA_SONDEO, CON_BORRADO_FISICO, es_excluida(), esta_en_catalogo(), Estrategia, estrategia(), PorUpdatedAt, Recarga (+22 more)

### Community 44 - "destino.rs"
Cohesion: 0.21
Nodes (22): ajustar_identidad(), borrar_ausentes(), ColumnaPg, contar(), copiar_de_paso(), duplicados(), EsquemaPg, ident() (+14 more)

### Community 46 - "auth_token.rs"
Cohesion: 0.11
Nodes (36): app(), BASE, bearer(), Cabeceras, cabeceras_con(), con(), config_con(), CUERPO_401 (+28 more)

### Community 47 - "legacy_inventario.rs"
Cohesion: 0.12
Nodes (43): leer(), raiz(), ArchivoPhp, archivos_php(), sha256_hex(), archivos_del_indice(), archivos_nombrados(), archivos_r14() (+35 more)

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
Nodes (45): CAMPOS, celda(), celdas(), desde_texto(), Detalle, detalles(), es_separador(), es_valor() (+37 more)

### Community 55 - "legacy.rs"
Cohesion: 0.12
Nodes (33): APPS, capturas(), cita_valida(), citas(), cors_abierto(), esquema(), ESQUEMA, hosts() (+25 more)

### Community 56 - "legacy_fotografias.rs"
Cohesion: 0.19
Nodes (26): carpeta_de(), casos(), con_fotografias(), endpoints_de_casos(), ESCENARIO, foto(), fotografias_de(), json_de_paridad() (+18 more)

### Community 57 - "escribe"
Cohesion: 0.18
Nodes (17): columnas_de(), columnas_entre_parentesis(), es_nombre(), escribe(), Escritura, Lectura, lee(), Operacion (+9 more)

### Community 58 - "origen.rs"
Cohesion: 0.21
Nodes (13): abrir_snapshot(), claves_de(), ColumnaOrigen, dependientes(), en_claves(), EsquemaOrigen, huerfanas(), ident() (+5 more)

### Community 59 - "comun/clerk.rs"
Cohesion: 0.06
Nodes (18): atender(), ClerkFalso, DatosClerk, error_clerk(), estado(), EstadoJwks, Falla, json_de_usuario() (+10 more)

### Community 60 - "main.rs"
Cohesion: 0.08
Nodes (17): accesos(), clerk(), importar(), main(), senal_de_apagado(), servidor(), CUERPO_503, pedir_salud() (+9 more)

### Community 61 - "MarcoApp.tsx"
Cohesion: 0.17
Nodes (22): EnlaceDestino(), MarcoApp(), MenuMas(), nombreDe(), PropsDeMarcoApp, textoDelContador(), MenuCuenta(), PropsDeMenuCuenta (+14 more)

### Community 62 - "ClienteClerk"
Cohesion: 0.12
Nodes (15): cambiar_correo(), ClienteClerk, codigo_de_error(), CorreoJson, ErrorClerk, NoResponde, Respuesta, espera_de_retry_after() (+7 more)

### Community 63 - "routeTree.gen.ts"
Cohesion: 0.05
Nodes (65): @tanstack/react-router, ClienteApi, EstadoDeAuth, AvisoDeGrupo(), ErrorDeRuta(), exigirGrupo(), Grupo, SinPermiso (+57 more)

### Community 64 - "importador_verificacion.rs"
Cohesion: 0.31
Nodes (16): Huella, identidades(), con_identidades_movidas(), crear_trigger(), foto(), medir(), r16_cada_tabla_cuadra_en_conteo_y_huella_antes_de_confirmar(), r16_la_huella_no_depende_del_orden_y_ve_cualquier_columna() (+8 more)

### Community 66 - "con-clerk.tsx"
Cohesion: 0.10
Nodes (30): @tanstack/react-query, @tanstack/react-query@5.108.7, sesion(), crearClienteApi(), Aplicacion(), cargarClerk(), LIMITE_DE_CARGA_DE_CLERK, ModuloClerk (+22 more)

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
Cohesion: 0.18
Nodes (19): Detencion, Base, ClerkNoResponde, actualizar(), alta(), baja(), clave_no_importable(), con_vinculo() (+11 more)

### Community 71 - "correr_bien"
Cohesion: 0.18
Nodes (23): caso(), casos(), clientes_pg(), conteos(), CORREGIBLES, duplicadas(), fechas_maria(), fechas_pg() (+15 more)

### Community 72 - "http.rs"
Cohesion: 0.12
Nodes (8): ClienteHttp, Cuerpo, error_con_causas(), ErrorHttp, Demasiado, Tiempo, Transporte, RespuestaHttp

### Community 73 - "importador_esquema.rs"
Cohesion: 0.40
Nodes (13): correr_bien(), avisos(), foto(), r4_basta_una_cuenta_con_solo_select_y_el_origen_queda_igual(), r5_columna_del_origen_que_no_existe_en_postgres_termina_con_2(), r5_las_tablas_migracion_backup_se_ignoran(), r5_tabla_del_origen_fuera_del_catalogo_termina_con_2_sin_escribir(), r6_columna_not_null_sin_default_que_falta_en_el_origen_termina_con_2() (+5 more)

### Community 74 - "cli/clerk.rs"
Cohesion: 0.15
Nodes (19): Importacion, Hecha, NoImportable, importar_usuario(), NoImportable, Inactivo, NoExiste, YaVinculado (+11 more)

### Community 75 - "importador_modos.rs"
Cohesion: 0.26
Nodes (17): MARGEN_VENTANA_MINUTOS, base_antigua(), foto_pg(), hora_origen(), ids(), igual_al_origen(), movimientos(), r19_completo_deja_exactamente_las_filas_del_snapshot() (+9 more)

### Community 76 - "lucide-react"
Cohesion: 0.16
Nodes (11): lucide-react, PropsDeChipEstado, TABLA, TonoChip, TONOS_CHIP, Dialogo(), PropsDeDialogo, Badge() (+3 more)

### Community 77 - "Boton.tsx"
Cohesion: 0.21
Nodes (13): Comunes, ConTexto, Nativas, PropsDeBoton, SoloIcono, VarianteBoton, Ancla(), Comunes (+5 more)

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
Cohesion: 0.15
Nodes (32): router(), r4_la_salud_no_pide_sesion_ni_depende_de_clerk(), pool_sin_base(), assert_error(), assert_sin_detalles(), casos_comunes(), casos_por_ruta(), DETALLES_DE_LA_BASE (+24 more)

### Community 82 - "Resultado"
Cohesion: 0.17
Nodes (9): Resultado, Baneado, ClaveActualizada, CorreoActualizado, Creado, Error, Reactivado, SinCambios (+1 more)

### Community 83 - "routes/despachos.rs"
Cohesion: 0.10
Nodes (21): ListadoDeDespachos, listar(), PARAMETROS, ParametrosDeDespachos, PARAMETROS, ListadoDeOrigenDestino, listar(), PARAMETROS (+13 more)

### Community 84 - "vinculos.rs"
Cohesion: 0.33
Nodes (8): CLAVE_DEL_BLOQUEO, Fila, hay_vinculos(), para_sincronizar(), SELECCION, tomar_bloqueo(), uno(), UsuarioParaClerk

### Community 85 - "Linea"
Cohesion: 0.39
Nodes (6): Linea, Sincronizacion, Detenida, Hecha, SinVinculos, sincronizar_usuarios()

### Community 86 - "medir_lectura.rs"
Cohesion: 0.15
Nodes (22): BASE_PERMITIDA, base_permitida(), Firmador, ids_del_dia(), instante_del_dia(), main(), MAX_CUERPO, medir() (+14 more)

### Community 87 - "AppError"
Cohesion: 0.08
Nodes (18): comprobar_base(), LIMITE, ping(), AppError, AutenticacionNoDisponible, BaseNoDisponible, DobleFactorRequerido, Interno (+10 more)

### Community 88 - "Aviso"
Cohesion: 0.19
Nodes (13): conteo(), KpisDeHoy, Aviso(), PropsDeAviso, Tono, TonoAviso, TONOS_AVISO, FilaKpis() (+5 more)

### Community 89 - "TransaccionDeUsuario"
Cohesion: 0.16
Nodes (13): sesion_actual(), SesionActual, nombres(), acceso_por_clerk(), AccesoClerk, iniciar_lectura(), transaccion_de_detalle(), transaccion_de_lectura() (+5 more)

### Community 90 - "listar_viajes.rs"
Cohesion: 0.13
Nodes (15): kpis_de_hoy(), KpisDeHoy, ListaDeViajes, listar_viajes(), obtener_viaje(), patron_que_contiene(), r10_ahora_viaja_como_segundos_unix(), r7_los_comodines_de_like_se_buscan_como_caracteres() (+7 more)

### Community 98 - "importador.rs"
Cohesion: 0.10
Nodes (14): main(), medir(), uso(), correr(), filas(), mover_identidades(), opciones(), imagenes_mariadb() (+6 more)

### Community 99 - "vitest"
Cohesion: 0.10
Nodes (37): @testing-library/react, vitest, tabla(), proveedorDeClerk(), TABLA, clases(), controlesSinFocoNiTamano(), esPantallaDePaso() (+29 more)

### Community 100 - "Verificador"
Cohesion: 0.26
Nodes (4): edad(), Llaves, llaves_del_jwks(), Verificador

### Community 101 - "Fecha"
Cohesion: 0.15
Nodes (14): listar_despachos(), PeticionDeDespachos, DESDE_DESPACHOS, FilaDespacho, filtrar(), FiltrosDeDespachos, pagina(), total() (+6 more)

### Community 102 - "lectura.rs"
Cohesion: 0.08
Nodes (10): JwksLocal, RelojDePrueba, Api, BAJIO, LECTOR_DOS_CLIENTES, LECTOR_NORTE, MONITORISTA, NORTE (+2 more)

### Community 104 - "routes/viajes.rs"
Cohesion: 0.16
Nodes (16): ve_campos_internos(), DetalleDeViaje, FacetasDeViajes, id_de_la_ruta(), Incidencia, ListadoDeViajes, listar(), obtener() (+8 more)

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
Cohesion: 0.15
Nodes (7): ApiDoc, documento(), documento_en_json(), r26_si_falla_la_serializacion_no_sale_un_documento_de_error_como_exito(), SEGURIDAD, serializar(), SesionDeClerk

### Community 109 - "salida-del-build.test.ts"
Cohesion: 0.07
Nodes (19): SRC, temporales, WEB, TABLA, VARIANTES, CLASE_SEMANTICA, SHADCN, SRC (+11 more)

### Community 110 - "contraste.test.ts"
Cohesion: 0.08
Nodes (43): aparienciaDeClerk(), TONOS_TARJETA, BloqueCss, bloquesDeCss(), Contenido, leerContenido(), leerTokens(), RAICES (+35 more)

### Community 111 - "db/seguimiento.rs"
Cohesion: 0.30
Nodes (12): listar_seguimiento(), PeticionDeSeguimiento, SeguimientoLeido, instante(), despacho_id(), FilaIncidenciaDeSeguimiento, FilaSeguimiento, filtrar() (+4 more)

### Community 112 - "Rechazo"
Cohesion: 0.27
Nodes (6): Rechazo, Invalido, NoDisponible, Reclamos, segundos_unix(), token_de()

### Community 113 - "FiltroDeCliente"
Cohesion: 0.24
Nodes (8): listar_origen_destino(), fecha(), FilaOrigenDestino, filtrar(), pagina(), total(), Paginacion, OrigenDestino

### Community 114 - "columnas_maria"
Cohesion: 0.47
Nodes (6): ColumnaMaria, columnas_maria(), defecto_esperado(), r2_cada_columna_tiene_el_tipo_traducido_su_nulidad_y_su_default(), r2_los_enum_tienen_los_mismos_valores_en_el_mismo_orden(), tipo_esperado()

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
Cohesion: 0.20
Nodes (9): SesionClerk, de_hoy(), IncidenciasDeHoy, KpisDeHoy, ParametrosDeKpis, ListadoDeUnidades, listar(), ParametrosDeUnidades (+1 more)

### Community 122 - "routes/seguimiento.rs"
Cohesion: 0.33
Nodes (5): IncidenciaDeSeguimiento, ListadoDeSeguimiento, listar(), ParametrosDeSeguimiento, Seguimiento

### Community 123 - "audit"
Cohesion: 0.18
Nodes (11): if, name, runs-on, timeout-minutes, if, name, runs-on, timeout-minutes (+3 more)

### Community 124 - "init.sh script"
Cohesion: 0.36
Nodes (7): check_env(), fail(), frontmatter_value(), ok(), require_human_approval(), init.sh script, warn()

### Community 125 - "despacho.tsx"
Cohesion: 0.08
Nodes (56): crearCliente(), perder(), CuerpoDeError, ErrorDeApi, OpcionesDelCliente, sinDuplicados(), useViajesPaginados(), RutaDeApi (+48 more)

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

### Community 140 - "TipoAviso"
Cohesion: 0.18
Nodes (11): TipoAviso, ColumnaAusente, ColumnaAusenteObligatoria, ColumnaDesconocida, ForaneaAjena, TablaAusente, TablaDesconocida, TablaExcluida (+3 more)

### Community 141 - "api-sintetica.ts"
Cohesion: 0.10
Nodes (34): RFC-3339, @axe-core/playwright, @playwright/test, cumpleFiltros(), Escenario, hoyEnCdmx(), INCIDENCIAS_HOY, instalarApiSintetica() (+26 more)

### Community 142 - "Rol"
Cohesion: 0.15
Nodes (7): Rol, Admin, ClienteEditor, ClienteLector, Monitorista, .TODOS, RolDesconocido

### Community 148 - "Avatar.tsx"
Cohesion: 0.29
Nodes (4): PropsDeAvatar, iniciales(), Avatar(), AvatarFallback()

### Community 150 - "clerk-stub.tsx"
Cohesion: 0.36
Nodes (5): Props, sinNada(), tokenE2e(), useAuth(), useClerk()

### Community 152 - "Modo"
Cohesion: 0.33
Nodes (5): leer_argumentos(), Modo, Completo, Incremental, Orden

### Community 154 - "EstadoDeTramo"
Cohesion: 0.40
Nodes (5): EstadoDeTramo, Cancelado, Completado, EnCurso, Pendiente

## Knowledge Gaps
- **173 isolated node(s):** `Alta`, `Baja`, `Media`, `Interno`, `NoDisponible` (+168 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 916 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **35 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `correr_bien()` connect `importador_esquema.rs` to `importador_verificacion.rs`, `importador.rs`, `importador_conversion.rs`, `auth_usuario.rs`, `importador/mod.rs`, `maria.rs`, `clerk_cli.rs`, `lectura.rs`, `correr_bien`, `importador_modos.rs`, `importador_produccion.rs`, `auth_rls.rs`, `escenario`, `Modo`, `legacy_fotografias.rs`?**
  _High betweenness centrality (0.029) - this node is a cross-community bridge._
- **Are the 45 inferred relationships involving `correr_bien()` (e.g. with `preparar_dos_clientes()` and `r18_el_importador_termina_con_codigo_0_con_rls_activado()`) actually correct?**
  _`correr_bien()` has 45 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Alta`, `Baja`, `Media` to the rest of the system?**
  _173 weakly-connected nodes found - possible missing edges._
- **Should `esquema_paridad.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08780487804878048 - nodes in this community are weakly interconnected._
- **Why does `escenario()` connect `escenario` to `lectura_comun.rs`, `importador_esquema.rs`, `lectura.rs`, `maria.rs`?**
  _High betweenness centrality (0.020) - this node is a cross-community bridge._
- **Are the 44 inferred relationships involving `escenario()` (e.g. with `correr_bien()` and `.drop()`) actually correct?**
  _`escenario()` has 44 INFERRED edges - model-reasoned connections that need verification._
- **Should `project-maps` be split into smaller, more focused modules?**
  _Cohesion score 0.13658536585365855 - nodes in this community are weakly interconnected._