# Informe 4 — vista pública (19, parte 4)

2026-12-16. Sin commits. El agente anterior había dejado `web/src/lib/api/publico.ts`; lo revisé y **no** lo reusé tal cual: su tipo local inventaba una forma plana (estado y operador por tramo, horarios sueltos), distinta del DTO real de la API de la parte 2 (`VistaDelEnlace` con `horarios` anidados). Corregí los tipos a esa forma y conservé su lógica de fetch (sin sesión, `credentials: "omit"`, 404/429/error como resultado, nunca lanza por HTTP).

## Archivos

- `web/src/lib/api/publico.ts` (corregido) — cliente sin sesión contra `GET /api/v2/s/{token}`: tipos del DTO real (folio, económico, estado, con_retraso, operador solo con permiso, tramos con `horarios` anidados solo con permiso), formato de token de 43 caracteres, espera del `Retry-After` (por omisión 60 s) y resultados `listo|no_encontrado|limite|error`. Nunca manda `Authorization`.
- `web/src/lib/api/publico.test.ts` — pruebas del cliente con `fetch` simulado.
- `web/src/routes/s.$token.tsx` (+ `s.$token.test.tsx`) — la vista pública: carga con esqueleto, 404 con el `Vacio` de R16, 429 con su espera y «Reintentar», error de red con «Reintentar», y listo con folio/económico, chip de estado, operador solo si viene, el `Vacio` «El mapa en vivo todavía no está disponible.» (R10, sin mapa todavía) y la tabla programado vs. real solo con `mostrar_horarios` (sin el permiso, lista de ruta por tramo). El título de la pestaña es genérico («Seguimiento del viaje», sin datos) y salen las metas `robots` `noindex, nofollow` y `referrer` `no-referrer` (React las eleva al `<head>`).
- `web/src/routes/__root.tsx` — la guarda raíz admite `/s/<token>` sin sesión (sin Clerk ni fase en esa ruta); el resto igual.
- `web/src/lib/ui/TablaProgramadoVsReal.tsx` — tipo mínimo `TramoDeTabla` (todos los campos que la tabla lee, opcionales salvo `tramo_numero`): las pantallas internas pasan el `Tramo` completo sin cambiar lo que muestran, y la vista pública pasa solo los campos del DTO. Sus pruebas siguen en verde.
- `web/e2e/enlace-publico.spec.ts` — Playwright con respuestas propias, puerto 4180, sin tocar `api-sintetica.ts`.

## R-id → prueba

| R-id | Prueba |
|---|---|
| R10 (vista pública) | `s.$token.test.tsx::R7/R10: con horarios muestra folio, económico, estado, el Vacio del mapa y la tabla programado vs. real`; e2e `R7/R10/R18: la vista pública carga solo su ruta, sin sesión ni Authorization` |
| R15 (vista pública) | e2e a 1440/1024/768/390 px: estructura contra la captura 15 (sin mapa todavía), axe completo sobre `main`, sin desbordamiento horizontal; `s.$token.test.tsx` cubre carga/error |
| R16 (vacío) | `s.$token.test.tsx::R16: el 404 muestra el Vacio de enlace vencido sin prometer otro`; e2e `R8/R16: el 404 muestra el Vacio de enlace vencido` |
| R17 | e2e `R17: capturas de la vista pública a 1440 y 390 px` + axe del primer test |
| R18 | `publico.test.ts::R18: pide solo la ruta pública, sin Authorization y con credentials omit`; e2e de interceptación: toda petición a `/api/v2` es ese único `GET /api/v2/s/<token>` sin `Authorization` (en desarrollo el efecto monta dos veces y salen dos GET idénticos; ninguna otra ruta, ni Clerk ni fase) |
| R7/R8/R9 | `publico.test.ts::R7/R8/R9…` (404, 429 con espera, error de red); `s.$token.test.tsx::R9/R16: el 429 dice cuánto esperar y el error de red ofrece reintentar`; e2e `R9/R16` y `R16: la caída de red ofrece reintentar` |

## Resultados reales

- `pnpm vitest run src/lib/api/publico.test.ts src/routes/s.$token.test.tsx src/lib/ui/TablaProgramadoVsReal.test.tsx src/lib/ui/Interruptor.test.tsx src/lib/ui/DialogoCompartir.test.tsx` → **5 archivos, 26 pruebas, todas pasan** (más `misViajes`/`detalleViaje` en la corrida anterior: 63 en total con las de la parte 3).
- `pnpm typecheck` → sin errores. `pnpm lint` → sin avisos.
- `E2E_PUERTO=4180 pnpm exec playwright test e2e/enlace-publico.spec.ts` → **18 pasan, 2 omitidas** (las de captura, solo a 1440/390 por diseño de la prueba).
- `bash scripts/format --check` sobre lo tocado → «OK formato al día». `git diff --check` sin errores.
- `pnpm test` completo: **no** lo corrí entero en esta vuelta (encargo común: solo las pruebas de lo mío); sí `src/salida-del-build.test.ts` (ver abajo).

## Presupuesto del bundle principal (R32) — NO cumple, sin tocar el límite

`src/salida-del-build.test.ts::R32` **falla**: el bundle principal pesa **510 686 bytes** (límite 500 000, sin tocarlo, como pide el encargo). Lo que sí cumple esta parte:

- El chunk de `/s/$token` es separado (`s._token-*.js`) y **no contiene Clerk** (0 menciones a `clerk` en el chunk) ni pantallas internas: su código es la ruta pública, `publico.ts` y la tabla.
- El chunk principal creció antes de esta parte: medí un build de HEAD exportado (`git archive`, sin tocar este árbol) y su chunk de entrada pesa 485 159 bytes; el actual pesa 510 096. Las cadenas propias del diálogo (`mostrar_operador`, «Enlace público») **no** están en el chunk principal (van en su chunk perezoso `DialogoCompartir-*.js`, igual que la vista pública), así que el exceso viene del código ya acumulado en `main` entre las partes 1–3 de esta feature y merges previos, no de la ruta pública. Dejo el límite intacto y el hallazgo para quien integra: hay que recortar ~11 KB del principal (o revisar qué entró estático) sin subir el presupuesto.

## Capturas

- `progress/enlace-publico-seguimiento/enlace-publico-1440.png` y `enlace-publico-390.png` (del e2e).

## Dudas

- El contrato generado aún no existe (la parte 1 no publicó `contrato-listo.md` en este worktree): los tipos de `publico.ts` copian el DTO real de la API de la parte 2 (`VistaDelEnlace` en `api/src/routes/seguimiento_publico.rs`, verificado), así que al regenerar `tipos.ts` solo hay que cambiar el tipo local por el generado.
- La respuesta de la API no trae `mostrar_mapa`, así que el `Vacio` del mapa se muestra siempre por ahora (R10 interino); cuando la 20 publique el permiso en el DTO, la misma vista lo muestra con el mapa.
