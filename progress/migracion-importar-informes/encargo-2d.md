# Encargo: descargar el periodo consultado (16, parte 2P, tracker-oc3)

Resuelve las dudas de `informe-2.md`. Mismas reglas.

1. **PDF y CSV del periodo (R26, R27).** Sí existe ese contrato: design §2, fila «Copias históricas y nativas, visibilidad y descargas», y design §9. `GET /api/v2/viajes` con la misma `vista_informe`, sus filtros y `formato=pdf` (KPI o ejecutivo) o `formato=csv` (solo ejecutivo). `If-Match` lleva la `version_consulta` que vio la persona: si cambió, 409 para volver a consultar. Solo monitoreo. El binario se declara en OpenAPI. Usa `calcular_periodo` y `generar_pdf_async`.
2. **Límites (R26, design §9).** Son de los dos tipos de descarga: 10 000 filas, 500 páginas, 25 MiB y 30 s, con la misma reserva de concurrencia que Excel (429 con `Retry-After` si ya hay otro archivo en proceso; pídele el nombre de esa pieza a la parte 1 por `contrato-listo.md`, o déjala preparada si aún no existe). El tope de páginas se cuenta en el generador, antes de terminar el archivo. Sin filas, 422 con el aviso de acotar o cambiar los filtros, sin archivo.
3. **Cabeceras.** `Content-Disposition` con el tipo y la fecha en ISO, `nosniff` y `no-store`.
4. **Categoría.** Solo explora la tabla: el archivo lleva siempre el conjunto completo.

Prueba roja primero en `tests/informes_archivos.rs`: cada formato, versión vieja, cliente 403, sin filas, pasado cada tope, y que el texto del PDF y el CSV coinciden con la vista de la misma persona. Regenera el contrato y anótalo en «Cambios posteriores» de `contrato-listo.md`. Informe: sección nueva al final de `informe-2.md`.
