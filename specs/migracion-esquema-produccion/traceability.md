---
feature: "migracion-esquema-produccion"
status: approved  # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[migracion-esquema-produccion]]

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | pendiente | pendiente |
| R2 | pendiente | pendiente |
| R3 | pendiente | pendiente |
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
| R15 | `api/tests/entorno_dev.rs::r15_legacy_db_corre_la_version_de_produccion`, `::r15_ningun_compose_ni_workflow_usa_otra_imagen_de_mariadb`, `::r8_mariadb_es_12_3_4_con_el_esquema_y_el_seed_de_bitacora` | `0246794` feat(migracion-esquema-produccion): legacy-db con mariadb:12.3.4, la versión de producción (R15) |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(migracion-esquema-produccion): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
