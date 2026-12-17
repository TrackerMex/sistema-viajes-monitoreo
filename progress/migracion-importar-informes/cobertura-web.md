# Cobertura comprobada R29–R41 (`tracker-agy`, commit `e255d5b`)

Auditoría sobre el commit `e255d5b` (`git archive HEAD`), leyendo los cuerpos reales de las pruebas en `web/src/lib/ui/ImportarExcel.test.tsx`, `web/src/lib/ui/InformesPeriodo.test.tsx`, `web/src/lib/ui/TablaDeInforme.test.tsx` y `web/e2e/importar-informes.spec.ts`.

---

## 1. Obligaciones por requisito (R29–R41)

### R29 — Flujo de Importar y validación de archivo
- **Orden de controles** (cliente, archivo y hoja, correspondencias y plantilla, filtro de fecha, «Validar archivo», vista previa, «Confirmar importación»): **débil** — `ImportarExcel.test.tsx::r29_flujo_importar_y_cancelar_confirmación`, `e2e/importar-informes.spec.ts::R29/R39: importar valida, confirma y pasa axe con controles de 44 × 44` (prueban cada paso y la alineación de los tres primeros labels, pero no el orden completo en el DOM).
- **Localizar cada error por fila y campo + descargar diagnósticos**: **cubierta** — `ImportarExcel.test.tsx::r34_errores_junto_al_campo_y_reintento`, `r34_los_diagnósticos_se_muestran_por_partes_con_el_total`, `r34_descargar_diagnosticos_muestra_el_error_y_permite_repetir`, `e2e/importar-informes.spec.ts::R29/R34: la vista previa con errores se lee por fila y se captura`.
- **Cambiar archivo, hoja o filtro de fecha invalida la confirmación/vista previa**: **cubierta** para archivo (`r29_flujo_importar_y_cancelar_confirmación`, `r29_otro_archivo_no_hereda_el_mapeo_del_anterior`, `r29_cambiar_de_archivo_deja_de_usar_la_plantilla_anterior`), hoja (`r29_cambiar_de_hoja_anula_la_vista_previa_y_repropone_el_mapeo`) y filtro de fecha (`r29_cambiar_el_filtro_de_fecha_anula_la_vista_previa`); **débil** para cambio manual de una correspondencia después de validar (no hay aserción explícita tras cambiar un selector).
- **Diálogo identifica cliente, hoja, tramos nuevos y omitidos; al cancelar conserva vista previa sin aplicar**: **débil** — `r29_flujo_importar_y_cancelar_confirmación` verifica `Cliente`, `Hoja`, `Tramos nuevos: 2` y que cancelar conserva la vista previa sin hacer `POST .../confirmaciones`, pero **no** verifica que el diálogo muestre `Tramos omitidos`.
- **Indica solo XLSX local de valores, hasta 25 MiB y 2 000 filas; otras fuentes exportar a XLSX**: **sin prueba en web** — no hay aserción en `ImportarExcel.test.tsx` ni en `importar-informes.spec.ts` sobre los textos o límites en cliente (solo en pruebas de API).

### R30 — KPIs, Informes y copias guardadas por rol
- **Vistas y acciones autorizadas por rol; cliente ve solo guardados autorizados sin identificadores internos**: **cubierta** — `InformesPeriodo.test.tsx::r30_vistas_por_rol_y_guardar_desde_total: el cliente solo ve sus guardados, sin guardar ni identificadores`, `e2e/importar-informes.spec.ts::R30: Mis informes del cliente solo trae sus copias guardadas`.
- **Indicadores filtran tabla, «Total» restablece, guardar/descargar requieren «Total» y filtros vigentes**: **cubierta** — `InformesPeriodo.test.tsx::r30_vistas_por_rol_y_guardar_desde_total`, `r30_cambiar_filtros_marca_desactualizado_y_bloquea_guardar_con_los_filtros_consultados`, `e2e/importar-informes.spec.ts::R30/R39: informes consulta el periodo, filtra por indicador y guarda solo desde Total`.
- **Gráficas de cumplimiento e incidencias + desglose por tipo de incidencia + equivalente textual en KPIs**: **débil** — `InformesPeriodo.test.tsx::r38_textos_de_la_spec` solo comprueba que el botón `Total (5)` contiene `"5"`; no hay prueba específica del desglose por tipo de incidencia ni de los valores de la gráfica en KPIs.
- **Tabla paginada (cambio de página en informe/KPIs)**: **sin prueba** en `InformesPeriodo.test.tsx` ni en `importar-informes.spec.ts`.
- **Guardar, consultar, descargar copia y confirmar eliminación**: **débil** en unitarias (solo `r22_guardar_con_copia_repetida...` y `r38_textos_de_la_spec` prueban guardar/reemplazar/ver copia; **no** hay unitaria para descargar copia ni retirar copia), **cubierta en E2E** para retirar (`R39: al retirar una copia el foco cae en el encabezado, nunca en body`).

