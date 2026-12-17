# Informe refresco tras importar (`tracker-agy`, R35/R36)

## Qué se implementó

1. **Invalidación compartida en `web/src/lib/api/operacion.tsx`**:
   - Extraído el helper `invalidarConsultasOperativas(cliente, retirado)` y reutilizado tanto en `useOperacion` como en `ImportarExcel.tsx`.
   - Marca como viejas (`invalidateQueries` con `refetchType: "active"` por defecto) las consultas operativas en caché (`viajes`, `inicio-destacado`, `inicio-cronograma`, `despachos`, `kpis`, `unidades`, etc.), excluyendo `fase` y `sesion`, y sin volver a pedir las consultas inactivas que no están montadas en pantalla.

2. **Refresco tras confirmar en `web/src/lib/ui/ImportarExcel.tsx`**:
   - Leído `QueryClientContext` con `useContext(QueryClientContext)` para invalidar las consultas afectadas al confirmar sin romper pruebas sin `QueryClientProvider`.
   - Si falla el refresco tras confirmar, el aviso ahora dice «La importación se guardó, pero no se pudieron actualizar las consultas.» y «Reintentar consulta» repite únicamente el refresco, nunca `confirmarVistaPrevia`.

3. **Limpieza completa ante `403` (`ImportarExcel.tsx`)**:
   - `limpiarPorSinPermiso()` ahora limpia también `plantillas` (`setPlantillas([])`), `confirmada` (`setConfirmada(null)`) y elimina de `queryClient` las consultas operativas en caché (`removeQueries` excluyendo `fase` y `sesion`).

4. **Región «Vista previa de importación» solo al validar o con resultado (`ImportarExcel.tsx`)**:
   - `<section aria-label="Vista previa de importación" ...>` solo se renderiza cuando `validandoPrevia || previa` es verdadero, conservando `min-h-48` al pasar del esqueleto a la tarjeta de vista previa para evitar saltos.

## Verificación

- Prueba roja previa en `ImportarExcelHuecos.test.tsx`: las 2 nuevas pruebas (`R35: al confirmar invalida las consultas afectadas en caché sin volver a pedir las inactivas` y `R36` con caché/plantillas/confirmada) fallaron antes de implementar los cambios.
- `bash scripts/format web/src/lib/api/operacion.tsx web/src/lib/ui/ImportarExcel.tsx web/src/lib/ui/ImportarExcelHuecos.test.tsx`: **OK formato aplicado**.
- `pnpm --dir web exec vitest run src/lib/ui/ImportarExcel.test.tsx src/lib/ui/ImportarExcelHuecos.test.tsx`: **2 archivos, 38/38 pruebas pasaron (26 + 12)**.
- `pnpm --dir web typecheck`: **0 errores**.
- `pnpm --dir web exec oxlint --deny-warnings src/lib/api/operacion.tsx src/lib/ui/ImportarExcel.tsx src/lib/ui/ImportarExcelHuecos.test.tsx`: **0 advertencias, 0 errores**.
- `pnpm --dir web build`: **OK** (`index-D-dsHLDR.js` 456.75 kB, `importar-Ct3pkBc3.js` 20.06 kB).
- Sin Playwright ni commit.
