---
feature: "pantalla-inicio"
role: spec_author
status: draft
---

# Resumen de spec — `pantalla-inicio`

- **Requisitos escritos:** 21 (`R1`–`R21`) en `specs/pantalla-inicio/requirements.md`
  (`status: draft`, casilla «Aprobado por humano» sin marcar).
- **Archivos generados:**
  - `specs/pantalla-inicio/requirements.md`
  - `specs/pantalla-inicio/design.md`
  - `specs/pantalla-inicio/tasks.md`
  - `specs/pantalla-inicio/traceability.md`
- **Validaciones:**
  - `bash scripts/format specs/pantalla-inicio` → OK
  - `bash scripts/format --check specs/pantalla-inicio` → OK
  - `bash scripts/validate-feature-gates pantalla-inicio spec_ready` → falla solo por
    el gate de aprobación (`status: draft` y casilla sin marcar).

## Dependencias con otras features

- `migracion-lectura-viajes` (en curso, aprobada): usa `GET /api/v2/kpis/hoy` y
  `GET /api/v2/viajes` (filtros, `salida_asc`, paginación) y el cliente
  `openapi-fetch` tipado (`cliente.ts` + `tipos.ts`). Sin cambios a esa API.
- `sistema-de-diseno` (en curso, aprobada): usa `MarcoApp` (riel 80 px / barra
  inferior), `EncabezadoPagina`, `Boton` / `EnlaceBoton`, `Campo` búsqueda,
  `ChipEstado`, `Tarjeta`, `Aviso`, `Avatar` (iniciales) y tokens; nunca `shadcn`
  directo. El buscador con `Ctrl K` / `⌘K` y su diálogo llegan con esta feature
  (con su velo, primero en `visual-direction` §3); la campana llega con
  `migracion-notificaciones`.
- `pantalla-despacho`: los KPIs y el cronograma navegan a `/despacho` con filtros;
  «Abrir despacho» es su enlace. El detalle (`/viajes/<id>`) lo publica
  `pantalla-detalle-viaje`.
- `motor-reglas` (18): causas, propuestas y «En riesgo» quedan fuera; el panel R9
  es provisional y se retira con esa feature.
- `mapa-en-vivo` (20): ETA, velocidad, restantes, «Detenido», minutos de retraso y
  el mapa mini quedan fuera; llegan con esa feature.

## Huecos de API (de `design.md`, sin datos de mentira)

- **H1 — En riesgo:** sin endpoint; se omite el KPI hasta `motor-reglas`.
- **H2 — Variaciones históricas:** sin endpoint y prohibidas sin histórico;
  propuesta a `migracion-importar-informes`, no aquí.
- **H3 — ETA, velocidad y restantes:** `gps_estado` / `gps_timestamp` sí están,
  pero no hay ETA ni posiciones; propuesta a `mapa-en-vivo`.
- **H4 — Causas y propuestas:** del motor; propuesta a `motor-reglas`.
- **H5 — Mapa «Red en vivo»:** propuesta a `mapa-en-vivo`; el nivel bajo es solo
  el cronograma.
- **H6 — Minutos de retraso y «Detenido»:** necesitan ETA y GPS; propuesta a
  `mapa-en-vivo`.

## Revisión 1

- **Origen:** `progress/pantallas-componentes.md` (decisión del leader del 2026-12-16):
  orden 7 → 8 → 9 → 10 y dueño de cada pieza compartida. Esta spec es la dueña de
  más piezas de las que traía.
- **Qué cambió:**
  1. `web/src/lib/dominio/estadoViaje.ts` → `web/src/lib/dominio/estados.ts` y cubre
     el estado del viaje **y** el del tramo (R7, R8; lo reusan 8, 9 y 10).
  2. Nuevo `web/src/lib/dominio/viajes.ts`: tramo en curso y diferencia
     programado–real en minutos, con prueba de cruce de medianoche y viajes de
     varios días; lo usan `LineaAvance` y la tarjeta destacada (R7, R8).
  3. `fechas.ts` ya existe (`migracion-preparacion` R12): se le agregan funciones
     («hoy», «mañana», formatos, «hace <n> min»), no se crea (R2, R7).
  4. `Esqueleto` y `Vacio` como componentes de `web/src/lib/ui/` sobre `skeleton`
     y `empty` de shadcn; los crea esta feature y los reusan las demás (R12, R13;
     también el vacío del buscador R3).
  5. El diálogo del buscador va sobre un `Dialogo` reutilizable en
     `web/src/lib/ui/` (Base UI) con el velo agregado a `visual-direction`; lo
     reusan `motor-reglas` y `enlace-publico-seguimiento` (R3).
  6. Playwright es infraestructura de esta feature para las cuatro:
     `web/playwright.config.ts`, el script `test:e2e` (hoy placeholder) y axe para
     el contraste (R20; `docs/stack.md` §5 con la versión de axe).
  7. R20 compara **estructura**, no píxeles: regiones presentes, AA con axe, sin
     desbordamiento horizontal y 44 × 44; las capturas de 1440 y 390 px quedan
     como artefacto para el reviewer.
