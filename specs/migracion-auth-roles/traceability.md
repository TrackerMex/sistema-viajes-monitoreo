---
feature: "migracion-auth-roles"
status: approved # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[migracion-auth-roles]]

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | `api/tests/auth_usuario.rs::r1_yo_devuelve_nombre_correo_rol_y_clientes_sin_cache`, `::r1_yo_solo_acepta_get` | `3b52691` feat(migracion-auth-roles): extractor Usuario, guardas y GET /api/v2/auth/yo (R1,R6,R7,R11,R12,R13) |
| R2 | `api/tests/auth_token.rs::r2_todo_token_que_no_cumple_recibe_401_con_el_motivo_en_la_traza_y_sin_el_token`, `::r2_un_token_valido_pasa_con_bearer_sin_importar_mayusculas`, `::r2_el_verificador_entrega_sub_sid_y_el_segundo_factor` | `6a2bd63` feat(migracion-auth-roles): verificador del token de Clerk con JWKS en caché (R2,R3,R4) |
| R3 | `api/tests/auth_token.rs::r3_cincuenta_peticiones_piden_el_jwks_una_vez_y_otra_a_los_61_minutos`, `::r3_cien_kid_desconocidos_en_un_minuto_piden_el_jwks_como_mucho_una_vez_mas`, `::r3_si_clerk_rota_sus_llaves_el_token_nuevo_se_acepta`, `::r3_del_jwks_solo_usa_llaves_rsa_de_firma_rs256_con_kid` | `6a2bd63` feat(migracion-auth-roles): verificador del token de Clerk con JWKS en caché (R2,R3,R4) |
| R4 | `api/tests/auth_token.rs::r4_sin_llaves_y_con_el_jwks_fallando_responde_503_nunca_401`, `::r4_si_el_jwks_no_responde_en_3_segundos_se_rinde`, `::r4_con_llaves_de_menos_de_24_horas_sigue_verificando_y_avisa`, `::r4_tras_una_falla_no_insiste_en_cada_peticion`, `::r4_la_salud_no_pide_sesion_ni_depende_de_clerk` | `6a2bd63` feat(migracion-auth-roles): verificador del token de Clerk con JWKS en caché (R2,R3,R4) |
| R5 | `api/tests/auth_token.rs::r5_sin_las_variables_de_clerk_el_servidor_no_arranca_y_las_nombra`, `::r5_un_valor_que_no_sirve_nombra_la_variable_sin_repetir_el_valor`, `::r5_clerk_issuer_acepta_https_y_http_solo_en_local_y_quita_la_barra_final`, `::r5_las_partes_autorizadas_son_origenes_separados_por_comas`, `::r5_el_servidor_no_lee_clerk_secret_key` | `f8416bd` feat(migracion-auth-roles): CLERK_ISSUER y CLERK_AUTHORIZED_PARTIES obligatorias y validadas (R5) |
| R6 | `api/tests/auth_usuario.rs::r6_sin_vinculo_sin_usuario_inactivo_o_sin_rol_responden_403_sin_acceso` | `3b52691` feat(migracion-auth-roles): extractor Usuario, guardas y GET /api/v2/auth/yo (R1,R6,R7,R11,R12,R13) |
| R7 | `api/tests/auth_usuario.rs::r7_el_extractor_entrega_id_rol_efectivo_y_clientes_activos` | `3b52691` feat(migracion-auth-roles): extractor Usuario, guardas y GET /api/v2/auth/yo (R1,R6,R7,R11,R12,R13) |
| R8 | `api/tests/accesos_cli.rs::r8_el_rol_efectivo_sigue_las_tres_reglas_en_orden`, `::r8_rls_y_la_busqueda_por_clerk_usan_el_mismo_rol_efectivo` | `2dfde41` feat(migracion-auth-roles): rol efectivo en la vista accesos_efectivos, vínculos y decisiones (R8) |
| R9 | `api/tests/accesos_cli.rs::r9_lista_una_fila_por_usuario_ordenada_por_id`, `::r9_con_pendientes_solo_salen_los_pendientes_de_revision`, `::r9_argumentos_invalidos_terminan_con_1_y_el_uso_sin_conectarse` | `2fb7d3e` feat(migracion-auth-roles): tracker-api accesos lista [--pendientes] (R9) |
| R10 | `api/tests/accesos_cli.rs::r10_asignar_guarda_la_decision_con_el_rol_legacy_de_hoy`, `::r10_asignar_reemplaza_la_decision_anterior`, `::r10_argumentos_invalidos_terminan_con_1_y_el_uso_sin_conectarse`, `::r10_usuario_inexistente_inactivo_o_cliente_sin_clientes_termina_con_2` | `584cff9` feat(migracion-auth-roles): tracker-api accesos asignar guarda la decisión con el rol legacy (R10) |
| R11 | `api/tests/auth_usuario.rs::r11_monitoreo_sin_segundo_factor_recibe_403_en_toda_ruta_con_sesion` | `3b52691` feat(migracion-auth-roles): extractor Usuario, guardas y GET /api/v2/auth/yo (R1,R6,R7,R11,R12,R13) |
| R12 | `api/tests/auth_usuario.rs::r12_cada_guarda_deja_pasar_solo_a_sus_roles` | `3b52691` feat(migracion-auth-roles): extractor Usuario, guardas y GET /api/v2/auth/yo (R1,R6,R7,R11,R12,R13) |
| R13 | `api/tests/auth_usuario.rs::r13_el_escenario_importado_entra_como_dice_la_tabla` | `3b52691` feat(migracion-auth-roles): extractor Usuario, guardas y GET /api/v2/auth/yo (R1,R6,R7,R11,R12,R13) |
| R14 | `api/tests/auth_rls.rs::r14_los_roles_existen_sin_login_y_tracker_app_sin_privilegios_especiales`, `::r14_tracker_app_solo_lee_las_26_tablas_y_el_catalogo_de_emergencias`, `::r14_el_rol_que_migra_es_miembro_de_los_dos`, `::r14_migrar_varias_bases_en_paralelo_no_falla_por_los_roles` | `288249a` feat(migracion-auth-roles): roles tracker_app y tracker_importador con solo lectura (R14) |
| R15 | `api/tests/auth_rls.rs::r15_la_transaccion_de_usuario_usa_tracker_app_y_fija_el_usuario`, `::r15_al_revertir_o_soltar_la_transaccion_tampoco_sobreviven` | `a1765e0` feat(migracion-auth-roles): transacción de usuario con SET LOCAL ROLE y tracker.usuario_id (R15) |
| R16 | `api/tests/auth_rls.rs::r16_las_26_tablas_tienen_rls_y_una_politica_de_lectura_para_tracker_app`, `::r16_ninguna_tabla_con_cliente_o_legible_por_tracker_app_queda_fuera_de_la_lista`, `::r16_sin_usuario_o_con_uno_inactivo_o_sin_rol_no_se_ve_ninguna_fila`, `::r16_una_fila_sin_cliente_solo_la_ve_monitoreo` | `b443329` feat(migracion-auth-roles): RLS de lectura en las 26 tablas para tracker_app (R16,R17) |
| R17 | `api/tests/auth_rls.rs::r17_una_consulta_sin_filtro_solo_devuelve_lo_que_el_usuario_puede_ver` | `b443329` feat(migracion-auth-roles): RLS de lectura en las 26 tablas para tracker_app (R16,R17) |
| R18 | `api/tests/auth_rls.rs::r18_quien_no_es_importador_no_puede_usar_tracker_importando`, `::r18_el_importador_conserva_el_updated_at_con_tracker_importando`, `::r18_el_importador_termina_con_codigo_0_con_rls_activado` | `745bc3a` feat(migracion-auth-roles): tracker.importando solo para miembros de tracker_importador (R18) |
| R19 | `api/tests/clerk_cli.rs::r19_importar_crea_el_usuario_con_external_id_correo_y_digest_y_lo_vincula`, `::r19_si_ya_existe_en_clerk_lo_vincula_sin_crear_otro`, `::r19_con_simular_no_cambia_clerk_ni_la_base`, `::r19_usuario_inexistente_inactivo_o_ya_vinculado_termina_con_2`. **Pendiente de Clerk real**: `::r19_real_importa_un_usuario_y_su_contrasena_entra` (`#[ignore]`, `scripts/clerk-prueba-real`) comprueba que la contraseña de siempre entra; no se corrió porque aún no hay cuenta de Clerk | `119d12f` feat(migracion-auth-roles): tracker-api clerk importar y sincronizar (R19,R20,R21,R22,R23,R24,R25) |
| R20 | `api/tests/clerk_cli.rs::r20_sincronizar_hace_en_clerk_solo_lo_que_cambio`, `::r20_sin_vinculos_termina_con_1_sin_llamar_a_clerk`, `::r20_con_simular_no_cambia_clerk_ni_la_base` | `119d12f` feat(migracion-auth-roles): tracker-api clerk importar y sincronizar (R19,R20,R21,R22,R23,R24,R25) |
| R21 | `api/tests/clerk_cli.rs::r21_solo_acepta_bcrypt_2y_2a_2b_coste_04_a_15_y_53_caracteres`, `::r21_la_huella_es_el_sha256_en_hexadecimal_del_hash`, `::r21_un_hash_no_importable_no_llama_a_clerk_y_marca_el_usuario` | `119d12f` feat(migracion-auth-roles): tracker-api clerk importar y sincronizar (R19,R20,R21,R22,R23,R24,R25) |
| R22 | `api/tests/clerk_cli.rs::r22_la_segunda_corrida_seguida_no_cambia_nada_en_clerk`, `::r22_un_usuario_creado_sin_vinculo_se_vincula_sin_crear_otro` | `119d12f` feat(migracion-auth-roles): tracker-api clerk importar y sincronizar (R19,R20,R21,R22,R23,R24,R25) |
| R23 | `api/tests/clerk_cli.rs::r23_ni_hashes_ni_correos_ni_la_clave_ni_respuestas_de_clerk_en_la_salida`, y los campos de cada petición en `::r20_sincronizar_hace_en_clerk_solo_lo_que_cambio` y `::r19_importar_crea_el_usuario_con_external_id_correo_y_digest_y_lo_vincula` | `119d12f` feat(migracion-auth-roles): tracker-api clerk importar y sincronizar (R19,R20,R21,R22,R23,R24,R25) |
| R24 | `api/tests/clerk_cli.rs::r24_retry_after_se_respeta_hasta_30_segundos`, `::r24_con_429_espera_y_reintenta_hasta_3_veces`, `::r24_otro_estado_marca_el_usuario_y_sigue_con_los_demas`, `::r24_un_404_con_vinculo_es_vinculo_no_encontrado_y_no_crea_otro`, `::r24_si_clerk_no_responde_se_detiene_con_1_y_guarda_lo_terminado`, `::r24_otra_corrida_en_curso_termina_con_4_sin_llamar_a_clerk` | `119d12f` feat(migracion-auth-roles): tracker-api clerk importar y sincronizar (R19,R20,R21,R22,R23,R24,R25) |
| R25 | `api/tests/clerk_cli.rs::r25_variables_y_argumentos_invalidos_terminan_con_1_sin_conectarse` | `119d12f` feat(migracion-auth-roles): tracker-api clerk importar y sincronizar (R19,R20,R21,R22,R23,R24,R25) |
| R26 | pendiente | pendiente |
| R27 | pendiente | pendiente |
| R28 | pendiente | pendiente |
| R29 | pendiente | pendiente |
| R30 | pendiente | pendiente |
| R31 | pendiente | pendiente |
| R32 | pendiente | pendiente |
| R33 | pendiente | pendiente |
| R34 | pendiente | pendiente |
| R35 | pendiente | pendiente |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(migracion-auth-roles): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
