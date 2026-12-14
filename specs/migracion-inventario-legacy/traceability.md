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
| R6 | pendiente | pendiente |
| R7 | pendiente | pendiente |
| R8 | pendiente | pendiente |
| R9 | pendiente | pendiente |
| R10 | pendiente | pendiente |
| R11 | pendiente | pendiente |
| R12 | pendiente | pendiente |
| R13 | pendiente | pendiente |
| R14 | pendiente | pendiente |
| R15 | pendiente | pendiente |
| R16 | `api/tests/legacy_grabacion.rs::r16_una_opcion_desconocida_sale_con_1_y_muestra_el_uso_sin_llamar_a_docker`, `::r16_no_usa_variables_de_conexion_y_solo_nombra_compose_fixtures` | `b7e1d5b` feat(migracion-inventario-legacy): grabar-fixtures solo graba contra su propia base (R16) |
| R17 | pendiente | pendiente |
| R18 | pendiente | pendiente |
| R19 | pendiente | pendiente |
| R20 | pendiente | pendiente |
| R21 | pendiente | pendiente |
| R22 | pendiente | pendiente |
| R23 | pendiente | pendiente |
| R24 | pendiente | pendiente |
| R25 | pendiente | pendiente |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(migracion-inventario-legacy): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
