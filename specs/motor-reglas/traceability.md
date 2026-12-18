---
feature: "motor-reglas"
status: approved        # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[motor-reglas]]

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | `api/tests/reglas_rutas.rs::r1_solo_admin_lista_las_reglas_con_su_umbral` | `9033bb9` rutas definitivas; `b248a60` contrato |
| R2 | `reglas_rutas.rs::r2_editar_regla_valida_guarda_y_deja_su_evento`; `domain/reglas/mod.rs::pruebas::r2_los_rangos_de_umbral_se_validan_por_regla` | `eac388d` casos de sesión; `cac6849` dominio; `9033bb9` rutas |
| R3 | `reglas_rutas.rs::r3_con_la_capacidad_apagada_editar_responde_503_antes_del_cuerpo`; `convivencia_escritura.rs::r12_todas_las_escrituras_de_openapi_rechazan_sin_tocar_filas` | `9033bb9` rutas; `ec68e2e` fase antes del cuerpo |
| R4 | `reglas_evaluacion.rs::r4_dos_pasadas_simultaneas_no_duplican`; `r4_sin_el_lock_la_pasada_omite_sin_error` | `bbf5962` job de evaluación |
| R5 | `reglas_evaluacion.rs::r5_un_disparo_crea_alerta_accion_y_evento_y_no_duplica` | `bbf5962` job; `94eb4bc` record sin asignar |
| R6 | `domain/reglas/{salida_tarde,retraso_acumulado,citas_empalmadas,monitorista_saturado}.rs::pruebas::r6_*_debajo_igual_y_encima_del_limite`; `reglas_evaluacion.rs::r6_en_el_limite_exacto_no_dispara_y_un_minuto_arriba_si` | `cac6849` dominio; `bbf5962` job; `dcdec72` clippy |
| R7 | `reglas_evaluacion.rs::r7_al_limpiarse_la_condicion_la_alerta_se_resuelve_y_la_accion_queda` | `bbf5962` job |
| R8 | `reglas_evaluacion.rs::r8_con_la_capacidad_apagada_el_job_no_crea_nada`; `reglas_rutas.rs::r8_con_la_capacidad_apagada_las_listas_responden_vacias`; `PanelReglas.test.tsx::R8: en solo lectura muestra el aviso del motor y ningún conteo` | `bbf5962` job; `9033bb9` rutas; `b58e22e` web |
| R9 | `reglas_rutas.rs::r10_r9_alertas_y_acciones_solo_monitoreo` | `eac388d` casos; `9033bb9` rutas |
| R10 | `reglas_rutas.rs::r10_r9_alertas_y_acciones_solo_monitoreo` | `eac388d` casos; `9033bb9` rutas |
| R11 | `reglas_rutas.rs::r11_r16_resumen_y_filtro_en_riesgo` | `eac388d` casos; `9033bb9` rutas y parámetro |
| R12 | `reglas_acciones.rs::r12_aprobar_abrir_incidencia_crea_una_sola_y_resuelve`; `r12_reasignar_monitorista_cambia_el_geo_de_los_tramos`; `r12_r13_avisar_cliente_publica_y_editar_valida_por_tipo`; `r12_citas_empalmadas_una_accion_por_viaje_sin_mezclar_clientes` | `eac388d` casos; `9033bb9` rutas |
| R13 | `reglas_acciones.rs::r12_r13_avisar_cliente_publica_y_editar_valida_por_tipo` | `eac388d` casos; `9033bb9` rutas |
| R14 | `reglas_acciones.rs::r14_descartar_cierra_la_alerta_y_no_vuelve_a_disparar_hasta_limpiar` | `eac388d` casos; `9033bb9` rutas |
| R15 | `reglas_acciones.rs::r15_dos_aprobaciones_simultaneas_ejecutan_una_sola_vez` | `eac388d` casos; `9033bb9` rutas |
| R16 | `estados.test.ts::R16: estadoViaje con alertas del motor`; `reglas_rutas.rs::r11_r16_resumen_y_filtro_en_riesgo`; `inicio.test.tsx` (KPI «En riesgo») | `d9c7b77` web; `9033bb9` API |
| R17 | `reglas_sse.rs::r17_sin_sesion_401_cliente_403_y_credenciales_en_url_400`; `r17_un_disparo_del_job_llega_como_evento_alerta`; `r17_si_el_rol_baja_el_flujo_se_cierra` | `9033bb9` SSE; `b248a60` canal y contrato |
| R18 | `useEventos.test.tsx` (clavesDeEvento y flujo); `notificaciones.test.tsx::R18 (motor): sin sondeo de 30 s…` | `7dabc05` SSE web y campana |
| R19 | `reglas_sse.rs::r19_el_detector_publica_planificacion_tras_confirmar` | `9033bb9` emisión tras el commit |
| R20 | `PanelReglas.test.tsx::R20: sin pendientes muestra el vacío; con pendientes, titular, conteo y filas`; `e2e/motor-reglas.spec.ts::R20/R21: el panel muestra la propuesta…` | `b58e22e` panel; `7dabc05` e2e |
| R21 | `PanelReglas.test.tsx::R21: abrir muestra miga y aviso; Aprobar ejecuta con clave y confirma con Toast`; `R21/R24: editar avisar_cliente valida junto al campo…` | `b58e22e` diálogo |
| R22 | `ReglasAdmin.test.tsx::R22: muestra la tabla y guarda por fila con su Toast`; `R22: un umbral fuera de rango se marca junto al campo y no se guarda`; `R22: en solo lectura el umbral y la activa quedan deshabilitados`; `e2e/motor-reglas.spec.ts::R22: Administración muestra Reglas al admin…` | `7dabc05` admin SSE y reglas |
| R23 | `e2e/motor-reglas.spec.ts` (1440/390: estructura, axe, sin desbordamiento, 44 px; capturas `progress/motor-reglas/motor-{1440,390}.png`) | `7dabc05` e2e |
| R24 | `PanelReglas.test.tsx::R24: si aprobar falla, el diálogo sigue abierto con lo capturado y Reintentar reusa la misma clave`; `ReglasAdmin.test.tsx::R24: si el guardado falla, conserva lo capturado y ofrece Reintentar` | `b58e22e` diálogo; `7dabc05` admin |
| R25 | `convivencia_escritura.rs::r12_todas_las_escrituras_de_openapi_rechazan_sin_tocar_filas`; `reglas_rutas.rs::r3_con_la_capacidad_apagada_editar_responde_503_antes_del_cuerpo`; `reglas_evaluacion.rs::r8_con_la_capacidad_apagada_el_job_no_crea_nada` | `ec68e2e` fase antes del cuerpo; `9033bb9` rutas |
| R26 | `reglas_aislamiento.rs` (6 pruebas por rol y servicio sin sesión); `auth_rls.rs` (tablas `reglas`, `alertas`, `acciones_propuestas`, `motor_supresiones`: RLS, grants y políticas) | `7efc430` migración; `7017ef4` sin FK; `bbf5962` job; `b35382d` paridad |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(motor-reglas): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).