### R31 — Solo lectura (`GET /api/v2/fase` y `503 solo_lectura`)
- **Impedir envío de escrituras y mostrar aviso común en solo lectura**: **cubierta** — `ImportarExcel.test.tsx::r31_solo_lectura_bloquea_envíos`, `r31_confirmar_queda_bloqueado_en_solo_lectura_aun_con_vista_previa`.
- **Ante `503 solo_lectura` actualiza ese estado sin reintentar automáticamente**: **débil** — probado en otras pantallas (`administracion`), pero **sin prueba específica** en `ImportarExcel.test.tsx` ni `InformesPeriodo.test.tsx`.

### R32 — Estados vacíos con motivo y siguiente paso
- **Importar (`Selecciona un archivo de Excel.`, `No hay plantillas para este cliente.`, `No hay tramos nuevos por importar.` + `Ver viajes`)**: **cubierta** — `ImportarExcel.test.tsx::r32_vacíos_con_siguiente_paso` y `: solo duplicados ofrece ver viajes`.
- **Informes/KPIs (`No hay tramos para estos filtros.` con `Cambiar filtros` y `No hay informes guardados.` con `Volver`)**: **sin prueba** en `InformesPeriodo.test.tsx` ni `importar-informes.spec.ts`.
- **Sin ícono de éxito en vacíos**: **débil** — ninguna prueba comprueba explícitamente la ausencia de ícono/tono de éxito.

### R33 — Carga, foco, espacio reservado, sin carrera ni doble envío
- **Bloquear envíos repetidos y descartar respuestas fuera de orden**: **cubierta** — `ImportarExcel.test.tsx::r33_validar_dos_veces_seguido_no_duplica_la_peticion`, `r29_una_respuesta_vieja_no_revive_la_vista_previa_tras_cambiar_de_cliente`; `InformesPeriodo.test.tsx::r33_carga_reserva_espacio_y_no_repite_envíos`, `r33_respuestas_fuera_de_orden_no_pisan_la_última_consulta`.
- **Anunciar carga/resultado y `If-Match`**: **cubierta** — `ImportarExcel.test.tsx::r33_validar_exitoso_anuncia_el_resultado`, `InformesPeriodo.test.tsx::r33_descargar_con_version_vieja_muestra_el_cambio_y_permite_volver_a_consultar`, `e2e/importar-informes.spec.ts::R26/R33: descargar el periodo consulta manda la versión consultada en If-Match`.
- **Conservar el foco del control y reservar espacio**: **débil** — `r33_carga_reserva_espacio_y_no_repite_envíos` llama `boton.focus()` antes de enviar, pero **no** afirma `document.activeElement === boton` durante la carga ni mide reserva de espacio.

### R34 — Errores junto al campo/sección y reintento sin duplicar
- **Errores de fila/archivo/red junto al campo o sección y «Reintentar»**: **cubierta** — `ImportarExcel.test.tsx::r34_errores_junto_al_campo_y_reintento`, `: red caída deja reintentar con bloqueos y seguir editando`, `r6_errores_de_contrato_junto_al_campo`, `r34_inspeccionar_el_archivo_sin_respuesta_muestra_el_error`, `r34_descargar_diagnosticos_muestra_el_error_y_permite_repetir`; `InformesPeriodo.test.tsx::r34_descargar_el_periodo_muestra_el_error`.
- **Mensaje literal `La programación cambió. Vuelve a validar el archivo` ante 409 al confirmar**: **débil** — `r6_errores_de_contrato_junto_al_campo` prueba 409 en `vistas-previas`, no en `confirmaciones`.

