# Informe: correcciones de la revisión de la 19, diálogo

2026-12-16, según `encargo-revision-dialogo.md` (hallazgos 3, 4, 8, 11, 14, 16 y 17 de `progress/review_enlace-publico-seguimiento.md` y las enmiendas R11/R16). Se trabajó solo en los archivos del encargo; no se tocaron los de la API ni los de la vista pública, que corrigen otras dos personas en este mismo worktree. Sin commits.

## Cambios por punto

1. **R16 (hallazgo 3) — «Ese enlace ya no está activo.»** En `useEnlaceDeViaje` (`web/src/lib/api/enlaces.ts`, `procesar`): si al guardar (`PATCH`) o desactivar (`DELETE`) la API responde 404 o 409, el mensaje que se muestra es «Ese enlace ya no está activo.» (no el del servidor, que habla del viaje: «No encontramos ese viaje.»), se vuelve a consultar el enlace (`invalidateQueries`) antes de cerrar la operación y, como la consulta da que ya no hay enlace activo, el campo con la URL y «Copiar enlace» dejan de ofrecerse. Si el viaje de verdad ya no existe, la consulta siguiente también da 404 y el enlace deja de mostrarse igual: el mensaje sigue teniendo sentido. Las pruebas simulan el texto real de la API («No encontramos ese viaje.») en el fallo de guardar/desactivar y también en la carga simulada (el gancho convierte ese 404 a «sin enlace», como antes). Las dos filas 404/409 de la tabla genérica de errores al guardar se retiraron de ahí porque ahora tienen su propio manejo; quedan cubiertas por las pruebas R16 dedicadas de abajo. Los demás errores (400, 403, 413, 415, 503) conservan su mensaje junto al diálogo y lo capturado.
2. **R12/R15 (hallazgo 4) — doble Enter.** Al mostrarse la confirmación de baja, el foco va a su botón «Cancelar» (`cancelarBajaRef` + efecto en `DialogoCompartir.tsx`): un segundo Enter pulsa Cancelar y cierra la confirmación, sin enviar ningún `DELETE`.
3. **Hallazgo 8 — hook tras el return.** `useAhora()` subió antes del `if (!puedeCompartir) return null`, junto a los demás ganchos del componente.
4. **Hallazgo 11 — copiar la URL completa.** La prueba de copiar ahora exige el valor exacto `${origin}/s/token-secreto-123`, no `stringContaining("/s/…")`: si se copiara la ruta relativa, la prueba falla.
5. **R11 (hallazgo 14) — «Sin cambio» con hora.** La opción deshabilitada del selector de vigencia dice ahora «Sin cambio (vence el dd/mm/aaaa hh:mm)» con `formatearFechaHora` (hora de Ciudad de México), en vez de solo la fecha.
6. **Hallazgo 16.** `detalleViaje.test.tsx`: «Compartir ETA» regresó al patrón prohibido de la pantalla de detalle (el botón legítimo «Compartir seguimiento» no se toca).
7. **Hallazgo 17 (solo el comentario).** Fuera el comentario viejo de `DialogoCompartir.test.tsx:3` («hasta que la parte 1 publique el contrato»): ahora dice que los tipos salen de `tipos.ts`. El resto del hallazgo 17 (status de documentos, casillas de tareas) no es de esta parte.

## Pruebas (primero en rojo, con su R-id)

Rojas antes del cambio y verdes después (única excepción: la de copiar, que ya pasaba y ahora exige el valor exacto):

- `web/src/lib/ui/DialogoCompartir.test.tsx::R16: un 404 al guardar dice «Ese enlace ya no está activo.», vuelve a consultar y deja de ofrecer la URL`
- `web/src/lib/ui/DialogoCompartir.test.tsx::R16: un 409 al guardar dice «Ese enlace ya no está activo.», vuelve a consultar y deja de ofrecer la URL`
- `web/src/lib/ui/DialogoCompartir.test.tsx::R16: un 404 al desactivar dice «Ese enlace ya no está activo.» y deja de ofrecer la URL`
- `web/src/lib/ui/DialogoCompartir.test.tsx::R12/R15: dos Enter seguidos en «Desactivar enlace» no lo desactivan y el foco va a Cancelar`
- `web/src/lib/ui/DialogoCompartir.test.tsx::R15: pasar puedeCompartir de falso a verdadero no truena por un hook tras el return` (monta con `puedeCompartir={false}` y lo cambia a verdadero con `rerender`; antes lanzaba el error de hooks)
- `web/src/lib/ui/DialogoCompartir.test.tsx::R12: copiar muestra «Enlace copiado.»` (endurecida: URL exacta con dominio)
- `web/src/lib/ui/DialogoCompartir.test.tsx::R3: con un enlace de 30 días creado hace 25, prender un permiso manda solo ese permiso, sin vigencia` (ahora exige «Sin cambio (vence el …)» con fecha y hora)
- `web/e2e/enlace-dialogo.spec.ts::R12/R15: dos Enter seguidos en «Desactivar enlace» no lo desactivan (foco a Cancelar)` (navegador, con teclado: crea el enlace, enfoca «Desactivar enlace», Enter dos veces y no sale ningún `DELETE`)

## Archivos tocados

`web/src/lib/ui/DialogoCompartir.tsx`, `web/src/lib/ui/DialogoCompartir.test.tsx`, `web/src/lib/api/enlaces.ts`, `web/src/lib/ui/detalleViaje.test.tsx` (solo el patrón del punto 6) y `web/e2e/enlace-dialogo.spec.ts` (solo la prueba nueva del doble Enter). Ningún archivo de la API ni de la vista pública.

## Resultados reales

- Corrida roja inicial de `DialogoCompartir.test.tsx`: **6 fallidas** (las tres R16, la del doble Enter, la de `puedeCompartir` y la de «Sin cambio» con hora), 21 pasadas.
- `pnpm vitest run src/lib/ui/DialogoCompartir.test.tsx src/lib/ui/detalleViaje.test.tsx`: **2 archivos, 44 pruebas, todas pasan** (tras formatear).
- `pnpm typecheck`: sin errores. `pnpm lint`: sin avisos.
- `E2E_PUERTO=4180 pnpm --dir web test:e2e e2e/enlace-dialogo.spec.ts`: **52 pasan** en los cuatro anchos. Las dos primeras corridas completas no arrancaron o fallaron por colisión con el servidor de Vite de la otra persona que trabaja en este mismo worktree a la vez (puerto y proceso ajenos, no se tocaron); la corrida final, ya libre el puerto, pasó completa, incluida la nueva del doble Enter a 1440/1024/768/390 px.
- `bash scripts/format` sobre los archivos tocados: aplicado. `git diff --check`: limpio.

## Dudas

- En el 404/409 al desactivar, el panel de confirmación queda abierto (el aviso «Ese enlace ya no está activo.» sale encima y el campo con la URL desaparece); cerrarlo con «Cancelar» o Esc es lo esperado, pero si se prefiere que el panel se cierre solo al reconsultar, es un cambio de una línea en el mismo archivo.
