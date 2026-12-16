# Informe web — pantalla Bitácora (24)

Worktree: `.claude/worktrees/bitacora-24`

## Archivos modificados y creados

- `web/src/lib/dominio/bitacora.ts`: tipos del contrato (`EventoBitacora`, `FacetasBitacora`, `PaginaBitacora` desde `web/src/lib/api/tipos.ts`) y funciones puras para traducir `accion`, `antes`, `despues` y `motivo` a texto legible en español (incluye todas las acciones de operación, solicitudes, papelera y administración, con respaldo legible para acciones desconocidas).
- `web/src/lib/dominio/bitacora.test.ts`: pruebas unitarias del formateador de dominio.
- `web/src/lib/dominio/filtrosViajes.ts`: exporta `esFecha` y `valorParaUrl` para reutilizarlas en la validación de búsqueda de bitácora.
- `web/src/lib/ui/BitacoraViaje.tsx`: reutiliza `etiquetaDeAccion`, `textoDeNota` y `cambiosDeEvento` de `web/src/lib/dominio/bitacora.ts` sin duplicar etiquetas.
- `web/src/lib/navegacion.ts`: agrega el destino «Bitácora» (`BookOpen`, `/bitacora`) en `DESTINOS_DE_MONITOREO`, nunca en `DESTINOS_DE_CLIENTE`.
- `web/src/lib/ui/BitacoraGeneral.tsx`: compuesto de la pantalla Bitácora. Nota: `Tabla` es exclusiva de viajes, por lo que `BitacoraGeneral` usa `shadcn/table` con el mismo marco (`rounded-tarjeta border border-borde bg-fondo`), encabezado en `tarjeta` y separadores `separador`. Incluye debounce de 300 ms en `Folio` conservando el foco, barra de filtros siempre montada tras la carga inicial (también en error y rango invertido), `aria-busy` durante recargas, conteo singular/plural (`1 evento` / `N eventos`), paginación, estados vacío/error y escape literal de texto.
- `web/src/routes/_monitoreo/bitacora.tsx`: ruta delgada con `validateSearch` (`validarBusquedaBitacora`), `placeholderData: keepPreviousData`, consulta tipada con `api.GET("/api/v2/bitacora", ...)` y `EncabezadoPagina` con `BuscadorViajes` (⌘K / Ctrl K).
- `web/src/routes/_monitoreo/-bitacora.test.tsx`: pruebas de componente y de ruta real (prefijo `-` para que TanStack Router no la tome como ruta).
- `web/e2e/api-sintetica.ts`: soporte sintético de `GET /api/v2/bitacora` (403 para clientes, filtros y `facetas`).
- `web/e2e/bitacora.spec.ts`: pruebas Playwright en 1440, 1024, 768 y 390 px, foco al escribir en `Folio`, recorrido con teclado, objetivos de 44 × 44 px, axe completo y sin desbordamiento horizontal.
- `web/playwright.config.ts`, `web/e2e/vite.e2e.config.ts`, `docs/conventions.md`, `.env.example`: soporte y documentación de `E2E_PUERTO` (4173 por omisión).
- Capturas C11: `progress/pantalla-bitacora/bitacora-1440.png` y `progress/pantalla-bitacora/bitacora-390.png`.

## Cobertura de requisitos (R-ids y pruebas)

