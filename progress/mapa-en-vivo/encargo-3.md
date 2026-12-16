# Encargo: MapaTracker, FichaUnidad y /seguimiento (20, parte 3)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. No haces commit. **No dependes de la 18: puedes empezar en paralelo** con un tipo local provisional mientras la parte 2 publica el contrato, usando sondeo cada 30 s.

- **Dependencia (`web/package.json`):** agrega `maplibre-gl@6.22.0` (`docs/stack.md:114`) con `pnpm --dir web add maplibre-gl@6.22.0` (exacta). Comprueba `scripts/stack-check`.
- **Consulta base (`web/src/lib/api/mapa.ts`):** hook TanStack Query para `/api/v2/seguimiento-vivo` y `/api/v2/viajes/{id}/mapa` con `refetchInterval: 30_000` (sondeo base de 30 s, `enmienda 20-C1`).
- **Componentes (`web/src/lib/ui/{MapaTracker,FichaUnidad,TablaUnidades}.tsx`):**
  - `MapaTracker.tsx` (`R8`–`R9`): inicializa `maplibregl.Map` en `useRef` dentro de `useEffect` con tiles de OpenFreeMap (sin API key, estilo base en grises) y actualiza capas GeoJSON y `maplibregl.Marker` imperativamente (**cero coordenadas o instancias de marcadores en `useState`**). Marcadores `<button>` de 44 × 44 px con aro `blanco` de 2 px, tono oscuro por estado, ícono Lucide distinto y `aria-label="<economico>, <estado>"`. Rutas: real en `texto`, retraso en `retraso`, programado restante punteado en `acento`. Botones `Acercar`, `Alejar`, `Centrar mapa` de 44 × 44 px en `fondo` con `shadow-flotante`. Leyenda siempre visible. Sin coordenadas: `Vacio` con `"Falta georreferenciar esta ruta personalizada."`.
  - `FichaUnidad.tsx` (`R10`): flotante (`shadow-flotante`) en modo Mapa o fija en modo Mixta; muestra `folio`, último GPS con antigüedad, `economico`, `ChipEstado`, `web/public/tracto.webp` (`alt=""`), `Avatar` + `operador`, chips de `Velocidad`, `Último GPS`, `Avance` y `ETA`, barra de avance con porcentaje en texto, «Ver viaje» (`EnlaceBoton` variante `negro`) y «Compartir seguimiento» que abre `DialogoCompartir` de la 19 con el viaje de la ficha (si tu base no lo trae, deja el botón deshabilitado con su nombre accesible y anótalo; no implementes un diálogo propio). `Esc` o cerrar (44 × 44 px) devuelve el foco.
  - `TablaUnidades.tsx` (`R11`, `enmienda 20-C2`): tabla propia de unidades sobre primitivas de `shadcn/table` dentro de `web/src/lib/ui/`; **no modifiques `web/src/lib/ui/Tabla.tsx`** (tabla de viajes de la 8).
- **Navegación y pantalla (`web/src/lib/navegacion.ts`, `web/src/routes/_monitoreo/seguimiento.tsx`, `web/src/routeTree.gen.ts`):**
  - Añade «Seguimiento en vivo» (`MapPinned`, `/seguimiento`) a `DESTINOS_DE_MONITOREO` (`enmienda 20-C7`: en móvil, si no cabe en la barra inferior, va bajo «Más» según `docs/visual-direction.md` §4).
  - `/_monitoreo/seguimiento`: `EncabezadoPagina` («OPERACIÓN / SEGUIMIENTO EN VIVO», `h1` «Seguimiento en vivo»), buscador ⌘K / Ctrl K, `Segmentado` **Mapa · Mixta · Lista**, `Filtros` (Todas · En ruta · Alertas), lista equivalente accesible para teclado/lector de pantalla y estados `Esqueleto` / `Vacio` / `Aviso` con «Reintentar».
- **E2E (`web/e2e/seguimiento.spec.ts`, `E2E_PUERTO=4180`):** 1440 y 390 px, axe AA, objetivos 44 × 44 px, teclado/Esc, y capturas comparadas con `docs/referencia/capturas/04-seguimiento-en-vivo.webp` y `05-seguimiento-panel-unidad.webp`.

## Pruebas exigidas por requisito (TDD: roja primero)

- **R8** (`web/src/lib/ui/MapaTracker.test.tsx::r8_maplibre_openfreemap_fuera_de_estado_react`): falla si guarda marcadores/capas en `useState` o usa API key.
- **R9** (`web/src/lib/ui/MapaTracker.test.tsx::r9_marcadores_44_leyenda_y_ruta_sin_geocodificar`): falla si falta leyenda, botones 44 × 44, `aria-label` unidad+estado o el estado `Vacio` sin coordenadas.
- **R10** (`web/src/lib/ui/FichaUnidad.test.tsx::r10_ficha_unidad_chips_escape_y_foco`): falla si falta algún campo/chip, `alt=""` en `tracto.webp` o no devuelve el foco al cerrar con `Esc`.
- **R11** (`web/e2e/seguimiento.spec.ts::r11_modos_mapa_mixta_lista_y_navegacion_movil`): falla si faltan los tres modos, la lista equivalente accesible, o si rompe `Tabla.tsx`.
- **R13** (`web/e2e/seguimiento.spec.ts::r13_estados_axe_44px_y_capturas_1440_390`): falla ante violación axe, desborde horizontal en 390 px o botón < 44 × 44 px.

Informe: `progress/mapa-en-vivo/informe-3.md`.
