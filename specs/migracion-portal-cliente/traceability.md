---
feature: "migracion-portal-cliente"
status: draft # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[migracion-portal-cliente]]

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
| R21 | pendiente | pendiente |
| R22 | pendiente | pendiente |
| R23 | pendiente | pendiente |
| R24 | pendiente | pendiente |
| R25 | pendiente | pendiente |
| R26 | pendiente | pendiente |
| R27 | pendiente | pendiente |
| R28 | `portal_cliente_lecturas.rs::r28_los_viajes_que_ocupan_la_unidad_o_su_operador`<br>`portal_cliente_lecturas.rs::r28_r3_una_unidad_o_un_operador_que_no_puede_ver_es_404` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia |
| R29 | `portal_cliente_lecturas.rs::r29_las_rutas_del_catalogo_y_de_los_tramos_una_por_firma` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia |
| R30 | `portal_cliente_catalogos.rs::r30_ocultar_una_ruta_la_saca_de_las_frecuentes` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia |
| R31 | `portal_cliente_lecturas.rs::r31_r36_r38_los_catalogos_del_cliente_por_nombre`<br>`portal_cliente_lecturas.rs::r3_r29_r31_r38_con_un_cliente_ajeno_la_lista_va_vacia` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia |
| R32 | `portal_cliente_catalogos.rs::r32_da_de_alta_un_operador_con_su_evento_sin_telefonos`<br>`portal_cliente_catalogos.rs::r32_un_nombre_repetido_es_409_y_el_de_uno_dado_de_baja_se_acepta`<br>`portal_cliente_catalogos.rs::r10_r32_dos_altas_a_la_vez_no_repiten_el_nombre`<br>`portal_cliente_catalogos.rs::r10_r32_el_bloqueo_compara_el_nombre_sin_espacios` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia<br>`dfb3736` fix(portal): serializa por nombre el alta y el cambio de operadores |
| R33 | `portal_cliente_catalogos.rs::r33_renombrar_un_operador_copia_su_nombre_a_sus_unidades`<br>`portal_cliente_catalogos.rs::r33_el_nombre_de_otro_operador_es_409_y_sin_cambios_no_hay_evento`<br>`portal_cliente_catalogos.rs::r10_r33_cambiar_dos_nombres_a_la_vez_no_los_repite` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia<br>`dfb3736` fix(portal): serializa por nombre el alta y el cambio de operadores |
| R34 | `portal_cliente_catalogos.rs::r34_un_operador_asignado_no_se_da_de_baja` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia |
| R35 | `portal_cliente_catalogos.rs::r35_da_de_alta_una_unidad_con_el_nombre_de_su_operador`<br>`portal_cliente_catalogos.rs::r35_el_economico_de_una_unidad_dada_de_baja_la_reactiva` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia |
| R36 | `portal_cliente_lecturas.rs::r31_r36_r38_los_catalogos_del_cliente_por_nombre`<br>`portal_cliente_lecturas.rs::r36_un_operador_dado_de_baja_no_sale_como_asignado`<br>`lectura_recursos.rs::r14_unidades_activas_por_economico_cliente_obligatorio_y_lista_vacia` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia<br>`1c4c48e` test(portal): paridad de lecturas y catálogos con las fotografías del PHP |
| R37 | `portal_cliente_catalogos.rs::r37_cambia_lo_que_viene_y_conserva_lo_demas`<br>`portal_cliente_catalogos.rs::r37_el_operador_de_una_unidad_con_viajes_no_se_empalma_ni_se_quita` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia |
| R38 | `portal_cliente_lecturas.rs::r31_r36_r38_los_catalogos_del_cliente_por_nombre`<br>`portal_cliente_lecturas.rs::r3_r29_r31_r38_con_un_cliente_ajeno_la_lista_va_vacia` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia |
| R39 | `portal_cliente_catalogos.rs::r39_da_de_alta_y_cambia_un_contacto_sin_duplicarlo`<br>`portal_cliente_catalogos.rs::r39_un_contacto_necesita_nombre_y_un_telefono_o_un_correo` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia |
| R40 | `portal_cliente_catalogos.rs::r40_da_de_baja_un_contacto` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia |
| R41 | `portal_cliente_lecturas.rs::r41_los_numeros_de_emergencia_son_solo_para_monitoreo` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia |
| R42 | pendiente | pendiente |
| R43 | pendiente | pendiente |
| R44 | `portal_cliente_paridad.rs::r44_cada_fotografia_de_lectura_con_su_mapeo` | `1c4c48e` test(portal): paridad de lecturas y catálogos con las fotografías del PHP |
| R45 | `portal_cliente_paridad.rs::r45_*` (25 pruebas, una por caso grabado)<br>`portal_cliente_paridad.rs::r45_cada_escritura_grabada_del_portal_tiene_su_prueba` | `20c15ec` (fotografías)<br>`1c4c48e` test(portal): paridad de lecturas y catálogos con las fotografías del PHP<br>`96b8d69` test(portal): paridad de crear, agregar tramo y corregir con el PHP |
| R46 | `portal_cliente_paridad.rs::r45_r46_*` (14 pruebas)<br>`portal_cliente_paridad.rs::r44_cada_fotografia_de_lectura_con_su_mapeo`<br>`docs/api-v2.md` «Diferencias intencionales del portal» nombra la prueba de cada una | `1c4c48e` test(portal): paridad de lecturas y catálogos con las fotografías del PHP<br>`96b8d69` test(portal): paridad de crear, agregar tramo y corregir con el PHP |
| R47 | `portal_cliente_aislamiento.rs::r47_sin_filtro_no_lee_ni_cuenta_nada_de_otro_cliente`<br>`portal_cliente_aislamiento.rs::r47_cada_lectura_con_todos_solo_da_lo_de_sus_clientes`<br>`portal_cliente_aislamiento.rs::r47_sin_filtro_no_escribe_catalogos_de_otro_cliente`<br>`portal_cliente_aislamiento.rs::r47_sin_filtro_no_programa_viajes_de_otro_cliente` | `5f9ab39` feat(portal): catálogos del cliente, rutas, empalmes y números de emergencia |
| R48 | pendiente | pendiente |
| R49 | pendiente | pendiente |
| R50 | pendiente | pendiente |
| R51 | pendiente | pendiente |
| R52 | pendiente | pendiente |
| R53 | pendiente | pendiente |
| R54 | pendiente | pendiente |
| R55 | pendiente | pendiente |
| R56 | pendiente | pendiente |
| R57 | pendiente | pendiente |
| R58 | pendiente | pendiente |
| R59 | pendiente | pendiente |
| R60 | pendiente | pendiente |
| R61 | pendiente | pendiente |
| R62 | pendiente | pendiente |
| R63 | pendiente | pendiente |
| R64 | pendiente | pendiente |
| R65 | pendiente | pendiente |
| R66 | pendiente | pendiente |
| R67 | pendiente | pendiente |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(migracion-portal-cliente): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
