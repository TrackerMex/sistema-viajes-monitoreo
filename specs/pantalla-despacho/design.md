---
feature: "pantalla-despacho"
status: draft        # draft | approved
tags: [harness, spec]
---

# Diseño — [[pantalla-despacho]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Sigue el reparto de piezas de `progress/pantallas-componentes.md` (orden 7 → 8 → 9 → 10).

## Decisiones técnicas

- **Rutas en TanStack Router (R1, R2):**
  - `web/src/routes/_monitoreo/despacho.tsx` (`/despacho`) y `web/src/routes/_monitoreo/viajes.tsx` (`/viajes`), ambas bajo `_monitoreo.tsx` (guarda `exigirGrupo(context, "monitoreo")` y `MarcoApp`).
  - `_monitoreo.tsx` registra en `MarcoApp` los destinos «Viajes» (`Package`, `/viajes`) y «Despacho» (`Send`, `/despacho`) en el orden de `docs/visual-direction.md` §4 (junto a «Inicio» de `pantalla-inicio`).
  - En `/despacho`, `validateSearch` declara y honra `filtro`, `q`, `viaje`, `cliente_id`, `desde` y `hasta` (estos tres últimos recibidos desde la campana de `migracion-notificaciones` R15 y los KPIs de `pantalla-inicio`), mapeándolos a `clientes`, `desde` y `hasta` de `GET /api/v2/viajes`; `/viajes` valida `filtro`, `q`, `desde`, `hasta`, `cliente_id`.
- **Reutilización de `pantalla-inicio` (7):**
  - Se reutilizan sin duplicar: `web/src/lib/dominio/{estados,viajes,fechas}.ts`, `Esqueleto`, `Vacio`, el buscador ⌘K / Ctrl K en `EncabezadoPagina`, `CronogramaOperadores` y la configuración de Playwright (`web/e2e/`, `web/playwright.config.ts`).
- **Piezas nuevas que crea esta feature (R4, R5, R7–R9):**
  - `web/src/lib/ui/shadcn/{toggle-group,table}.tsx` generados con `pnpm exec shadcn add` desde `web/` y tematizados solo con tokens de `tokens.css`.
  - `web/src/lib/ui/Filtros.tsx` (sobre `toggle-group`, 44 px min, activo `negro`/`blanco`, inactivo `borde`, `aria-pressed`).
  - `web/src/lib/ui/Tabla.tsx` (sobre `table`, encabezado `tarjeta`, separadores `separador`, cifras tabulares, scroll horizontal interno en celular).
  - `web/src/lib/ui/ColaViajes.tsx` (tarjetas de cola reutilizables en `pantalla-mis-viajes`, con selección `aria-current="true"`, borde 2 px `acento`, fondo `fondo`, y carrusel horizontal en `< 768 px` con `prefers-reduced-motion`).
  - `web/src/lib/ui/ListaViajesPaginada.tsx` (o hook compartido `useViajesPaginados` en `web/src/lib/api/viajes.ts`) sobre TanStack Query + `web/src/lib/api/cliente.ts` para paginar `GET /api/v2/viajes` con `limite: 50` y botón «Mostrar más» / «Cargar más viajes».
- **Bloques diferidos a `mapa-en-vivo` (20) y `motor-reglas` (18) (R6):**
  - En lugar de simular coordenadas, marcadores o propuestas de reglas, la columna central muestra la tarjeta real del viaje seleccionado + un `Vacio` informativo para el mapa futuro, y la columna derecha muestra la `Tarjeta` acento «Acciones propuestas» con un `Vacio` informativo. Así se respeta el layout de `02-despacho.webp` sin datos ficticios.
- **Pruebas:**
  - `web/src/lib/ui/Filtros.test.tsx`, `web/src/lib/ui/Tabla.test.tsx`, `web/src/lib/ui/ColaViajes.test.tsx` (Vitest + Testing Library).
  - `web/src/routes/_monitoreo/despacho.test.tsx` y `web/src/routes/_monitoreo/viajes.test.tsx` cubriendo R1–R14.
  - `web/e2e/despacho.spec.ts` y `web/e2e/viajes.spec.ts` en Playwright a 1440 × 900 y 390 × 844 px (axe contraste AA, sin desbordamiento horizontal, objetivos 44 × 44, capturas para C11).

## Huecos de API detectados

Al contrastar `02-despacho.webp` y `06-viajes.webp` con `specs/migracion-lectura-viajes/requirements.md`:

1. **Mapa de despacho (coordenadas GPS y geometría de rutas):** no existen en `migracion-lectura-viajes`. Llegan con `mapa-en-vivo` (id 20).
2. **Acciones propuestas del motor de reglas y estado «En riesgo»:** no existen en `migracion-lectura-viajes`. Llegan con `motor-reglas` (id 18).
3. **Columna `ETA` en `/viajes`:** no existe en `GET /api/v2/viajes`; llega con `mapa-en-vivo` (id 20).
4. **Filtros «En ruta» y «Sin GPS» en `/viajes`, y filtro combinado «Alertas» (`con_retraso OR con_incidencias`) en `/despacho`:** `GET /api/v2/viajes` (R7) aplica `AND` entre `con_retraso` y `con_incidencias`, y no tiene filtro de URL para `gps_estado` o movimiento. **Propuesta:** no tocar la API en esta feature; usar los filtros exactos que ya soporta `GET /api/v2/viajes` y evaluar en `motor-reglas` (18) o `mapa-en-vivo` (20) si se agrega un filtro compuesto.

## Archivos afectados

- `web/src/routes/_monitoreo.tsx` — destinos «Viajes» y «Despacho» en `MarcoApp`.
- `web/src/routes/_monitoreo/despacho.tsx` — pantalla Despacho en solo lectura.
- `web/src/routes/_monitoreo/viajes.tsx` — listado paginado de Viajes.
- `web/src/lib/api/viajes.ts` — query paginada compartida sobre `cliente.ts`.
- `web/src/lib/ui/shadcn/{toggle-group,table}.tsx` — componentes base de shadcn adaptados a tokens.
- `web/src/lib/ui/{Filtros,Tabla,ColaViajes}.tsx` — componentes compartidos de tracker.
- `web/src/routes/_monitoreo/{despacho,viajes}.test.tsx` y `web/e2e/{despacho,viajes}.spec.ts`.

## Alternativas descartadas

- **Crear un parámetro `alerta=true` nuevo en `api/src/routes/viajes.rs`:** esta feature es solo web (`feature_list.json` solo lista `web/`) y `migracion-lectura-viajes` ya está en implementación; no conviene reabrir su contrato por un filtro que cambiará con `motor-reglas`.
- **Renderizar un mapa estático o SVG simulado en Despacho:** prohibido por `progress/pantallas-componentes.md` («Sin datos de mentira») y `docs/visual-direction.md` §7.
- **Usar la fila completa de `Tabla` como botón/enlace:** prohibido por `docs/DISENO.md` («la fila no es el control: el folio es el enlace»).
