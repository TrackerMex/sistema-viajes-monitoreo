---
feature: "pantalla-mis-viajes"
status: draft        # draft | approved
tags: [harness, spec]
---

# Diseño — [[pantalla-mis-viajes]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Consume exclusivamente las rutas de [[../migracion-lectura-viajes/requirements|migracion-lectura-viajes]]
> y sigue el reparto de piezas de `progress/pantallas-componentes.md` (orden 7 → 8 → 9 → 10).

## Dependencias y reutilización

Esta feature no crea componentes base ni compuestos compartidos nuevos; los
reusa de las features anteriores:

- **De `sistema-de-diseno` (6):** `MarcoApp`, `EncabezadoPagina`, `Boton`, `Campo`, `ChipEstado`, `Tarjeta`, `Aviso`, `Avatar`, `cn()`.
- **De `pantalla-inicio` (7):** `web/src/lib/dominio/estados.ts`, `web/src/lib/dominio/viajes.ts`, las utilidades de `web/src/lib/dominio/fechas.ts` (hoy, mañana y formato `HH:MM` en `America/Mexico_City`), `Esqueleto`, `Vacio`, `LineaAvance` y la configuración de Playwright con axe (`web/e2e/`, `web/playwright.config.ts`).
- **De `pantalla-despacho` (8):** `Filtros` (`toggle-group`), `Tabla` (`table`), la lista paginada de viajes (`web/src/lib/api/viajes.ts`) y `ColaViajes`.
- **De `pantalla-detalle-viaje` (9):** `Segmentado` (`tabs`) y el compuesto «Programado vs. real».

## Decisiones técnicas

- **Ruta y detalle dentro de «Mis viajes» (R1, R2, R4–R7):** `web/src/routes/_cliente/mis-viajes.tsx` permanece como ruta delgada bajo el layout `_cliente.tsx` (que ya aplica `exigirGrupo(context, "cliente")` y `MarcoApp`). No existe ruta de detalle aparte para el cliente: la selección de un viaje se conserva en `?viaje=<id>` dentro de `/mis-viajes` (sin mostrar el `id` como texto visible) junto con `filtro` (`"todos" | "hoy" | "proximos"`) y `q` (`string`) en `validateSearch`. Los datos se obtienen reusando el query paginado de `web/src/lib/api/viajes.ts` (`pantalla-despacho`) con `limite: 50`.
- **Mapeo de estado, fechas y tramo activo (R4, R8–R10):** se consumen directamente `web/src/lib/dominio/estados.ts`, `viajes.ts` y `fechas.ts` creados/ampliados en `pantalla-inicio` (7), sin duplicar lógica en `_cliente/mis-viajes.tsx`.
- **Composición de la pantalla (R5–R9, R11–R16):**
  - Columna izquierda: `ColaViajes` + `Filtros` + `Campo` de búsqueda + botón «Mostrar más» (de `pantalla-despacho`).
  - Columna derecha: tarjeta de resumen del viaje seleccionado (con `Tarjeta`, `ChipEstado`, `Avatar`, `LineaAvance` de `pantalla-inicio` y espacio reservado para el botón «Compartir seguimiento» de `enlace-publico-seguimiento`, 19) arriba, y el compuesto «Programado vs. real» (de `pantalla-detalle-viaje`, que ya incluye `Segmentado` por tramo, `Tabla` de hitos y `Aviso` de `instrucciones`) debajo, más `Aviso` de solo lectura para `incidencias` si aplica (R11).
- **Pruebas (R1–R17):**
  - Pruebas de componente/integración con Vitest + Testing Library y mock del cliente tipado (`web/src/routes/_cliente/mis-viajes.test.tsx`) cubriendo R1–R16.
  - Pruebas E2E con Playwright + axe (`web/e2e/mis-viajes.spec.ts`) a 1440 × 900 y 390 × 844 px verificando regiones estructurales, contraste AA, ausencia de desbordamiento horizontal y objetivos de 44 × 44 px, guardando las capturas para revisión (C11).

## Huecos de API detectados

Al contrastar `docs/referencia/capturas/13-cliente-mis-viajes.webp` y `docs/referencia/prototipo/web/planificador.js` con `specs/migracion-lectura-viajes/requirements.md`, faltan los siguientes datos en `GET /api/v2/viajes`:

1. **ETA del viaje (`eta`) y porcentaje de avance (`pct`):** no existen en `migracion-lectura-viajes`. **Propuesta:** no agregarlos aquí; pertenecen a `mapa-en-vivo` (id 20), que calcula ETA con posiciones GPS. Mientras tanto, la tarjeta de resumen muestra la hora programada («Cita HH:MM») y la línea de avance por hitos reales vs. programados.
2. **Coordenadas / geometría de ruta para el mapa del trayecto:** no existen en `migracion-lectura-viajes`. **Propuesta:** el mapa del trayecto en la parte inferior de `13-cliente-mis-viajes.webp` llega con `mapa-en-vivo` (id 20).
3. **Bandera de «En riesgo» (`en_riesgo`):** pertenece a `motor-reglas` (id 18). **Propuesta:** no simularla en el cliente; se incorporará al mapeo de `estados.ts` cuando `motor-reglas` la exponga en la API.
4. **Carretera y distancia del tramo:** excluidos explícitamente por decisión del humano del 2026-12-15 (`docs/product.md` §9).

## Archivos afectados

- `web/src/routes/_cliente/mis-viajes.tsx` — ruta y composición de la pantalla Mis viajes con los componentes reusados (infrastructure / web).
- `web/src/routes/_cliente/mis-viajes.test.tsx` — pruebas de componente e integración de R1–R16.
- `web/e2e/mis-viajes.spec.ts` — pruebas Playwright + axe a 1440 × 900 y 390 × 844 px (R16, R17) y captura para C11.

## Alternativas descartadas

- **Usar `GET /api/v2/viajes/{id}` al hacer clic en cada tarjeta de la cola:** `GET /api/v2/viajes` (con `con_tramos=true` por defecto) ya devuelve todos los tramos, hitos, catálogo e incidencias de cada viaje. Hacer una petición extra por clic añadiría latencia innecesaria; se puede complementar después si se optimiza la cola con `con_tramos=false`.
- **Calcular «Hoy» y «Próximos» en el cliente filtrando un listado sin parámetros:** rompería la paginación (`total` y «Mostrar más») cuando el cliente tiene más de 50 viajes. Usar `desde`/`hasta` de `GET /api/v2/viajes` delega el filtro y el conteo exacto a PostgreSQL.
- **Dibujar un mapa estático o simulado antes de `mapa-en-vivo`:** violaría `docs/visual-direction.md` §7 («Los datos del prototipo son de ejemplo y no pasan al código») y duplicaría trabajo antes de integrar MapLibre en la feature 20.
- **Instalar `date-fns` o `dayjs` para formatear horas:** `Intl.DateTimeFormat` nativo con `timeZone: "America/Mexico_City"` cubre el formato `HH:MM`, fecha corta y cálculo de `hoy`/`mañana` sin añadir dependencias.
