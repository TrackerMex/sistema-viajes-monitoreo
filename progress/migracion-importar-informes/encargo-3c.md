# Encargo: corregir la revisión cruzada de la web (16)

Mismas reglas que `encargo-3.md`. Fuente: `cruce.md`. Deja de esperar el contrato; lo retomas al final.

1. **H1.** Cambiar la hoja anula la vista previa y vuelve a proponer las correspondencias con los encabezados de esa hoja.
2. **H2.** Una respuesta de un cliente, archivo u opciones que ya no son los vigentes se descarta. Resuélvelo para todas las peticiones de la pantalla con una sola regla, no caso por caso. Lo que se confirma es exactamente lo que se ve.
3. **H3.** Confirmar usa una clave por lote: doble clic y reintento repiten la misma. El error y «Reintentar» salen dentro del diálogo. A medio envío no se puede cerrar; tras un resultado incierto, cerrar conserva el pendiente y la pantalla lo dice.
4. **H4.** Al cambiar periodo, cliente o estado sin consultar, los resultados se marcan como «Cambiaste los filtros. Consulta de nuevo para actualizar los resultados.» y guardar o descargar quedan bloqueados. Guardar y descargar usan los filtros consultados, no los que están en los campos. Cambiar de indicador o de página mientras hay una consulta en curso gana siempre lo último.
5. **H6.** Control de archivo en español («Elegir archivo XLSX» y el nombre elegido) y que elegir otra vez el mismo archivo funcione. Los encabezados no se parten a media palabra. En 390 px, cada informe guardado se lee completo con sus acciones a la vista. Los diagnósticos se muestran por partes, con el total.
6. **Periodos** en la tabla de guardados como `01/12/2026 a 16/12/2026`, nunca `2026-12-01`.
7. **Barras de indicadores.** Hoy todas usan el color de acento. Revisa en `docs/visual-direction.md` qué color corresponde a cada estado y aplícalo; el número y el texto se quedan.
8. **Ayuda del archivo** debajo del control, para que las tres etiquetas de la fila queden a la misma altura.
9. **Pruebas que faltan:** W1 a W4 de `cruce.md`. Repite cada rotura, comprueba que ahora falla y revierte.

Prueba roja primero, con su R-id. Mira las capturas nuevas a 1440 y 390. Después, el punto 7 de `encargo-3b.md` (tipos generados) cuando exista `contrato-listo.md`, revisando cada dos minutos hasta 40. Informe: `informe-3c.md`.
