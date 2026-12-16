---
feature: "enlace-publico-seguimiento"
role: spec_author
status: draft
---

# Resumen de spec — `enlace-publico-seguimiento`

- **Requisitos escritos:** 18 (`R1`–`R18`) en
  `specs/enlace-publico-seguimiento/requirements.md` (`status: draft`, casilla
  «Aprobado por humano» sin marcar).
- **Archivos generados:**
  - `specs/enlace-publico-seguimiento/requirements.md`
  - `specs/enlace-publico-seguimiento/design.md`
  - `specs/enlace-publico-seguimiento/tasks.md`
  - `specs/enlace-publico-seguimiento/traceability.md`
- **Validaciones:**
  - `bash scripts/format specs/enlace-publico-seguimiento` → OK
  - `bash scripts/format --check specs/enlace-publico-seguimiento` → OK
  - `bash scripts/validate-feature-gates enlace-publico-seguimiento spec_ready` →
    falla solo por el gate de aprobación (`status: draft` y casilla sin marcar).

## Dependencias con otras features

- `migracion-lectura-viajes` (aprobada, en curso): visibilidad y recorte del viaje,
  cliente `openapi-fetch` tipado; sin cambios a esa API.
- `migracion-auth-roles` (hecha): extractor `Usuario`, guardas, doble factor.
- `pantalla-inicio` (7): reusa `Dialogo`, `Esqueleto`, `Vacio`, `estados.ts`,
  `viajes.ts`, `fechas.ts` e infraestructura Playwright + axe.
- `pantalla-detalle-viaje` (9): reusa su compuesto «Programado vs. real» (si esta
  feature se adelanta, lo introduce ella y la 9 lo reusa); las pantallas 9 y 10
  colocan el botón «Compartir seguimiento» con lo que entrega R14.
- `migracion-escritura-monitoreo` (13): tabla `bitacora_eventos` (si no está, esta
  feature la crea mínima y la 13 la reutiliza).
- `migracion-notificaciones` o `migracion-administracion`: capacidad de escritura
  nativa (esta feature la reutiliza; solo la introduce si llega primero).
- `mapa-en-vivo` (20): rellena mapa + leyenda + ETA cuando `mostrar_mapa` está
  activo; `motor-reglas` (18) y `mensajes-viaje` (23) reusan `Interruptor`,
  `Casilla` y `Toast`.

## Huecos de API (de `design.md`, sin datos de mentira)

- **H1 — Mapa, posiciones y ETA:** la vista pública muestra el `Vacio` hasta la
  20; esa feature rellena la sección sin cambiar este contrato.
- **H2 — Compuesto «Programado vs. real»:** de la 9; si esta se adelanta, lo
  introduce ella.
- **H3 — Tabla `bitacora_eventos`:** de la 13; si esta llega primero, la crea
  mínima.
- **H4 — `%` de avance y velocidad:** solo con posiciones GPS; propuesta a la 20.

## Revisión 1

- **Origen:** `progress/pantallas-componentes.md` actualizado por el leader
  (decisiones 2026-12-16): `Toast` y `Casilla` los crea `migracion-escritura-monitoreo`
  (13), anterior a esta feature.
- **Qué cambió (mismos 18 requisitos, sin ids nuevos):**
  1. R14: contrato con «cualquier pantalla huésped» (detalle 9, Mis viajes 10 y
     ficha de unidad de `mapa-en-vivo` 20), no solo 9 y 10. Diseño y tareas.
  2. Rutas de la API unificadas en `/api/v2/viajes/{id}/enlaces` (`GET` devuelve el
     activo o 404). R2–R4, diseño y menciones.
  3. `Toast` y `Casilla` los crea la 13 y esta feature los reusa; aquí solo se crea
     `Interruptor`. R12, R13, diseño («Archivos afectados») y tareas.
- **Validaciones:**
  - `bash scripts/format specs/enlace-publico-seguimiento` → OK
  - `bash scripts/format --check specs/enlace-publico-seguimiento` → OK
  - `bash scripts/validate-feature-gates enlace-publico-seguimiento spec_ready` →
    falla solo por el gate de aprobación (`status: draft` y casilla sin marcar).

## Preguntas para el humano (con recomendación)

