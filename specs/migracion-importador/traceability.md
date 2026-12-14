---
feature: "migracion-importador"
status: approved     # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[migracion-importador]]

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | `api/tests/importador_cli.rs::r1_importar_completo_e_incremental_terminan_con_0_sin_abrir_el_servidor` | `c90c300` feat(migracion-importador): subcomando importar con configuración, errores sin secretos y bloqueo (R1,R2,R3,R24) |
| R2 | `api/tests/importador_cli.rs::r2_sin_legacy_database_url_termina_con_1_sin_conectarse`, `::r2_sin_database_url_termina_con_1_sin_conectarse`, `::r2_variables_vacias_cuentan_como_faltantes`, `::r2_url_con_esquema_equivocado_termina_con_1_sin_repetir_el_valor`, `::r2_acepta_mariadb_y_postgresql_como_esquemas`, `::r2_modo_u_opcion_invalidos_muestran_el_uso_y_terminan_con_1`, `::r2_el_servidor_sin_subcomando_no_pide_legacy_database_url` | `c90c300` feat(migracion-importador): subcomando importar con configuración, errores sin secretos y bloqueo (R1,R2,R3,R24) |
| R3 | `api/tests/importador_cli.rs::r3_mariadb_que_rechaza_la_conexion_termina_con_1_y_nombra_la_base`, `::r3_postgres_que_rechaza_la_conexion_termina_con_1_y_nombra_la_base`, `::r3_base_que_no_escucha_termina_con_1_y_nombra_la_base`, `::r3_consulta_que_falla_a_media_corrida_revierte_todo_y_termina_con_1` | `c90c300` feat(migracion-importador): subcomando importar con configuración, errores sin secretos y bloqueo (R1,R2,R3,R24) |
| R4 | `api/tests/importador_esquema.rs::r4_basta_una_cuenta_con_solo_select_y_el_origen_queda_igual` | `b1689dd` feat(migracion-importador): origen de solo lectura y comparación de esquemas (R4,R5,R6,R7) |
| R5 | `api/tests/importador_esquema.rs::r5_tabla_del_origen_fuera_del_catalogo_termina_con_2_sin_escribir`, `::r5_columna_del_origen_que_no_existe_en_postgres_termina_con_2`, `::r5_las_tablas_migracion_backup_se_ignoran` | `b1689dd` feat(migracion-importador): origen de solo lectura y comparación de esquemas (R4,R5,R6,R7) |
| R6 | `api/tests/importador_esquema.rs::r6_sin_las_columnas_del_planificador_usa_sus_default_y_las_lista`, `::r6_columna_not_null_sin_default_que_falta_en_el_origen_termina_con_2` | `b1689dd` feat(migracion-importador): origen de solo lectura y comparación de esquemas (R4,R5,R6,R7) |
| R7 | `api/tests/importador_esquema.rs::r7_tablas_fuera_del_catalogo_no_se_tocan`, `::r7_una_fk_ajena_hacia_el_catalogo_impide_vaciarlo`, `::r7_una_fk_ajena_sin_arrastre_solo_impide_el_modo_completo` | `b1689dd` feat(migracion-importador): origen de solo lectura y comparación de esquemas (R4,R5,R6,R7) |
| R8 | `api/tests/importador_conversion.rs::r8_datetime_se_lee_con_el_desfase_fijo_menos_6`, `::r8_datetime_timestamp_y_date_llegan_como_el_mismo_instante` | `9937987` test(migracion-importador): conversión de fechas con -06:00 fijo, ENUM, booleanos, JSON, números y texto (R8,R9) |
| R9 | `api/tests/importador_conversion.rs::r9_enum_booleanos_numeros_y_texto_se_convierten_sin_perdida`, `::r9_json_conserva_el_valor`, `::r9_tipos_de_postgres_que_entiende_el_importador`, `::r9_valores_que_no_caben_no_se_convierten_en_silencio`, `::r9_enum_boolean_json_numeros_y_texto_llegan_iguales` | `9937987` test(migracion-importador): conversión de fechas con -06:00 fijo, ENUM, booleanos, JSON, números y texto (R8,R9) |
| R10 | `api/tests/importador_datos.rs::r10_mismas_claves_e_identidades_que_siguen_al_origen`, `::r10_sin_auto_increment_en_el_origen_usa_max_mas_uno` | `940e104` test(migracion-importador): modo completo, claves e identidades y fechas de control (R19,R10,R11) |
| R11 | `api/tests/importador_datos.rs::r11_created_at_y_updated_at_llegan_tal_cual`, `::r11_fuera_de_una_corrida_tocar_updated_at_sigue_funcionando` | `940e104` test(migracion-importador): modo completo, claves e identidades y fechas de control (R19,R10,R11) |
| R12 | `api/tests/importador_datos.rs::r12_valores_que_postgres_no_guarda_terminan_con_2_y_se_listan_todos` | `d4b48d2` feat(migracion-importador): datos que no se importan tal cual y reporte sin valores (R12,R13,R14,R15) |
| R13 | `api/tests/importador_datos.rs::r13_huerfanas_cascade_o_restrict_y_duplicados_terminan_con_2` | `d4b48d2` feat(migracion-importador): datos que no se importan tal cual y reporte sin valores (R12,R13,R14,R15) |
| R14 | `api/tests/importador_datos.rs::r14_corrige_los_cuatro_casos_y_termina_normalmente` | `d4b48d2` feat(migracion-importador): datos que no se importan tal cual y reporte sin valores (R12,R13,R14,R15) |
| R15 | `api/tests/importador_datos.rs::r15_ni_el_reporte_ni_la_salida_ni_las_trazas_llevan_valores` | `d4b48d2` feat(migracion-importador): datos que no se importan tal cual y reporte sin valores (R12,R13,R14,R15) |
| R16 | `api/tests/importador_verificacion.rs::r16_cada_tabla_cuadra_en_conteo_y_huella_antes_de_confirmar`, `::r16_la_huella_no_depende_del_orden_y_ve_cualquier_columna` | `867bce3` feat(migracion-importador): huellas por tabla, reporte JSON y reversión si no cuadran (R16,R17,R18) |
| R17 | `api/tests/importador_verificacion.rs::r17_imprime_una_linea_por_tabla_y_escribe_el_reporte_json` | `867bce3` feat(migracion-importador): huellas por tabla, reporte JSON y reversión si no cuadran (R16,R17,R18) |
| R18 | `api/tests/importador_verificacion.rs::r18_si_una_huella_no_cuadra_revierte_todo_y_termina_con_3`, `::r18_en_incremental_tras_recargar_si_sigue_sin_cuadrar_termina_con_3`, `::r18_un_json_distinto_tambien_descuadra` | `867bce3` feat(migracion-importador): huellas por tabla, reporte JSON y reversión si no cuadran (R16,R17,R18) |
| R19 | `api/tests/importador_modos.rs::r19_completo_deja_exactamente_las_filas_del_snapshot`, `::r19_completo_sobre_un_origen_vacio_vacia_el_catalogo` | `940e104` test(migracion-importador): modo completo, claves e identidades y fechas de control (R19,R10,R11) |
| R20 | `api/tests/importador_modos.rs::r20_sin_corrida_previa_el_incremental_trae_todo`, `::r20_por_updated_at_solo_lee_la_ventana_y_las_demas_se_recargan`, `::r20_no_reescribe_las_filas_que_no_cambiaron` | `baad660` test(migracion-importador): incremental con ventana y recarga, registro de corridas e idempotencia (R20,R21,R22,R23) |
| R21 | `api/tests/importador_modos.rs::r21_una_tabla_por_updated_at_que_no_cuadra_se_recarga_y_se_anota` | `baad660` test(migracion-importador): incremental con ventana y recarga, registro de corridas e idempotencia (R20,R21,R22,R23) |
| R22 | `api/tests/importador_modos.rs::r22_cada_corrida_queda_registrada_y_solo_las_correctas_llevan_marca` | `baad660` test(migracion-importador): incremental con ventana y recarga, registro de corridas e idempotencia (R20,R21,R22,R23) |
| R23 | `api/tests/importador_modos.rs::r23_dos_corridas_seguidas_sin_cambios_dejan_lo_mismo` | `baad660` test(migracion-importador): incremental con ventana y recarga, registro de corridas e idempotencia (R20,R21,R22,R23) |
| R24 | `api/tests/importador_cli.rs::r24_con_otra_corrida_en_curso_termina_con_4_sin_tocar_nada` | `c90c300` feat(migracion-importador): subcomando importar con configuración, errores sin secretos y bloqueo (R1,R2,R3,R24) |
| R25 | `api/tests/importador_volumen.rs::r25_el_volumen_tiene_las_filas_pedidas_es_determinista_e_importable` | `0338e9d` feat(migracion-importador): volumen sintético determinista para la línea base (R25) |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(migracion-importador): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
