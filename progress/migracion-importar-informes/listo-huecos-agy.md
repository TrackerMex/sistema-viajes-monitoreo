Listo huecos-agy (`web/src/lib/ui/ImportarExcelHuecos.test.tsx`):
- Agregadas 11 pruebas para los huecos de R29, R31, R33, R34, R35 y R36 sin tocar `ImportarExcel.tsx` ni sus pruebas existentes.
- 7 pruebas verdes + 4 defectos reales aislados con `it.fails` y documentados con archivo y línea en `progress/migracion-importar-informes/informe-huecos-agy.md` (R33 reserva de espacio/`aria-busy` en `ImportarExcel.tsx:813`, R35 enlace «Ver viajes» sin filtro de periodo en `:932` y `.catch(() => undefined)` en refresco `:428-431`, R36 `403` no borra archivo ni vista previa en `:363-365`/`438-444`).
- 4/4 mutaciones muertas en copia temporal; `typecheck` en 0 errores y formato aplicado.
