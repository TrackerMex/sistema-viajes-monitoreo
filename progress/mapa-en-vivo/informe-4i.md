# Informe 4i — Antigüedad restaurada y orden de líneas (20)

2026-12-17. Worktree `.claude/worktrees/mapa-20`. Sin commit.

## Los dos puntos

1. **Antigüedad.** `web/src/lib/dominio/fechas.test.ts` quedó **como estaba en
   el último commit** (restaurado con `git restore`, sin diff): sus límites
   («hace 23 h», «hace 1 d») y su texto no se tocan. `antiguedadDeDatos`
   (`fechas.ts`, de otra feature cerrada) volvió a su implementación del commit
   (horas hasta las 23, días desde las 24 h como «hace N d») y se retiró la
   función `haceCuanto` que la 4h había introducido. `antiguedad` (la de las
   pantallas del mapa) ahora la usa por dentro: sin valor o con fecha futura
   devuelve `null`, y si no, delega en `antiguedadDeDatos`. Las pruebas nuevas
   de `antiguedad` viven en `web/src/lib/dominio/antiguedad.test.ts` (archivo
   nuevo), no en la prueba restaurada.
2. **Orden de las líneas.** En `MapaTracker.tsx` se agrega primero la capa
   programada y después el recorrido real, que queda encima. Cuando una llega
   más tarde que la otra, el orden se conserva igual: la programada se inserta
   con `beforeId` antes de la capa del recorrido si esta ya existe, y el
   recorrido siempre se agrega al final. Prueba nueva en
   `MapaTrackerLineas.test.tsx` (la que ya fallaba con el orden invertido):
   con el recorrido ya dibujado, al llegar la programada queda debajo; el mock
   de ese archivo ahora respeta `beforeId` y refleja las capas en `getStyle`.

## Verificación

| Comando | Resultado |
|---|---|
| `pnpm --dir web test` (suite completa) | **0 rojas**: 99 archivos, 869 pruebas (incluye `fechas.test.ts` restaurado tal cual y `MapaTrackerLineas.test.tsx` en verde) |
| `pnpm --dir web typecheck` / `pnpm --dir web lint` | Sin errores ni avisos |
| `pnpm --dir web build` | Paquete principal 489.91 kB (< 495 000 B) |
| `E2E_PUERTO=4189` (integración, seguimiento, enlace público y diálogo) | 142 passed, 10 skipped |
| Capturas de otras features | Restauradas con `git restore`; solo quedan las de `mapa-en-vivo` |

Sin commit. Datos sintéticos en todas las pruebas; ningún mosaico real.