- **Requisitos:** siguen 21 (`R1`–`R21`), sin ids nuevos; cambian R2, R3, R7, R8,
  R12, R13 y R20 para el reparto.
- **Validaciones:**
  - `bash scripts/format specs/pantalla-inicio` → OK
  - `bash scripts/format --check specs/pantalla-inicio` → OK
  - `bash scripts/validate-feature-gates pantalla-inicio spec_ready` → falla solo
    por el gate de aprobación (`status: draft` y casilla sin marcar).

## Revisión 2

- **Origen:** `progress/pantallas-componentes.md` actualizado por el leader
  (decisiones 2026-12-16): `CronogramaOperadores` con título y enlace
  configurables, prop de folio en la tarjeta, definición única de tramo activo y
  estados GPS con umbral parametrizado.
- **Qué cambió (mismos 21 requisitos, sin ids nuevos):**
  1. `CronogramaViajes` → `CronogramaOperadores`, con props de título y enlace:
     aquí «Cronograma de viajes» + «Abrir despacho» (`/despacho`); la 8 lo reusa
     como «Turno de operadores» + «Ver viajes» (`/viajes`). Archivos, R10 y tareas
     renombrados.
  2. `TarjetaViajeDestacado` con prop `folioComoEnlace` (enlace o texto; el detalle
     9 usa texto). R7, diseño y tareas.
  3. Tramo activo, definición única en `viajes.ts`: primero `en_curso`, si no
     primero `pendiente`, si no último por `tramo_numero`. Términos, R7–R8, diseño
     y tareas.
  4. `estados.ts` cubre «Sin GPS» (umbral parametrizado, valor de la 20) y
     «En patio». Términos, R7, diseño.
- **Validaciones:**
  - `bash scripts/format specs/pantalla-inicio` → OK
  - `bash scripts/format --check specs/pantalla-inicio` → OK
  - `bash scripts/validate-feature-gates pantalla-inicio spec_ready` → falla solo
    por el gate de aprobación (`status: draft` y casilla sin marcar).

## Preguntas para el humano (con recomendación)

1. **¿Cinco KPIs sin «En riesgo» hasta el motor?** (R4) — Recomiendo cinco
   (activos, en ruta, completados, con retraso, incidencias), sin tarjeta
   deshabilitada ni número inventado.
2. **¿El destacado es el primer con retraso y si no el primer activo?** (R6) —
   Recomiendo esa regla (`con_retraso=true` en `salida_asc`, si no
   `solo_activos=true`).
3. **¿La tarjeta muestra Cita sin ETA y oculta velocidad y restantes?** (R7) —
   Recomiendo Cita + chip + operador + último GPS, sin ETA, sin «+55 min», sin
   velocidad, sin restantes y sin «Desvío sugerido» (prohibidos en producto §9).
4. **¿El panel dice «Resumen de hoy» con conteos reales y avisa del motor?** (R9) —
   Recomiendo mostrarlo (conteos + aviso + «Abrir despacho») en vez de ocultarlo.
5. **¿El nivel bajo es solo el cronograma hasta el mapa?** (R10, R11) —
   Recomiendo solo el cronograma a ancho completo, sin tarjeta de «próximamente».
6. **¿Los KPIs y el cronograma navegan a `/despacho` con los filtros de R5?**
   (R5, R10) — Recomiendo `/despacho?desde=<hoy>&hasta=<hoy>&…`.
7. **¿El saludo usa el nombre de la sesión?** (R2) — Recomiendo
   «Buenos días/tardes/noches, <nombre>» con `GET /api/v2/auth/yo` y fecha
   `America/Mexico_City`.

## Decisiones (2026-12-16)

- **Origen:** el humano aceptó todas las recomendaciones de
  `progress/preguntas-negocio.md` (las 7 de esta spec son técnicas) y delegó las
  futuras en el leader (`AGENTS.md` §3). `status` y la casilla de aprobación no
  cambian: el leader aprueba después de revisar.
- **Qué cambió (mismos 21 requisitos, sin ids nuevos):**
  1. Las 7 preguntas se convirtieron en «Decidido el 2026-12-16 (recomendación
     aceptada)»: cinco KPIs sin «En riesgo» (R4); destacado = primer con retraso y
     si no primer activo (R6); tarjeta con Cita sin ETA/velocidad/restantes ni
     desvío (R7); panel «Resumen de hoy» con aviso del motor (R9); solo cronograma
     hasta el mapa (R10, R11); navegación a `/despacho` con filtros (R5, R10);
     saludo con el nombre de la sesión (R2).
  2. R6 pierde la marca `(supuesto)` y su condición abierta («si monitoreo define
     otra urgencia…»): la regla queda probable con solo filtros y orden de la
     API aprobada.
  3. `design.md` («Alternativas descartadas»): «(pregunta 6 para el humano)» →
     «(decisión del 2026-12-16)».
- **Validaciones:**
  - `bash scripts/format specs/pantalla-inicio` → OK
  - `bash scripts/format --check specs/pantalla-inicio` → OK
  - `bash scripts/validate-feature-gates pantalla-inicio spec_ready` → falla solo
    por el gate de aprobación (`status: draft` y casilla sin marcar).
