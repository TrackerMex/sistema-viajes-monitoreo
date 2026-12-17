---
feature: "migracion-importar-informes"
status: draft
tags: [harness, spec]
---

# Trazabilidad — [[migracion-importar-informes]]

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | `importaciones_plantillas.rs::r7_solo_admin_401_403_mfa_403_otros_roles_y_perdida_de_rol`; `importaciones_diagnosticos.rs::r27_csv_solo_admin_y_lotes_propios` (débil: no recorre todas las rutas, ver cobertura-api) | `f69f4a5` plantillas; `5d1871b` alta y diagnósticos |
| R2 | `importaciones_plantillas.rs::r7_plantillas_activas_ordenadas_crear_actualizar_version_y_evento`; `importaciones_alta.rs::r16_aplicar_con_rol_perdido_es_403`; `auth_rls.rs` (tablas de la 16) | `f69f4a5` plantillas; `5d1871b` alta; `751e35b` RLS y roles |
| R3 | `importaciones_alta.rs::r16_aplicar_con_fase_apagada_es_503`; `importaciones_plantillas.rs::r7_plantillas_activas_…` (débil: una sola ruta con la fase afirmada) | `5d1871b` alta del lote |
| R4 | `importaciones_plantillas.rs::r7_plantillas_activas_…`; `importaciones_diagnosticos.rs::r27_csv_solo_admin_y_lotes_propios`; `auth_rls.rs` (débil: sin RLS directa con el filtro desactivado, ver cobertura-api) | `751e35b` RLS y roles; `f69f4a5` plantillas; `5d1871b` diagnósticos |
| R5 | `importaciones_plantillas.rs::r7_plantillas_activas_…` (evento de plantilla); `importaciones_alta.rs::r16_aplicar_crea_unidad_viajes_tramos_despachos_y_eventos` y `r16_aplicar_choque_a_media_transaccion_revierte_todo` | `f69f4a5` plantillas; `5d1871b` alta |
| R6 | `importaciones_archivo.rs::r8_la_inspección_por_http`, `r6_r8_el_envío_se_revisa_mientras_llega`; `importaciones_plantillas.rs::r7_mapeo_invalido_y_reactivacion` (débil: sin cabeceras repetidas ni 409 con otra huella en estas rutas) | `a344ff4` lectura segura y plaza común; `e255d5b` lector en proceso aparte |
| R7 | `importaciones_plantillas.rs::r7_plantillas_activas_ordenadas_crear_actualizar_version_y_evento`, `r7_mapeo_invalido_y_reactivacion`, `r7_solo_admin_401_403_mfa_403_otros_roles_y_perdida_de_rol` | `f69f4a5` plantillas de mapeo |
| R8 | `importaciones_archivo.rs::r8_hojas_encabezados_y_tipos_de_un_libro`, `r8_spike_calamine_fórmulas_y_tipos`, `r8_un_libro_protegido_con_macros_vinculos_u_objetos_no_se_procesa`, `r8_la_inspección_por_http`; `importaciones_excel_huecos.rs::h1_…` | `a344ff4` lectura segura; `e255d5b` lector en proceso aparte |
| R9 | `importaciones_archivo.rs::r9_el_paquete_no_puede_engañar_a_quien_lo_lee`, `r9_límites_de_expansión`, `r9_la_selección_cabe_en_2000_filas_y_16_mib`, `r9_tiempo_y_memoria_agotados_cierran_el_proceso`; `importaciones_excel_huecos.rs::h5_…` | `a344ff4`; `e255d5b` |
| R10 | `domain/importaciones/columnas.rs::pruebas::r10_se_compara_sin_acentos_mayusculas_ni_signos`, `r10_sugiere_por_alias_y_no_adivina_lo_ambiguo`, `r10_un_mapeo_no_admite_campos_reservados_repetidos_ni_faltantes`, `r10_cada_dato_queda_unido_a_una_sola_columna`; `domain/importaciones/mod.rs::pruebas::r10_los_20_destinos_van_en_orden_y_ninguno_es_de_monitoreo` (sin prueba de API hasta R14) | `7cafad6` columnas, celdas y revisión |
| R11 | `domain/importaciones/celdas.rs::pruebas::r11_una_fila_completa_conserva_ceros_y_lleva_las_horas_a_su_dia`, `r11_cada_obligatorio_vacio_es_un_error_y_el_lugar_de_carga_no`, `r11_fechas_en_texto_y_en_serial`, `r11_horas_solas_con_fecha_y_en_fraccion_de_dia`, `r11_lo_ilegible_queda_senalado_sin_repetir_el_valor`, `r11_regreso_y_numero_de_tramo`; `domain/importaciones/revision.rs::r11_agrupa_por_folio_unidad_y_dia_y_numera_en_orden`, `r11_el_operador_tiene_que_ser_uno_activo_del_cliente`, `r11_un_folio_con_otra_unidad_u_otra_fecha_es_error_en_todas_sus_filas` (sin prueba de API hasta R14) | `7cafad6` |
| R12 | `domain/importaciones/revision.rs::pruebas::r12_casos_de_programacion_compartidos_con_el_portal_y_la_web`, `r12_un_tramo_intercalado_no_pisa_al_que_ya_estaba`, `r12_caben_20_tramos_y_el_21_es_error_en_cada_fila_nueva`, `r12_empalmes_con_lo_guardado_por_unidad_y_por_operador`, `r12_empalmes_entre_viajes_del_mismo_archivo_en_ambas_filas` (sin prueba de API hasta R14) | `7cafad6` |
| R13 | `domain/importaciones/revision.rs::pruebas::r13_un_tramo_repetido_es_error_aunque_cambie_la_ruta`, `r13_un_tramo_que_ya_esta_se_omite_y_uno_nuevo_amplia_el_viaje`, `r13_lo_que_esta_en_la_papelera_no_se_restaura_ni_se_amplia`, `r13_el_folio_de_otro_viaje_vigente_es_error`, `r13_un_despacho_suelto_o_eliminado_con_la_misma_clave_es_error` (sin prueba de API hasta R14) | `7cafad6` |
| R14 | pendiente (en curso: la vista previa y sus pruebas aún no tienen commit) | pendiente |
| R15 | pendiente (en curso: `api/tests/importaciones_confirmar.rs` existe sin commit en `importaciones_confirmar.rs::r15_confirmar_aplica_la_vista_y_responde_201` y hermanas) | pendiente |
| R16 | `importaciones_alta.rs::r16_aplicar_crea_unidad_viajes_tramos_despachos_y_eventos`, `r16_aplicar_choque_a_media_transaccion_revierte_todo`, `r16_aplicar_segunda_vez_sobre_el_mismo_lote_declina`, `r16_aplicar_unidad_existente_con_otro_operador_no_aplica`, `r16_aplicar_con_rol_perdido_es_403`, `r16_aplicar_con_fase_apagada_es_503` | `5d1871b` alta del lote en una transacción |
| R17 | `informes_periodo.rs::r17_kpi_cruza_el_periodo_y_excluye_papelera` (+ `r17_facetas_clientes_y_aislamiento`: roles cliente 403, faceta con solo cancelados) | `a65af7b` informes del periodo (semilla de bordes en `3cbe7b6`) |
| R18 | `informes_periodo.rs::r18_cinco_categorias_suman_el_total`; `domain/informes.rs::pruebas::r18_los_cinco_conteos_suman_el_total_y_el_tardio_en_curso_no_es_con_retraso` | `a65af7b`; dominio en `3cbe7b6` |
| R19 | `informes_periodo.rs::r19_ejecutivo_por_salida_de_patio` (medianoche exacta, un segundo antes, tramo sin salida, cancelado) | `a65af7b` (bordes de medianoche y cancelado en `3cbe7b6`) |
| R20 | `informes_periodo.rs::r20_incidencias_una_vez_y_separadas`; `domain/informes.rs::pruebas::r20_los_tipos_de_incidencia_se_normalizan_como_el_legado` | `a65af7b` |
| R21 | `informes_guardados.rs::r21_matriz_de_roles_y_proyeccion_cliente` (+ `r21_copia_del_cliente_sin_viaje_id`, `r21_tipos_de_incidencia_en_la_proyeccion_sin_texto_libre`) | `a65af7b`; `r21_copia_del_cliente_sin_viaje_id` en `3cbe7b6` |
| R22 | `informes_guardados.rs::r22_guardar_recalcula_y_compara_version` (+ `r22_reemplazar_con_version_y_recibo`, `r22_copia_repetida_409_da_referencia_a_la_existente`, `informes_archivos.rs::r22_estado_invalido_al_guardar_es_400_no_500`) | `a65af7b`; estado inválido y copia repetida en `3cbe7b6` |
| R23 | `informes_guardados.rs::r23_listado_y_detalle_congelado` (+ `r23_q_acentos_y_comodines_literales`, `r23_pagina_no_lee_detalles_ajenos`) | `a65af7b` |
| R24 | `informes_guardados.rs::r24_historico_con_pertenencia_incierta` (+ `r24_error_de_base_en_pertenencia_se_propaga`) | `a65af7b` |
| R25 | `informes_guardados.rs::r25_retiro_con_version`; `informes_paridad.rs::r40_paridad_informes_y_calculos` (retiro contra la foto) | `a65af7b` |
| R26 | `informes_archivos.rs::r26_pdf_lleva_referencia_desglose_y_filtros_por_nombre` (+ `r26_pdf_completo_sin_parciales`, `r26_pdf_del_periodo_con_version_y_csv_solo_ejecutivo`, `pdf.rs::pruebas::r26_pdf_determinista_y_completo`) | `a65af7b` (referencia y desglose en `3cbe7b6`) |
| R27 | `informes_archivos.rs::r27_csv_con_escape_y_orden_de_la_vista`; `pdf.rs::pruebas::r27_csv_entrecomilla_crlf_y_neutraliza_formulas`. Nota: el CSV de diagnósticos de lote es de la parte 1 y no tiene prueba de API en este árbol (solo la web, `ImportarExcel.test.tsx::r34_descargar_diagnosticos_muestra_el_error_y_permite_repetir`) | `a65af7b`; diagnósticos de lote en `5d1871b` |
| R28 | `informes_archivos.rs::r28_sin_contenido_activo_y_detalle_no_disponible` (+ `r26_pdf_con_sustituciones_avisa_al_final_y_sin_ellas_no`) | `a65af7b` |
| R29 | `ImportarExcel.test.tsx::r29_flujo_importar_y_cancelar_confirmación`; `e2e/importar-informes.spec.ts::R29/R39: importar valida, confirma y pasa axe con controles de 44 × 44` | `8315ddc` pantallas; `9cee07b` y `6015b67` correcciones |
| R30 | `InformesPeriodo.test.tsx::r30_vistas_por_rol_y_guardar_desde_total`; `e2e/importar-informes.spec.ts::R30/R39: informes consulta el periodo, filtra por indicador y guarda solo desde Total` | `8315ddc`; `9cee07b`; `46d9d04` tarjetas y color |
| R31 | `ImportarExcel.test.tsx::r31_solo_lectura_bloquea_envíos` (+ `r31_confirmar_queda_bloqueado_en_solo_lectura_aun_con_vista_previa`) | `8315ddc` |
| R32 | `ImportarExcel.test.tsx::r32_vacíos_con_siguiente_paso` (+ `: solo duplicados ofrece ver viajes`) | `8315ddc` (los defectos R32 de `InformesPeriodoHuecos.test.tsx` están en `5fc19d7`, en rojo) |
| R33 | `InformesPeriodo.test.tsx::r33_carga_reserva_espacio_y_no_repite_envíos` (+ `r33_respuestas_fuera_de_orden_no_pisan_la_última_consulta`, `r33_descargar_con_version_vieja_muestra_el_cambio_y_permite_volver_a_consultar`) | `8315ddc`; `6015b67` doble envío |
| R34 | `InformesPeriodo.test.tsx::r34_descargar_el_periodo_muestra_el_error`; `ImportarExcel.test.tsx::r34_errores_junto_al_campo_y_reintento` | `8315ddc`; `6015b67`; `46d9d04` concordancia y reintento |
| R35 | `ImportarExcel.test.tsx::r35_éxito_anuncia_conteos_y_refresca`; `InformesPeriodo.test.tsx::r38_textos_de_la_spec` (afirma «Informe guardado en Informes.» y «Ver copia») | `8315ddc` |
| R36 | `InformesPeriodo.test.tsx::r36_sin_permiso_y_pérdida_de_asignación` (+ `: un 403 al reconsultar borra los resultados`); `ImportarExcel.test.tsx::r29_sin_permiso_para_no_admin` | `8315ddc` |
| R37 | `InformesPeriodo.test.tsx::r37_textos_largos_y_móvil`; `pdf.rs::pruebas::r26_h5_una_palabra_ancha_tras_otra_se_parte_sin_pasar_del_ancho` | `8315ddc`; `b2ece9b` texto largo; `46d9d04` tarjetas |
| R38 | `InformesPeriodo.test.tsx::r38_antigüedad_del_gps` (+ `r38_textos_de_la_spec`) | `8315ddc` |
| R39 | `e2e/importar-informes.spec.ts::R29/R39: importar valida, confirma y pasa axe con controles de 44 × 44` y `R39: con movimiento reducido no hay transiciones en importar e informes`; `R39: el foco vuelve al botón que abrió cada diálogo y se ve de 2 px` (contorno de 2 px y regreso al abridor con Escape y con «Cancelar») y `R39: al retirar una copia el foco cae en el encabezado, nunca en body` (al desaparecer la fila, foco al encabezado «Informes guardados») | `8315ddc`; `6015b67`; `9cee07b`; `b2ece9b` |
| R40 | `informes_paridad.rs::r40_paridad_informes_y_calculos` (+ `r40_sheet_descargar_no_existe`) contra las fotografías de `informe-4.md`; divergencias en `docs/api-v2.md` | `a65af7b` informes; `d95dba7` paridad de importación (roja hasta la vista previa) |
| R41 | `lectura_openapi.rs::r41_el_contrato_publica_importacion_e_informes_con_sus_errores` (+ `r27_el_contrato_de_la_web_esta_al_dia`) | `3cbe7b6` contrato y trazabilidad de informes |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(<scope>): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
