---
feature: "migracion-lectura-viajes"
status: draft # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[migracion-lectura-viajes]]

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
| R15 | pendiente | pendiente |
| R16 | pendiente | pendiente |
| R17 | pendiente | pendiente |
| R18 | pendiente | pendiente |
| R19 | pendiente | pendiente |
| R20 | pendiente | pendiente |
| R21 | `api/tests/lectura_aislamiento.rs::r21_un_cliente_ve_seguimiento_y_origen_destino_por_su_despacho`, `::r21_la_fila_con_cliente_ajeno_no_se_ve_aunque_su_despacho_sea_propio`; `api/tests/auth_rls.rs` (r16, r17) siguen verdes | `3c11c5e` feat(migracion-lectura-viajes): migración 0005 con índice en cada FK y RLS por despacho (R21,R24) |
| R22 | pendiente | pendiente |
| R23 | pendiente | pendiente |
| R24 | `api/tests/esquema_indices.rs::r24_toda_clave_foranea_tiene_un_indice_que_empieza_por_su_columna`, `::r24_las_4_de_0003_llevan_el_nombre_de_produccion`, `::r24_no_queda_el_indice_que_repite_a_uq_viaje_tramo`; `api/tests/esquema_paridad.rs::r1_las_mismas_claves_unicas_e_indices_con_su_nombre` | `3c11c5e` feat(migracion-lectura-viajes): migración 0005 con índice en cada FK y RLS por despacho (R21,R24) |
| R25 | pendiente | pendiente |
| R26 | pendiente | pendiente |
| R27 | pendiente | pendiente |
| R28 | pendiente | pendiente |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(migracion-lectura-viajes): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
