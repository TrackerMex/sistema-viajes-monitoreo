# Informe 4d — Hallazgos de la revisión de la web del mapa (20)

2026-12-17. Worktree `.claude/worktrees/mapa-20`. Sin commit. Desde esta vuelta
la web de la 20 es de esta parte también (`MapaTracker`, `FichaUnidad`,
`TablaUnidades`, `seguimiento.tsx` incluidos). Pruebas rojas primero; cinco
mutaciones al final, cada una revertida.

## Los ocho puntos

1. **Ficha que se cierra sola.** En `seguimiento.tsx`, si la unidad elegida sale
   de la lista filtrada (o de la respuesta), se anuncia en una región
   `aria-live="polite"` («TN-101 ya no está en la lista.») y el foco va al
   encabezado «Unidades» (`tabIndex={-1}`) cuando quedó en `body`. `FichaUnidad`
   ya no enfoca un disparador desprendido del documento.
2. **Foco al abrir.** `FichaUnidad` enfoca su título al montar (solo al montar,
   para que un sondeo no lo robe); al cerrar vuelve al botón que la abrió.
   Pruebas en `FichaUnidad.test.tsx` y en la nueva ruta
   `web/src/routes/_monitoreo/-seguimiento.test.tsx`.
3. **Leyenda por estados.** `sinEstadoSinGps` pasa a ser `estados: readonly EstadoTonoMapa[]`.
   Por omisión la leyenda ya no nombra «En riesgo» (llega con la 18): trae
   «En tiempo», «Con retraso», «Detenido» y «Sin GPS». La vista pública pasa
   `estados={["ok", "retraso"]}`.
4. **Aviso de ruta.** La vista pública muestra `mapa.aviso_ruta` cuando viene
   (encima del mapa, con la posición si hay). `avance_pct` no se muestra en la
   pantalla pública (no se muestra desde la 4c y el contrato publicado aún no
   existe para retirarlo del tipo local).
5. **Mapa sin puntos.** Con el mapa base vacío se ve un aviso encima:
   «Ninguna unidad tiene posición ahora.» por omisión y «Este viaje todavía no
   tiene posición.» en `SeccionMapaDelViaje` y en la vista pública
   (prop `mensajeSinPuntos`).
6. **Trabajo repetido.** `MapaTracker` ya no reescribe un marcador que no
   cambió (compara posición, texto, tono y clase por id) ni recrea paradas
   iguales (mapa por clave tipo+etiqueta+coordenadas). Prueba con 200 unidades
   y dos respuestas idénticas contando `setLngLat` y remociones.
7. **Pruebas que faltaban.** Nueva `web/src/routes/_monitoreo/-seguimiento.test.tsx`:
   foco al abrir/cerrar, anuncio y foco al salir del filtro, selección desde el
   marcador, sondeo de 30 s con respuesta fallida que conserva las unidades.
   Vista pública: `aviso_ruta` visible y caso adversarial (la respuesta trae
   `velocidad`/`rumbo`/`detenido` y la pantalla no los usa ni los pinta).
   E2E: caso nuevo con `mapa` en `enlace-publico.spec.ts` (marcador dentro del
   lienzo, leyenda pública sin «Sin GPS»/«Detenido»/«En riesgo», sin km/h).
8. **Contrato.** Al cerrar esta vuelta aún no existe `contrato-listo.md`; siguen
   los tipos locales de `contrato-previo.md` en `mapa.ts` y `VistaPublica.tsx`.

Además, de paso y por los guardas de la suite: el círculo del marcador lleva
`motion-reduce:transition-none` y el buscador de `/seguimiento` usa `Campo`
(en vez de importar `shadcn/input` desde la ruta), con el atajo Ctrl+K intacto.

## Mutaciones (5, todas detectadas y revertidas)

| # | Rotura | Prueba que la nota |
|---|---|---|
| M1 | Quitar el foco al título de la ficha | `FichaUnidad.test` «al abrir, el foco va al título» |
| M2 | Quitar el anuncio al salir del filtro | `-seguimiento.test` «se anuncia y el foco va al encabezado» |
| M3 | Leyenda por omisión otra vez con «En riesgo» | `MapaTracker.test` «por omisión la leyenda no nombra En riesgo» |
| M4 | Ocultar el aviso sin puntos | `MapaTracker.test` «sin puntos el mapa base lleva el aviso» |
| M5 | Reescribir marcadores siempre (sin guardas) | `MapaTracker.test` «con 200 unidades… no reescribe» contando `setLngLat` |

## Verificación

| Comando | Resultado |
|---|---|
| `pnpm --dir web test` (suite completa) | 840 passed, 3 failed — los tres guardas de estilo heredados de la parte 3, sin relación con esta vuelta: `contraste` (blanco sobre fondo/tarjeta en `MapaTracker`), `valores-sueltos` (33 hallazgos en `MapaTracker`/`FichaUnidad`/`seguimiento`: `gap-1.5`, `rgba()`, literales `#…`, valores arbitrarios) y `texto-largo` (`whitespace-nowrap` de la 3b, «Textos sin partir»). Corregidos en esta vuelta los guardas de foco, movimiento y límites de shadcn, que sí eran de los archivos tocados |
| `pnpm --dir web typecheck` / `pnpm --dir web lint` | Sin errores ni avisos |
| `E2E_PUERTO=4189 pnpm --dir web test:e2e` (todo Playwright, tras comprobar con `pgrep` que tracker-agy había terminado su corrida) | 419 passed, 5 skipped |

Sin commit. Datos sintéticos en todas las pruebas; ningún mosaico real.
