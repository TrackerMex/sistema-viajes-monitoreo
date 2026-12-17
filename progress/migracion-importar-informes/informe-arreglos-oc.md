# Informe arreglos (tracker-oc) — los cuatro defectos de Informes

2026-12-17. Worktree `importar-16`, tras esperar a `listo-3h.md` y a que los
cambios de tracker-oc3 tuvieran commit (`46d9d04`). Sin commit. Las pruebas
rojas de `InformesPeriodoHuecos.test.tsx` pasan a verde **sin cambiar lo que
esperan**: se quitó el bloque `DEFECTOS conocidos` y los prefijos `DEFECTO:`
de los títulos; ninguna aserción se aflojó (solo se ajustó una consulta de
prueba de `button` a `link` para «Volver», que es un `EnlaceBoton`).

## Los cuatro defectos, corregidos en `InformesPeriodo.tsx`

1. **R31 — 503 al guardar.** Ante un `503 solo_lectura`, el componente refleja
   el estado común de solo lectura: marca la fase compartida con
   `bloquearEscritura(queryClient)` (el patrón de `api/fase`, el mismo que el
   cliente aplica vía `alResponderSoloLectura`) y lo refleja de inmediato con
   `soloLecturaEfectiva`, que muestra el aviso común y deshabilita
   guardar/descargar/retirar. Sin reintento automático (una sola llamada).
2. **R31 — 503 al retirar.** El mismo camino en `confirmarRetiro` (y en
   `reemplazarCopia`, por la misma regla).
3. **R32 — «No hay tramos para estos filtros.»** Lleva el botón
   «Cambiar filtros», que manda el foco al primer filtro («Desde»), tanto en
   la tabla vacía como en el `Vacio` sin informe.
4. **R32 — «No hay informes guardados.»** Lleva «Volver» (enlace a Informes).
   Ningún vacío lleva ícono ni tono de éxito (afirmado en las pruebas).

Nota de implementación: para no romper el componente cuando se renderiza sin
proveedor de consultas (pruebas aisladas), el cliente se lee con
`useContext(QueryClientContext)` y `bloquearEscritura` solo se llama si hay
cliente; el estado local refleja el 503 igual.

## Verificación

| Comando | Resultado |
|---|---|
| `pnpm --dir web test` (suite completa) | 1049 passed; **1 rojo ajeno**: `InformesPeriodoError.test.tsx > r34_error_sin_datos_no_muestra_el_vacio`, archivo nuevo de tracker-oc3 (su prueba roja en curso, creada hoy a las 04:06); no es de esta vuelta y no se tocó. Los 4 `expected fail` son los defectos de tracker-agy aún sin corregir |
| `pnpm --dir web typecheck` / `pnpm --dir web lint` | Sin errores ni avisos |
| `pnpm --dir web build` | Paquete principal 456.71 kB (< 495 000 B) |
| `E2E_PUERTO=4186 pnpm --dir web test:e2e` (completa, sin corrida ajena en este worktree) | 469 passed en la corrida conjunta, con 1 fallo de infraestructura de captura (`Page.captureScreenshot: Unable to capture screenshot` en Inicio 1440) que al repetir en solitario pasó; 38 skipped |
| Capturas de otras features | Restauradas con `git restore`; solo quedan las de `migracion-importar-informes` |

Las pruebas de esta vuelta (`InformesPeriodoHuecos.test.tsx`, 10/10) quedan en
verde: paginación con límites y regreso a la página 1 al cambiar de filtro,
desglose por tipo de incidencia y equivalente textual, descargar y retirar
copias con confirmación y cancelación, los dos 503, los dos vacíos con su
botón, foco y espacio durante la carga, y «Sin validación GPS» con `gps` nulo.
