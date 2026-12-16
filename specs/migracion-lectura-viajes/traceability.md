---
feature: "migracion-lectura-viajes"
status: draft # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[migracion-lectura-viajes]]

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | `api/tests/lectura_comun.rs::r1_sin_token_es_401_y_no_consulta_la_base`, `::r1_sin_llaves_de_clerk_es_503`, `::r1_sin_rol_efectivo_es_403_y_monitoreo_sin_doble_factor_tambien`, `::r1_los_cuatro_roles_entran_con_json_y_no_store`, `::r1_otro_metodo_es_405_sin_consultar_la_base` | `1863a29` feat(migracion-lectura-viajes): rutas de lectura con sesión, parámetros validados, errores y fechas de México (R1,R2,R3,R4), `ebafaef` validación previa y errores HTTP |
| R2 | `api/tests/lectura_comun.rs::r2_parametro_desconocido_repetido_vacio_o_fuera_de_formato_es_400`, `::r2_los_formatos_validos_se_aceptan`; `api/src/routes/parametros.rs::pruebas::r2_lee_cada_formato`, `::r2_nombra_el_primer_invalido_sin_su_valor`, `::r2_rechaza_lo_que_sale_de_cada_formato`; `api/src/domain/fechas.rs::pruebas::r2_acepta_solo_dias_que_existen_en_aaaa_mm_dd`; `::r2_un_parametro_invalido_es_400_antes_de_resolver_el_acceso` | `1863a29` feat(migracion-lectura-viajes): rutas de lectura con sesión, parámetros validados, errores y fechas de México (R1,R2,R3,R4), `ebafaef` validación previa y errores HTTP |
| R3 | `api/tests/lectura_comun.rs::r3_una_tabla_que_falta_es_500_sin_texto_de_la_base`, `::r3_sin_postgresql_es_503`; `::r3_con_el_pool_cerrado_es_503` | `1863a29` feat(migracion-lectura-viajes): rutas de lectura con sesión, parámetros validados, errores y fechas de México (R1,R2,R3,R4), `ebafaef` validación previa y errores HTTP |
| R4 | `api/tests/lectura_comun.rs::r4_instantes_con_el_desfase_de_mexico_fechas_booleanos_y_nulos` | `1863a29` feat(migracion-lectura-viajes): rutas de lectura con sesión, parámetros validados, errores y fechas de México (R1,R2,R3,R4), `ebafaef` validación previa y errores HTTP |
| R5 | `api/tests/viajes_listado.rs::r5_forma_del_listado_y_campos_de_cada_viaje` | `71ad4fd` feat(migracion-lectura-viajes): forma del listado y campos de cada viaje (R5); la regla, en `1863a29` (rojo por mutación anotado en progress/impl_migracion-lectura-viajes.md) |
| R6 | `api/tests/viajes_listado.rs::r6_solo_viajes_y_tramos_visibles_en_listado_conteos_filtros_y_orden` | `146f1cf` feat(migracion-lectura-viajes): solo viajes y tramos visibles en listado, conteos, filtros y orden (R6); la regla, en `1863a29` (rojo por mutación anotado en progress/impl_migracion-lectura-viajes.md) |
| R7 | `api/tests/viajes_listado.rs::r7_cada_filtro_por_separado_y_todos_a_la_vez` | `d2a057a` feat(migracion-lectura-viajes): filtros del listado con q sin mayúsculas, acentos ni comodines (R7); la regla, en `1863a29` (rojo por mutación anotado en progress/impl_migracion-lectura-viajes.md) |
| R8 | `api/tests/viajes_listado.rs::r8_cinco_ordenes_con_sus_desempates_y_el_id_al_final` | `eb292a6` feat(migracion-lectura-viajes): cinco órdenes con sus desempates y el id al final (R8); la regla, en `1863a29` (rojo por mutación anotado en progress/impl_migracion-lectura-viajes.md) |
| R9 | `api/tests/viajes_listado.rs::r9_cada_viaje_una_sola_vez_en_las_paginas_de_los_cinco_ordenes`; `api/src/domain/paginacion.rs::pruebas::r9_la_pagina_n_empieza_despues_de_las_anteriores` | `c9adf31` feat(migracion-lectura-viajes): páginas sin repetir ni perder viajes en los cinco órdenes (R9); la regla, en `1863a29` (rojo por mutación anotado en progress/impl_migracion-lectura-viajes.md) |
| R10 | `api/tests/viajes_listado.rs::r10_cada_condicion_del_retraso_con_el_reloj_de_la_api` | `bed13b8` feat(migracion-lectura-viajes): retraso e incidencias con el reloj de la API en cada condición (R10); la regla, en `1863a29` (rojo por mutación anotado en progress/impl_migracion-lectura-viajes.md) |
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
| E1 | pendiente | pendiente |
| E2 | pendiente | pendiente |
| E3 | pendiente | pendiente |
| E4 | pendiente | pendiente |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(migracion-lectura-viajes): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
