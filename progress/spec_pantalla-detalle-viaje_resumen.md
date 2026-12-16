---
feature: "pantalla-detalle-viaje"
role: spec_author
status: draft
---

# Resumen de spec — `pantalla-detalle-viaje`

- **Requisitos escritos:** 20 (`R1`–`R20`) en
  `specs/pantalla-detalle-viaje/requirements.md` (`status: draft`, casilla de
  aprobación sin marcar).
- **Archivos generados:**
  - `specs/pantalla-detalle-viaje/requirements.md`
  - `specs/pantalla-detalle-viaje/design.md`
  - `specs/pantalla-detalle-viaje/tasks.md`
  - `specs/pantalla-detalle-viaje/traceability.md`
- **Validaciones:**
  - `bash scripts/format specs/pantalla-detalle-viaje` → OK
  - `bash scripts/format --check specs/pantalla-detalle-viaje` → OK
  - `bash scripts/validate-feature-gates pantalla-detalle-viaje spec_ready` →
    falla solo por el gate de aprobación (frontmatter `draft` y casilla sin
    marcar); sin filas de trazabilidad fuera de correspondencia.

## Dependencias con otras features

- **`migracion-lectura-viajes`** (se implementa ahora mismo): único origen de
  datos (`GET /api/v2/viajes/{id}` con tramos e incidencias), cliente tipado y
  tipos generados; sesión y guardas existentes. Sin ella no hay nada que
  mostrar.
- **`sistema-de-diseno`**: componentes base (`Boton`, `EnlaceBoton`,
  `ChipEstado`, `Tarjeta`, `EncabezadoPagina`, `Aviso`, `Avatar`) y tokens.
- **`pantalla-inicio` (7, antes que esta):** `estados.ts`, `viajes.ts`,
  funciones nuevas de `fechas.ts`, `Esqueleto`, `Vacio`, config de Playwright
  con axe, `LineaAvance`, `TarjetaViajeDestacado` y `tracto.webp`; aquí solo se
  reusan.
- **`pantalla-despacho` (8, antes que esta):** `Tabla` (`table`); aquí solo se
  reusa.
- **`pantalla-mis-viajes` (10, después que esta):** reusa `Segmentado`,
  `TablaProgramadoVsReal` y `BitacoraViaje` dentro de `/mis-viajes?viaje=<id>`,
  sin ruta de detalle aparte.
- **Reciben slots sin rehacer nada:** `migracion-escritura-monitoreo` (13:
  reales, incidencias, bitácora completa, notas), `motor-reglas` (18: panel y
  propuesta), `enlace-publico-seguimiento` (19: compartir), `mensajes-viaje`
  (23: conversación), `mapa-en-vivo` (20: mapa, ETA, velocidad, restante) y
  `pantalla-bitacora` (24: bitácora global).

## Huecos de API (van en `design.md`, ninguno se inventa en el cliente)

- **H1:** historial del viaje (actor, antes/después, regla) → lo expone la
  feature 13; aquí `BitacoraViaje` con las incidencias del detalle, en el slot
  `lateral`.
- **H2:** velocidad, restante y ETA calculada → a `mapa-en-vivo`; aquí solo
  cita + último reporte o «Sin GPS».
- **H3:** estado de incidencia (abierta / en seguimiento / resuelta) → a la
  feature 13; aquí la lista no muestra estados.
- **H4:** visibilidad de `operador_monitoreo` para el cliente → pregunta 1
  (recomendación: ocultarlo).
- **H5:** conversación y «Avisar al cliente» → a la feature 23.

## Preguntas para el humano (con mi recomendación)

1. **¿El cliente ve lo mismo que monitoreo salvo el monitorista asignado?**
   (R8) — Recomiendo que el cliente vea reales e incidencias de sus viajes en
   solo lectura y que el `operador_monitoreo` se oculte al cliente.
2. **¿La bitácora completa del viaje espera a la dueña de `bitacora_eventos`?**
   (R12–R14, H1) — Recomiendo esperar: aquí `BitacoraViaje` con las incidencias
   del detalle; el historial con actor y regla lo agrega la feature 13 en el
   slot reservado.
3. **¿Qué datos GPS/ETA ve cada rol?** (R7, H2–H3) — Recomiendo solo cita,
   último reporte con antigüedad o «Sin GPS»; nada de velocidad, restante ni
   ETA calculada hasta `mapa-en-vivo`.
