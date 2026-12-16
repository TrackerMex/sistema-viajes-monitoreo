---
feature: "migracion-notificaciones"
role: spec_author
status: draft
---

# Resumen de spec — `migracion-notificaciones`

- **Requisitos escritos:** 15 (`R1`–`R15`) en `specs/migracion-notificaciones/requirements.md` (`status: draft`, casilla de aprobación sin marcar).
- **Archivos generados:**
  - `specs/migracion-notificaciones/requirements.md`
  - `specs/migracion-notificaciones/design.md`
  - `specs/migracion-notificaciones/tasks.md`
  - `specs/migracion-notificaciones/traceability.md`
- **Validaciones:**
  - `bash scripts/format --check specs/migracion-notificaciones` → OK
  - `bash scripts/validate-feature-gates migracion-notificaciones spec_ready` → falla solo por falta de aprobación humana (`status: draft` y casilla sin marcar).

## Preguntas para el humano

1. **¿Quién recibe las notificaciones de «planificación registrada»?** (`R4`, `R9`, `R12`)
   - **Recomendación:** habilitarlas para todo monitoreo (`admin` y `monitorista`, guarda `UsuarioMonitoreo`), con estado de lectura independiente por usuario en `notificacion_lecturas`.
2. **¿Por qué canales se avisa y qué tan intrusivo es el aviso?** (`R12`, `R13`, `R15`)
   - **Recomendación:** campana con badge y panel desplegable + sondeo cada 30 s + toast discreto al llegar viajes nuevos + avisos de escritorio opcionales (opt-in), sin el modal emergente bloqueante del PHP.
3. **¿Qué ve el cliente (`cliente_editor` y `cliente_lector`)?** (`R9`, `R12`)
   - **Recomendación:** nada (sin campana en su interfaz y `403 sin_permiso` en la API).
4. **¿A dónde lleva el clic en una notificación mientras `pantalla-despacho` no está implementada?** (`R14`)
   - **Recomendación:** marcar como leída y navegar a `/despacho?cliente_id=<id>&desde=<fecha>&hasta=<fecha>`.

## Revisión (cruzada API, 2026-12-16)

Enmiendas técnicas de `progress/revision-cruzada-api.md` (§§2, 3, 5, 7) sobre
la spec aprobada; `status: approved` y la casilla quedan como están (el leader
las vuelve a aprobar). No se renumeró ni borró ningún R-id. El negocio (§§4, 8)
queda como pregunta para el humano.

- **Guarda acotada a planificaciones (R10, lo más importante)**: el 403 de roles
  cliente vale solo para `/api/v2/notificaciones/planificaciones` y sus marcas;
  la familia `/api/v2/notificaciones/mensajes` de `mensajes-viaje` (23) funciona
  con los cuatro roles (23 define su autorización).
- **Capacidad y `SoloLectura`: dueña 11** (`progress/orden-api.md`; R9, design
  §1, `main.rs`, `error.rs`): esta feature la reutiliza y es su dependencia;
  tarea con comprobación de capacidad en cada pasada y referencia verificada
  tras la carga final.
- **Migración sin número fijo** («migración de esta feature»; design §5 y
  Archivos afectados).
- **Detector**: inicializa o conserva la referencia, operaciones internas
  acotadas bajo la autorización de servicio de la 11 (R1, R11, design §2/§5).
- **Campana**: con la pestaña oculta el sondeo solo sigue con permiso de avisos
  concedido; al migrar a SSE (18, dueña) se quita el sondeo (R16, design §7,
  Alternativas).
- **Dejado al humano**: preguntas 1–4 tal como están (destinatarios, canales,
  qué ve el cliente, destino del clic); la composición de la campana con
  mensajes la coordina 23.

## Revisión 1

- **Requisitos actualizados:** 16 (`R1`–`R16`).
- **Qué cambió:**
  1. **Convivencia y corte (`R9`, `R4`, `R14`, `R15`, `design.md` §1):** se definió la bandera `TRACKER_SOLO_LECTURA` en `Config` (por defecto `false`; `true` en `migracion-convivencia-lectura` hasta `migracion-corte`). Antes del corte, no corre la tarea de detección, `GET` solo lee lo importado (devolviendo `solo_lectura: true`), los `POST .../marcar-*` responden `503 solo_lectura` sin tocar `notificacion_lecturas`, y la web muestra el aviso de solo lectura deshabilitando el marcado. Después del corte (`TRACKER_SOLO_LECTURA=false`), se habilitan la detección periódica y las marcas de lectura.
  2. **Sin efectos secundarios en `GET` (`R1`–`R3`, `R12`, `design.md` §2):** se sacó la detección de `GET /api/v2/notificaciones/planificaciones` (que ahora es una lectura pura) y se movió a una tarea periódica en Tokio cada 30 s (activa solo cuando `!solo_lectura`), serializada con `pg_try_advisory_xact_lock` y tolerante a fallos con `tracing::warn!`.
- **Preguntas para el humano actualizadas:**
  1. **¿Quién recibe las notificaciones de «planificación registrada»?** (`R4`, `R10`, `R13`) — Recomendación: todo monitoreo (`admin` y `monitorista`, guarda `UsuarioMonitoreo`).
  2. **¿Por qué canales se avisa y qué tan intrusivo es el aviso?** (`R13`, `R14`, `R16`) — Recomendación: campana con badge y panel desplegable + sondeo cada 30 s + toast discreto + avisos de escritorio opcionales (opt-in), sin modal emergente bloqueante.
  3. **¿Qué ve el cliente (`cliente_editor` y `cliente_lector`)?** (`R10`, `R13`) — Recomendación: nada (sin campana en su interfaz y `403 sin_permiso` en la API).
  4. **¿A dónde lleva el clic en una notificación mientras `pantalla-despacho` no está implementada?** (`R15`) — Recomendación: navegar a `/despacho?cliente_id=<id>&desde=<fecha>&hasta=<fecha>` (marcando como leída solo si `!solo_lectura`).
