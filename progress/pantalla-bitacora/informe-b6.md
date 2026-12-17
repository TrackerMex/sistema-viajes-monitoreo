# Informe B6 — estados de incidencia en la bitácora (pantalla-bitacora, R8)

2026-12-16, según `encargo-b6.md` (Cuarta revisión, bloqueo B6). Solo `web/` y la trazabilidad de la spec; sin commits. No se corrió Playwright, como pide el encargo.

## Qué se hizo

1. **Etiquetas de incidencia (B6).** `web/src/lib/dominio/estados.ts` ahora es la única fuente de los textos de estado de incidencia: exporta `ETIQUETAS_ESTADO_INCIDENCIA` (`abierta` → «Abierta», `en_seguimiento` → «En seguimiento», `resuelta` → «Resuelta»). La bitácora la reutiliza al componer `ETIQUETAS_DE_VALOR_ESTADO` en `web/src/lib/dominio/bitacora.ts`, y las tres vistas que ya tenían esos textos sueltos pasaron a leerlos de ahí: `IncidenciasDeViaje.tsx`, `ColaIncidencias.tsx` (solo el mapa de estado; los textos de filtro en plural no cambian) y `EstadoDeIncidencia` en `ResumenMisViajes.tsx`. El `textoDeLado` de la bitácora no cambió: un estado sin etiqueta sigue saliendo literal (`?? valor`), que era el comportamiento de «lo que escribe una persona se muestra tal cual» que se conserva para el resto de campos.
2. **Recorrido de la columna `estado` en `db/migrations/*.sql`.** Los únicos tipos y restricciones que fijan valores para columnas `estado` son: los ENUM de `0001_base.sql` (`viajes_estado`: `planificado`, `en_curso`, `completado`, `cancelado`; `viaje_tramos_estado`: `pendiente`, `en_curso`, `completado`, `cancelado`; `solicitudes_edicion_tramo_estado`: `pendiente`, `en_revision`, `aplicada`, `rechazada`, `cancelada`) y el `CHECK` de `estados_incidencia` en `0009_incidencias.sql` (`abierta`, `en_seguimiento`, `resuelta`). Otras menciones son comparaciones contra esos mismos valores o un `smallint BETWEEN 200 AND 299` que no es un código de estado. La unión son **12 valores**, y con los tres de incidencia ya suman los 12 con etiqueta en la bitácora; la prueba `B6/R8: todo valor de estado de las migraciones tiene etiqueta legible` los recorre uno a uno y exige su texto exacto, así que si una migración futura agrega un valor y nadie le pone etiqueta (o se quita una existente), la prueba —actualizada con el valor nuevo— lo detecta. La lista vive en la prueba, con la fuente citada en un comentario.
3. **`origen` viaje/seguimiento.** Las etiquetas ya estaban en `ETIQUETAS_ORIGEN`; quedó la prueba que pedía la revisión («Menor» de la cuarta revisión) para que no se puedan quitar en silencio.

## Pruebas (primero en rojo)

Nuevas en `web/src/lib/dominio/bitacora.test.ts`, todas con `R8` en el nombre:

- `B6/R8: los estados de una incidencia se leen con su etiqueta, no con el código interno` — `abierta → en_seguimiento` se lee «Estado: Abierta → En seguimiento», `en_seguimiento → resuelta` «… → Resuelta» y el alta «Estado: — → Abierta». **Roja antes del cambio** (salía el código literal).
- `B6/R8: todo valor de estado de las migraciones tiene etiqueta legible` — recorre los 12 valores anteriores esperando su texto. **Roja antes del cambio** por los tres de incidencia.
- `B6/R8: el origen viaje y seguimiento conservan su etiqueta` — «Origen: Viaje → Seguimiento». Pasaba ya (las etiquetas existían); queda como guarda para que quitarlas rompa la suite.

Corrida roja inicial: 2 fallidas, 19 pasadas en ese archivo. Verde después del cambio.

## Archivos tocados

- `web/src/lib/dominio/estados.ts` (mapa compartido nuevo), `web/src/lib/dominio/bitacora.ts` (lo compone en `ETIQUETAS_DE_VALOR_ESTADO`), `web/src/lib/dominio/bitacora.test.ts` (las tres pruebas) y, solo para reutilizar el mapa, `web/src/lib/ui/IncidenciasDeViaje.tsx`, `web/src/lib/ui/ColaIncidencias.tsx` y `web/src/lib/ui/ResumenMisViajes.tsx` (mismos textos, sin cambio visible).
- `specs/pantalla-bitacora/traceability.md`: fila R8 con las tres pruebas nuevas y el hueco de hash en blanco al final de la columna de commit (lo rellena el leader).

## Resultados reales

- `pnpm --dir web test` completo: **79 archivos, 697 pruebas, todas pasan** (694 de la revisión anterior + las 3 nuevas).
- `pnpm --dir web typecheck`: sin errores. `pnpm --dir web lint`: sin avisos.
- `bash scripts/format` sobre los archivos tocados: aplicado («OK formato aplicado»); un `tsc` intermedio marcó los textos del mapa compartido como posiblemente indefinidos en `IncidenciasDeViaje.tsx` y se resolvió con la misma aserción que ya usa `ColaIncidencias.tsx`.
- Playwright: no corrido, por instrucción expresa del encargo.
