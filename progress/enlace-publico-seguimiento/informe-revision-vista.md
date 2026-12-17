# Informe — Correcciones de la revisión de la 19, vista pública

Encargo: `encargo-revision-vista.md` (hallazgos 5, 9, 10, 12 y 13 de
`progress/review_enlace-publico-seguimiento.md` y las enmiendas del 2026-12-16 en R7/R10).
Solo se tocaron mis archivos: `web/src/lib/ui/VistaPublica.tsx`,
`web/src/lib/ui/TablaProgramadoVsReal.tsx`, `web/src/routes/-s.$token.test.tsx` y
`web/e2e/enlace-publico.spec.ts` (más la captura `enlace-publico-390.png` que el propio e2e
regenera). Sin commits. El contrato v2 (`mostrar_mapa`, `tramo_en_curso` en `tipos.ts`) lo
publicó el agente de la parte API a mitad de esta sesión (`contrato-2-listo.md`); los puntos 2
y 4 se hicieron contra esos tipos generados, sin tocarlos.

## Qué se corrigió, por punto del encargo

1. **R15 — foco tras «Reintentar» (hallazgo 5).** `VistaPublica.tsx`: al pulsar «Reintentar» se
   arma una marca; cuando la respuesta llega bien, el foco va al `<h1>` del viaje
   (`tabIndex={-1}`), no a `body`. Si el reintento vuelve a fallar, la marca queda para el
   siguiente éxito.
2. **R10 — sin permiso de mapa no hay espacio ni texto de mapa (hallazgo 9).** El `Vacio`
   «El mapa en vivo todavía no está disponible.» solo se dibuja con `viaje.mostrar_mapa`
   (campo nuevo del contrato v2); sin el permiso no aparece ni el espacio ni la palabra.
3. **R10 — a 390 px sin desplazamiento lateral (hallazgo 10).** `TablaProgramadoVsReal` acepta
   una prop opt-in `apiladaEnMovil` (solo la pasa la vista pública): bajo `sm` se lee por hito
   (nombre y lugar, y debajo `Programado`, `Real` y `Diferencia` en un `dl` con `dt`/`dd`, que
   conserva la relación encabezado→valor para el lector de pantalla) y la tabla clásica queda
   oculta; desde `sm` se ve la tabla de siempre. Sin la prop, el DOM y las clases de detalle y
   Mis viajes quedan exactamente como estaban (sus pruebas pasan tal cual, ver abajo).
4. **R7/R10 — encabezado y Cita desde `tramo_en_curso` (hallazgo 12).** El tramo de referencia
   es primero el que trae el contrato (`viaje.tramo_en_curso`, con la regla de Mis viajes en el
   servidor); lo inferido de los horarios reales queda solo como respaldo cuando el contrato
   trae `null`. La tabla arranca también en ese tramo
   (`tramo={tramoElegido ?? viaje.tramo_en_curso ?? undefined}`). `estadoInferido` **no** se
   quitó: sigue usándose en `aTramoDeTabla` para el `estado` que lee la tabla (respaldo de
   selección y chip de cancelado) y en el respaldo anterior; lo que dejó de usarse para decidir
   el encabezado es la inferencia como única fuente.
5. **R10 — el chip nunca dice «Sin GPS» (hallazgo 13).** En la vista pública, un viaje
   `en_curso` sin retraso muestra el chip «En curso» (tono e ícono del estado en curso); con
   retraso muestra su retraso, como siempre. La lógica de monitoreo (`estadoViaje`) no cambió:
   Mis viajes sigue diciendo «Sin GPS». La prueba que fijaba la igualdad entre ambas
   (`detalles-4/4`) se cambió con la enmienda como motivo: ahora afirma el contraste.

## R-ids y sus pruebas (`archivo::nombre`)

