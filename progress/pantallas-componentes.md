# Pantallas 7–10: orden y dueño de cada pieza compartida

> Decisión del leader del 2026-12-16 (técnica). Las specs de `pantalla-inicio` (7),
> `pantalla-despacho` (8), `pantalla-detalle-viaje` (9) y `pantalla-mis-viajes` (10) se escriben
> a la vez y comparten componentes. Para que ninguna cree lo que ya creó otra, se implementan en
> este orden, **una feature web a la vez** (en paralelo con una feature de API):
>
> **7 → 8 → 9 → 10**
>
> Cada spec crea solo lo que este documento le asigna y **reusa** lo de las anteriores. La spec
> lo dice así: «reusa `X` de `pantalla-…` (id N)», y pone esa feature como dependencia. Si una
> pieza le hace falta a una feature anterior a su dueño, se adelanta a esa feature y se corrige
> aquí, no se duplica.

Los componentes base de `sistema-de-diseno` (6) ya existen para todas: `MarcoApp`,
`EncabezadoPagina`, `Boton`, `EnlaceBoton`, `Campo`, `ChipEstado`, `Tarjeta`, `Aviso`, `Avatar`,
`PantallaDePaso` y `cn()`. `web/src/lib/dominio/fechas.ts` ya existe (`migracion-preparacion`, R12):
se le **agregan** funciones, no se crea otro.

## Dueño de cada pieza

| Pieza | Dónde vive | La crea | La reusan |
|---|---|---|---|
| Playwright, capturas a 1440 y 390 px y comparación con `docs/referencia/capturas/` (spec 6, «Fuera de alcance») | `web/e2e/`, `web/playwright.config.ts` | 7 | 8, 9, 10 |
| Estado de viaje y de tramo → texto, tono e ícono (visual-direction §6) | `web/src/lib/dominio/estados.ts` | 7 | 8, 9, 10 |
| Tramo activo de un viaje y diferencia programado–real en minutos | `web/src/lib/dominio/viajes.ts` | 7 | 8, 9, 10 |
| «Hoy», «mañana» y formatos de hora en `America/Mexico_City` | `web/src/lib/dominio/fechas.ts` (se agrega) | 7 | 8, 9, 10 |
| `Esqueleto` (`skeleton`) y `Vacio` (`empty`) | `web/src/lib/ui/` | 7 | 8, 9, 10 |
| Buscador ⌘K / Ctrl K y `Dialogo` (`dialog` de Base UI) | `web/src/lib/ui/` | 7 | las demás |
| Fila de KPIs, `TarjetaViajeDestacado` (con prop para el folio como texto o enlace), `LineaAvance` y `CronogramaOperadores` (con título y enlace configurables) | `web/src/lib/ui/` | 7 | 8 (cronograma), 9 (destacado y línea), 10 (línea) |
| `Filtros` (`toggle-group`) y `Tabla` (`table`) | `web/src/lib/ui/` | 8 | 9, 10 |
| Lista paginada de viajes («Mostrar más» o páginas) y `ColaViajes` | `web/src/lib/ui/` | 8 | 10 |
| `Segmentado` (`tabs`), «Programado vs. real» y bitácora del viaje (solo lectura) | `web/src/lib/ui/` | 9 | 10 |
| Detalle del viaje para el cliente: dentro de «Mis viajes» (`?viaje=<id>`), con el compuesto de 9; sin ruta aparte | `web/src/routes/_cliente/mis-viajes.tsx` | 10 | — |

## Reglas para las cuatro specs

- **Tramo activo** (una sola definición, en `viajes.ts`): el primer tramo visible `en_curso`; si
  no hay, el primero `pendiente`; si todos están `completado` o `cancelado`, el último por
  `tramo_numero`.
- **Estados con GPS:** `estados.ts` cubre también «Sin GPS» y «En patio». El umbral de «Sin GPS»
  es un parámetro; su valor lo fija `mapa-en-vivo` (20) con la respuesta del humano.

- **Sin datos de mentira.** Lo que la API de `migracion-lectura-viajes` no da (ETA, porcentaje de
  avance, mapa, «En riesgo», KPIs con histórico) no se simula. Se anota como hueco de API y la
  pantalla muestra lo que sí hay, sin el bloque o con un `Vacio` que diga cuándo llega.
- **Capturas.** La comparación con las capturas es de **estructura**, no de píxeles: el prototipo
  tiene datos de ejemplo. La prueba de Playwright revisa que existan las regiones (encabezado,
  cola, detalle, tabla…), contraste AA con axe, sin desbordamiento horizontal y objetivos de
  44 × 44. Las capturas de 1440 y 390 px quedan como artefacto para el reviewer (C11).
- **Textos de estado del cliente.** Hasta que el humano diga otra cosa, el cliente ve los mismos
  textos de visual-direction §6 que monitoreo (pregunta abierta en `pantalla-mis-viajes`).

## Otras features con interfaz

| Pieza | La crea | La reusan |
|---|---|---|
| `Toast` (de Base UI) y `Casilla` (`checkbox`) | `migracion-escritura-monitoreo` (13), que se implementa antes que 19 | 18, 19, 23 |
| `Interruptor` (`switch`) | `enlace-publico-seguimiento` (19) | 18 |
| Página de bitácora general | `pantalla-bitacora` (24), con `Tabla` y `Filtros` de 8 | — |
