---
feature: "motor-reglas"
role: spec_author
status: draft
---

# Resumen de spec — `motor-reglas`

- **Requisitos escritos:** 26 (`R1`–`R26`) en
  `specs/motor-reglas/requirements.md` (`status: draft`, casilla de aprobación
  sin marcar).
- **Archivos generados:**
  - `specs/motor-reglas/requirements.md`
  - `specs/motor-reglas/design.md`
  - `specs/motor-reglas/tasks.md`
  - `specs/motor-reglas/traceability.md`
- **Validaciones:**
  - `bash scripts/format specs/motor-reglas` → OK
  - `bash scripts/format --check specs/motor-reglas` → OK
  - `bash scripts/validate-feature-gates motor-reglas spec_ready` → falla solo
    por el gate de aprobación (frontmatter `draft` y casilla sin marcar).

## Dependencias con otras features

- **`migracion-lectura-viajes`** (en implementación): lecturas, cliente tipado,
  `db/viajes.rs` (visibilidad y retraso reusados) y `docs/api-v2.md`; esta
  feature agrega el parámetro aditivo `en_riesgo` a `GET /api/v2/viajes` y
  regenera tipos (coordina su R2/R7 y pruebas).
- **`migracion-escritura-monitoreo`** (13, borrador): `bitacora_eventos` con
  regla proponente y los casos que ejecutar approbar reutiliza (incidencia,
  `operador_monitoreo`); punto a coordinar: eventos del job sin sesión
  (usuario NULL + `regla_id`).
- **`mensajes-viaje`** (23, en spec en paralelo): publica el aviso de
  `avisar_cliente`; orden recomendado: 23 antes de probar ese tipo (el resto no
  depende de 23).
- **`migracion-notificaciones`** (12, aprobada): capacidad de escritura, job con
  lock, `AppError::SoloLectura`; esta feature migra su campana de sondeo 30 s a
  SSE (su R16 queda sustituido, con motivo en `impl`).
- **`migracion-administracion`** (14, aprobada): layout y guardas de
  Administración para la sección «Reglas».
- **Pantallas 7–10**: `Dialogo`, `Esqueleto`, `Vacio`, `Tabla`,
  `TarjetaViajeDestacado`, `estados.ts`, config de Playwright (reusos); esta
  feature reemplaza el panel provisional de 7, llena las acciones de 8 y define
  «En riesgo» que 7–10 muestran (chip + KPI + filtro).
- **`enlace-publico-seguimiento`** (19): `Toast`, `Interruptor`, `Casilla`; la
  parte web de 18 va después de 19.
- **`mapa-en-vivo`** (20): activa los huecos H1–H3 (reglas con posiciones/ETA)
  y el «Ubicar» al mapa; **`pantalla-bitacora`** (24) y **`migracion-corte`**
  (17) reciben sin cambios.

## Huecos de API (van en `design.md`, ninguno se inventa en el cliente)

- **H1–H3:** `gps_silencio`, `detenido` y `cita_por_eta` necesitan posiciones,
  geocercas y ETA → a `mapa-en-vivo` (20); no implementadas aquí.
- **Conversación del viaje:** `avisar_cliente` ejecuta contra `mensajes-viaje`
  (23); hasta 23, ese tipo espera.
- **Ventana de entrega, carretera, distancia, desvío:** fuera de alcance por
  decisión del humano (product §9); ni siquiera como opción.

## Preguntas para el humano (con mi recomendación)

1. **¿El conjunto inicial es estas 4 reglas con estos umbrales?** —
   Recomiendo incluir `salida_tarde` (30 min), `retraso_acumulado` (45 min),
   `citas_empalmadas` (30 min) y `monitorista_saturado` (40), y diferir
   `gps_silencio`, `detenido` y `cita_por_eta` a 20.
2. **¿Solo monitoreo ve y decide, y solo `admin` edita reglas?** — Recomiendo
   sí (product §6; mismo reparto que notificaciones).
3. **¿«Avisar al cliente» aprobado publica el aviso en la conversación?** —
   Recomiendo sí (borrador editable + casilla de detalle, sin ETA/distancias);
   23 antes de probar ese tipo.
4. **¿El admin crea tipos de regla nuevos o solo edita umbral y activa?** —
   Recomiendo solo umbral y `activa`; un tipo nuevo es otra feature.
5. **¿Editar cambia parámetros y descartar cierra con motivo opcional?** —
   Recomiendo sí (así queda «aprueba, edita o descarta» en la API).
6. **¿El motor apagado en convivencia?** — Recomiendo sí (capacidad común;
   listas vacías y aviso provisional hasta el corte).
7. **¿«En riesgo» es alerta activa sin retraso, ganando «Con retraso»?** —
   Recomiendo sí (el retraso ocurrido manda sobre la predicción).
