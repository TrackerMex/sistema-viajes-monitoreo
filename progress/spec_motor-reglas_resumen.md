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

## Dependencias con otras features (`progress/orden-api.md`)

- **11 (capacidad, dueña)**: capacidad de escritura nativa, lectura de fase,
  `AppError::SoloLectura`, autorización de servicio para el job; esta feature
  la reutiliza y es su dependencia.
- **`migracion-lectura-viajes`** (en implementación): lecturas, cliente tipado,
  `db/viajes.rs` (visibilidad y retraso reusados) y `docs/api-v2.md`; esta
  feature agrega el parámetro aditivo `en_riesgo` a `GET /api/v2/viajes` y
  regenera tipos (coordina su R2/R7 y pruebas).
- **`migracion-escritura-monitoreo`** (13, borrador; dueña de `bitacora_eventos`
  y recibos de idempotencia): tabla y escritor de eventos, recibos
  (`Idempotency-Key`), casos que ejecutar/aprobar reutiliza (incidencia,
  `operador_monitoreo`); eventos del motor con actor de sistema + regla.
- **`mensajes-viaje`** (23, en spec en paralelo; su R9 `publicar_aviso_regla`):
  publica el aviso de `avisar_cliente`; orden recomendado: 23 antes de probar
  ese tipo (el resto no depende de 23).
- **`migracion-notificaciones`** (12, aprobada; dueña de detector y campana):
  detector de planificaciones (emite el evento), campana que migra de sondeo
  30 s a SSE solo para planificaciones (su R16 queda sustituido, con motivo en
  `impl`).
- **`migracion-administracion`** (14, aprobada; dueña de identidad y
  administración): layout y guardas de Administración para la sección «Reglas».
- **Pantallas 7–9**: `Dialogo`, `Esqueleto`, `Vacio`, `Tabla`,
  `TarjetaViajeDestacado`, `estados.ts`, config de Playwright (reusos); esta
  feature reemplaza el panel provisional de 7, llena las acciones de 8 y define
  «En riesgo» que 7–9 muestran (chip + KPI + filtro). Mis viajes (10) no muestra
  el indicador.
- **`enlace-publico-seguimiento`** (19, dueña del `Interruptor`): la parte web
  de 18 con `Interruptor` va después de 19 (`Toast` y `Casilla` son de 13).
- **`mapa-en-vivo`** (20): activa los huecos H1–H3 (reglas con posiciones/ETA)
  y el «Ubicar» al mapa; **`pantalla-bitacora`** (24) y **`migracion-corte`**
  (17) reciben sin cambios.

## Revisión (cruzada API, 2026-12-16)

Aplicadas solo las correcciones técnicas asignadas a esta spec en
`progress/revision-cruzada-api.md` (§§2, 3, 5, 7); el negocio (§§4, 8) queda
como pregunta para el humano.

- **Dueños y dependencias**: capacidad y autorización de servicio → 11;
  `bitacora_eventos`, recibos y casos → 13; layout/guardas del admin → 14;
  detector y campana → 12; `Interruptor` → 19; `publicar_aviso_regla` (R9) → 23.
  Ninguna spec dice «la crea la primera que se implemente»; migraciones sin
  número fijo («migración de esta feature»).
- **SSE sin sesión en URL**: Bearer por `fetch` con streaming, 400 a
  credenciales en URL, revalidación al reconectar y cierre ante baja de rol
  (14 R12); eventos de invalidación mínima distribuidos entre réplicas por
  NOTIFY; campana migra solo planificaciones (mensajes mantienen sondeo).
- **Acciones**: clave de alcance estable (`viaje:`/`tramo:`/`geo:`) con unicidad
  parcial; `Idempotency-Key` (recibos de 13) en aprobar e `If-Match` con
  `version` en editar/descartar (409 a propuesta caducada); revalidación de
  condición, estado, papelera y versión al aprobar; `reasignar_monitorista` con
  tramos elegibles; un aviso por viaje sin mezclar clientes (prueba con dos
  clientes).
- **Comparadores por regla** (`>` retrasos/conteos, `<` cercanía) con pruebas
  debajo/igual/encima; **En riesgo limitado a 7–9** (10 pendiente).
- **Pregunta 6 retirada** (activación ya decidida en stack §6.2; §8 del informe):
  el motor apagado en convivencia queda como mecanismo decidido, no se pregunta.
- **Dejado al humano** (§§4, 8): conjunto inicial y umbrales (Q1), roles y
  admin (Q2), aviso en conversación (Q3, cita 23 R9), tipos nuevos (Q4),
  editar/descartar (Q5), En riesgo y matriz de visibilidad (Q6, cita 13 P2 y
  19 P3/P6).

