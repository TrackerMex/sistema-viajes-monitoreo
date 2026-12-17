# Informe huecos web (`tracker-agy`, `ImportarExcelHuecos.test.tsx`)

## Archivo creado

- `web/src/lib/ui/ImportarExcelHuecos.test.tsx` (sin tocar `ImportarExcel.tsx`, `InformesPeriodo.tsx`, `TablaDeInforme.tsx` ni sus archivos de pruebas).

## Cobertura agregada

1. **Pruebas verdes (7)**:
   - **R29**: orden completo de controles y secciones en el DOM (`Cliente` → `Archivo de Excel` → `Hoja` → `Plantilla` → `Correspondencias de columnas` → `Filtro de fecha` → `Validar archivo` → `Vista previa` → `Confirmar importación`).
   - **R29**: cambiar una correspondencia tras validar anula la vista previa.
   - **R29**: el diálogo de confirmación identifica `Omitidos: 1` además de cliente, hoja y tramos nuevos.
   - **R29**: muestra los límites (`XLSX`, `25 MiB`, `2 000 filas`) y qué hacer con otras fuentes (exportar a XLSX).
   - **R31**: un `503 solo_lectura` al validar y al confirmar no reintenta automáticamente y no ofrece «Reintentar».
   - **R34**: un `409` al confirmar muestra el texto exacto «La programación cambió. Vuelve a validar el archivo».
   - **R36**: sin permiso (`monitorista`) muestra «No tienes permiso para esta acción.» y el enlace «Volver a Inicio» (`/inicio`).

2. **Defectos reales detectados (4 pruebas en `describe("Defectos detectados en ImportarExcel (R33, R35, R36)")` con `it.fails`)**:
   - **R33 (`web/src/lib/ui/ImportarExcel.tsx:813`)**: durante la carga de la vista previa no se reserva espacio (`min-h-*`) ni se marca `aria-busy="true"` en una región de vista previa; `{previa ? <Tarjeta ...> : null}` no renderiza contenedor alguno hasta terminar la petición.
   - **R35 (`web/src/lib/ui/ImportarExcel.tsx:932`)**: tras confirmar, el enlace «Ver viajes» apunta a `/viajes` sin filtrar al periodo afectado (`desde` / `hasta`).
   - **R35 (`web/src/lib/ui/ImportarExcel.tsx:428-431`)**: tras confirmar, `listarPlantillas(api, clienteId).catch(() => undefined)` silencia el error de refresco e impide repetir la consulta sin repetir la escritura.
   - **R36 (`web/src/lib/ui/ImportarExcel.tsx:363-365` y `438-444`)**: ante un `403` al validar o confirmar no borra el archivo elegido ni la vista previa y no muestra «No tienes permiso para esta acción.».

## Mutaciones (en `/tmp/huecos-mut-agy`, una por requisito verde)

- **M1 (R29)**: cambiar `Omitidos:` por `Filas:` en el diálogo de confirmación → **MUERTA**.
- **M2 (R31)**: quitar `error.codigo !== "solo_lectura"` en `confirmar()` → **MUERTA**.
- **M3 (R34)**: devolver `"Error genérico"` en lugar de `error.message` en `confirmar()` → **MUERTA**.
- **M4 (R36)**: cambiar `to="/inicio"` por `to="/"` en el enlace sin permiso → **MUERTA**.

## Verificación

- `bash scripts/format web/src/lib/ui/ImportarExcelHuecos.test.tsx`: **OK formato aplicado**.
- `timeout 60 pnpm --dir web exec vitest run src/lib/ui/ImportarExcelHuecos.test.tsx`: **1 archivo, 7 pasaron, 4 fallos esperados (`it.fails` por los defectos listados)**.
- `pnpm --dir web typecheck`: **0 errores**.
- `pnpm --dir web lint`: 0 avisos en `ImportarExcelHuecos.test.tsx` (1 aviso preexistente en `e2e/importar-estados.spec.ts`, archivo de otro agente no modificado).