1. **¿Vigencias 24 horas, 7 días y 30 días, con 24 horas por defecto?** (R5) —
   Recomiendo esas tres, con 24 horas por defecto.
2. **¿Un enlace activo por viaje?** (R1–R4) — Recomiendo uno: crear reemplaza,
   guardar actualiza, desactivar revoca.
3. **¿Permisos por defecto mapa y horarios activos, operador apagado?** (R5, R7) —
   Recomiendo esos defectos.
4. **¿Revoca quien puede crear?** (R4) — Recomiendo el mismo permiso que crear,
   sin limitarlo al creador.
5. **¿Textos «Crear enlace», «Guardar cambios», «Desactivar enlace» y aviso sin
   envíos?** (R11, R12) — Recomiendo los de la spec (el prototipo dice «Simular
   envío» porque es demo).
6. **¿La vista pública omite cliente y placas?** (R7) — Recomiendo folio y
   económico, sin cliente, placas ni teléfonos.
7. **¿Sin destinatarios ni envío desde la app?** (R11) — Recomiendo omitirlos: la
   app no envía correos ni mensajes.

## Revisión (cruzada API)

- **Dueños y dependencias (`progress/orden-api.md`):** capacidad de escritura nativa y `AppError::SoloLectura` asignados a `migracion-convivencia-lectura` (11); `bitacora_eventos`, recibos `Idempotency-Key`, `Casilla` y `Toast` a `migracion-escritura-monitoreo` (13); compuesto «Programado vs. real» a `pantalla-detalle-viaje` (9). Se eliminaron H2 y H3 (alternativa mínima de `bitacora_eventos`) y la numeración fija de migración (`migración de esta feature`).
- **Idempotencia en `POST` (`R1`, `design.md`):** `POST /api/v2/viajes/{id}/enlaces` exige `Idempotency-Key` UUID con los recibos de la 13 para que una pérdida de respuesta no rote el token ni recupere enlaces revocados (`409` si cambia la huella).
- **`PATCH` conserva permisos omitidos (`R3`, `R5`):** los valores por defecto (`true`/`true`/`false`, `24h`) aplican solo en `POST`; en `PATCH`, los permisos y vigencia omitidos conservan su valor actual.
- **Sin FK física hacia `viajes` (`design.md`):** `enlaces.viaje_id` se valida en transacción y la FK física se aplaza hasta `migracion-limpieza` para no interferir con recargas del importador en ensayos.
- **Esperando al humano:** preguntas 1–7 existentes, más pregunta 8 sobre revocar el enlace activo al enviar el viaje a la papelera y exigir uno nuevo tras restaurar (`13` R24).

## Decisiones (2026-12-16)

- **Origen:** el humano aceptó todas las recomendaciones de
  `progress/preguntas-negocio.md` y `docs/product.md` §6 («Decisiones del
  2026-12-16»). La línea «Esperando al humano» de arriba queda sustituida por
  esta sección. `status` y la casilla no cambian; los requisitos van 18 → **19**.
- **Qué cambió:**
  1. Las 8 preguntas se convirtieron en «Decidido el 2026-12-16 (recomendación
     aceptada)»: vigencias 24 h/7 d/30 d (R5); un enlace activo por viaje
     (R1–R4); defectos mapa/horarios sí, operador no (R5, R7); revoca quien puede
     crear (R4); textos de R11 y R12; sin cliente/placas/teléfonos en la vista
     pública (R7); sin destinatarios ni envío (R11) y papelera (abajo).
  2. Nuevo **R19**: al enviar el viaje a la papelera (13) se revoca el enlace
     activo en la misma transacción; al restaurar no revive, se crea uno nuevo
     (`product.md` §6 «Papelera»). Su bloque en `tasks.md` y su fila en
     `traceability.md`. `design.md`: la condición «si se confirma la pregunta 8»
     se convierte en la regla decidida.
  3. «Fuera de alcance» dice ahora que `Casilla` y `Toast` son de la 13 (el
     `Interruptor` sí es de esta feature).
- **Validaciones:**
  - `bash scripts/format specs/enlace-publico-seguimiento` → OK
  - `bash scripts/format --check specs/enlace-publico-seguimiento` → OK
  - `bash scripts/validate-feature-gates enlace-publico-seguimiento spec_ready` →
    falla solo por el gate de aprobación (`status: draft` y casilla sin marcar).