| Requisito | Pruebas |
|---|---|
| **R5** | `web/src/routes/_monitoreo/-bitacora.test.tsx::R5: navegación y validación de parámetros > R5: incluye Bitácora en destinos de monitoreo y nunca en clientes`; `web/e2e/bitacora.spec.ts::R5–R8 y R15: estructura de Bitácora > encabezado, filtros, tabla de eventos y capturas 1440 y 390` |
| **R6** | `web/src/routes/_monitoreo/-bitacora.test.tsx::R6–R9: tabla de BitácoraGeneral, filtros y paginación > R6 y R8: dibuja columnas de tabla, enlace a viaje y «—» en evento administrativo`; `web/e2e/bitacora.spec.ts::R5–R8 y R15: estructura de Bitácora > encabezado, filtros, tabla de eventos y capturas 1440 y 390` |
| **R7** | `web/src/routes/_monitoreo/-bitacora.test.tsx::R5: navegación y validación de parámetros > R7: validarBusquedaBitacora conserva folios numéricos y ceros a la izquierda, y rechaza fechas imposibles`; `web/src/routes/_monitoreo/-bitacora.test.tsx::R6–R9: tabla de BitácoraGeneral, filtros y paginación > R7: filtros sincronizados y botón Limpiar filtros cuando hay filtro activo`; `web/src/routes/_monitoreo/-bitacora.test.tsx::R10–R12: estados cargando, vacío, error y rango invertido > R7: con rango de fechas invertido muestra error del campo y conserva la tabla anterior sin mostrar 0 eventos`; `web/src/routes/_monitoreo/-bitacora.test.tsx::R7 y R10: ruta real /_monitoreo/bitacora conserva foco en Folio y espera 300 ms > mantiene el foco en Folio al escribir letra por letra y hace una sola consulta final`; `web/e2e/bitacora.spec.ts::R5–R8 y R15: estructura de Bitácora > R7 y R11: Folio conserva el foco al escribir, sincroniza URL y limpia filtros` |
| **R8** | `web/src/lib/dominio/bitacora.test.ts::R8: formato legible de eventos de bitácora` (4 pruebas); `web/src/routes/_monitoreo/-bitacora.test.tsx::R6–R9: tabla de BitácoraGeneral, filtros y paginación > R6 y R8: dibuja columnas de tabla, enlace a viaje y «—» en evento administrativo`; `web/src/routes/_monitoreo/-bitacora.test.tsx::R6–R9: tabla de BitácoraGeneral, filtros y paginación > R8 y R13: escapa HTML literalmente sin interpretarlo y parte textos largos` |
| **R9** | `web/src/routes/_monitoreo/-bitacora.test.tsx::R6–R9: tabla de BitácoraGeneral, filtros y paginación > R9: muestra conteo de eventos y paginación sincronizada` |
| **R10** | `web/src/routes/_monitoreo/-bitacora.test.tsx::R10–R12: estados cargando, vacío, error y rango invertido > R10: muestra Esqueleto solo en la carga inicial sin datos` |
| **R11** | `web/src/routes/_monitoreo/-bitacora.test.tsx::R10–R12: estados cargando, vacío, error y rango invertido > R11: muestra mensajes de vacío con y sin filtros activos`; `web/e2e/bitacora.spec.ts::R5–R8 y R15: estructura de Bitácora > R7 y R11: Folio conserva el foco al escribir, sincroniza URL y limpia filtros` |
| **R12** | `web/src/routes/_monitoreo/-bitacora.test.tsx::R10–R12: estados cargando, vacío, error y rango invertido > R12: ante error conserva la barra de filtros visible y muestra Aviso en lugar de la tabla` |
| **R13** | `web/src/routes/_monitoreo/-bitacora.test.tsx::R6–R9: tabla de BitácoraGeneral, filtros y paginación > R8 y R13: escapa HTML literalmente sin interpretarlo y parte textos largos`; `web/src/lib/ui/texto-largo.test.tsx::R25: el texto largo se parte` |
| **R15** | `web/e2e/bitacora.spec.ts::R13 y R15: teclado, 44 × 44 px, axe completo y sin desborde horizontal > recorrido con teclado por los filtros, buscador y objetivos de 44 × 44 px`; `web/e2e/bitacora.spec.ts::R13 y R15: teclado, 44 × 44 px, axe completo y sin desborde horizontal > sin violaciones de axe completo ni desbordamiento horizontal de página` |

## Comandos ejecutados y resultados reales

1. `pnpm --dir web test src/lib/dominio/bitacora.test.ts src/lib/ui/BitacoraViaje.test.tsx src/routes/_monitoreo/-bitacora.test.tsx src/lib/ui/MarcoApp.test.tsx src/lib/ui/limites-shadcn.test.ts src/styles/valores-sueltos.test.ts src/styles/tokens.test.ts src/lib/ui/texto-largo.test.tsx`
   - Resultado: **8 archivos de prueba pasaron, 69 pruebas pasaron (0 fallos)**. Sin advertencias del enrutador.
2. `pnpm --dir web typecheck` (`tsc --noEmit`)
   - Resultado: **0 errores**.
3. `pnpm --dir web lint` (`oxlint --deny-warnings`)
   - Resultado: **0 advertencias, 0 errores** (224 archivos).