## Huecos de API (van en `design.md`, ninguno se inventa en el cliente)

- **H1–H3:** `gps_silencio`, `detenido` y `cita_por_eta` necesitan posiciones,
  geocercas y ETA → a `mapa-en-vivo` (20); no implementadas aquí.
- **Conversación del viaje:** `avisar_cliente` ejecuta contra `mensajes-viaje`
  (23); hasta 23, ese tipo espera.
- **Ventana de entrega, carretera, distancia, desvío:** fuera de alcance por
  decisión del humano (product §9); ni siquiera como opción.

## Preguntas para el humano (con mi recomendación; §§4 y 8 del informe no se deciden aquí)

1. **¿El conjunto inicial es estas 4 reglas con estos umbrales?** —
   Recomiendo incluir `salida_tarde` (30 min), `retraso_acumulado` (45 min),
   `citas_empalmadas` (30 min) y `monitorista_saturado` (40), y diferir
   `gps_silencio`, `detenido` y `cita_por_eta` a 20.
2. **¿Solo monitoreo ve y decide, y solo `admin` edita reglas?** — Recomiendo
   sí (product §6; mismo reparto que notificaciones).
3. **¿«Avisar al cliente» aprobado publica el aviso en la conversación?** —
   Recomiendo sí (borrador editable + casilla de detalle, sin ETA/distancias;
   cita 23 R9 `publicar_aviso_regla`); 23 antes de probar ese tipo.
4. **¿El admin crea tipos de regla nuevos o solo edita umbral y activa?** —
   Recomiendo solo umbral y `activa`; un tipo nuevo es otra feature.
5. **¿Editar cambia parámetros y descartar cierra con motivo opcional?** —
   Recomiendo sí (así queda «aprueba, edita o descarta» en la API).
6. **¿«En riesgo» es alerta activa sin retraso, ganando «Con retraso»?** —
   Recomiendo sí (el retraso ocurrido manda sobre la predicción); indicador en
   7–9, 10 pendiente; matriz compartida con 13 P2 y 19 P3/P6.

## Decisiones (2026-12-16)

El humano aceptó todas las recomendaciones de `progress/preguntas-negocio.md`.
Las 6 preguntas de esta spec quedan convertidas en la sección «Decisiones» de
[[../specs/motor-reglas/requirements|requirements]] y los R ya no llevan marcas
de pregunta ni condiciones abiertas. `status: draft` y la casilla quedan tal
cual (aprueba el leader). Sin cambios de numeración (siguen R1–R26).

- **N43 (conjunto inicial)**: se incluyen `salida_tarde` (30 min),
  `retraso_acumulado` (45 min), `citas_empalmadas` (30 min) y
  `monitorista_saturado` (40); se difieren a 20 las 3 que piden GPS/ETA.
  El comparador por regla (`>`/`<`) ya estaba en design.
- **N6 (roles)**: solo monitoreo ve y decide; solo `admin` edita umbrales.
- **N7 (aviso)**: «Avisar al cliente» aprobado publica en la conversación del
  viaje vía 23 R9 `publicar_aviso_regla`, con evento y regla; sin ETAs,
  distancias ni ventanas.
- **N8 (tipos)**: el admin solo edita umbral y `activa`; un tipo nuevo es otra
  feature.
- **N44 (editar/descartar)**: editar cambia parámetros (sigue `pendiente`),
  descartar cierra con motivo opcional.
- **En riesgo (técnica aceptada)**: alerta activa sin retraso; «Con retraso»
  gana. El indicador vive en 7–9; Mis viajes (10) no lo muestra (sin
  proyección al cliente).
- **11 (fase y servicio)**: la fase se lee solo de `GET /api/v2/fase` (11 R20,
  `useFase()` compartida por `MarcoApp` y las pantallas que escriben); el SSE
  no publica la fase. Las rutas que escriben usan el extractor
  `EscrituraNativa` (tras la guarda, antes del cuerpo) y
  `db::fase::confirmar_escritura` dentro de la transacción (11 design §6).
  El job corre como `tracker_servicio`, sin `SET ROLE tracker_app`: toma el
  lado compartido del bloqueo de fase en cada pasada, relee la capacidad y
  escribe solo con funciones acotadas `SECURITY DEFINER` con `EXECUTE` para
  ese rol; el DML directo sin sesión da `42501`. Ajustado en R4, R17, R25,
  R26, design («Job», «SSE») y tasks (dependencia 11).
- **Dato pendiente (no bloquea)**: proveedor GPS (N39/N42: canal, costo y
  credenciales). Mientras tanto, `gps_silencio`, `detenido` y `cita_por_eta`
  quedan diferidas a 20 sin implementarlas.
