# Informe de la parte 4a — detalles A, B, D, E y F

Fecha: 2026-12-16. Worktree `.claude/worktrees/mapa-20` (feature 20, parte 4a).
Se resolvieron los detalles A, B, D, E y F de la tabla de `arranque.md`
(«Hallazgos nuevos» de `progress/review_enlace-publico-seguimiento.md`). El
detalle C es de la parte 2 (API) y no se tocó.

Archivos tocados, solo los asignados: `web/src/lib/ui/DialogoCompartir.tsx`,
`web/src/lib/ui/VistaPublica.tsx` y sus pruebas
(`web/src/lib/ui/DialogoCompartir.test.tsx`,
`web/src/routes/-s.$token.test.tsx`, `web/e2e/enlace-publico.spec.ts`).
`s.$token.tsx` no necesitó cambios: su vista ya delega en `VistaPublica`.

## Método

Por cada detalle: prueba roja primero (falla por la razón buscada), arreglo
mínimo, prueba en verde y, al final, **romper el arreglo a propósito** para
comprobar que la prueba lo nota. Datos sintéticos y API simulada; sin secretos.

## Detalle por detalle

| Detalle | Prueba añadida | Arreglo | Comprobación rompiendo el arreglo |
|---|---|---|---|
| **A.** Al cancelar «Desactivar enlace», el foco vuelve a ese botón y no a «Vista previa» | `DialogoCompartir.test.tsx` «A: al cancelar la confirmación de baja el foco vuelve a «Desactivar enlace»» | `DialogoCompartir.tsx`: la confirmación marca una bandera al cancelar y un efecto devuelve el foco a «Desactivar enlace» cuando la vista normal ya está montada. Al desactivar de verdad no se refocusea. | Comentado `desactivarRef.current?.focus()` → la prueba A falla; restaurado. |
| **B.** El foco no se pierde en `body` tras «Guardar cambios» (éxito o 404/409) | `DialogoCompartir.test.tsx` «B: tras «Guardar cambios» el foco no queda en body» y «B: un 404 al guardar deja el foco en el aviso, no en body» | `DialogoCompartir.tsx`: al terminar el envío (guardar o crear) se pide enfocar; un efecto espera al cuadro en que el enlace recargado o el aviso ya existe: foco al campo «Enlace público» si salió bien y al aviso si falló. | Comentado `setFocoTrasGuardar(...)` → las dos pruebas B fallan; restaurado. |
| **D.** Prueba de que la tabla pública abre en el tramo en curso | `-s.$token.test.tsx` «D: la tabla pública abre en el tramo en curso del contrato, no en el inferido de los horarios» (con `tramo_en_curso: 2` y horarios que harían inferir el 1, comprueba `aria-pressed` de las pestañas) | Ninguno: el código ya estaba bien; faltaba la prueba. | Quitado `viaje.tramo_en_curso` del prop `tramo` de la tabla en `VistaPublica.tsx` → la prueba D falla; restaurado. |
| **E.** El encabezado enfocado usa el contorno de 2 px en acento | `enlace-publico.spec.ts` «E: el encabezado enfocado tras reintentar lleva el contorno de 2 px en acento» (reintento por teclado y medición con `getComputedStyle`) | `VistaPublica.tsx`: el `h1` que recibe el foco lleva `focus-visible:foco` (utilidad de `tokens.css`, 2 px sólidos en acento). | Quitada la clase `focus-visible:foco` → la prueba E falla en 1440; restaurada. |
| **F.** Las páginas de 404, 429 y 503 tienen encabezado de nivel 1 | `-s.$token.test.tsx` «F: las páginas de 404, 429 y 503 tienen encabezado de nivel 1» (los tres estados) y la aserción de `h1` en las pruebas e2e del 404, el 429 y la caída de red | `VistaPublica.tsx`: el 404 muestra el mensaje en un `h1` dentro de `Empty`; el 429 y el 503 llevan `h1` («Demasiadas solicitudes» y «No se pudo cargar el seguimiento») antes de su aviso. El aviso del 503 quedó en «Revisa tu conexión y vuelve a intentarlo.» para no repetir el texto del encabezado. | La prueba F nació roja: los tres estados no tenían `h1`. Con los `h1` pasa. |

## Comandos y resultados

| Comando | Resultado |
|---|---|
| `pnpm typecheck` | Sin errores |
| `pnpm lint` | Sin avisos |
| `pnpm exec vitest run src/lib/ui/DialogoCompartir.test.tsx src/routes/-s.$token.test.tsx` | 2 archivos, 44 pruebas en verde |
| `E2E_PUERTO=4189 pnpm exec playwright test e2e/enlace-dialogo.spec.ts e2e/enlace-publico.spec.ts --project=1440 --project=390` | 51 en verde, 1 omitida (una captura que solo corre en su ancho) |
| `bash scripts/format --check` sobre los archivos tocados | «OK formato al día» |

## Notas para quien siga

- La prueba D es la que faltaba: cualquier cambio futuro que deje de pasar
  `viaje.tramo_en_curso` a la tabla la rompe.
- En E, `:focus-visible` sí se pinta sobre el encabezado cuando el reintento se
  dispara por teclado (comprobado en Chromium a 1440 y 390). Si se dispara con
  ratón no se pinta, como manda la regla del sistema visual.
- **Capturas reescritas por Playwright:** correr `enlace-dialogo.spec.ts` reescribió
  `progress/enlace-publico-seguimiento/enlace-dialogo-1440.png` y `-390.png`
  (las toma el propio spec). No las restauré porque este encargo prohíbe
  `checkout`: descártalas antes de confirmar cambios.
- Sin commit, push, stash, reset ni checkout.