| R-id | Prueba |
|---|---|
| R15 (punto 1) | `web/src/routes/-s.$token.test.tsx::R15: tras «Reintentar» con éxito, el foco va al encabezado del viaje y no a body` |
| R10 (punto 2) | `web/src/routes/-s.$token.test.tsx::R10: sin el permiso mostrar_mapa no se dibuja el espacio del mapa ni su texto` |
| R10 (punto 3) | `web/src/routes/-s.$token.test.tsx::R10: en celular los horarios se ofrecen apilados, sin desplazar hacia los lados`; `web/e2e/enlace-publico.spec.ts::R10: a 390 px programado, real y diferencia se ven apilados dentro de la pantalla, sin desplazar hacia los lados` (mide en el navegador que la versión apilada es la visible, que la tabla queda oculta, que no hay desborde de página y que ningún elemento sale del ancho; también se reforzó el primer test del spec para medir lo apilado a 390 px en vez de la tabla desplazable) |
| R7/R10 (punto 4) | `web/src/routes/-s.$token.test.tsx::R7/R10: el encabezado y la Cita salen de tramo_en_curso del contrato, no de lo inferido de los horarios` (fixture donde lo inferido daría el tramo 1 y el contrato manda el 2); la prueba previa `correccion-4/H2: ruta, Cita y estado salen del tramo en curso, no del primero` quedó con `tramo_en_curso: 2` en su fixture y sigue verde |
| R10 (punto 5) | `web/src/routes/-s.$token.test.tsx::R10 (enmienda tras la revisión): el mismo viaje en curso y sin retraso dice «Sin GPS» en Mis viajes y «En curso» en la vista pública, que nunca dice «Sin GPS»` (sustituye a la antigua `detalles-4/4`, que fijaba «Sin GPS» en ambos lados) |

Las tres pruebas nuevas de unidad y la de navegador se corrieron en rojo antes del cambio
(3 fallos de unidad y el e2e a 390 px en rojo, cada uno por la ausencia de lo que afirma), y en
verde después. Las pruebas preexistentes tocadas por el cambio de DOM (la fila de «Regreso a
origen» se busca ahora dentro de la tabla, porque la versión apilada trae el mismo texto, y la
pestaña de tramo del e2e busca el lugar en la versión visible según el ancho) quedaron ajustadas
solo en ese alcance.

## Comandos corridos y resultado real

- Rojo → verde (unidades): las 3 pruebas nuevas/rectificadas fallaron antes y pasan después.
- `pnpm --dir web exec vitest run src/routes/-s.$token.test.tsx
  src/lib/ui/TablaProgramadoVsReal.test.tsx src/lib/ui/detalleViaje.test.tsx
  src/lib/ui/misViajes.test.tsx src/lib/api/publico.test.ts` → **74 passed** (detalle y
  Mis viajes, los otros consumidores de la tabla, sin cambios).
- `pnpm --dir web typecheck` → limpio. `pnpm --dir web lint` → limpio.
- `E2E_PUERTO=4179 pnpm --dir web test:e2e e2e/enlace-publico.spec.ts` (390, 768, 1024 y
  1440) → **43 passed, 5 skipped** en la corrida final. Hubo corridas intermedias con fallos
  intermitentes en pruebas ajenas a este cambio (foco de teclado, 404 de red) y una que ni
  arrancó el servidor de Vite por el lock de otro agente corriendo e2e en este mismo worktree;
  repetidas de forma aislada, esas pruebas pasan (8/8).
- `bash scripts/format` sobre los 4 archivos tocados → aplicado (y reverificado tras el último
  ajuste del spec).

## Dudas y lo que falta

- Los puntos 2 y 4 dependían del contrato v2; como aterrizó a mitad de sesión, quedaron
  implementados contra los tipos generados (`mostrar_mapa: boolean` obligatorio,
  `tramo_en_curso?: number | null`). Si el contrato volviera a cambiar la nulabilidad de
  `tramo_en_curso`, el respaldo inferido seguiría cubriendo el caso.
- `estadoInferido` se conserva a propósito (ver punto 4 arriba): quitarlo exigiría que la tabla
  dejara de recibir `estado` por tramo, lo que cambiaría la selección por defecto en
  detalle/Mis viajes, fuera de mi alcance.
- En el árbol quedaron cambios de otros agentes en curso en este mismo worktree (API de la
  revisión, diálogo y sus capturas); no los toqué.
