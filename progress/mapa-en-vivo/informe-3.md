# Informe Parte 3 — `mapa-en-vivo` (20)

## Qué se implementó

1. **Interfaz pública para Parte 4 (`progress/mapa-en-vivo/mapa-listo.md`)**:
   - Documentados `PropsDeMapaTracker`, `MarcadorMapa`, `ParadaMapa`, `EstadoTonoMapa`, `LEYENDA_MAPA`, `FichaUnidad` y el patrón de importación diferida `React.lazy(() => import("../lib/ui/MapaTracker"))`.
2. **Dependencia y cliente de API (`web/package.json`, `web/src/lib/api/mapa.ts`)**:
   - Instalado `maplibre-gl@6.22.0` con `pnpm`.
   - Implementados `INTERVALO_SONDEO_MAPA_MS` (`30_000`), `useActualizacionMapa()`, `useSeguimientoVivo()` y `useMapaDeViaje()` usando los tipos locales de `contrato-previo.md` (nota: `progress/mapa-en-vivo/contrato-listo.md` aún no existe al cierre de esta parte, por lo que `web/src/lib/api/mapa.ts` queda listo para cambiar a los tipos generados de `tipos.ts` en cuanto se publique).
3. **Componentes UI (`web/src/lib/ui/MapaTracker.tsx`, `FichaUnidad.tsx`, `TablaUnidades.tsx`)**:
   - `MapaTracker.tsx`: carga dinámica de `maplibre-gl` y su CSS en `useEffect`, instancia y marcadores fuera del estado de React (`useRef`), leyenda siempre visible (`LEYENDA_MAPA`), botones 44×44, soporte `prefers-reduced-motion`, aviso `"Falta georreferenciar esta ruta personalizada."` cuando `geocodificado === false`, lista accesible y respaldo ante fallo/ausencia de WebGL.
   - `FichaUnidad.tsx`: ficha de unidad seleccionada con chip de estado + ícono Lucide, avatar de operador, velocidad/detenido, último GPS, avance con barra y texto en `%`, ETA, `Ver viaje`, `DialogoCompartir` y cierre con `Esc` o botón 44×44 devolviendo el foco.
   - `TablaUnidades.tsx`: tabla sobre `shadcn/table` sin modificar `Tabla.tsx`.
4. **Navegación y pantalla `/seguimiento` (`web/src/lib/navegacion.ts`, `web/src/routes/_monitoreo/seguimiento.tsx`)**:
   - Agregado `Seguimiento en vivo` (`/seguimiento`, `MapPinned`) a `DESTINOS_DE_MONITOREO` (sin aparecer en `DESTINOS_DE_CLIENTE`).
   - Implementada la ruta `/_monitoreo/seguimiento` con `EncabezadoPagina`, buscador, `Filtros` (`Estado`: Todas · En ruta · Alertas; `Vista`: Mapa · Mixta · Lista), carga diferida de `MapaTracker` con `Suspense`, `Esqueleto`, `Aviso` con `Reintentar`, `Vacio`, `FichaUnidad` y `TablaUnidades`.
5. **Pruebas unitarias y E2E (`MapaTracker.test.tsx`, `FichaUnidad.test.tsx`, `navegacion.test.ts`, `web/e2e/seguimiento.spec.ts`)**:
   - Interceptadas `**/api/v2/seguimiento-vivo` y `**/tiles.openfreemap.org/**` sin llamadas reales a servidores de tiles.
   - Verificados modos Mixta/Lista/Mapa, filtros, búsqueda, `FichaUnidad`, `Esc`, axe WCAG AA, objetivos táctiles 44×44 y capturas en `progress/mapa-en-vivo/seguimiento-1440.png` y `seguimiento-390.png`.

## Verificación ejecutada

- `pnpm --dir web exec vitest run src/lib/ui/MapaTracker.test.tsx src/lib/ui/FichaUnidad.test.tsx src/lib/navegacion.test.ts src/salida-del-build.test.ts`: **4 archivos, 16 pruebas pasaron** (incluyendo presupuesto del paquete principal `<= 500 000` bytes).
- `pnpm --dir web typecheck`: **0 errores**.
- `pnpm --dir web lint`: **0 warnings, 0 errors**.
- `E2E_PUERTO=4188 pnpm --dir web test:e2e e2e/seguimiento.spec.ts`: **8/8 pasaron** (`1440`, `1024`, `768`, `390`).
- `bash scripts/format && bash scripts/format --check`: **OK formato al día**.
