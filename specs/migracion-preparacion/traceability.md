---
feature: "migracion-preparacion"
status: approved     # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[migracion-preparacion]]

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | pendiente | pendiente |
| R2 | pendiente | pendiente |
| R3 | pendiente | pendiente |
| R4 | pendiente | pendiente |
| R5 | pendiente | pendiente |
| R6 | pendiente | pendiente |
| R7 | pendiente | pendiente |
| R8 | `api/tests/entorno_dev.rs::r8_postgres_es_18_con_postgis_3_7_y_las_migraciones_de_db_migrations`, `api/tests/entorno_dev.rs::r8_mariadb_es_11_8_6_con_el_esquema_y_el_seed_de_bitacora`, `api/tests/entorno_dev.rs::r8_compose_reporta_sanas_db_y_legacy_db` | `f3c7c61` feat(migracion-preparacion): compose.dev.yml con Postgres 18 + PostGIS 3.7 y MariaDB 11.8.6 (R8) |
| R9 | pendiente | pendiente |
| R10 | pendiente | pendiente |
| R11 | pendiente | pendiente |
| R12 | pendiente | pendiente |
| R13 | pendiente | pendiente |
| R14 | pendiente | pendiente |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(migracion-preparacion): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
