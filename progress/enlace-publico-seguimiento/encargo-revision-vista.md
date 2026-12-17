# Encargo: correcciones de la revisión de la 19, vista pública

Reglas: `encargo-comun.md` de esta carpeta. Fuente: hallazgos 5, 9, 10, 12 y 13 de `progress/review_enlace-publico-seguimiento.md` y las enmiendas del 2026-12-16 en `requirements.md` (R7, R10).
Tus archivos: `web/src/lib/ui/VistaPublica.tsx` y su prueba, `web/src/routes/s.$token.tsx`, `web/e2e/` de la vista pública. `TablaProgramadoVsReal.tsx` también la usan el detalle y Mis viajes: si la cambias, que esas pantallas queden igual y corre sus pruebas.

El contrato crece con `mostrar_mapa: boolean` y `tramo_en_curso: number | null`. Otra persona lo genera en `tipos.ts`; cuando exista `contrato-2-listo.md` ya está. Empieza por lo que no depende de eso.

1. **R15.** Tras «Reintentar» con éxito, el foco va al encabezado del viaje, no a `body`.
2. **R10.** Sin `mostrar_mapa` no se dibuja ese espacio ni su texto.
3. **R10.** A 390 px, programado, real y diferencia se ven sin desplazar hacia los lados. Conserva encabezados y relación de celda para lector de pantalla. Prueba de navegador a 390 px que mida que las cuatro columnas (o su versión apilada) quedan dentro de la pantalla.
4. **R10.** El encabezado y la Cita salen de `tramo_en_curso`, no de lo inferido. Quita `estadoInferido` si deja de usarse.
5. **R10.** El chip nunca dice «Sin GPS»: un viaje en curso dice «En curso» o su retraso. Cambia la prueba que hoy fija «Sin GPS», con la enmienda como motivo.

Prueba roja primero, con su R-id. Corre `typecheck`, `lint`, las pruebas unitarias de lo que toques y tus e2e con `E2E_PUERTO=4179` a 390, 768, 1024 y 1440 (usa solo datos de la API simulada que ya trae el e2e). Informe: `informe-revision-vista.md` en esta carpeta.
