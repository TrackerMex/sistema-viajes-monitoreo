---
feature: "migracion-inventario-legacy"
status: approved     # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[migracion-inventario-legacy]]

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | `api/tests/legacy_inventario.rs::r1_los_archivos_php_de_legacy_son_los_de_la_tabla_archivos`, `::r1_un_archivo_que_falta_y_una_fila_sin_archivo_se_nombran` | `a04e6c7` feat(migracion-inventario-legacy): archivos PHP de legacy en el inventario (R1) |
| R2 | `api/tests/legacy_inventario.rs::r2_la_huella_de_cada_archivo_es_la_de_la_tabla`, `::r2_un_archivo_que_cambio_se_nombra` | `fd3c9de` feat(migracion-inventario-legacy): huella sha256 de cada archivo PHP (R2) |
| R3 | `api/tests/legacy_inventario.rs::r3_la_clase_de_cada_archivo_es_coherente`, `::r3_una_clase_incoherente_se_nombra` | `f7e1df5` feat(migracion-inventario-legacy): índice de los 84 endpoints y literales que no son selectores (R3, R4) |
| R4 | `api/tests/legacy_inventario.rs::r4_cada_literal_de_un_selector_esta_en_el_indice_o_justificado`, `::r4_los_literales_se_detectan_en_comparaciones_arreglos_y_case` | `f7e1df5` feat(migracion-inventario-legacy): índice de los 84 endpoints y literales que no son selectores (R3, R4) |
| R5 | `api/tests/legacy_inventario.rs::r5_cada_fila_del_indice_esta_completa_y_tiene_detalle`, `::r5_un_id_malo_un_valor_fuera_de_vocabulario_y_un_detalle_huerfano_se_nombran` | `77604cd` feat(migracion-inventario-legacy): índice en su vocabulario y una sección por endpoint (R5) |
| R6 | `api/tests/legacy_inventario.rs::r6_cada_detalle_tiene_sus_campos_su_esquema_y_citas_que_existen`, `::r6_un_campo_vacio_una_columna_inexistente_y_una_cita_mala_se_nombran` (falta `::r6_el_ejemplo_de_un_endpoint_con_fotografias_nombra_una_que_existe`, con la primera grabación) | `f878823` feat(migracion-inventario-legacy): detalle de cada endpoint contra el esquema y las citas (R6, R7) |
| R7 | `api/tests/legacy_inventario.rs::r7_cada_escritura_sql_de_legacy_esta_en_el_inventario`, `::r7_una_escritura_o_un_ddl_sin_inventario_se_nombran` | `f878823` feat(migracion-inventario-legacy): detalle de cada endpoint contra el esquema y las citas (R6, R7) |
| R8 | `api/tests/legacy_inventario.rs::r8_la_feature_de_cada_endpoint_existe`, `::r8_una_feature_inexistente_y_un_retiro_sin_motivo_se_nombran` | `c1ea051` feat(migracion-inventario-legacy): feature de destino de cada endpoint (R8) |
| R9 | `api/tests/legacy_inventario.rs::r9_cada_servicio_externo_de_legacy_tiene_su_fila`, `::r9_un_servicio_sin_fila_y_una_fila_incompleta_se_nombran` | `bc9af0c` feat(migracion-inventario-legacy): integraciones externas de legacy (R9) |
| R10 | `api/tests/legacy_inventario.rs::r10_cada_duplicada_nombra_un_id_que_la_lleva_de_vuelta`, `::r10_a_r13_las_marcas_que_faltan_o_sobran_se_nombran` | `aadd665` feat(migracion-inventario-legacy): marcas de duplicados, filtro, regla de oro y seguridad (R10-R13) |
| R11 | `api/tests/legacy_inventario.rs::r11_sin_filtro_cliente_si_y_solo_si_un_rol_de_cliente_lee_sin_filtro`, `::r10_a_r13_las_marcas_que_faltan_o_sobran_se_nombran` | `aadd665` feat(migracion-inventario-legacy): marcas de duplicados, filtro, regla de oro y seguridad (R10-R13) |
| R12 | `api/tests/legacy_inventario.rs::r12_regla_de_oro_si_y_solo_si_un_rol_de_cliente_escribe_lo_de_monitoreo`, `::r10_a_r13_las_marcas_que_faltan_o_sobran_se_nombran` | `aadd665` feat(migracion-inventario-legacy): marcas de duplicados, filtro, regla de oro y seguridad (R10-R13) |
| R13 | `api/tests/legacy_inventario.rs::r13_marcas_de_sesion_cors_diagnostico_y_privilegios`, `::r10_a_r13_las_marcas_que_faltan_o_sobran_se_nombran` | `aadd665` feat(migracion-inventario-legacy): marcas de duplicados, filtro, regla de oro y seguridad (R10-R13) |
| R14 | `api/tests/legacy_inventario.rs::r14_ni_el_inventario_ni_casos_ni_fotografias_tienen_secretos`, `::r14_cada_tipo_de_secreto_se_detecta_sin_repetir_el_valor` | `4752fd8` feat(migracion-inventario-legacy): detector de secretos en inventario, casos y fotografías (R14) |
| R15 | `api/tests/legacy_grabacion.rs::r15_compose_fixtures_tiene_su_mariadb_y_las_apps_de_legacy_sin_cambios`, `::r15_el_php_ve_la_fecha_ancla_sobre_el_escenario_recien_creado` (`#[ignore]`) | `749e42e` feat(migracion-inventario-legacy): escenario con fecha ancla, importable y con reloj fijo (R15, R24) |
| R16 | `api/tests/legacy_grabacion.rs::r16_una_opcion_desconocida_sale_con_1_y_muestra_el_uso_sin_llamar_a_docker`, `::r16_no_usa_variables_de_conexion_y_solo_nombra_compose_fixtures` | `b7e1d5b` feat(migracion-inventario-legacy): grabar-fixtures solo graba contra su propia base (R16) |
| R17 | pendiente | pendiente |
| R18 | pendiente | pendiente |
| R19 | pendiente | pendiente |
| R20 | pendiente | pendiente |
| R21 | pendiente | pendiente |
| R22 | pendiente | pendiente |
| R23 | pendiente | pendiente |
| R24 | `api/tests/legacy_fotografias.rs::r24_el_escenario_con_la_fecha_ancla_se_importa_completo` | `749e42e` feat(migracion-inventario-legacy): escenario con fecha ancla, importable y con reloj fijo (R15, R24) |
| R25 | pendiente | pendiente |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(migracion-inventario-legacy): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
