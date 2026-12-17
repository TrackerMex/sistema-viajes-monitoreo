# Informe: un solo estado para el error de las marcas (B9, N13, N14, N15)

## Qué se quitó (`web/src/lib/api/notificaciones.ts`)
- `ultimaAccionFallidaRef` y su `useEffect` de limpieza por `idSesion` y por `!errorDeAccionVisible`.
- `hayErrorDeAccion` (`marcarLeidaMutation.isError || marcarTodasMutation.isError`), `exitoEn`, `errorDeAccionEn` y sus dos `useEffect` de sincronización.
- `resetearLeida` (`marcarLeidaMutation.reset`) y `resetearTodas` (`marcarTodasMutation.reset`) dentro de `reintentar`.

## Qué quedó (`web/src/lib/api/notificaciones.ts`)
- **Un solo estado (`B9`):** `accionFallida: { accion: "todas"; en: number } | { accion: "lote"; id: number; en: number } | null`.
  - Se limpia al cambiar `idSesion` (en render con `ultimaSesion`), en `onMutate` (si `activoRef.current`) y en `onSuccess` de cualquiera de las dos mutaciones.
  - Se fija en `onError` de cada mutación solo si `activoRef.current` es verdadero y `contexto.idSesion === idSesion`.
  - Lo visible se deriva al dibujar sin efectos: `errorDeAccionVisible = accionFallida !== null && query.dataUpdatedAt <= accionFallida.en`; `errorVisible = query.isError || errorDeAccionVisible`.
  - `reintentar` usa exactamente `errorDeAccionVisible` y `accionFallida`: solo repite `marcarLeida(id)` o `marcarTodas()` si el error visible es de esa marca; en otro caso llama únicamente a `refetch()`.
- **N14:** `onMutate` de `marcarLeidaMutation` y `marcarTodasMutation` vuelve a llamar `await queryClient.cancelQueries({ queryKey, exact: true })` para que un sondeo en curso previo al clic no borre el error si la marca falla.
- **N15:** el `tag` de `Notification` ahora incluye `id` y `total_viajes` por cada lote (`planificaciones-${nuevas.map((n) => `${n.id}-${n.total_viajes}`).join("-")}`).
- **Trazabilidad:** actualizadas las filas `R14`, `R15` y `R16` en `specs/migracion-notificaciones/traceability.md` dejando `pendiente` en la columna de commit.

## Pruebas nuevas / actualizadas (nombres exactos)
- `web/src/lib/ui/CampanaNotificaciones.test.tsx`:
  - `B9: tras fallar una acción y limpiarla un sondeo bueno, fallar la otra acción se ve; luego un fallo de consulta al reintentar solo consulta`
  - `N13 (contexto.idSesion): cambiar de cuenta monitorista con «Marcar todas» pendiente no confirma ni pisa la caché nueva`
  - `N13 (activoRef): cambiar a cliente_editor con «Marcar todas» pendiente no confirma ni repinta la caché`
- `web/src/lib/api/notificaciones.test.tsx`:
  - `R16/N6+N8: el aviso de escritorio lleva tag y no sale con la pestaña visible; sondear lo mismo no repite el aviso` (tags actualizados a `planificaciones-9-3` y `planificaciones-10-3`)
  - `N15: un lote que crece cambia de tag`
  - `N14: un sondeo en curso antes del clic que responde tras fallar la marca no borra el error`
  - `N13 (contexto.idSesion): si la cuenta cambia con «Marcar todas» pendiente, su respuesta no pisa la caché ni avisa`

## Mutaciones en copia temporal (`/tmp/mut-b9`, borrada al terminar)

| Mutación | Resultado | Prueba(s) que fallaron |
|---|---|---|
| Limpio (sin mutar) | código 0 | — |
| Quitar `cancelQueries` de `onMutate` (`N14`) | código **1** | `N14: un sondeo en curso antes del clic que responde tras fallar la marca no borra el error` |
| Quitar `total_viajes` del `tag` (`N15`) | código **1** | `R16/N6+N8: ...` y `N15: un lote que crece cambia de tag` |
| Quitar `activoRef.current` de `marcarTodasMutation.onSuccess` (`N13`) | código **1** | `N13 (activoRef): cambiar a cliente_editor con «Marcar todas» pendiente no confirma ni repinta la caché` |
| Quitar `contexto.idSesion !== idSesion` de `marcarTodasMutation.onSuccess` (`N13`) | código **1** | `N13 (contexto.idSesion): si la cuenta cambia con «Marcar todas» pendiente, su respuesta no pisa la caché ni avisa` |

## Resultados reales de las comprobaciones

| Comprobación | Resultado |
|---|---|
| `bash scripts/format --check` | **OK formato al día** (`oxfmt` 516 archivos, `rustfmt` 209 archivos, `shfmt` 2 archivos) |
| `pnpm --dir web typecheck` | **código 0** (`tsc --noEmit`) |
| `pnpm --dir web lint` | **código 0** (`oxlint --deny-warnings`: 0 warnings, 0 errors en 252 archivos) |
| `pnpm --dir web exec vitest run` | **81 test files passed, 739 tests passed** (`notificaciones.test.tsx` 21/21, `CampanaNotificaciones.test.tsx` 30/30) |
| `E2E_PUERTO=4175 pnpm --dir web test:e2e e2e/notificaciones.spec.ts e2e/bitacora.spec.ts` | **40 passed (1.9m)** |
