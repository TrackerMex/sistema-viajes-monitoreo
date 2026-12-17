# Encargo 4 — Mapas y ETA en Inicio, Despacho, Viajes, Detalle, Mis viajes y enlace público (`mapa-en-vivo`, R12)

Lee primero `progress/mapa-en-vivo/encargo-comun.md`, `progress/mapa-en-vivo/contrato-previo.md`, `specs/mapa-en-vivo/requirements.md` (R12, R13) y `docs/DISENO.md`. Depende de `MapaTracker` y `useActualizacionMapa` de la Parte 3 (puedes arrancar en paralelo contra sus interfaces acordadas o una vez publicados).

## R-ids

- **R12:** activar mapa con leyenda siempre visible y ETA/distancia/detenido en:
  1. Inicio (`web/src/routes/_monitoreo/inicio.tsx`, `TarjetaViajeDestacado.tsx`, `CronogramaOperadores.tsx`): mapa mini «Red en vivo» + ETA/velocidad/km restantes/«Detenido».
  2. Despacho y Viajes (`despacho.tsx`, `viajes.index.tsx` / `Tabla.tsx` — solo la columna `ETA` opcional en viajes, sin romper `Tabla.tsx` existente).
  3. Detalle del viaje (`viajes.$viajeId.tsx`): mapa del trayecto + ETA.
  4. Mis viajes (`_cliente/mis-viajes.tsx`, `ResumenMisViajes.tsx`): mapa del trayecto + ETA (respetando aislamiento del cliente).
  5. Enlace público (`s.$token.tsx` y `VistaPublica.tsx`, sobre la base de `enlace-19`): mapa con leyenda siempre visible y ETA **solo** cuando `mostrar_mapa === true` y `viaje.estado === "en_curso"`, respetando `operador === null` si `mostrar_operador` es falso, y **nunca** mostrando el texto «Sin GPS» en la vista pública.

## Archivos permitidos

- `web/src/routes/_monitoreo/inicio.tsx`
- `web/src/routes/_monitoreo/despacho.tsx`
- `web/src/routes/_monitoreo/viajes.index.tsx`
- `web/src/routes/_monitoreo/viajes.$viajeId.tsx`
- `web/src/routes/_cliente/mis-viajes.tsx`
- `web/src/routes/s.$token.tsx`
- `web/src/lib/ui/TarjetaViajeDestacado.tsx`
- `web/src/lib/ui/CronogramaOperadores.tsx`
- `web/src/lib/ui/ResumenMisViajes.tsx`
- `web/src/lib/ui/Tabla.tsx` (solo columna `ETA` opcional sin romper llamadas actuales)
- `web/src/lib/ui/VistaPublica.tsx`
- Pruebas correspondientes (`inicio.test.tsx`, `detalleViaje.test.tsx`, `misViajes.test.tsx`, `VistaPublica.test.tsx` y specs E2E afectadas)

## Archivos prohibidos

- `api/**`, `db/**`
- `web/src/lib/ui/MapaTracker.tsx`, `FichaUnidad.tsx`, `TablaUnidades.tsx`, `web/src/routes/_monitoreo/seguimiento.tsx` (son de la Parte 3)

## Orden de trabajo (TDD)

1. **Prueba roja R12 público (`VistaPublica.test.tsx`):**
   - cuando `mostrar_mapa: false` o `estado !== "en_curso"` (p. ej. `completado` o `planificado`), el mapa **no** se renderiza;
   - cuando `mostrar_mapa: true` y `estado === "en_curso"`, el mapa se renderiza con leyenda visible y ETA si llega;
   - la vista pública **nunca** muestra el texto «Sin GPS» (ni sin reporte GPS ni al cargar).
2. **Prueba roja R12 monitoreo y cliente (`inicio.test.tsx`, `detalleViaje.test.tsx`, `misViajes.test.tsx`):**
   - Inicio muestra sección «Red en vivo» con mapa y datos de ETA/km restantes/velocidad/«Detenido»;
   - Despacho reemplaza el `Vacio` de `despacho.tsx:57` por el mapa de despacho con leyenda;
   - Viajes muestra columna `ETA`;
   - Detalle y Mis viajes muestran el mapa del trayecto (con leyenda) y ETA cuando existe.
3. **Implementación R12:** carga `MapaTracker` de forma diferida (`React.lazy` + `Suspense` con `Esqueleto`) en cada vista para no subir el paquete principal.

## Trampas conocidas

- **Vista pública (`/s/$token`):**
  - Nunca muestres «Sin GPS» en `VistaPublica.tsx` (usa un estado neutro del viaje cuando no haya señal reciente).
  - Respeta `mostrar_mapa` **y** `estado === "en_curso"`: si el viaje terminó o fue cancelado, oculta el mapa aunque `mostrar_mapa` sea `true`.
  - Respeta `operador === null`: nunca intentes inferir ni mostrar el operador si no viene.
- **Paquete principal (`<= 500 000` B):** importa `MapaTracker` con `React.lazy` en todas estas pantallas/componentes compartidos (`ResumenMisViajes`, `TarjetaViajeDestacado`, `VistaPublica`, etc.) y comprueba `src/salida-del-build.test.ts` tras cada cambio.
- **Tiles en pruebas:** simula/intercepta tiles de OpenFreeMap en unitarias y E2E; nunca hagas peticiones reales.
- **Suites huésped:** actualiza solo los stubs/expectativas de red que necesiten las pantallas modificadas sin relajar aserciones existentes.

## Comprobación y entrega

- `pnpm --dir web exec vitest run src/lib/ui/inicio.test.tsx src/lib/ui/detalleViaje.test.tsx src/lib/ui/misViajes.test.tsx src/lib/ui/VistaPublica.test.tsx src/salida-del-build.test.ts`
- `pnpm --dir web typecheck && pnpm --dir web lint`
- `E2E_PUERTO=4183 pnpm --dir web test:e2e e2e/inicio.spec.ts e2e/despacho.spec.ts e2e/detalle-viaje.spec.ts e2e/mis-viajes.spec.ts e2e/enlace-publico.spec.ts`
- `bash scripts/format && bash scripts/format --check`
- Escribe tu informe en `progress/mapa-en-vivo/informe-4.md`.