4. `E2E_PUERTO=4174 pnpm --dir web test:e2e e2e/bitacora.spec.ts`
   - Resultado: **16 passed (24.3s)** en los 4 proyectos (`1440`, `1024`, `768`, `390`). En la inspección visual de `bitacora-1440.png` y `bitacora-390.png` contra `docs/referencia/capturas/11-bitacora.webp`, la estructura (riel/barra inferior, miga, `h1` «Bitácora», buscador, barra de filtros, tabla con `tarjeta`/`separador` y sin botones de nota/nuevo viaje) coincide con la spec.
5. `bash scripts/format --check ...` sobre los 12 archivos de código/config modificados
   - Resultado: **OK formato al día**.

## Dudas y pendientes

- Ninguno pendiente del lado web.

## Últimos ajustes

1. **Carrera entre «Folio» y los demás filtros (`web/src/lib/ui/BitacoraGeneral.tsx`):** `filtrosRef` y `alCambiarRef` se actualizan en cada render, de modo que el temporizador de 300 ms de «Folio» lee siempre los filtros vigentes y no revierte cambios hechos en otros controles dentro de esa ventana.
   - Prueba: `web/src/routes/_monitoreo/-bitacora.test.tsx::R7 y R10: ruta real /_monitoreo/bitacora conserva foco en Folio y espera 300 ms > no pierde cambios de Cliente hechos antes de vencer los 300 ms del Folio`.
2. **Facetas en consulta separada (`web/src/routes/_monitoreo/bitacora.tsx`, `web/src/lib/ui/BitacoraGeneral.tsx`):** `useQuery` independiente con `queryKey: ["bitacora", "facetas"]`, `incluir_facetas: true`, `limite: 1` y `staleTime` de 5 minutos; la consulta de eventos ya no envía `incluir_facetas`. Si fallan las facetas, la tabla sigue funcionando; si falla la tabla, las opciones de filtros permanecen.
   - Prueba: `web/src/routes/_monitoreo/-bitacora.test.tsx::R7 y R10: ruta real /_monitoreo/bitacora conserva foco en Folio y espera 300 ms > pide facetas aparte con limite=1; si fallan las facetas la tabla funciona, y si falla la tabla las facetas sobreviven`.
3. **Página fuera de rango (`web/src/routes/_monitoreo/bitacora.tsx`, `web/src/lib/ui/BitacoraGeneral.tsx`):** `validarBusquedaBitacora` descarta `pagina > 10_000`. Cuando `total > 0` y la página pedida queda vacía, `BitacoraGeneral` muestra `Vacio` con «No hay eventos en esta página.» y el botón «Volver a la última página» en lugar de decir que no hay coincidencias.
   - Pruebas: `web/src/routes/_monitoreo/-bitacora.test.tsx::R5: navegación y validación de parámetros > R7: validarBusquedaBitacora conserva folios numéricos y ceros a la izquierda, y rechaza fechas imposibles` y `web/src/routes/_monitoreo/-bitacora.test.tsx::R7 y R10: ruta real /_monitoreo/bitacora conserva foco en Folio y espera 300 ms > R9: si total > 0 y la página queda vacía, ofrece volver a la última página en vez de decir que no hay coincidencias`.
4. **Tipo `QueryBitacora` (`web/src/routes/_monitoreo/bitacora.tsx`):** `NonNullable<operations["listar_bitacora"]["parameters"]["query"]>` con `import type { operations }`, sin condicionales redundantes.
5. **Clave de consulta (`web/src/routes/_monitoreo/bitacora.tsx`):** `queryKey: ["bitacora", busqueda]` usando directamente el objeto validado.

### Verificación tras los últimos ajustes

- `pnpm --dir web typecheck` (`tsc --noEmit`): **0 errores**.
- `pnpm --dir web lint` (`oxlint --deny-warnings`): **0 advertencias, 0 errores** (224 archivos).
- `pnpm --dir web test src/lib/dominio/bitacora.test.ts src/lib/ui/BitacoraViaje.test.tsx src/routes/_monitoreo/-bitacora.test.tsx src/lib/ui/MarcoApp.test.tsx`: **4 archivos, 53 pruebas pasaron (0 fallos)**.
- `E2E_PUERTO=4174 pnpm --dir web test:e2e e2e/bitacora.spec.ts`: **16 passed (27.7s)** en los 4 anchos (`1440`, `1024`, `768`, `390`).
- `bash scripts/format --check ...`: **OK formato al día**.
