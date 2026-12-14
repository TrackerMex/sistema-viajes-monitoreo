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
| R4 | pendiente | pendiente |
| R5 | pendiente | pendiente |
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
| R16 | pendiente | pendiente |
| R17 | pendiente | pendiente |
| R18 | pendiente | pendiente |
| R19 | pendiente | pendiente |
| R20 | pendiente | pendiente |
| R21 | pendiente | pendiente |
| R22 | pendiente | pendiente |
| R23 | pendiente | pendiente |
| R24 | `api/tests/importador_cli.rs::r24_con_otra_corrida_en_curso_termina_con_4_sin_tocar_nada` | `c90c300` feat(migracion-importador): subcomando importar con configuración, errores sin secretos y bloqueo (R1,R2,R3,R24) |
| R25 | pendiente | pendiente |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(migracion-importador): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
