# Revisión de migracion-lectura-viajes

Fecha: 2026-12-16 10:49 CDMX

Veredicto: APROBADO

Revisé `feat/migracion-lectura-viajes` sobre la integración de la 6 (`1fb6849`).
Ejecuté `./init.sh` en `48c57f4`, después de la verificación del implementador.
Confirmé que `2a142e2` solo cambia documentación e informes. Incluye la matriz final,
los controles de consola y la evidencia de las mutaciones. No modifica código ni pruebas.

## C1 — Arnés

- [x] Comprobé archivos base, documentos, plantilla, agentes y ejecución completa.

## C2 — Estado

- [x] Solo la 5 está en curso en esta rama. `progress/current.md` describe el relevo.
  Las entregas anteriores mantienen sus pruebas y su historial de cierre.

## C3 — Arquitectura

- [x] El dominio conserva fechas, filtros, roles y paginación sin SQLx, Axum ni Tokio.
  Las rutas validan parámetros, los casos coordinan y `db` ejecuta las consultas.
  El acceso directo de los casos a `db` sigue la excepción de `docs/architecture.md`.

## C4 — Pruebas

- [x] Las 32 filas R1–R28 y E1–E4 tienen pruebas con su identificador, incluidas
  las de contrato, los tipos web y los dos casos de R25 en el ejemplo de medición.
- [x] El historial separa las entregas y correcciones por requisito. Entre otras,
  `ebafaef` corrige el orden de validación, `4c8e687` los campos y vínculos
  y `60ac0fd` la latencia del detalle. La cobertura de R5–R10 se incorporó tras
  `1863a29`. El implementador registró las seis mutaciones en copia aislada.
  Cada una hizo fallar la prueba esperada y las seis pasaron al restaurar el código.
  Parte de las pruebas HTTP y de paridad de R11–R23
  llegó después de las consultas heredadas. El historial no acredita una ejecución
  en rojo previa a cada implementación. Esta limitación consta en la entrega.

## C5 — Trazabilidad

- [x] Contrasté 65 referencias a pruebas con sus archivos y 22 hashes con los
  antecesores de HEAD. No hay filas pendientes. Los cambios funcionales indican
  alcance y requisitos. `bash scripts/validate-feature-gates migracion-lectura-viajes done`
  terminó con código 0.

## C6 — Aprobación

- [x] `requirements.md` figura como `approved` con aprobación el 2026-12-15.
  La enmienda E1–E4 y su precisión del día 16 citan la aprobación delegada.

## C7 — Sustituciones

- [x] El adaptador de sesión usa el cliente tipado compartido. Se eliminaron la
  descripción manual de la sesión y la implementación duplicada de las peticiones.
  Las pruebas anteriores siguen cubriendo el adaptador. El PHP se conserva para
  paridad y reversión hasta el corte según el plan de migración.

## C8 — Seguridad

- [x] `bash scripts/audit-deps` sin hallazgos en Cargo y pnpm. Composer no está
  disponible para los dos submódulos PHP. Esta excepción de solo aviso figura en
  `docs/security.md`. Gitleaks revisó 285 commits en `2a142e2` sin detectar secretos.
- [x] `docs/security.md` recoge los ocho GET y las dos entradas de consola.
  Con entorno vacío comprobé salida 1 de `tracker-api openapi inesperado` y de
  `medir_lectura` ante el 29 de febrero de 2026, cantidades 0 y 501 y opción
  desconocida. El binario de pruebas del ejemplo pasó sus dos casos de R25.
- [x] Comprobé autorización, parámetros enlazados y políticas de lectura.
  R19–R21 y E1–E2 cubren los dos roles cliente y RLS sin el filtro explícito.
  El vínculo de origen y destino respeta el despacho indicado y exige todos los
  clientes en coincidencias ambiguas. Los campos de incidencia del cliente se
  verifican antes de normalizar las fotografías. Se mantienen los controles previos.

## C9 — Stack y migración

- [x] Stack en migración aprobada. `1863a29` y `19b6536` incluyen manifiestos
  y bloqueos de las nuevas dependencias. utoipa 6.0.0, openapi-typescript 7.13.0
  y openapi-fetch 0.17.0 cubren generación, tipos y transporte según el plan.
  TypeScript 5.9.3 sirve al generador y la web conserva 7.0.2.
  `bash scripts/stack-check` sin avisos.
- [x] Paridad sobre las 52 fotografías y siete endpoints, incluidas las diferencias
  de `docs/api-v2.md`. Se conserva la reversión y no se habilitan escrituras nuevas.
  R25 tiene p95 de 35.49 ms para listado y 2.99 ms para detalle, por debajo de 122
  y 4 ms. Revisé la medición del implementador y el código del ejemplo. No repetí
  la carga sobre el volumen sintético.

## C10 — Formato

- [x] `bash scripts/format --check` pasó en el diff de la entrega. Revisé la
  migración SQL manualmente. `git diff --check` limpio, sin reformateo ajeno.

## C11 — Producto

- [x] Producto aprobado. Se respeta el vocabulario del dominio y la separación
  de información entre monitoreo y clientes. No hay pantallas ni controles nuevos
  en esta feature. La revisión de tokens, estados y teclado no aplica.

## Verificación independiente

`./init.sh` terminó con código 0. Pasaron el build, 327 pruebas de Rust y 197 de
Vitest, lint, formato, tipos y auditoría. Se omitieron las cinco pruebas optativas
habituales, una de Clerk real y cuatro de regrabación de PHP. A continuación se incluye
la salida sin colores, con las rutas locales abreviadas.

