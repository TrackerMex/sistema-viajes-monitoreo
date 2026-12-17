# Informe: el texto que escribe la gente se muestra tal cual (B5, M7, M11, M12)

## Cambios aplicados

### 1. `web/src/lib/dominio/bitacora.ts`
- **B5:** se eliminó de `textoValor` el bloque que intentaba leer como JSON cualquier cadena iniciada con `{` o `[`. Todo texto fuera de `gps_estado` se muestra literal.
- **GPS heredado (`interpretarGpsEstado`):** si el texto inicia con `{` o `[` pero `JSON.parse` falla (p. ej. `[Patio] Carr. 57`), se trata como texto libre y se muestra completo. `Formato no reconocido` queda únicamente para JSON válido que no corresponde a una estructura GPS conocida.
- **`origen`, `estado`, `rol` (`textoDeLado`):**
  - `origen` etiqueta solo códigos conocidos (`pendiente` → `Pendiente`, `decision` → `Decisión`, `legacy` → `Heredado`, `nativo` → `Nativo`, `viaje` → `Viaje`, `seguimiento` → `Seguimiento`) y devuelve literal cualquier otro valor escrito por una persona (p. ej. `PATIO_NORTE`).
  - `estado` / `estado_previo` / `estado_anterior` y `rol` también devuelven literal cualquier valor fuera de sus catálogos conocidos en lugar de pasarlo por `textoLegible`.
- **M7 (`esIdInterno`):** se oculta `tramo_activado` (es un id interno de tramo; la activación ya tiene su propio evento).
- **M12:** se agregó `ETIQUETAS_SEVERIDAD` (`alta` → `Alta`, `media` → `Media`, `baja` → `Baja`) y `lugar_carga: "Lugar de carga"` en `ETIQUETAS_CAMPO`.
- No se modificó `web/src/lib/ui/BitacoraGeneral.tsx`.

### 2. Pruebas y trazabilidad (`specs/pantalla-bitacora/traceability.md`)
- Todas las pruebas de Bitácora nombran ahora su requisito (`R5`–`R15`), actualizando también las filas correspondientes en `specs/pantalla-bitacora/traceability.md` con `pendiente` en el commit.
- Nuevas pruebas añadidas (verificadas en rojo antes del arreglo):
  - `web/src/lib/dominio/bitacora.test.ts::B5/R8: textos que empiezan con «[» o «{», GPS heredado con «[» y origen libre se muestran literales`
  - `web/src/lib/dominio/bitacora.test.ts::M7/M12/R8: oculta tramo_activado, etiqueta Severidad y lee completo Lugar de carga`
  - `web/src/lib/ui/BitacoraViaje.test.tsx::B5/R8: textos con «[» o «{», GPS heredado con «[» y origen libre se leen literales en la bitácora del viaje`
  - `web/src/routes/_monitoreo/-bitacora.test.tsx::B5/R8: en BitácoraGeneral notas, nombres, instrucciones, GPS heredado con «[» y origen libre se muestran literales`
  - `web/src/routes/_monitoreo/-bitacora.test.tsx::M11/R7: escribir en Folio y cambiar Tipo antes de 300 ms conserva lo escrito y aplica ambos filtros`
- Pruebas renombradas para incluir R-id:
  - `web/src/routes/_monitoreo/-bitacora.test.tsx`: `N3/R7: ...`, `N2/R9: ...`, `M1/R7: ...` (dos), `M2/R8: ...`, `M4/N5/R7/R13: ...`, `M5/R10: ...`
  - `web/e2e/bitacora.spec.ts`: `R5/R6/R15: ...`, `R15: ...`, `R13/R15: ...`, `M1/M6/R7/R13: ...`

## Resultados reales de las comprobaciones

| Comprobación | Resultado |
|---|---|
| `bash scripts/format --check` | **OK formato al día** (`oxfmt` 510 archivos, `rustfmt` 200 archivos, `shfmt` 2 archivos) |
| `pnpm --dir web typecheck` | **código 0** (`tsc --noEmit`) |
| `pnpm --dir web lint` | **código 0** (`oxlint --deny-warnings`: 0 warnings, 0 errors en 246 archivos) |
| `pnpm --dir web exec vitest run` | **79 test files passed, 694 tests passed** (`bitacora.test.ts` 18/18, `BitacoraViaje.test.tsx` 17/17, `-bitacora.test.tsx` 26/26) |
| `E2E_PUERTO=4174 pnpm --dir web test:e2e e2e/bitacora.spec.ts` | **24 passed (1.0m)** |
