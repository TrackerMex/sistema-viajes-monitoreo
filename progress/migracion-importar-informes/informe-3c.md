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

## Vuelta 3d

Seis detalles de `encargo-3d.md`, con prueba roja primero (6 rojas nuevas, todas con su R-id):

1. **Otro archivo no hereda el mapeo (R29).** Al elegir un archivo nuevo, las correspondencias se proponen desde cero desde su primera hoja (`r29_otro_archivo_no_hereda_el_mapeo_del_anterior`).
2. **Encabezado repetido por columna (R29).** Los encabezados repetidos se distinguen en la lista por su letra («Cita de carga (columna I)»), la persona elige la columna y esa es la que se manda en `opciones.columnas` (`r29_encabezado_repetido_se_elige_por_columna_y_se_manda_elegida`).
3. **Descargar diagnósticos con error visible (R34).** `descargarDiagnosticos` captura el fallo, muestra el mensaje y permite repetir (`r34_descargar_diagnosticos_muestra_el_error_y_permite_repetir`). Lo mismo quedó en las descargas de informes (periodo y copia), que antes callaban los errores no tipados (`r34_descargar_el_periodo_muestra_el_error`).
4. **Fila «Cliente, archivo y hoja» alineada (R39).** La rejilla alinea arriba (`items-start`) y el estado «Selecciona un archivo» vive dentro de la columna del archivo, así que «Hoja» ya no cae de fila. Medido en la e2e a 1440 y 1024: las tres etiquetas quedan a ±2 px, y la captura `importar-1440.png` lo muestra.
5. **Estado de fila en singular (R30).** La tabla de KPIs dice «Programado» y «Cancelado» por tramo; los indicadores siguen en plural (`r30_estado_de_fila_en_singular_y_folio_sin_partir`).
6. **Folio y fechas sin partir (R37).** Nueva columna `sinPartir` en `TablaDeInforme` (`whitespace-nowrap` en vez de `wrap-anywhere`), aplicada al folio y a las cuatro fechas del informe; la tabla se desplaza en su contenedor. Verificado en unitarias y con la altura del folio a 390 px en la e2e.

Verificación de la vuelta: `pnpm typecheck` y `pnpm lint` limpios; unitarias propias + `src/salida-del-build.test.ts`, 60 passed; e2e propio con `E2E_PUERTO=4186`, 24 passed. Sin commit.
