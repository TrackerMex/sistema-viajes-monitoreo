---
feature: "mapa-en-vivo"
status: draft        # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[mapa-en-vivo]]

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | `mapa_ingesta.rs::r1_columnas_geograficas_indices_y_clave_de_deduplicacion`, `r1_un_cliente_solo_ve_sus_posiciones_y_ninguna_ubicacion_aun_con_sql_directo`, `r1_nadie_con_sesion_escribe_posiciones_y_un_cliente_no_cambia_ubicaciones`, `r1_las_funciones_dejan_pg_temp_al_final_y_solo_las_ejecuta_quien_debe`, `r1_un_lugar_se_reconoce_sin_importar_acentos_mayusculas_ni_espacios` | `340329b` migración 0021; `5a229d8` correcciones de la 0021 |
| R2 | `mapa_gps.rs::r2_ingesta_acepta_repetida_y_guarda_una_sola_vez`, `r2_ingesta_sin_secreto_o_apagado_es_401`, `r2_ingesta_fuera_de_rango_es_400_nunca_500`, `r2_ingesta_ambigua_y_desconocida_dan_la_misma_respuesta`, `r2_ingesta_cuerpo_grande_413_y_tipo_no_json_415`, `r2_ingesta_pasado_el_limite_es_429`, `r2_proveedor_falso_publica_y_el_servicio_registra`; `mapa_funciones.rs::r2_registrar_guardada_repetida_ambigua_y_sin_unidad`, `r2_registrar_coordenadas_en_el_borde_y_no_finitas`, `r2_registrar_instante_en_el_borde`, `r2_registrar_identificador_recortado_y_vacio`; `domain/gps.rs::pruebas::r2_reporte_valido_…`, `r2_bordes_de_coordenadas…`, `r2_bordes_del_instante` | `8edb85b` receptor y purga; `5a229d8` funciones SQL de la 0021 |
| R3 | `mapa_gps.rs::r3_retencion_purga_por_lotes_y_no_dos_a_la_vez`; `mapa_funciones.rs::r3_purgar_en_el_borde_de_90_dias_y_por_lotes` | `8edb85b` receptor y purga; `5a229d8` función de purga de la 0021 |
| R4 | `domain/eta.rs::pruebas::r4_calculo_normal_…`, `r4_borde_exactamente_10_kmh_…`, `r4_borde_detenido_exactamente_2_kmh`, `r4_borde_antiguedad_…`, `r4_total_cero_…`, `r4_redondeo_con_medios_hacia_arriba`; `mapa_funciones.rs::r4_lugares_de_tramos_…`, `r4_tramo_en_curso_…`, `r4_ventana_del_viaje_…` | `5a229d8` contrato, ETA y 0021 corregida |
| R5 | pendiente (API en curso: los casos responden 500; solo el contrato está publicado y la web lo consume con datos simulados en `MapaTracker.test.tsx::R5 (4b/3)`) | pendiente |
| R6 | `mapa_ubicaciones.rs::r6_get_ubicaciones_no_verificadas_primero_con_no_store`, `r6_patch_ubicaciones_actualiza_y_registra_evento_en_misma_tx`, `r6_patch_ubicaciones_funciona_durante_convivencia`, `r6_validaciones_rango_campo_desconocido_no_finito_y_404`, `r6_solo_monitoreo_401_403_mfa_403_clientes_y_perdida_de_rol_y_405`, `r6_perder_el_rol_a_media_peticion_da_403`, `r6_los_rechazos_de_los_extractores_son_json_del_proyecto` | `5a229d8` ubicaciones; `31bebc7` etiqueta en Bitácora |
| R7 | `web/src/routes/_monitoreo/-seguimiento.test.tsx::R7 (4d/7): sondea a los 30 s…`; `MapaTracker.test.tsx::R7/R8/R13: conserva foco…` y `R7 (4d/6): con 200 unidades…` | `c04774a` seguimiento y mapas en las vistas; `3a216f3` foco y tipos del contrato |
| R8 | `MapaTracker.test.tsx::R8/R9: dibuja marcadores…`, `R8: usa estilo OpenFreeMap positron…`, `R8: desatura capas vectoriales…`; `e2e/seguimiento.spec.ts::dibuja MapLibre con estilo positron…`; `MapaTrackerLineas.test.tsx::R8: 50 actualizaciones…` | `c04774a`; `3a216f3`; `b46edaa` CSP de mosaicos |
| R9 | `MapaTracker.test.tsx::R8/R9: dibuja marcadores…`, `R9: sin coordenadas muestra…`, `R5 (4b/3): dibuja paradas y la leyenda…`, `R9 (4g/4): el centro del círculo…`; `MapaTrackerLineas.test.tsx::R9: recorrido en texto continuo…` (roja: orden de capas, defecto en informe-11) | `c04774a`; `3a216f3` |
| R10 | `FichaUnidad.test.tsx::muestra datos, chips, porcentaje en texto, enlaces y cierra con Esc devolviendo foco`, `R10: Esc no cierra…`, `R10 (4d/2): al abrir, el foco va al título…`; `-seguimiento.test.tsx::R10/R13 (4d/2)…`, `R10: elegir desde el marcador…`; `FichaUnidadSombra.test.tsx::R10: flotante lleva shadow-flotante…` | `c04774a`; `3a216f3` |
| R11 | `e2e/seguimiento.spec.ts::dibuja MapLibre con estilo positron…` (miga, h1, lista, modos, filtros, buscador, tabla Lista), `accesibilidad axe AA…`; `-seguimiento.test.tsx` (R7/R10 en la pantalla); `MarcoSeguimiento.test.tsx::R11: monitoreo lo tiene visible…` y `R11: administración también…` | `c04774a`; `3a216f3` |
| R12 | Web: `e2e/seguimiento-integracion.spec.ts` (Inicio, Despacho, Viajes, Detalle, Mis viajes, Público), `inicio.test.tsx::R12…` y `R12 (4b/3)…`; SQL del enlace: `mapa_funciones.rs::r12_enlace_mapa_matriz_de_visibilidad`. API: pendiente (en curso) | `c04774a` web; `5a229d8` SQL del enlace; API pendiente |
| R13 | `e2e/seguimiento.spec.ts::accesibilidad axe AA, objetivos táctiles 44×44…`; `MapaTracker.test.tsx::R8/R13: si falla el mapa/red…`, `R13: con prefers-reduced-motion…`, `R13 (4d/5): sin puntos…`; `e2e/seguimiento-integracion.spec.ts::390 px…`; `-seguimiento-error.test.tsx::R13: con datos viejos…` y `R13: sin datos…` | `c04774a`; `3a216f3` |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(<scope>): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
