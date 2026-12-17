# Encargo 3 — `MapaTracker`, `FichaUnidad`, tabla de unidades y Seguimiento en vivo (`mapa-en-vivo`, R7–R11, R13)

Lee primero `progress/mapa-en-vivo/encargo-comun.md`, `progress/mapa-en-vivo/contrato-previo.md`, `specs/mapa-en-vivo/requirements.md` (R7–R11, R13), `docs/visual-direction.md`, `docs/DISENO.md` («Mapa y marcadores» y «Ficha de unidad») y las capturas `docs/referencia/capturas/04-seguimiento-en-vivo.webp` y `05-seguimiento-panel-unidad.webp`.

## R-ids

- **R7 (web):** hook `useActualizacionMapa` con sondeo cada 30 s en TanStack Query y punto único para conectar SSE de la 18 cuando exista.
- **R8–R9:** `MapaTracker.tsx` con `maplibre-gl` (`6.22.0`) y estilo monocromo de OpenFreeMap (sin API key), marcadores fuera del estado de React (`useRef`), botones 44 × 44 (`Acercar`, `Alejar`, `Centrar mapa`), marcadores 44 × 44 con aro `blanco` 2 px, ícono Lucide por estado y `aria-label` («TN-101, En tiempo»), rutas por estado, **leyenda siempre visible** y estado `Vacio` «Falta georreferenciar esta ruta personalizada.».
- **R10:** `FichaUnidad.tsx` flotante (`shadow-flotante` en Mapa) o fija (en Mixta), con `tracto.webp` (`alt=""`), `Avatar`, chips, barra de avance con porcentaje en texto, «Ver viaje», «Compartir seguimiento» (de la 19) y cierre con `Esc` o botón 44 × 44 devolviendo foco.
- **R11, R13:** destino «Seguimiento en vivo» (`MapPinned`) en `navegacion.ts` (bajo «Más» en móvil si no cabe), ruta `/_monitoreo/seguimiento.tsx` con `Segmentado` **Mapa · Mixta · Lista**, `Filtros` (`Todas · En ruta · Alertas`), buscador, `TablaUnidades.tsx` propia sobre `shadcn/table` para modo Lista (sin tocar `Tabla.tsx`), lista equivalente sin WebGL/red, sin animación con movimiento reducido, y `web/e2e/seguimiento.spec.ts` (1440 y 390 px, axe, 44 × 44).

## Archivos permitidos

- `web/package.json` y `pnpm-lock.yaml` (solo `pnpm --dir web add maplibre-gl@6.22.0`)
- `web/src/lib/api/mapa.ts` (nuevo: hook `useActualizacionMapa` y consultas tipadas o tipos locales de `contrato-previo.md` hasta `contrato-listo.md`)
- `web/src/lib/ui/MapaTracker.tsx`, `MapaTracker.test.tsx` (nuevos)
- `web/src/lib/ui/FichaUnidad.tsx`, `FichaUnidad.test.tsx` (nuevos)
- `web/src/lib/ui/TablaUnidades.tsx` (nuevo, sobre `shadcn/table`)
- `web/src/lib/navegacion.ts` y `web/src/lib/navegacion.test.ts`
- `web/src/routes/_monitoreo/seguimiento.tsx` (nuevo)
- `web/e2e/seguimiento.spec.ts` (nuevo)

## Archivos prohibidos

- `api/**`, `db/**`
- `web/src/lib/api/openapi.json` y `web/src/lib/api/tipos.ts` (los regenera la Parte 2)
- `web/src/lib/ui/Tabla.tsx` (no se modifica la tabla de viajes)
- `inicio.tsx`, `despacho.tsx`, `viajes.index.tsx`, `viajes.$viajeId.tsx`, `_cliente/mis-viajes.tsx`, `VistaPublica.tsx`, `s.$token.tsx` (son de la Parte 4)

## Orden de trabajo (TDD)

1. **Instalar `maplibre-gl@6.22.0`:** `pnpm --dir web add maplibre-gl@6.22.0`. Verificar desde el inicio `pnpm --dir web exec vitest run src/salida-del-build.test.ts` (el paquete principal debe seguir `<= 500 000` bytes: `MapaTracker.tsx` carga `maplibre-gl` dinámicamente o vía `React.lazy` desde chunks de ruta).
2. **Pruebas rojas R8–R9 (`MapaTracker.test.tsx`):**
   - sin llamar a servidores reales (simular `maplibre-gl` o interceptar estilo/tiles);
   - marcadores de 44 × 44 con `aria-label` unidad+estado, botones `Acercar`/`Alejar`/`Centrar mapa` de 44 × 44, leyenda siempre visible;
   - sin coordenadas muestra «Falta georreferenciar esta ruta personalizada.»;
   - sin WebGL o sin red renderiza lista equivalente accesible;
   - con `prefers-reduced-motion: reduce` no usa animación de cámara/transición.
3. **Implementación R8–R9:** `MapaTracker.tsx` (marcadores e instancia de mapa en `useRef`, nunca en `useState`).
4. **Pruebas rojas y verdes R10 (`FichaUnidad.test.tsx`):** datos, barra con porcentaje en texto, «Ver viaje», «Compartir seguimiento», cierre con `Esc` y devolución de foco.
5. **Implementación R7/R11 (`mapa.ts`, `TablaUnidades.tsx`, `navegacion.ts`, `seguimiento.tsx`):** modos Mapa · Mixta · Lista, filtros, lista equivalente, destino `MapPinned`.
6. **Prueba E2E R11/R13 (`web/e2e/seguimiento.spec.ts`):** interceptar todas las peticiones de tiles/estilo con `page.route` (nunca red real a OpenFreeMap), validar axe AA, 44 × 44 y capturas a 1440 y 390 px.

## Trampas conocidas

- **Paquete principal (`<= 500 000` B):** la base ronda `492 378` B. Nunca importes `maplibre-gl` de forma estática desde módulos del arranque (`main.tsx`, `marco.tsx`, `Tabla.tsx`, etc.). Carga `MapaTracker` diferido (`React.lazy` + `Suspense` o `import("maplibre-gl")` dentro de `useEffect`).
- **Estado fuera de React:** instancias de `maplibregl.Map` y `Marker` viven en `useRef`. No guardes coordenadas ni marcadores en `useState`.
- **Sin WebGL / sin red / movimiento reducido:** si falla la inicialización WebGL o el estilo, muestra la lista equivalente accesible (nunca pantalla en blanco); si `matchMedia("(prefers-reduced-motion: reduce)")` coincide, desactiva animaciones de mapa (`animate: false`).
- **Tiles en pruebas:** intercepta OpenFreeMap en Vitest y Playwright; nunca hagas peticiones reales en tests.
- **No tocar `Tabla.tsx`:** la tabla de unidades del modo Lista es `TablaUnidades.tsx` en `web/src/lib/ui/` (importando `shadcn/table` dentro de `lib/ui/`, nunca desde la ruta directamente).

## Comprobación y entrega

- `pnpm --dir web exec vitest run src/lib/ui/MapaTracker.test.tsx src/lib/ui/FichaUnidad.test.tsx src/lib/navegacion.test.ts src/salida-del-build.test.ts`
- `pnpm --dir web typecheck && pnpm --dir web lint`
- `E2E_PUERTO=4183 pnpm --dir web test:e2e e2e/seguimiento.spec.ts`
- `bash scripts/format && bash scripts/format --check`
- Escribe tu informe en `progress/mapa-en-vivo/informe-3.md`.
