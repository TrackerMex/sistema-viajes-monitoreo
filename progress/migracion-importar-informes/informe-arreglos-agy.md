# Informe arreglos web (`tracker-agy`, `ImportarExcel.tsx`)

## Qué se arregló en `web/src/lib/ui/ImportarExcel.tsx`

1. **R33 — Espacio reservado y `aria-busy` durante la validación (`ImportarExcel.tsx`)**:
   - Agregado `validandoPrevia` y envuelta la vista previa en `<section aria-label="Vista previa de importación" aria-busy={validandoPrevia || undefined} className="min-h-48 min-w-0">`, mostrando `<Esqueleto etiqueta="Validando archivo de Excel" className="min-h-48" />` mientras se valida.
2. **R35 — «Ver viajes» filtrado al periodo afectado (`ImportarExcel.tsx`)**:
   - En el aviso de éxito (`Importación aplicada`), `<EnlaceBoton variante="enlace" to="/viajes" search={...}>` pasa `desde` y `hasta` de `confirmada` usando los parámetros que `validarListado` (`/viajes`) ya acepta.
3. **R35 — Fallo en el refresco tras confirmar (`ImportarExcel.tsx`)**:
   - Extraído `refrescarCatalogo(idCliente)` con estado `falloRefresco`. Si `listarPlantillas` falla tras confirmar la importación, se muestra un `<Aviso tono="error">` con el botón **«Reintentar consulta»**, que repite únicamente `listarPlantillas` y nunca `confirmarVistaPrevia`.
4. **R36 — Limpieza total y aviso de permiso ante `403` (`ImportarExcel.tsx`)**:
   - Agregado `limpiarPorSinPermiso()` y `sinPermiso` + `entradaArchivoRef` sobre `<Campo ref={entradaArchivoRef} tipo="archivo" ... />`.
   - Ante `ErrorDeApi` con `estado === 403` en inspección, validación, confirmación o refresco, limpia `archivo`, el `<input type="file">`, `hojas`, `hoja`, `mapeo`, `columnasElegidas`, `plantillaId`, `previa` y `confirmando`, y muestra «No tienes permiso para esta acción.» con «Volver a Inicio».

## Pruebas (`web/src/lib/ui/ImportarExcelHuecos.test.tsx`)

- Retirados `it.fails` y el bloque `describe("Defectos detectados en ImportarExcel (R33, R35, R36)")`, integrando las 4 pruebas en `ImportarExcelHuecos (R29–R36)` sin aflojar ninguna aserción.

## Verificación

- `bash scripts/format web/src/lib/ui/ImportarExcel.tsx web/src/lib/ui/ImportarExcelHuecos.test.tsx`: **OK formato aplicado**.
- `pnpm --dir web exec vitest run src/lib/ui/ImportarExcel.test.tsx src/lib/ui/ImportarExcelHuecos.test.tsx`: **2 archivos, 37/37 pruebas pasaron (26 + 11)**.
- `pnpm --dir web test` (corrida completa, 103 archivos): **99 archivos / 1051 pruebas pasaron**; los 4 archivos que fallaron (`InformesPeriodoError.test.tsx`, `InformesPeriodoHuecos.test.tsx`, `TablaDeInformeMovil.test.tsx`, `texto-largo.test.tsx` sobre `TablaDeInforme.tsx`) corresponden a los archivos en curso de `tracker-oc` / `tracker-oc3`.
- `pnpm --dir web typecheck`: **0 errores**.
- `pnpm --dir web exec oxlint --deny-warnings src/lib/ui/ImportarExcel.tsx src/lib/ui/ImportarExcelHuecos.test.tsx`: **0 advertencias, 0 errores**.
- `pnpm --dir web build`: **OK** (`index-CvotoEbf.js` 456.70 kB, `importar-BDZGuceD.js` 19.91 kB).
- Playwright no ejecutado aquí (queda a cargo de `tracker-oc` al final con `E2E_PUERTO=4186`).
