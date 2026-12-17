# Informe — prueba inestable de «Mis viajes» (12)

Fecha: 2026-12-16. Worktree: `.claude/worktrees/notificaciones-12`. Sin commits,
sin tocar `legacy/`, `api/` ni las specs. Único archivo de código tocado:
`web/src/lib/auth/prueba/entorno.tsx` (más este informe).

## Causa confirmada

La hipótesis del encargo es correcta:

- La primera prueba de `web/src/lib/ui/misViajes.test.tsx` («R1 R2 R6 un viaje
  ajeno no selecciona el primero…», línea 109) espera en la línea 113 con
  `await waitFor(() => expect(peticionesPortal()).toEqual([YO, lista()]));`
  **sin timeout explícito**. El valor por defecto de `asyncUtilTimeout` en la
  `@testing-library/dom` instalada es **1000 ms**
  (`node_modules/@testing-library/dom/dist/config.js:15`).
- Esa primera prueba paga la carga inicial de la aplicación: montar el router y
  la app (`montar`), la sesión de Clerk precargada en `beforeAll`, y las
  consultas del marco (sesión, fase y viajes) hasta que quedan registradas en la
  API falsa. Dentro del `waitFor`, `peticionesPortal()` (línea 38) exige que ya
  se haya pedido la fase; mientras la app sigue arrancando, esa lista está vacía.
- Con la máquina ocupada, ese arranque pasa de 1 s: el `waitFor` agota su segundo
  y la prueba falla con `expected [] to have a length of 1` viendo la pantalla
  todavía en «cargando» (`aria-busy`), tal como en la verificación completa. No
  hay una carrera en la aplicación: pasado el arranque, las mismas aserciones
  pasan (ver mediciones).

`web/vite.config.ts` no fija `testTimeout`, así que rige el defecto de Vitest de
5 s por prueba.

## Lo medido (antes del arreglo)

Máquina de 12 núcleos ya cargada por otros agentes (load average 17–25 durante
las mediciones). En cada corrida se midió la duración de esa única prueba con el
reporte JSON de Vitest.

| Escenario | Resultado | Duración de la prueba |
|---|---|---|
| Sola, 3 corridas | 3/3 pasan | 1125 ms, 1389 ms, 1200 ms |
| 4 procesos propios en paralelo (misma prueba), ronda 1 | 3/4 pasan | 1401 / **1203 (falla)** / 1394 / 1338 ms |
| Ídem, ronda 2 | 3/4 pasan | **1475 (falla)** / 2050 / 1903 / 1632 ms |
| Ídem, ronda 3 | 0/4 pasan | **1310, 1272, 1277, 1405 ms (fallan)** |

Total bajo carga: **6 de 12 fallan**, todas con la misma firma del fallo
original (`expected [] to have a length of 1 but got +0`, dentro del `waitFor`
de la línea 113 vía `peticionesPortal()`), y duraciones de ~1,2–1,5 s coherentes
con el vencimiento del segundo por defecto más el arranque previo. Sola pasa
siempre, como decía el encargo (3/3 aquí).

## Arreglo

Un solo lugar, sin reintentos y sin tocar aserciones ni nombres de pruebas:
en `usarEntornoDePrueba()` (`web/src/lib/auth/prueba/entorno.tsx`), el entorno
común que llaman los 20 archivos de prueba que lo usan:

```ts
configure({ asyncUtilTimeout: 4000 });
```

con un comentario que deja el porqué. 4000 ms está por debajo del límite de 5 s
por prueba de Vitest: si una espera se cuelga de verdad, la prueba sigue
fallando a tiempo y con el mensaje de la aserción, no con un timeout genérico.
Las esperas con timeout explícito (p. ej. `region(..., { timeout: 4000 })` en la
misma prueba) no cambian.

## Lo medido (después del arreglo)

Misma carga en paralelo (4 procesos propios, 3 rondas, misma prueba):

- **12/12 pasan**, duraciones entre 1579 ms y 2152 ms (antes: 6/12).

## Verificación completa (resultados reales)

- `pnpm --dir web typecheck` → exit 0.
- `pnpm --dir web lint` → exit 0.
- `bash scripts/format --check` → exit 0 («OK formato al día»).
- `pnpm --dir web test` repetido 3 veces → **602/602 pruebas pasan en cada
  corrida** (71 archivos), paredes de 55 s, 52 s y 38 s.

Nota de alcance: en el worktree ya había cambios ajenos sin commitear
(`specs/migracion-notificaciones/tasks.md`, `traceability.md` y encargos en
`progress/`); no se tocaron. El `git diff` de este encargo es solo
`web/src/lib/auth/prueba/entorno.tsx` (+8/−1) y este informe.