### R35 — Confirmación de cambio, conteos, refresco y fallo del refresco
- **Anunciar qué se guardó y dónde + conteos reales + refresco de catálogo**: **cubierta** — `ImportarExcel.test.tsx::r35_éxito_anuncia_conteos_y_refresca`, `r35_confirmar_doble_clic_y_reintento_usan_la_misma_clave_y_el_error_sale_en_el_diálogo`; `InformesPeriodo.test.tsx::r38_textos_de_la_spec` («Informe guardado en Informes.» y «Ver copia»).
- **Acceso a Viajes filtrado al periodo afectado (`desde`/`hasta`)**: **débil** — `r35_éxito_anuncia_conteos_y_refresca` solo comprueba que existe el enlace `Ver viajes`, sin afirmar que su `href` incluya el periodo afectado.
- **Si falla el refresco permite repetir la consulta sin repetir la escritura**: **sin prueba** en web.

### R36 — Sin permiso y pérdida de sesión/asignación
- **Ocultar controles restringidos, mostrar «No tienes permiso para esta acción.» y enlace de vuelta**: **cubierta** en KPIs/Informes (`InformesPeriodo.test.tsx::r36_sin_permiso_y_pérdida_de_asignación`); **débil** en Importar (`r29_sin_permiso_para_no_admin` no comprueba el enlace «Volver a Inicio»).
- **Al recibir 403 elimina resultados y archivos de pantalla/caché**: **cubierta** para resultados en Informes (`r36_sin_permiso_y_pérdida_de_asignación: un 403 al reconsultar borra los resultados`); **sin prueba** en `ImportarExcel.test.tsx` (limpiar archivo/vista previa ante 403).

### R37 — Textos largos, 390 px, desplazamiento en contenedor y PDF
- **Textos largos partidos sin truncar y desplazamiento horizontal propio de tabla**: **cubierta** — `TablaDeInforme.test.tsx` (ambas pruebas), `InformesPeriodo.test.tsx::r37_textos_largos_y_móvil`, `e2e/importar-informes.spec.ts::R37: un folio de 40 caracteres se lee completo sin estirar la página`, `pdf.rs::r26_h5_una_palabra_ancha_tras_otra_se_parte_sin_pasar_del_ancho`.
- **La barra inferior a 390 px no oculta acciones**: **débil** — `e2e::R30: Mis informes del cliente...` verifica que el botón no salga del ancho (`<= 391`), pero no verifica solapamiento vertical contra la barra inferior.

### R38 — Validación GPS y antigüedad en tono neutro
- **«Sin fecha de validación», formato con antigüedad y nunca «Sin GPS»**: **cubierta** — `InformesPeriodo.test.tsx::r38_antigüedad_del_gps`, `e2e/importar-informes.spec.ts::R30/R39: informes consulta el periodo...`.
- **«Sin validación GPS» (cuando `gps` es `null`)**: **débil** — `r38_antigüedad_del_gps` solo cubre `gps.fecha === null` («Sin fecha de validación»).

### R39 — Teclado, 4 anchos, contraste AA, foco 2 px, 44 × 44 y movimiento reducido
- **44 × 44 px, axe AA, foco de 2 px en acento, retorno de foco en diálogos, foco en encabezado al retirar copia y movimiento reducido**: **cubierta en E2E** (`e2e/importar-informes.spec.ts::R29/R39...`, `R39: el foco vuelve...`, `R39: al retirar una copia...`, `R39: con movimiento reducido...`).
- **Equivalente textual de gráfica en KPIs**: **débil** (ver R30).

### R40 y R41 — Paridad y contrato OpenAPI
- **R40**: cubierta por `api/tests/informes_paridad.rs::r40_paridad_informes_y_calculos` y `r40_sheet_descargar_no_existe`.
- **R41**: cubierta por `api/tests/lectura_openapi.rs::r41_el_contrato_publica_importacion_e_informes_con_sus_errores` y `r27_el_contrato_de_la_web_esta_al_dia`.

---

## 2. Diez mutaciones sobre el commit `e255d5b` (en `/tmp/cobertura-web-agy`)

Todas ejecutadas contra `ImportarExcel.test.tsx` (M1–M6) e `InformesPeriodo.test.tsx` (M7–M10) sobre el código de `HEAD` (`e255d5b`):