4. **¿La URL del detalle de monitoreo usa el `id` interno?** (R6) —
   Recomiendo `/viajes/$viajeId` en monitoreo; el cliente lo ve embebido en
   `/mis-viajes?viaje=<id>` (10). El título muestra solo el folio.

## Revisión 1 (2026-12-16, reparto `progress/pantallas-componentes.md`)

- **Reusas y ya no creas:** `estados.ts`, `viajes.ts` (tramo activo y
  diferencia), funciones nuevas de `fechas.ts` (el archivo ya existe desde
  `migracion-preparacion`), `Esqueleto`, `Vacio`, config de Playwright con axe,
  `LineaAvance` y tarjeta de viaje destacado (de 7); `Tabla` (`table`) de 8.
  Salieron de «Archivos afectados», de tasks y de tu lista de shadcn (queda solo
  `tabs`).
- **Lo que crea esta feature:** `Segmentado` (`tabs`), el compuesto
  `TablaProgramadoVsReal` (antes `DetalleViaje`) y `BitacoraViaje` (bitácora en
  solo lectura con las incidencias del detalle). Lo reusa 10.
- **Sin ruta cliente aparte:** 10 muestra los compuestos en
  `/mis-viajes?viaje=<id>`; quitado `_cliente/mis-viajes.$viajeId.tsx`. La
  pregunta 1 se queda: aplica al compuesto vía rol/bandera `ocultarMonitorista`.
- **Capturas estructurales:** R20 ahora pide regiones presentes, contraste AA
  con axe, sin desbordamiento horizontal y 44 × 44 (config de 7; spec propio;
  capturas como artefacto C11), no comparación de píxeles.
- **Renombres y ajustes:** `DetalleViaje` → `TablaProgramadoVsReal`;
  `estadosViaje.ts` y `fechas.ts` propios desaparecen (se reusan los de 7); el
  tramo por omisión pasa del primero al tramo activo (`viajes.ts`); la tarjeta
  incluye la `LineaAvance` reusada; el foco/teclado vive en R17.
- **Requisitos:** siguen `R1`–`R20` (sin agregar ni quitar; `traceability.md`
  intacta). Preguntas 1–3 intactas; la 4 ahora es URL solo de monitoreo.

## Validaciones (revisión 1)

- `bash scripts/format specs/pantalla-detalle-viaje` → OK
- `bash scripts/format --check specs/pantalla-detalle-viaje` → OK
- `bash scripts/validate-feature-gates pantalla-detalle-viaje spec_ready` →
  falla solo por el gate de aprobación (frontmatter `draft` y casilla sin
  marcar).

## Decisiones (2026-12-16)

- **Origen:** el humano aceptó todas las recomendaciones de
  `progress/preguntas-negocio.md` (las 4 de esta spec: N1, N2 de negocio y dos
  técnicas) y `docs/product.md` §6 («Qué ve el cliente»). `status` y la casilla
  no cambian; los requisitos siguen siendo R1–R20, sin renumerar.
- **Qué cambió:**
  1. Las 4 preguntas se convirtieron en «Decidido el 2026-12-16 (recomendación
     aceptada)»: el cliente ve reales e incidencias y se oculta el
     `operador_monitoreo` (R8); la bitácora completa espera a la 13 (R12, hueco
     H1); solo Cita + último reporte, sin velocidad/restante/ETA hasta la 20
     (R7; el proveedor GPS queda como **dato pendiente antes del despliegue** de
     la 20, sin bloquear esta pantalla); URL por `id` con título en folio (R6).
  2. R8 y R12 pierden su marca `(pregunta N)`; el encabezado ya no dice que
     «dependen de la respuesta del humano» y `tasks.md` («Antes de R1») dice
     «Las decisiones del 2026-12-16… ya reflejadas en la spec».
  3. `design.md`: «(R6, pregunta 4)» → «(R6)»; huecos H1/H3 sin «pregunta 2» y H4
     como decisión tomada (ocultar al cliente, R8, sin cambio de API); la ruta
     por folio se descarta por la decisión de `migracion-lectura-viajes`
     (detalle por `id`), ya no por un «supuesto».
- **Validaciones:**
  - `bash scripts/format specs/pantalla-detalle-viaje` → OK
  - `bash scripts/format --check specs/pantalla-detalle-viaje` → OK
  - `bash scripts/validate-feature-gates pantalla-detalle-viaje spec_ready` →
    falla solo por el gate de aprobación (frontmatter `draft` y casilla sin
    marcar).
