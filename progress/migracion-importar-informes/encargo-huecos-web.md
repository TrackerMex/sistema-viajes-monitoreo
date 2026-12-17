# Encargo: cerrar los huecos de prueba de la web (16, tracker-agy y tracker-oc)

Salen de `cobertura-web.md`. tracker-oc3 edita ahora `ImportarExcel.tsx`, `InformesPeriodo.tsx`, `TablaDeInforme.tsx` y sus pruebas: **no los toques**; escribe en archivos nuevos.

**tracker-agy → `web/src/lib/ui/ImportarExcelHuecos.test.tsx`**
- R29: orden completo de los controles en el DOM; cambiar una correspondencia tras validar anula la vista; «Tramos omitidos» en el diálogo; texto con los límites (XLSX, 25 MiB, 2 000 filas) y qué hacer con otros formatos.
- R31: un `503 solo_lectura` al validar y al confirmar actualiza el estado común y no reintenta solo.
- R33: durante la carga el foco sigue en su botón y el espacio está reservado.
- R34: 409 al **confirmar** con el texto exacto de la spec.
- R35: «Ver viajes» lleva el periodo afectado; si falla el refresco, se repite la consulta y nunca la escritura.
- R36: «Volver a Inicio» sin permiso; un 403 borra archivo y vista previa.

**tracker-oc → `web/src/lib/ui/InformesPeriodoHuecos.test.tsx`**
- R30: paginación de la tabla (límites, al cambiar de filtro vuelve a la página 1); desglose por tipo de incidencia y equivalente en texto de la gráfica; descargar y retirar una copia, con confirmación y cancelación.
- R31: lo mismo del 503 al guardar y al retirar.
- R32: los dos vacíos con su botón, y que ninguno lleve ícono ni tono de éxito.
- R33: foco y espacio durante la carga.
- R38: «Sin validación GPS» cuando `gps` es nulo.

Para los dos: lee el texto exacto en `specs/migracion-importar-informes/requirements.md`. Si la prueba sale roja, es un **defecto**: no la aflojes ni lo arregles; anótalo con archivo y línea, déjala en un bloque aparte marcado con su R-id y avísalo en el informe. Una mutación por requisito, en tu copia. Solo pruebas unitarias: nada de Playwright, que está ocupado. Sin commit. Informe: `informe-huecos-agy.md` + `listo-huecos-agy.md`, o `informe-huecos-oc.md` + `listo-huecos-oc.md`.
