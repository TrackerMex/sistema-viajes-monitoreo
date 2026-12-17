# Informe — El paquete principal se pasó del límite (19)

Fecha: 2026-12-16. Worktree: `.claude/worktrees/enlace-19`. Encargo: `encargo-paquete.md`.
Sin commits, sin subir el límite y sin tocar `salida-del-build.test.ts`. No se tocaron
`DialogoCompartir.tsx`, `Interruptor.tsx`, `enlaces.ts` ni sus pruebas (del otro agente).

## Causa

`web/src/routes/s.$token.tsx` exportaba **dos** cosas: `Route` y `export function VistaPublica`
(línea 61, la consumía `s.$token.test.tsx`). Con `autoCodeSplitting: true`, el plugin del router
solo parte una ruta cuando el archivo exporta únicamente `Route`; con otra exportación, todo el
archivo (y su grafo: `TablaProgramadoVsReal`, `Segmentado`/Tabs de Base UI, `Avatar`, `ChipEstado`,
`estados`/`viajes` de dominio) quedó enlazado estáticamente desde `routeTree.gen.ts` y Rolldown lo
subió al chunk de entrada. En el build base (HEAD sin la web de la 19, exportado con `git archive`
a una copia temporal) ese grafo vivía en su propio chunk compartido
(`TablaProgramadoVsReal-*.js`, 10 898 bytes); con la web de la 19 pasó entero a la entrada.

## Módulos comparados (reporte `generateBundle` por chunk, misma herramienta en ambos builds)

Chunk de entrada, antes → después (bytes renderizados por módulo, solo los que entraron):

| Módulo que entró a la entrada | Bytes (renderizado) |
|---|---|
| `@base-ui/react/tabs/root/TabsRoot.mjs` y su contexto | 8 008 + 231 |
| `@base-ui/react/internals/composite/root/useCompositeRoot.mjs` (+ `CompositeRoot` 1 883) | 7 445 |
| `src/lib/ui/TablaProgramadoVsReal.tsx` | 6 155 |
| `@base-ui/react/internals/composite/list/CompositeList.mjs` (+ item/contexto) | 5 933 |
| `@base-ui/react/tabs/tab/TabsTab.mjs`, `tabs/list/TabsList.mjs` | 3 652 + 2 981 |
| `src/lib/ui/shadcn/table.tsx` | 1 838 |
| `src/lib/ui/shadcn/tabs.tsx` + `src/lib/ui/Segmentado.tsx` | 1 344 + 1 148 |
| `src/lib/dominio/estados.ts` + `src/lib/dominio/viajes.ts` | 1 135 + 1 024 |
| `Avatar`/`shadcn/avatar`, `ChipEstado`, `shadcn/badge` e íconos (calendar-days, wifi-off, warehouse, ban, clock-3, check, user-round) | ≈ 4 100 en conjunto |
| Resto (`useControlled`, contextos, `iniciales.ts`, estado y atributos de tabs/avatar) | ≈ 2 600 |
| **Total que entró a la entrada** | **≈ 46 000 renderizados** (la entrada creció de 483 526 a 508 910 bytes) |

No entró ningún módulo de `DialogoCompartir.tsx`, `Interruptor.tsx` ni `enlaces.ts`: el chunk
`DialogoCompartir-*.js` (12,8 KB) sigue aparte, así que la causa no estaba en los archivos del
otro agente.

## Corrección (en el origen, sin partir el paquete a mano)

Se movió la vista completa —`VistaPublica` y sus helpers `aTramoDeTabla`/`rutaDe`— de la ruta a
`web/src/lib/ui/VistaPublica.tsx`. La ruta quedó delgada y exportando solo `Route`:

- `web/src/routes/s.$token.tsx`: solo `createFileRoute("/s/$token")` con un componente que lee
  el token y renderiza `VistaPublica`.
- `web/src/lib/ui/VistaPublica.tsx` (nuevo): el componente tal cual, sin cambios de
  comportamiento.
- `web/src/routes/s.$token.test.tsx`: su import de `VistaPublica` ahora apunta a
  `../lib/ui/VistaPublica` (ningún otro cambio; ningún nombre de prueba cambió).
- `web/src/routeTree.gen.ts`: regenerado por el plugin al compilar (21 líneas: el registro de
  la ruta `/s/$token` que el árbol cometido aún no tenía).

No hizo falta tocar `vite.config.ts` ni `build.rollupOptions`: con la ruta partida, Rolldown
volvió a dejar el grafo en chunks propios (`s._token-*.js` 4 604 bytes y
`TablaProgramadoVsReal-*.js` 11 049 bytes, compartido con Mis viajes y el detalle). `/s/<token>`
sigue sin cargar Clerk ni pantallas internas: su chunk no importa `con-clerk` y la prueba R32
sigue exigiendo que Clerk viva en un chunk aparte.

## Pesos antes y después (mismo reporte, bytes del chunk de entrada)

| Build | Entrada | Bundle principal (entrada + imports estáticos) |
|---|---|---|
| Base: HEAD sin la web de la 19 | 483 526 | — |
| Con la web de la 19, antes de corregir | 508 910 | > 500 000 (la prueba marcaba 510 686) |
| **Después de la corrección** | **483 8xx** | **484 389 (libres 15 611)** |

Quedan **15 611 bytes libres** sobre el límite de 500 000 (más de los 8 000 pedidos para cuando
se unan la 12 y la 15).

## Verificación (resultados reales)

- `pnpm --dir web build` → `index-*.js` 485,64 kB en el listado de Vite; con el reporte por
  módulos, bundle principal = **484 389 bytes**.
- `pnpm --dir web test src/salida-del-build.test.ts "src/routes/s.$token.test.tsx" src/lib/ui/TablaProgramadoVsReal.test.tsx` → **19 passed** (incluido R32: bajo el límite, sin Clerk en el principal y Clerk en su chunk aparte).
- `pnpm --dir web typecheck` → sin errores. `pnpm --dir web lint` → limpio (tras borrar la
  carpeta `dist-reporte/` que dejó mi propio reporte de medición dentro de `web/`).
- `bash scripts/format` sobre los tres archivos tocados → aplicado.
