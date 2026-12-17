---
feature: "migracion-importar-informes"
status: draft
tags: [harness, spec]
---

# Trazabilidad — [[migracion-importar-informes]]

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
| R17 | `informes_periodo.rs::r17_kpi_cruza_el_periodo_y_excluye_papelera` (+ `r17_facetas_clientes_y_aislamiento`: roles cliente 403, faceta con solo cancelados) | pendiente |
| R18 | `informes_periodo.rs::r18_cinco_categorias_suman_el_total`; `domain/informes.rs::pruebas::r18_los_cinco_conteos_suman_el_total_y_el_tardio_en_curso_no_es_con_retraso` | pendiente |
| R19 | `informes_periodo.rs::r19_ejecutivo_por_salida_de_patio` (medianoche exacta, un segundo antes, tramo sin salida, cancelado) | pendiente |
| R20 | `informes_periodo.rs::r20_incidencias_una_vez_y_separadas`; `domain/informes.rs::pruebas::r20_los_tipos_de_incidencia_se_normalizan_como_el_legado` | pendiente |
| R21 | `informes_guardados.rs::r21_matriz_de_roles_y_proyeccion_cliente` (+ `r21_copia_del_cliente_sin_viaje_id`, `r21_tipos_de_incidencia_en_la_proyeccion_sin_texto_libre`) | pendiente |
| R22 | `informes_guardados.rs::r22_guardar_recalcula_y_compara_version` (+ `r22_reemplazar_con_version_y_recibo`, `r22_copia_repetida_409_da_referencia_a_la_existente`, `informes_archivos.rs::r22_estado_invalido_al_guardar_es_400_no_500`) | pendiente |
| R23 | `informes_guardados.rs::r23_listado_y_detalle_congelado` (+ `r23_q_acentos_y_comodines_literales`, `r23_pagina_no_lee_detalles_ajenos`) | pendiente |
| R24 | `informes_guardados.rs::r24_historico_con_pertenencia_incierta` (+ `r24_error_de_base_en_pertenencia_se_propaga`) | pendiente |
| R25 | `informes_guardados.rs::r25_retiro_con_version`; `informes_paridad.rs::r40_paridad_informes_y_calculos` (retiro contra la foto) | pendiente |
| R26 | `informes_archivos.rs::r26_pdf_lleva_referencia_desglose_y_filtros_por_nombre` (+ `r26_pdf_completo_sin_parciales`, `r26_pdf_del_periodo_con_version_y_csv_solo_ejecutivo`, `pdf.rs::pruebas::r26_pdf_determinista_y_completo`) | pendiente |
| R27 | `informes_archivos.rs::r27_csv_con_escape_y_orden_de_la_vista`; `pdf.rs::pruebas::r27_csv_entrecomilla_crlf_y_neutraliza_formulas`. Nota: el CSV de diagnósticos de lote es de la parte 1 y no tiene prueba de API en este árbol (solo la web, `ImportarExcel.test.tsx::r34_descargar_diagnosticos_muestra_el_error_y_permite_repetir`) | pendiente |
| R28 | `informes_archivos.rs::r28_sin_contenido_activo_y_detalle_no_disponible` (+ `r26_pdf_con_sustituciones_avisa_al_final_y_sin_ellas_no`) | pendiente |
| R29 | `ImportarExcel.test.tsx::r29_flujo_importar_y_cancelar_confirmación`; `e2e/importar-informes.spec.ts::R29/R39: importar valida, confirma y pasa axe con controles de 44 × 44` | pendiente |
| R30 | `InformesPeriodo.test.tsx::r30_vistas_por_rol_y_guardar_desde_total`; `e2e/importar-informes.spec.ts::R30/R39: informes consulta el periodo, filtra por indicador y guarda solo desde Total` | pendiente |
| R31 | `ImportarExcel.test.tsx::r31_solo_lectura_bloquea_envíos` (+ `r31_confirmar_queda_bloqueado_en_solo_lectura_aun_con_vista_previa`) | pendiente |
| R32 | `ImportarExcel.test.tsx::r32_vacíos_con_siguiente_paso` (+ `: solo duplicados ofrece ver viajes`) | pendiente |
| R33 | `InformesPeriodo.test.tsx::r33_carga_reserva_espacio_y_no_repite_envíos` (+ `r33_respuestas_fuera_de_orden_no_pisan_la_última_consulta`, `r33_descargar_con_version_vieja_muestra_el_cambio_y_permite_volver_a_consultar`) | pendiente |
| R34 | `InformesPeriodo.test.tsx::r34_descargar_el_periodo_muestra_el_error`; `ImportarExcel.test.tsx::r34_errores_junto_al_campo_y_reintento` | pendiente |
| R35 | `ImportarExcel.test.tsx::r35_éxito_anuncia_conteos_y_refresca`; `InformesPeriodo.test.tsx::r38_textos_de_la_spec` (afirma «Informe guardado en Informes.» y «Ver copia») | pendiente |
| R36 | `InformesPeriodo.test.tsx::r36_sin_permiso_y_pérdida_de_asignación` (+ `: un 403 al reconsultar borra los resultados`); `ImportarExcel.test.tsx::r29_sin_permiso_para_no_admin` | pendiente |
| R37 | `InformesPeriodo.test.tsx::r37_textos_largos_y_móvil`; `pdf.rs::pruebas::r26_h5_una_palabra_ancha_tras_otra_se_parte_sin_pasar_del_ancho` | pendiente |
| R38 | `InformesPeriodo.test.tsx::r38_antigüedad_del_gps` (+ `r38_textos_de_la_spec`) | pendiente |
| R39 | `e2e/importar-informes.spec.ts::R29/R39: importar valida, confirma y pasa axe con controles de 44 × 44` y `R39: con movimiento reducido no hay transiciones en importar e informes`; `R39: el foco vuelve al botón que abrió cada diálogo y se ve de 2 px` (contorno de 2 px y regreso al abridor con Escape y con «Cancelar») y `R39: al retirar una copia el foco cae en el encabezado, nunca en body` (al desaparecer la fila, foco al encabezado «Informes guardados») | pendiente |
| R40 | `informes_paridad.rs::r40_paridad_informes_y_calculos` (+ `r40_sheet_descargar_no_existe`) contra las fotografías de `informe-4.md`; divergencias en `docs/api-v2.md` | pendiente |
| R41 | `lectura_openapi.rs::r41_el_contrato_publica_importacion_e_informes_con_sus_errores` (+ `r27_el_contrato_de_la_web_esta_al_dia`) | pendiente |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(<scope>): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