1. **M1 (R29 — Confirmar sin vista válida)**: quitar `previa.totales.con_errores > 0` del `disabled` de «Confirmar importación» en `ImportarExcel.tsx` → **MUERTA** por `ImportarExcel.test.tsx::r29_vista_previa_con_indicadores_y_confirmar_explica_el_bloqueo_con_errores`.
2. **M2 (R29 — Cambio de archivo tras validar)**: omitir `invalidarPrevia()` en `alElegirArchivo` (`ImportarExcel.tsx`) → **MUERTA** por `ImportarExcel.test.tsx` (`r29_flujo_importar_y_cancelar_confirmación`).
3. **M3 (R33 — Doble envío en Validar)**: desactivar `if (guardando) return;` en `validar()` (`ImportarExcel.tsx`) → **MUERTA** por `ImportarExcel.test.tsx` (`r33_validar_dos_veces_seguido_no_duplica_la_peticion`).
4. **M4 (R35 — Clave de idempotencia en Confirmar)**: generar `nuevaClave()` en cada clic/reintento en `confirmar()` (`ImportarExcel.tsx`) → **MUERTA** por `ImportarExcel.test.tsx` (`r35_confirmar_doble_clic_y_reintento_usan_la_misma_clave_y_el_error_sale_en_el_diálogo`).
5. **M5 (R31 — Solo lectura)**: quitar `soloLectura` de `const bloqueado = soloLectura || pendiente !== null;` (`ImportarExcel.tsx`) → **MUERTA** por `ImportarExcel.test.tsx::r31_solo_lectura_bloquea_envíos`.
6. **M6 (R36 — Permiso por rol en Importar)**: desactivar `if (rol !== "admin")` (`ImportarExcel.tsx`) → **MUERTA** por `ImportarExcel.test.tsx::r29_sin_permiso_para_no_admin`.
7. **M7 (R30 — Guardar solo desde Total)**: quitar `categoria !== null` del `disabled` de «Guardar informe» (`InformesPeriodo.tsx`) → **MUERTA** por `InformesPeriodo.test.tsx::r30_vistas_por_rol_y_guardar_desde_total`.
8. **M8 (R30 — Cambio de filtros invalida guardado/descarga)**: forzar `desactualizado = false` (`InformesPeriodo.tsx`) → **MUERTA** por `InformesPeriodo.test.tsx` (`r30_cambiar_filtros_marca_desactualizado_y_bloquea_guardar_con_los_filtros_consultados`).
9. **M9 (R36 — 403 al reconsultar borra resultados)**: omitir `setInforme(null)` ante `403/404` en `consultar` (`InformesPeriodo.tsx`) → **MUERTA** por `InformesPeriodo.test.tsx` (`r36_sin_permiso_y_pérdida_de_asignación: un 403 al reconsultar borra los resultados`).
10. **M10 (R38 — Texto prohibido GPS)**: devolver `"Sin GPS"` en lugar de `"Sin fecha de validación"` cuando falta `gps.fecha` (`InformesPeriodo.tsx`) → **MUERTA** por `InformesPeriodo.test.tsx` (`r38_antigüedad_del_gps`).

Resultado: **10/10 mutaciones muertas** (ninguna sobrevivió).

---

## 3. Comparación con `specs/migracion-importar-informes/traceability.md` (R29–R41)

- Todas las pruebas citadas en `traceability.md` para R29–R41 **existen** en `HEAD` (`e255d5b`) con los nombres indicados.
- Todas las filas R29–R41 siguen en estado `pendiente` en `traceability.md`.
- Observaciones por fila donde la cita no cubre toda la obligación (sin editar `traceability.md`):
  - **R29**: las pruebas citadas no cubren el límite de 25 MiB / 2 000 filas en web ni `Tramos omitidos` en el diálogo de confirmación.
  - **R30**: las pruebas citadas no cubren paginación de tabla en informe/KPIs ni descarga de copia guardada.
  - **R31**: las pruebas citadas de `ImportarExcel.test.tsx` no cubren actualización ante respuesta `503 solo_lectura`.
  - **R32**: faltan pruebas para «No hay tramos para estos filtros.» («Cambiar filtros») y «No hay informes guardados.» («Volver»).
  - **R33**: `r33_carga_reserva_espacio_y_no_repite_envíos` no comprueba conservación efectiva del foco ni reserva geométrica.
  - **R35**: `r35_éxito_anuncia_conteos_y_refresca` no comprueba filtro de periodo en el enlace «Ver viajes» ni fallo del refresco tras confirmar.
  - **R36**: `r29_sin_permiso_para_no_admin` no comprueba «Volver a Inicio»; falta prueba de limpieza de archivos en Importar ante 403.
  - **R37**: no cita `TablaDeInforme.test.tsx` ni `e2e/importar-informes.spec.ts::R37: un folio de 40 caracteres...`.
  - **R38**: `r38_antigüedad_del_gps` no prueba el caso `gps === null` («Sin validación GPS»).
