# Informe 3c — Correcciones de la revisión cruzada de la web (16)

2026-12-16. Sin commit. Solo se trabajó en este worktree; no se leyeron secretos (§4).

## Correcciones (pruebas rojas primero, con su R-id)

| Punto | Qué cambió |
|---|---|
| H1 | Cambiar de hoja anula la vista previa y repropone las correspondencias con los encabezados de esa hoja (`r29_cambiar_de_hoja_anula_la_vista_previa_y_repropone_el_mapeo`). |
| H2 | Una sola regla de secuencia para todas las peticiones de Importar: cada invalidación la sube y cada respuesta vieja se descarta (`r29_una_respuesta_vieja_no_revive_la_vista_previa_tras_cambiar_de_cliente`, `r29_cambiar_el_filtro_de_fecha_anula_la_vista_previa`). |
| H3 | Confirmar usa una clave por lote (doble clic y reintento repiten la misma); el error y «Reintentar» viven dentro del diálogo; a medio envío no se puede cerrar; tras un resultado incierto, cerrar conserva el pendiente y la pantalla lo anuncia (`r35_confirmar_doble_clic_y_reintento_usan_la_misma_clave_y_el_error_sale_en_el_diálogo`). |
| H4 | Al cambiar periodo/cliente/estado sin consultar, los resultados se marcan «Cambiaste los filtros…» y guardar/descargar se bloquean; guardar y descargar usan los filtros consultados; con una consulta en curso, cambiar de indicador o de página gana siempre lo último (`r30_cambiar_filtros_marca_desactualizado_y_bloquea_guardar_con_los_filtros_consultados`, `r33_respuestas_fuera_de_orden_no_pisan_la_última_consulta`). |
| H6 | Control de archivo en español («Elegir archivo XLSX» + nombre una sola vez) y re-elegir el mismo archivo funciona; encabezados sin partir a media palabra; a 390 px cada informe guardado se lee completo en versión apilada, con sus acciones a la vista; diagnósticos por partes de 10, con el total (`r34_los_diagnósticos_se_muestran_por_partes_con_el_total` + aserción e2e a 390 px). |
| Periodos | En guardados se escriben `01/12/2026 a 16/12/2026`, nunca `2026-12-01`. |
| Barras | Color por estado según `docs/visual-direction.md` (ok, retraso, acento, neutro); número y texto se quedan. |
| Ayuda del archivo | Debajo del control, para que las tres etiquetas de la fila queden a la misma altura. |

## Mutaciones W1–W4 (`cruce.md`)

Cada rotura se repitió en una copia temporal, se comprobó que su prueba nueva falla y se revirtió: W1 (filtro de fecha sin invalidar) roja, W2 (confirmar sin el bloqueo de solo lectura) roja, W3 (diálogo sin `focoInicial`) roja, W4 (consultar sin guarda de secuencia) roja.

## Punto 7 de `encargo-3b.md`: tipos generados

`contrato-listo.md` apareció durante la espera (revisiones cada dos minutos). Se aplicó su sección «Lo que la web tiene que cambiar»:

- Tipos locales sustituidos por los generados de `tipos.ts` en `web/src/lib/api/importaciones.ts`; las pantallas reciben el `ClienteApi` de la sesión y se quitó el cast de las cuatro rutas (`importar`, `kpis`, `informes`, `mis-informes`).
- La confirmación reenvía el mismo multipart (archivo y opciones); `opciones` lleva `fila_encabezado` tal como devolvió la inspección, `columnas` cuando un encabezado se repite y `version_plantilla` con la plantilla elegida. La correspondencia automática usa primero la sugerencia del servidor (`columnas[].destino`) y luego los alias locales. `POST hojas` ya no manda `Idempotency-Key`.
- Informes: el detalle va siempre en `detalle: { pagina, limite, total, filas }`; `puede_retirar` decide el botón de retiro; guardar exige `cliente_id` numérico, como pide `InformeNuevo`.
- Pendiente de la v2 (parte 2): `vista_informe` y documentos afines aún no están en los parámetros generados de `GET /api/v2/viajes`; `consultarPeriodo` y `descargarPeriodo` conservan un cast acotado y comentado en `importaciones.ts`, que se quita cuando se publique `contrato-listo.md` v2. Las rutas de la API aún se están terminando: la e2e sigue con respuestas simuladas.

## Verificación

- `pnpm typecheck` y `pnpm lint`: limpios.
- Unitarias propias + `src/salida-del-build.test.ts`: 54 passed.
- E2E propio con `E2E_PUERTO=4186`: 24 passed (1440/1024/768/390).
- Capturas nuevas a 1440 y 390 revisadas (`importar-*`, `informes-*`, `kpis-*`, `mis-informes-*`): el control de archivo en español con la ayuda debajo, los guardados completos a 390 px y el periodo en formato `01/12/2026 a 16/12/2026` se ven correctos.