```text
48c57f4

══════════════════════════════════════════
  INIT — tracker (Harness SDD)
══════════════════════════════════════════

→ Verificando entorno...
✅ git disponible (/usr/bin/git)
✅ cargo disponible (/usr/bin/cargo)
✅ pnpm disponible (~/.local/share/pnpm/bin/pnpm)
✅ docker disponible (/usr/bin/docker)

→ Verificando variables de entorno...
⚠️  Sin variables de entorno requeridas configuradas en init.config.sh

→ Instalando dependencias...

✓ Lockfile passes supply-chain policies
· Lockfile is up to date, resolution step is skipped

Packages awaiting approval:
  @tanstack/react-router  skills
  @tanstack/router-plugin  skills

Run "pnpm approve" to review the packages awaiting approval.
Done in 160ms using pnpm v12.26.0
✅ Dependencias instaladas (0 s)

→ Verificando coherencia del harness...
✅ Archivos del harness presentes
✅ Sin secretos versionados
✅ feature_list.json válido
⚠️  Feature en progreso: migracion-lectura-viajes
✅ Feature 'migracion-preparacion' supera los gates para done
✅ Feature 'migracion-importador' supera los gates para done
✅ Feature 'migracion-inventario-legacy' supera los gates para done
✅ Feature 'migracion-auth-roles' supera los gates para done
✅ Feature 'migracion-lectura-viajes' supera los gates para in_progress
✅ Feature 'sistema-de-diseno' supera los gates para done
✅ Feature 'pantalla-inicio' supera los gates para spec_ready
✅ Feature 'pantalla-despacho' supera los gates para spec_ready
✅ Feature 'pantalla-detalle-viaje' supera los gates para spec_ready
✅ Feature 'pantalla-mis-viajes' supera los gates para spec_ready
✅ Feature 'migracion-convivencia-lectura' supera los gates para spec_ready
✅ Feature 'migracion-notificaciones' supera los gates para spec_ready
✅ Feature 'migracion-escritura-monitoreo' supera los gates para spec_ready
✅ Feature 'migracion-administracion' supera los gates para spec_ready
✅ Feature 'migracion-portal-cliente' supera los gates para spec_ready
✅ Feature 'migracion-importar-informes' supera los gates para spec_ready
✅ Feature 'migracion-corte' supera los gates para spec_ready
✅ Feature 'motor-reglas' supera los gates para spec_ready
✅ Feature 'enlace-publico-seguimiento' supera los gates para spec_ready
✅ Feature 'mapa-en-vivo' supera los gates para spec_ready
✅ Feature 'migracion-limpieza' supera los gates para spec_ready
✅ Feature 'migracion-esquema-produccion' supera los gates para done
✅ Feature 'mensajes-viaje' supera los gates para spec_ready
✅ Feature 'pantalla-bitacora' supera los gates para spec_ready
✅ STATUS.md sincronizado con feature_list.json
✅ Sin riesgos aceptados vencidos
Skills verificadas contra .claude/skills/skills.lock
✅ Sandbox de Claude Code: bubblewrap y socat disponibles
✅ Herramientas: no falta ninguna
✅ Producto definido (docs/product.md)
✅ Perfil de skills en modo migración (se revisa al cerrar migracion-limpieza)
✅ Migración de stack en curso (docs/stack.md §6). Al cerrar migracion-limpieza, harness-stack-advisor la da por terminada
✅ Dirección visual definida (docs/visual-direction.md: centro-de-control-claro)
✅ Stack: pnpm fijado (pnpm@12.26.0)
✅ Stack: versión de Node fijada
✅ Stack: imágenes base de Docker con versión fija
✅ Stack: higiene del stack sin avisos
⚠️  Mapas: grafo: 1 archivo(s) de código cambiaron después del grafo. Ejecuta: bash scripts/project-maps graph
✅ Mapas: diagramas no configurados (opcional; ver skill docs-project-maps)
✅ Mapas: diagrama del stack no configurado (opcional; ver skill docs-project-maps)

→ Build...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.35s
$ vite build
vite v8.4.2 building client environment for production...
transforming...
✓ 2814 modules transformed.
rendering chunks...
computing gzip size...
dist/index.html                                              0.55 kB │ gzip:   0.33 kB
dist/assets/inter-vietnamese-wght-normal-DhWuCktV.woff2     10.30 kB
dist/assets/inter-greek-ext-wght-normal-B3KD7d9_.woff2      11.33 kB
dist/assets/inter-cyrillic-wght-normal-2agz58b6.woff2       18.78 kB
dist/assets/inter-greek-wght-normal-Cya7PFu9.woff2          18.90 kB
dist/assets/inter-cyrillic-ext-wght-normal-msQlbvh4.woff2   25.98 kB
dist/assets/inter-latin-wght-normal-B-_oQOMI.woff2          48.36 kB
dist/assets/inter-latin-ext-wght-normal-D1UEuuI2.woff2      85.16 kB
dist/assets/index-BeaIAOKC.css                              31.35 kB │ gzip:   7.30 kB
dist/assets/_cliente-Bavw0AuG.js                             0.07 kB │ gzip:   0.09 kB
dist/assets/_monitoreo-Bavw0AuG.js                           0.07 kB │ gzip:   0.09 kB
dist/assets/routes-Bavw0AuG.js                               0.07 kB │ gzip:   0.09 kB
dist/assets/inicio-Bjtn7cmC.js                               0.25 kB │ gzip:   0.21 kB
dist/assets/mis-viajes-Duq12YIL.js                           0.25 kB │ gzip:   0.21 kB
dist/assets/_cliente-DBvlJUlF.js                             0.32 kB │ gzip:   0.24 kB
dist/assets/_monitoreo-DDyFtzcQ.js                           0.32 kB │ gzip:   0.24 kB
dist/assets/entrar-CyHSNz7q.js                               0.51 kB │ gzip:   0.35 kB
dist/assets/rolldown-runtime-Dl_DZoUm.js                     0.59 kB │ gzip:   0.35 kB
dist/assets/sin-acceso-HGJkjSvi.js                           0.73 kB │ gzip:   0.43 kB
dist/assets/doble-factor-B7xkTug6.js                         0.86 kB │ gzip:   0.48 kB
dist/assets/EncabezadoPagina-yMbJGPue.js                     1.00 kB │ gzip:   0.51 kB
dist/assets/con-clerk-DZBmm63E.js                           83.54 kB │ gzip:  22.10 kB
dist/assets/dist-CWlba_by.js                               103.52 kB │ gzip:  26.91 kB
dist/assets/marco-8NMHSMdH.js                              145.97 kB │ gzip:  48.81 kB
dist/assets/index-DZihJGed.js                              384.49 kB │ gzip: 124.26 kB

✓ built in 679ms
✅ Build exitoso (2 s)

→ Ejecutando tests...
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.14s
     Running unittests src/lib.rs (api/target/debug/build/tracker-api/0424cd4dfb46689a/out/tracker_api-0424cd4dfb46689a)

running 17 tests
test db::formato::pruebas::r10_ahora_viaja_como_segundos_unix ... ok
test db::formato::pruebas::r7_los_comodines_de_like_se_buscan_como_caracteres ... ok
test domain::paginacion::pruebas::r9_la_pagina_n_empieza_despues_de_las_anteriores ... ok
test domain::fechas::pruebas::r2_acepta_solo_dias_que_existen_en_aaaa_mm_dd ... ok
test domain::fechas::pruebas::r2_las_fechas_se_ordenan_por_dia ... ok
test domain::viajes::pruebas::e3_solo_monitoreo_ve_los_campos_internos ... ok
test domain::viajes::pruebas::r19_monitoreo_ve_todo_salvo_que_pida_clientes ... ok
test domain::viajes::pruebas::r19_un_rol_cliente_solo_ve_los_suyos_que_pidio ... ok
test domain::viajes::pruebas::r7_con_estado_cancelado_los_tramos_cancelados_son_visibles ... ok
test domain::viajes::pruebas::r8_los_cinco_ordenes_se_leen_de_su_texto ... ok
test routes::openapi::pruebas::r26_si_falla_la_serializacion_no_sale_un_documento_de_error_como_exito ... ok
test routes::parametros::pruebas::r2_el_rango_invertido_se_nombra_al_leer_la_segunda_fecha ... ok
test routes::parametros::pruebas::r2_lee_cada_formato ... ok
test routes::parametros::pruebas::r2_un_texto_o_un_correo_con_caracteres_de_control_es_invalido ... ok
test routes::viajes::pruebas::r13_un_id_de_la_ruta_invalido_no_nombra_un_viaje ... ok
test routes::parametros::pruebas::r2_nombra_el_primer_invalido_sin_su_valor ... ok
test routes::parametros::pruebas::r2_rechaza_lo_que_sale_de_cada_formato ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (api/target/debug/build/tracker-api/8d7fc4ddc2b37726/out/tracker_api-8d7fc4ddc2b37726)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/accesos_cli.rs (api/target/debug/build/tracker-api/048b1fad356574fb/out/accesos_cli-048b1fad356574fb)

running 9 tests
test r9_argumentos_invalidos_terminan_con_1_y_el_uso_sin_conectarse ... ok
test r10_argumentos_invalidos_terminan_con_1_y_el_uso_sin_conectarse ... ok
test r9_con_pendientes_solo_salen_los_pendientes_de_revision ... ok
test r8_el_rol_efectivo_sigue_las_tres_reglas_en_orden ... ok
test r9_lista_una_fila_por_usuario_ordenada_por_id ... ok
test r8_rls_y_la_busqueda_por_clerk_usan_el_mismo_rol_efectivo ... ok
test r10_asignar_guarda_la_decision_con_el_rol_legacy_de_hoy ... ok
test r10_asignar_reemplaza_la_decision_anterior ... ok
test r10_usuario_inexistente_inactivo_o_cliente_sin_clientes_termina_con_2 ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.78s

     Running tests/auth_rls.rs (api/target/debug/build/tracker-api/d6fc31a38bab4010/out/auth_rls-d6fc31a38bab4010)

running 14 tests
test r16_las_26_tablas_tienen_rls_y_una_politica_de_lectura_para_tracker_app ... ok
test r14_el_rol_que_migra_es_miembro_de_los_dos ... ok
test r15_la_transaccion_de_usuario_usa_tracker_app_y_fija_el_usuario ... ok
test r18_el_importador_conserva_el_updated_at_con_tracker_importando ... ok
test r14_los_roles_existen_sin_login_y_tracker_app_sin_privilegios_especiales ... ok
test r16_ninguna_tabla_con_cliente_o_legible_por_tracker_app_queda_fuera_de_la_lista ... ok
test r15_al_revertir_o_soltar_la_transaccion_tampoco_sobreviven ... ok
test r16_sin_usuario_o_con_uno_inactivo_o_sin_rol_no_se_ve_ninguna_fila ... ok
test r14_tracker_app_solo_lee_las_26_tablas_y_el_catalogo_de_emergencias ... ok
test r16_una_fila_sin_cliente_solo_la_ve_monitoreo ... ok
test r14_migrar_varias_bases_en_paralelo_no_falla_por_los_roles ... ok
test r17_una_consulta_sin_filtro_solo_devuelve_lo_que_el_usuario_puede_ver ... ok
test r18_quien_no_es_importador_no_puede_usar_tracker_importando ... ok
test r18_el_importador_termina_con_codigo_0_con_rls_activado ... ok

test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.03s

     Running tests/auth_token.rs (api/target/debug/build/tracker-api/7a8421f1f14879a1/out/auth_token-7a8421f1f14879a1)

running 17 tests
test r4_tras_una_falla_no_insiste_en_cada_peticion ... ok
test r5_clerk_issuer_acepta_https_y_http_solo_en_local_y_quita_la_barra_final ... ok
test r5_el_servidor_no_lee_clerk_secret_key ... ok
test r5_las_partes_autorizadas_son_origenes_separados_por_comas ... ok
test r5_sin_las_variables_de_clerk_el_servidor_no_arranca_y_las_nombra ... ok
test r5_un_valor_que_no_sirve_nombra_la_variable_sin_repetir_el_valor ... ok
test r2_el_verificador_entrega_sub_sid_y_el_segundo_factor ... ok
test r3_del_jwks_solo_usa_llaves_rsa_de_firma_rs256_con_kid ... ok
test r2_un_token_valido_pasa_con_bearer_sin_importar_mayusculas ... ok
test r3_si_clerk_rota_sus_llaves_el_token_nuevo_se_acepta ... ok
test r2_todo_token_que_no_cumple_recibe_401_con_el_motivo_en_la_traza_y_sin_el_token ... ok
test r4_sin_llaves_y_con_el_jwks_fallando_responde_503_nunca_401 ... ok
test r4_con_llaves_de_menos_de_24_horas_sigue_verificando_y_avisa ... ok
test r4_la_salud_no_pide_sesion_ni_depende_de_clerk ... ok
test r3_cincuenta_peticiones_piden_el_jwks_una_vez_y_otra_a_los_61_minutos ... ok
test r3_cien_kid_desconocidos_en_un_minuto_piden_el_jwks_como_mucho_una_vez_mas ... ok
test r4_si_el_jwks_no_responde_en_3_segundos_se_rinde ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.27s

     Running tests/auth_usuario.rs (api/target/debug/build/tracker-api/abc5aaec17ff025c/out/auth_usuario-abc5aaec17ff025c)

running 7 tests
test r1_yo_solo_acepta_get ... ok
test r6_sin_vinculo_sin_usuario_inactivo_o_sin_rol_responden_403_sin_acceso ... ok
test r7_el_extractor_entrega_id_rol_efectivo_y_clientes_activos ... ok
test r11_monitoreo_sin_segundo_factor_recibe_403_en_toda_ruta_con_sesion ... ok
test r12_cada_guarda_deja_pasar_solo_a_sus_roles ... ok
test r1_yo_devuelve_nombre_correo_rol_y_clientes_sin_cache ... ok
test r13_el_escenario_importado_entra_como_dice_la_tabla ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.82s

     Running tests/calidad.rs (api/target/debug/build/tracker-api/8279dcbb7c77ceb4/out/calidad-8279dcbb7c77ceb4)

running 26 tests
test ci_gitleaks_fija_la_version_y_el_sha256_sin_la_accion_de_pago ... ok
test ci_las_acciones_van_fijadas_por_sha_con_su_version ... ok
test ci_los_checkout_no_guardan_el_token_en_disco ... ok
test r13_init_config_prueba_api_y_web ... ok
test r13_init_config_instala_con_el_lockfile_congelado ... ok
test r13_init_config_compila_api_y_web ... ok
test ci_zizmor_bloquea_si_encuentra_algo ... ok
test r13_init_config_revisa_el_formato_de_rust_y_de_web ... ok
test r13_init_config_revisa_los_tipos_de_web ... ok
test ci_zizmor_revisa_los_workflows_sin_red_con_version_fijada ... ok
test r14_el_ci_corre_en_cada_pr_y_en_cada_push_a_main ... ok
test r13_init_config_revisa_el_lint_de_api_y_web_sin_avisos ... ok
test r14_el_job_de_init_sh_levanta_las_dos_bases_y_corre_init_sh ... ok
test r14_la_auditoria_semanal_bloquea_por_api_y_web_con_la_auditoria_de_init_sh ... ok
test ci_cargo_deny_bloquea_si_encuentra_algo ... ok
test ci_cargo_deny_revisa_api_con_su_deny_toml_y_version_fijada ... ok
test r14_rust_toolchain_fija_la_version_de_stack_md_con_clippy_y_rustfmt ... ok
test r13_la_auditoria_de_init_sh_corre_cargo_audit_y_pnpm_audit_y_no_legacy ... ok
test r13_la_auditoria_de_init_sh_falla_si_cargo_audit_encuentra_algo ... ok
test r13_la_auditoria_de_init_sh_falla_si_pnpm_audit_encuentra_algo ... ok
test r13_la_auditoria_de_init_sh_respeta_audit_level ... ok
test ci_gitleaks_no_ejecuta_un_binario_con_otro_sha256 ... ok
test ci_gitleaks_revisa_todo_el_historial_con_el_binario_verificado ... ok
test ci_gitleaks_bloquea_si_encuentra_un_secreto ... ok
test ci_la_cache_de_cargo_no_cuela_otra_version_de_cargo_audit_ni_de_cargo_deny ... ok
test r14_la_auditoria_semanal_revisa_legacy_y_solo_avisa ... ok

test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s

     Running tests/clerk_cli.rs (api/target/debug/build/tracker-api/03509c06dc2b10ab/out/clerk_cli-03509c06dc2b10ab)

running 21 tests
test r19_real_importa_un_usuario_y_su_contrasena_entra ... ignored, llama a la instancia de desarrollo de Clerk: scripts/clerk-prueba-real
test r21_solo_acepta_bcrypt_2y_2a_2b_coste_04_a_15_y_53_caracteres ... ok
test r21_la_huella_es_el_sha256_en_hexadecimal_del_hash ... ok
test r19_si_ya_existe_en_clerk_lo_vincula_sin_crear_otro ... ok
test r20_sin_vinculos_termina_con_1_sin_llamar_a_clerk ... ok
test r20_sincronizar_hace_en_clerk_solo_lo_que_cambio ... ok
test r23_ni_hashes_ni_correos_ni_la_clave_ni_respuestas_de_clerk_en_la_salida ... ok
test r19_con_simular_no_cambia_clerk_ni_la_base ... ok
test r24_retry_after_se_respeta_hasta_30_segundos ... ok
test r22_un_usuario_creado_sin_vinculo_se_vincula_sin_crear_otro ... ok
test r19_importar_crea_el_usuario_con_external_id_correo_y_digest_y_lo_vincula ... ok
test r21_un_hash_no_importable_no_llama_a_clerk_y_marca_el_usuario ... ok
test r22_la_segunda_corrida_seguida_no_cambia_nada_en_clerk ... ok
test r19_usuario_inexistente_inactivo_o_ya_vinculado_termina_con_2 ... ok
test r20_con_simular_no_cambia_clerk_ni_la_base ... ok
test r25_variables_y_argumentos_invalidos_terminan_con_1_sin_conectarse ... ok
test r24_un_404_con_vinculo_es_vinculo_no_encontrado_y_no_crea_otro ... ok
test r24_otro_estado_marca_el_usuario_y_sigue_con_los_demas ... ok
test r24_otra_corrida_en_curso_termina_con_4_sin_llamar_a_clerk ... ok
test r24_con_429_espera_y_reintenta_hasta_3_veces ... ok
test r24_si_clerk_no_responde_se_detiene_con_1_y_guarda_lo_terminado ... ok

test result: ok. 20 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 13.52s

     Running tests/config.rs (api/target/debug/build/tracker-api/7209a3216cbf195e/out/config-7209a3216cbf195e)

running 6 tests
test r11_config_sin_database_url_devuelve_el_error_con_el_nombre ... ok
test r11_config_api_addr_invalida_nombra_la_variable ... ok
test r11_config_completa_usa_127_0_0_1_8080_si_no_hay_api_addr ... ok
test r11_sin_database_url_el_binario_termina_con_error_que_nombra_la_variable ... ok
test r11_database_url_vacia_cuenta_como_faltante ... ok
test r11_database_url_que_no_es_de_postgres_falla_y_nombra_la_variable ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/entorno_dev.rs (api/target/debug/build/tracker-api/811e5cb1ac60d1e8/out/entorno_dev-811e5cb1ac60d1e8)

running 6 tests
test r15_legacy_db_corre_la_version_de_produccion ... ok
test r15_ningun_compose_ni_workflow_usa_otra_imagen_de_mariadb ... ok
test r8_mariadb_es_12_3_4_con_el_esquema_y_el_seed_de_bitacora ... ok
test r8_postgres_es_18_con_postgis_3_7_y_las_migraciones_de_db_migrations ... ok
test r8_compose_reporta_sanas_db_y_legacy_db ... ok
test r8_las_bases_solo_se_publican_en_127_0_0_1 ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s

     Running tests/esquema_indices.rs (api/target/debug/build/tracker-api/2ca5d17602dbc69f/out/esquema_indices-2ca5d17602dbc69f)

running 4 tests
test r24_toda_clave_foranea_tiene_un_indice_que_empieza_por_su_columna ... ok
test r24_las_4_de_0003_llevan_el_nombre_de_produccion ... ok
test r24_r25_el_intervalo_del_dia_usa_el_fin_de_viajes_vigentes ... ok
test r24_no_queda_el_indice_que_repite_a_uq_viaje_tramo ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s

     Running tests/esquema_paridad.rs (api/target/debug/build/tracker-api/e83755dad8ff486f/out/esquema_paridad-e83755dad8ff486f)

running 23 tests
test r1_cada_tabla_tiene_las_mismas_columnas ... ok
test r3_cada_updated_at_con_on_update_en_mariadb_tiene_su_trigger ... ok
test r3_cambiar_solo_mayusculas_tambien_cuenta_como_cambio ... ok
test r1_las_migraciones_crean_las_mismas_tablas_que_01_schema ... ok
test r2_los_enum_tienen_los_mismos_valores_en_el_mismo_orden ... ok
test r1_las_mismas_claves_foraneas_con_su_on_delete ... ok
test r2_cada_columna_tiene_el_tipo_traducido_su_nulidad_y_su_default ... ok
test r1_las_mismas_claves_unicas_e_indices_con_su_nombre ... ok
test r1_las_mismas_claves_primarias ... ok
test r3_un_update_que_no_cambia_nada_no_toca_updated_at ... ok
test r3_actualizar_una_fila_pone_updated_at_a_la_hora_de_la_actualizacion ... ok
test r4_el_readme_lista_cada_diferencia_con_su_archivo_y_linea_php ... ok
test r2_las_tablas_aceptan_todas_las_filas_del_seed_legacy ... ok
test r7_dos_correos_que_solo_difieren_en_mayusculas_chocan_en_la_clave_unica ... ok
test r6_postgis_queda_habilitada_al_migrar_una_base_vacia ... ok
test r5_operadores_pertenece_a_clientes_y_unidades_apunta_a_operadores ... ok
test r7_la_collation_ci_ai_ignora_mayusculas_y_acentos ... ok
test r3_un_updated_at_explicito_y_distinto_se_respeta ... ok
test r7_las_columnas_unicas_o_buscadas_por_texto_usan_ci_ai ... ok
test r4_las_columnas_que_usa_el_php_existen_con_su_tipo ... ok
test r5_un_operador_nuevo_queda_activo_y_su_updated_at_se_toca_solo ... ok
test r7_buscar_con_igual_o_like_ignora_mayusculas_y_acentos ... ok
test r5_operadores_tiene_sus_columnas_y_activo_es_verdadero_por_defecto ... ok

test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.00s

     Running tests/importador_cli.rs (api/target/debug/build/tracker-api/4a073dafdc5c46bb/out/importador_cli-4a073dafdc5c46bb)

running 13 tests
test r2_acepta_mariadb_y_postgresql_como_esquemas ... ok
test r2_sin_database_url_termina_con_1_sin_conectarse ... ok
test r2_sin_legacy_database_url_termina_con_1_sin_conectarse ... ok
test r2_el_servidor_sin_subcomando_no_pide_legacy_database_url ... ok
test r2_variables_vacias_cuentan_como_faltantes ... ok
test r2_url_con_esquema_equivocado_termina_con_1_sin_repetir_el_valor ... ok
test r2_modo_u_opcion_invalidos_muestran_el_uso_y_terminan_con_1 ... ok
test r3_base_que_no_escucha_termina_con_1_y_nombra_la_base ... ok
test r3_mariadb_que_rechaza_la_conexion_termina_con_1_y_nombra_la_base ... ok
test r3_postgres_que_rechaza_la_conexion_termina_con_1_y_nombra_la_base ... ok
test r24_con_otra_corrida_en_curso_termina_con_4_sin_tocar_nada ... ok
test r3_consulta_que_falla_a_media_corrida_revierte_todo_y_termina_con_1 ... ok
test r1_importar_completo_e_incremental_terminan_con_0_sin_abrir_el_servidor ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.03s

     Running tests/importador_conversion.rs (api/target/debug/build/tracker-api/24870ca120e89050/out/importador_conversion-24870ca120e89050)

running 7 tests
test r9_json_conserva_el_valor ... ok
test r9_tipos_de_postgres_que_entiende_el_importador ... ok
test r8_datetime_se_lee_con_el_desfase_fijo_menos_6 ... ok
test r9_enum_booleanos_numeros_y_texto_se_convierten_sin_perdida ... ok
test r9_valores_que_no_caben_no_se_convierten_en_silencio ... ok
test r9_enum_boolean_json_numeros_y_texto_llegan_iguales ... ok
test r8_datetime_timestamp_y_date_llegan_como_el_mismo_instante ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.39s

     Running tests/importador_datos.rs (api/target/debug/build/tracker-api/2440ec3b6309e7e7/out/importador_datos-2440ec3b6309e7e7)

running 11 tests
test r13_huerfanas_cascade_o_restrict_y_duplicados_terminan_con_2 ... ok
test r10_sin_auto_increment_en_el_origen_usa_max_mas_uno ... ok
test r11_created_at_y_updated_at_llegan_tal_cual ... ok
test r13_en_incremental_un_choque_con_una_fila_que_ya_estaba_termina_con_2 ... ok
test r10_mismas_claves_e_identidades_que_siguen_al_origen ... ok
test r12_un_nulo_en_una_columna_obligatoria_de_postgres_termina_con_2 ... ok
test r12_valores_que_postgres_no_guarda_terminan_con_2_y_se_listan_todos ... ok
test r14_corrige_los_cuatro_casos_y_termina_normalmente ... ok
test r13_con_codigo_2_las_identidades_quedan_como_antes ... ok
test r11_fuera_de_una_corrida_tocar_updated_at_sigue_funcionando ... ok
test r15_ni_el_reporte_ni_la_salida_ni_las_trazas_llevan_valores ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.80s

     Running tests/importador_esquema.rs (api/target/debug/build/tracker-api/c707b26b87b6a41c/out/importador_esquema-c707b26b87b6a41c)

running 9 tests
test r6_columna_not_null_sin_default_que_falta_en_el_origen_termina_con_2 ... ok
test r5_columna_del_origen_que_no_existe_en_postgres_termina_con_2 ... ok
test r5_las_tablas_migracion_backup_se_ignoran ... ok
test r4_basta_una_cuenta_con_solo_select_y_el_origen_queda_igual ... ok
test r5_tabla_del_origen_fuera_del_catalogo_termina_con_2_sin_escribir ... ok
test r7_una_fk_ajena_sin_arrastre_solo_impide_el_modo_completo ... ok
test r6_sin_las_columnas_del_planificador_usa_sus_default_y_las_lista ... ok
test r7_una_fk_ajena_hacia_el_catalogo_impide_vaciarlo ... ok
test r7_tablas_fuera_del_catalogo_no_se_tocan ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.14s

     Running tests/importador_modos.rs (api/target/debug/build/tracker-api/bd479cdfa6f95dfd/out/importador_modos-bd479cdfa6f95dfd)

running 8 tests
test r20_sin_corrida_previa_el_incremental_trae_todo ... ok
test r20_no_reescribe_las_filas_que_no_cambiaron ... ok
test r20_por_updated_at_solo_lee_la_ventana_y_las_demas_se_recargan ... ok
test r22_cada_corrida_queda_registrada_y_solo_las_correctas_llevan_marca ... ok
test r19_completo_deja_exactamente_las_filas_del_snapshot ... ok
test r21_una_tabla_por_updated_at_que_no_cuadra_se_recarga_y_se_anota ... ok
test r19_completo_sobre_un_origen_vacio_vacia_el_catalogo ... ok
test r23_dos_corridas_seguidas_sin_cambios_dejan_lo_mismo ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.69s

     Running tests/importador_produccion.rs (api/target/debug/build/tracker-api/85910e5afeadefda/out/importador_produccion-85910e5afeadefda)

running 10 tests
test r12_los_limites_de_una_fecha_plausible ... ok
test r9_las_tablas_excluidas_no_se_leen_se_avisan_con_su_motivo_y_quedan_vacias ... ok
test r14_el_origen_de_desarrollo_importa_con_0_y_lista_las_columnas_que_no_tiene ... ok
test r11_una_unica_de_expresion_bloquea_antes_de_leer_filas ... ok
test r10_una_fila_que_apunta_por_restrict_a_una_omitida_termina_con_2 ... ok
test r12_una_fecha_implausible_se_copia_tal_cual_y_se_observa ... ok
test r10_la_omision_sigue_la_cadena_cascade_a_cualquier_profundidad ... ok
test r11_un_choque_en_una_unica_parcial_termina_con_2_y_solo_cuentan_las_que_cumplen ... ok
test r13_la_estructura_de_produccion_con_datos_sinteticos_importa_con_0 ... ok
test r10_una_huerfana_cascade_se_omite_con_sus_dependientes_y_se_reporta ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.49s

     Running tests/importador_verificacion.rs (api/target/debug/build/tracker-api/a341e0020d30b32f/out/importador_verificacion-a341e0020d30b32f)

running 9 tests
test r16_cada_tabla_cuadra_en_conteo_y_huella_antes_de_confirmar ... ok
test r18_un_json_distinto_tambien_descuadra ... ok
test r16_la_huella_no_depende_del_orden_y_ve_cualquier_columna ... ok
test r18_en_incremental_tras_recargar_si_sigue_sin_cuadrar_termina_con_3 ... ok
test r18_tras_un_codigo_3_en_incremental_con_recarga_las_identidades_quedan_como_antes ... ok
test r3_si_falla_el_commit_las_identidades_quedan_como_antes ... ok
test r18_si_una_huella_no_cuadra_revierte_todo_y_termina_con_3 ... ok
test r18_tras_un_codigo_3_las_identidades_quedan_como_antes ... ok
test r17_imprime_una_linea_por_tabla_y_escribe_el_reporte_json ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.96s

     Running tests/importador_volumen.rs (api/target/debug/build/tracker-api/5f62bd7f8f0d8a29/out/importador_volumen-5f62bd7f8f0d8a29)

running 1 test
test r25_el_volumen_tiene_las_filas_pedidas_es_determinista_e_importable ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.41s

     Running tests/lectura_aislamiento.rs (api/target/debug/build/tracker-api/8407a53e4b47b756/out/lectura_aislamiento-8407a53e4b47b756)

running 12 tests
test r21_e1_seguimiento_con_cliente_ajeno_no_se_ve_aunque_su_despacho_sea_propio ... ok
test r19_e2_una_unidad_de_otro_cliente_no_se_asocia_al_viaje_ni_al_despacho ... ok
test r17_e2_seguimiento_no_entrega_el_id_de_un_despacho_invisible_o_de_otro_cliente ... ok
test r21_e1_la_funcion_de_origen_no_expone_ids_ajenos ... ok
test r21_e1_e2_origen_ambiguo_exige_todos_los_clientes_y_excluye_unidad_ajena ... ok
test r20_cada_funcion_de_db_con_todos_bajo_un_lector_solo_da_sus_filas ... ok
test r21_un_cliente_ve_seguimiento_y_origen_destino_por_su_despacho ... ok
test r18_e1_e2_origen_destino_por_http_solo_con_despacho_y_unidad_del_mismo_cliente ... ok
test r21_e1_origen_destino_con_cliente_ajeno_no_se_ve_aunque_su_despacho_sea_propio ... ok
test r19_r20_las_cargas_por_id_respetan_el_filtro_de_cliente ... ok
test r18_r21_e1_un_vinculo_explicito_prevalece_sobre_el_texto ... ok
test r19_ambos_roles_solo_reciben_filas_conteos_y_facetas_propios ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.85s

     Running tests/lectura_campos_internos.rs (api/target/debug/build/tracker-api/bab1bb4b77557616/out/lectura_campos_internos-bab1bb4b77557616)

running 2 tests
test r7_e3_el_filtro_monitorista_es_403_para_los_roles_cliente ... ok
test r5_r12_r13_r17_e3_los_roles_cliente_no_reciben_campos_internos ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.67s

     Running tests/lectura_comun.rs (api/target/debug/build/tracker-api/1d8f1249df4175c8/out/lectura_comun-1d8f1249df4175c8)

running 12 tests
test r1_sin_llaves_de_clerk_es_503 ... ok
test r1_sin_token_es_401_y_no_consulta_la_base ... ok
test r1_otro_metodo_es_405_sin_consultar_la_base ... ok
test r2_un_parametro_invalido_es_400_antes_de_resolver_el_acceso ... ok
test r3_sin_postgresql_es_503 ... ok
test r4_instantes_con_el_desfase_de_mexico_fechas_booleanos_y_nulos ... ok
test r1_sin_rol_efectivo_es_403_y_monitoreo_sin_doble_factor_tambien ... ok
test r3_con_el_pool_cerrado_es_503 ... ok
test r2_los_formatos_validos_se_aceptan ... ok
test r3_una_tabla_que_falta_es_500_sin_texto_de_la_base ... ok
test r1_los_cuatro_roles_entran_con_json_y_no_store ... ok
test r2_parametro_desconocido_repetido_vacio_o_fuera_de_formato_es_400 ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.98s

     Running tests/lectura_openapi.rs (api/target/debug/build/tracker-api/605d9571a533a79a/out/lectura_openapi-605d9571a533a79a)

running 4 tests
test r27_el_contrato_de_la_web_esta_al_dia ... ok
test r26_openapi_31_con_operaciones_unicas_sesion_parametros_y_errores ... ok
test r26_e3_campos_de_incidencia_omitidos_para_clientes_y_nulos_para_monitoreo ... ok
test r26_cli_sin_entorno_y_http_con_sesion_entregan_el_mismo_documento ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.12s

     Running tests/lectura_paridad.rs (api/target/debug/build/tracker-api/5583eba007ef2f84/out/lectura_paridad-5583eba007ef2f84)

running 3 tests
test r15_r22_r23_kpis_del_dia_desde_las_fotografias_sin_filtrar_por_cliente ... ok
test r13_r23_papelera_tambien_fuera_del_detalle_y_parametros_antes_tolerados ... ok
test r22_r23_e4_cada_fotografia_con_su_usuario_y_las_correcciones_de_v2 ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.31s

     Running tests/lectura_recursos.rs (api/target/debug/build/tracker-api/0848236a56da2c2f/out/lectura_recursos-0848236a56da2c2f)

running 11 tests
test r12_despacho_por_dia_local_o_inicio_aun_en_papelera_y_sin_firma ... ok
test r14_unidades_activas_por_economico_cliente_obligatorio_y_lista_vacia ... ok
test r11_resumen_de_todas_las_paginas_y_facetas_sin_el_filtro_unidad ... ok
test r13_detalle_incluye_cancelados_pero_los_excluye_de_agregados ... ok
test r13_mismo_404_para_id_invalido_ausente_eliminado_invisible_o_ajeno ... ok
test r6_r10_r15_kpis_del_dia_solo_tramos_visibles_y_retrasos_al_mediodia ... ok
test r18_origen_destino_orden_desempates_y_despacho_en_papelera ... ok
test r12_tramo_completo_catalogo_unicode_e_incidencias_por_fecha_e_id ... ok
test r17_seguimiento_por_cliente_efectivo_despachos_fechas_e_incidencias ... ok
test r16_despachos_visibles_orden_filtros_y_lectores_por_usuario ... ok
test r11_facetas_limitadas_a_las_primeras_dos_mil_unidades_en_orden ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.31s

     Running tests/legacy_fotografias.rs (api/target/debug/build/tracker-api/b9a66367d1c7a1c4/out/legacy_fotografias-b9a66367d1c7a1c4)

running 9 tests
test r22_las_listas_vacias_se_distinguen_de_las_llenas ... ok
test r21_un_inventario_que_no_coincide_se_nombra ... ok
test r18_una_fotografia_vieja_o_incompleta_se_nombra ... ok
test r21_sesion_roles_y_cors_coinciden_con_lo_que_respondio_el_php ... ok
test r19_las_fotografias_anotan_cada_reemplazo_y_los_logins_no_guardan_tokens ... ok
test r22_el_escenario_tiene_datos_para_cada_lectura_y_correos_reservados ... ok
test r17_cada_lectura_tiene_sus_casos_minimos_y_una_fotografia_por_caso ... ok
test r18_cada_fotografia_esta_completa_y_al_dia ... ok
test r24_el_escenario_con_la_fecha_ancla_se_importa_completo ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.10s

     Running tests/legacy_grabacion.rs (api/target/debug/build/tracker-api/c1223c664dcac4c7/out/legacy_grabacion-c1223c664dcac4c7)

running 9 tests
test r15_el_php_ve_la_fecha_ancla_sobre_el_escenario_recien_creado ... ignored, graba contra compose.fixtures.yml
test r20_una_lectura_que_cambia_la_base_falla_y_la_que_escribe_anota_sus_efectos ... ignored, graba contra compose.fixtures.yml
test r23_verificar_regraba_aparte_y_sale_con_0_solo_si_todo_es_igual ... ignored, graba contra compose.fixtures.yml
test r25_los_archivos_que_no_son_endpoint_responden_lo_que_dice_su_clase ... ignored, graba contra compose.fixtures.yml
test r15_compose_fixtures_tiene_su_mariadb_y_las_apps_de_legacy_sin_cambios ... ok
test r19_una_respuesta_que_no_es_json_queda_como_texto_sin_tokens ... ok
test r19_quita_el_bom_y_reemplaza_jwt_hora_de_php_y_lo_declarado ... ok
test r16_una_opcion_desconocida_sale_con_1_y_muestra_el_uso_sin_llamar_a_docker ... ok
test r16_no_usa_variables_de_conexion_y_solo_nombra_compose_fixtures ... ok

test result: ok. 5 passed; 0 failed; 4 ignored; 0 measured; 0 filtered out; finished in 0.09s

     Running tests/legacy_inventario.rs (api/target/debug/build/tracker-api/f8d59d2b5aec1a62/out/legacy_inventario-f8d59d2b5aec1a62)

running 26 tests
test r10_cada_duplicada_nombra_un_id_que_la_lleva_de_vuelta ... ok
test r11_sin_filtro_cliente_si_y_solo_si_un_rol_de_cliente_lee_sin_filtro ... ok
test r12_regla_de_oro_si_y_solo_si_un_rol_de_cliente_escribe_lo_de_monitoreo ... ok
test r14_cada_tipo_de_secreto_se_detecta_sin_repetir_el_valor ... ok
test r4_los_literales_se_detectan_en_comparaciones_arreglos_y_case ... ok
test r5_un_id_malo_un_valor_fuera_de_vocabulario_y_un_detalle_huerfano_se_nombran ... ok
test r2_la_huella_de_cada_archivo_es_la_de_la_tabla ... ok
test r10_a_r13_las_marcas_que_faltan_o_sobran_se_nombran ... ok
test r2_un_archivo_que_cambio_se_nombra ... ok
test r1_los_archivos_php_de_legacy_son_los_de_la_tabla_archivos ... ok
test r1_un_archivo_que_falta_y_una_fila_sin_archivo_se_nombran ... ok
test r5_cada_fila_del_indice_esta_completa_y_tiene_detalle ... ok
test r8_una_feature_inexistente_y_un_retiro_sin_motivo_se_nombran ... ok
test r8_la_feature_de_cada_endpoint_existe ... ok
test r6_el_ejemplo_de_un_endpoint_con_fotografias_nombra_una_que_existe ... ok
test r9_un_servicio_sin_fila_y_una_fila_incompleta_se_nombran ... ok
test r7_una_escritura_o_un_ddl_sin_inventario_se_nombran ... ok
test r6_un_campo_vacio_una_columna_inexistente_y_una_cita_mala_se_nombran ... ok
test r4_cada_literal_de_un_selector_esta_en_el_indice_o_justificado ... ok
test r9_cada_servicio_externo_de_legacy_tiene_su_fila ... ok
test r7_cada_escritura_sql_de_legacy_esta_en_el_inventario ... ok
test r13_marcas_de_sesion_cors_diagnostico_y_privilegios ... ok
test r14_ni_el_inventario_ni_casos_ni_fotografias_tienen_secretos ... ok
test r6_cada_detalle_tiene_sus_campos_su_esquema_y_citas_que_existen ... ok
test r3_la_clase_de_cada_archivo_es_coherente ... ok
test r3_una_clase_incoherente_se_nombra ... ok

test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.67s

     Running tests/produccion_esquema.rs (api/target/debug/build/tracker-api/d9dd9fafe111b13a/out/produccion_esquema-d9dd9fafe111b13a)

running 6 tests
test r5_la_regla_de_ancho_distingue_lo_que_cabe_de_lo_que_no ... ok
test r8_las_mismas_foraneas_que_produccion_con_su_on_delete ... ok
test r5_ninguna_columna_es_mas_estrecha_que_en_produccion ... ok
test r6_las_columnas_que_produccion_no_tiene_admiten_null_sin_default ... ok
test r7_las_mismas_unicas_que_produccion_con_el_texto_en_ci_ai ... ok
test r4_las_columnas_de_produccion_existen_con_su_tipo_y_sus_restricciones ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.59s

     Running tests/produccion_volcado.rs (api/target/debug/build/tracker-api/130a143fc1b78067/out/produccion_volcado-130a143fc1b78067)

running 9 tests
test r3_los_fixtures_de_esta_feature_solo_usan_correos_de_example_com_o_local ... ok
test r2_la_estructura_solo_tiene_create_table_y_alter_table_sin_definer_ni_contadores ... ok
test r1_un_volcado_que_no_existe_termina_con_error_sin_crear_la_salida ... ok
test r1_una_opcion_desconocida_termina_con_error_y_muestra_el_uso ... ok
test r1_un_volcado_sin_create_table_termina_con_error_sin_tocar_la_salida ... ok
test r1_solo_saca_create_table_y_alter_table_sin_valores_en_ninguna_salida ... ok
test r1_una_salida_que_no_pasaria_r2_termina_con_error_sin_tocar_la_salida ... ok
test r3_ningun_archivo_versionado_trae_los_datos_de_un_volcado ... ok
test r2_la_estructura_carga_en_mariadb_12_3_4_y_deja_sus_tablas_sin_filas ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s

     Running tests/salud.rs (api/target/debug/build/tracker-api/162b6451d1eaae79/out/salud-162b6451d1eaae79)

running 5 tests
test r9_salud_solo_acepta_get ... ok
test r9_el_binario_sirve_la_salud_en_api_addr ... ok
test r9_salud_responde_200_con_estado_ok_y_base_ok ... ok
test r10_salud_responde_503_si_postgres_no_contesta_en_2_segundos ... ok
test r10_salud_responde_503_sin_detalles_si_postgres_rechaza_la_conexion ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.03s

     Running tests/viajes_listado.rs (api/target/debug/build/tracker-api/a57c2fe1864726a7/out/viajes_listado-a57c2fe1864726a7)

running 6 tests
test r5_forma_del_listado_y_campos_de_cada_viaje ... ok
test r6_solo_viajes_y_tramos_visibles_en_listado_conteos_filtros_y_orden ... ok
test r8_cinco_ordenes_con_sus_desempates_y_el_id_al_final ... ok
test r10_cada_condicion_del_retraso_con_el_reloj_de_la_api ... ok
test r7_cada_filtro_por_separado_y_todos_a_la_vez ... ok
test r9_cada_viaje_una_sola_vez_en_las_paginas_de_los_cinco_ordenes ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.63s

   Doc-tests tracker_api

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ vitest run

 RUN  v5.1.2 <repositorio>/web


 Test Files  37 passed (37)
      Tests  197 passed (197)
   Start at  10:48:55
   Duration  7.57s (tests 40%, import 33%, environment 22%, transform 3%, worker 1%)

    Isolate  37 workers spawned · ~255ms startup each (spawn + environment, per file)
             at least ~2.10s faster with isolate: false — reuses workers across files instead of one per file

✅ Tests pasados (104 s)

→ Lint...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.27s
$ oxlint --deny-warnings
✅ Lint sin errores

→ Formato...
→ oxfmt (JS/TS y web): 321 archivo(s)
→ rustfmt (Rust): 116 archivo(s)
→ shfmt (Shell): 2 archivo(s)
AVISO sin formateador automático: Dockerfile (1), SQL (13). Los formatea el agente con la skill harness-code-format
OK formato al día
✅ Código con formato

→ Typecheck...
$ tsc --noEmit
✅ Typecheck sin errores

→ Auditoría de dependencias...
    Fetching advisory database from `https://github.com/RustSec/advisory-db.git`
      Loaded 1651 security advisories (from ~/.cargo/advisory-db)
    Updating crates.io index
    Scanning api/Cargo.lock for vulnerabilities (249 crate dependencies)
No known vulnerabilities found
✅ Sin vulnerabilidades sobre el umbral (o solo riesgos aceptados y vigentes)

══════════════════════════════════════════
✅ Todo verde. Listo para trabajar.

  Features: 6/24 completadas | 0 pendientes
```
