---
feature: "migracion-esquema-produccion"
status: approved  # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[migracion-esquema-produccion]]

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | `api/tests/produccion_volcado.rs::r1_solo_saca_create_table_y_alter_table_sin_valores_en_ninguna_salida`, `::r1_un_volcado_que_no_existe_termina_con_error_sin_crear_la_salida`, `::r1_un_volcado_sin_create_table_termina_con_error_sin_tocar_la_salida`, `::r1_una_salida_que_no_pasaria_r2_termina_con_error_sin_tocar_la_salida`, `::r1_una_opcion_desconocida_termina_con_error_y_muestra_el_uso` | `e780eca` feat(migracion-esquema-produccion): scripts/estructura-produccion saca solo la estructura del volcado (R1) |
| R2 | `api/tests/produccion_volcado.rs::r2_la_estructura_solo_tiene_create_table_y_alter_table_sin_definer_ni_contadores`, `::r2_la_estructura_carga_en_mariadb_12_3_4_y_deja_sus_tablas_sin_filas` | `4e03423` feat(migracion-esquema-produccion): la estructura de producción versionada, sin filas (R2) |
| R3 | `api/tests/produccion_volcado.rs::r3_ningun_archivo_versionado_trae_los_datos_de_un_volcado`, `::r3_los_fixtures_de_esta_feature_solo_usan_correos_de_example_com_o_local`; gitleaks en el CI (`.github/workflows/harness.yml`) | `5ed4c18` test(migracion-esquema-produccion): ningún archivo versionado trae datos de un volcado (R3) |
| R4 | `api/tests/produccion_esquema.rs::r4_las_columnas_de_produccion_existen_con_su_tipo_y_sus_restricciones` | `54b0a46` feat(migracion-esquema-produccion): las 7 columnas de producción y contactos.nombre NOT NULL (R4) |
| R5 | `api/tests/produccion_esquema.rs::r5_ninguna_columna_es_mas_estrecha_que_en_produccion`, `::r5_la_regla_de_ancho_distingue_lo_que_cabe_de_lo_que_no` | `761a487` feat(migracion-esquema-produccion): ninguna columna más estrecha que en producción (R5) |
| R6 | `api/tests/produccion_esquema.rs::r6_las_columnas_que_produccion_no_tiene_admiten_null_sin_default` | `936277e` feat(migracion-esquema-produccion): columnas que producción no tiene, NULL sin DEFAULT (R6) |
| R7 | `api/tests/produccion_esquema.rs::r7_las_mismas_unicas_que_produccion_con_el_texto_en_ci_ai` | `a76fec2` feat(migracion-esquema-produccion): las únicas de producción, la de operador solo entre activos (R7) |
| R8 | `api/tests/produccion_esquema.rs::r8_las_mismas_foraneas_que_produccion_con_su_on_delete` | `4692a8b` feat(migracion-esquema-produccion): las FK de producción con su ON DELETE (R8) |
| R9 | `api/tests/importador_produccion.rs::r9_las_tablas_excluidas_no_se_leen_se_avisan_con_su_motivo_y_quedan_vacias`; además `importador_esquema.rs::r5_las_tablas_migracion_backup_se_ignoran` | `0bb2c68` feat(migracion-esquema-produccion): lista de exclusiones con su motivo; import_lote_errores queda vacía (R9) |
| R10 | `api/tests/importador_produccion.rs::r10_una_huerfana_cascade_se_omite_con_sus_dependientes_y_se_reporta`, `importador_produccion.rs::r10_una_fila_que_apunta_por_restrict_a_una_omitida_termina_con_2`, `importador_produccion.rs::r10_la_omision_sigue_la_cadena_cascade_a_cualquier_profundidad`; además `importador_datos.rs::r13_huerfanas_cascade_o_restrict_y_duplicados_terminan_con_2` | `0a63da0` feat(migracion-esquema-produccion): las huérfanas de una FK CASCADE se omiten con sus dependientes (R10); `ac92aa9` test(migracion-esquema-produccion): la omisión sigue la cadena CASCADE a cualquier profundidad (R10) |
| R11 | `api/tests/importador_produccion.rs::r11_un_choque_en_una_unica_parcial_termina_con_2_y_solo_cuentan_las_que_cumplen`, `importador_produccion.rs::r11_una_unica_de_expresion_bloquea_antes_de_leer_filas` | `5f85a21` feat(migracion-esquema-produccion): los choques en una única parcial dan código 2 y una de expresión bloquea (R11) |
| R12 | `api/tests/importador_produccion.rs::r12_los_limites_de_una_fecha_plausible`, `importador_produccion.rs::r12_una_fecha_implausible_se_copia_tal_cual_y_se_observa` | `381044f` feat(migracion-esquema-produccion): las fechas implausibles se copian tal cual y se observan (R12) |
| R13 | `api/tests/importador_produccion.rs::r13_la_estructura_de_produccion_con_datos_sinteticos_importa_con_0`; fixture en `produccion_volcado.rs::r3_los_fixtures_de_esta_feature_solo_usan_correos_de_example_com_o_local` | `86cbc61` test(migracion-esquema-produccion): la estructura de producción con datos sintéticos importa con 0 (R13) |
| R14 | `api/tests/importador_produccion.rs::r14_el_origen_de_desarrollo_importa_con_0_y_lista_las_columnas_que_no_tiene`; además `importador_esquema.rs::r6_sin_las_columnas_del_planificador_usa_sus_default_y_las_lista` | `d2fbb07` test(migracion-esquema-produccion): el origen de desarrollo sigue importando con código 0 (R14) |
| R15 | `api/tests/entorno_dev.rs::r15_legacy_db_corre_la_version_de_produccion`, `::r15_ningun_compose_ni_workflow_usa_otra_imagen_de_mariadb`, `::r8_mariadb_es_12_3_4_con_el_esquema_y_el_seed_de_bitacora` | `0246794` feat(migracion-esquema-produccion): legacy-db con mariadb:12.3.4, la versión de producción (R15) |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(migracion-esquema-produccion): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
