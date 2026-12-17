# Encargo: cerrar B6 de la 24 (estados de incidencia)

Worktree: este (`feat/pantalla-bitacora`). Lee «Cuarta revisión» en `progress/review_pantalla-bitacora.md`.

1. Prueba roja primero, en `web/src/lib/dominio/bitacora.test.ts`, con `R8` en el nombre: un evento de incidencia con `estado` `abierta` → `en_seguimiento` y otro a `resuelta` se leen «Estado: Abierta → En seguimiento» y «… → Resuelta»; el alta se lee «Estado: — → Abierta».
2. Agrega `abierta`, `en_seguimiento` y `resuelta` a `ETIQUETAS_DE_VALOR_ESTADO` (`web/src/lib/dominio/bitacora.ts`). Si el dominio web ya tiene esas etiquetas para incidencias, reúsalas en vez de copiarlas.
3. Recorre las columnas `estado` de `db/migrations/*.sql` (restricciones `CHECK` y tipos) y confirma que cada valor posible tiene etiqueta. Anota la lista. Una prueba que la recorra evita que falte otro.
4. Agrega una prueba que falle si se quitan las etiquetas «Viaje» o «Seguimiento» de `ETIQUETAS_ORIGEN`.

No cambies nada más. Corre `pnpm --dir web typecheck`, `pnpm --dir web lint`, `pnpm --dir web test` completo y `bash scripts/format` sobre tus archivos. No corras Playwright. Agrega la prueba nueva a la fila R8 de `specs/pantalla-bitacora/traceability.md`, con el hash en blanco (lo pongo yo).

Cumple `AGENTS.md` §4, incluida la regla de secretos. Sin commit, push, stash, reset ni checkout. Informe: `progress/pantalla-bitacora/informe-b6.md`. Responde solo `done → <ruta>`.
