# Resumen de spec — `mensajes-viaje`

- **Requisitos escritos:** 13 (`R1`–`R13`) en `specs/mensajes-viaje/requirements.md` (`status: draft`, casilla de aprobación humana sin marcar).

## Dependencias con otras features

- **`migracion-auth-roles` (`done`):** extractor `Usuario`, RLS y aislamiento por `usuario_clientes`.
- **`migracion-lectura-viajes` (`in_progress`):** visibilidad de viajes, `AppError`, `Cache-Control: no-store`, OpenAPI y `web/src/lib/api/cliente.ts`.
- **`migracion-notificaciones` (`spec_ready`):** mecanismo de fase (`solo_lectura`, `migracion-notificaciones/design.md` §1) y campana de monitoreo con sondeo cada 30 s.
- **`migracion-escritura-monitoreo` (13, `draft`):** `bitacora_eventos` y patrón de tablas nativas sin FK hacia tablas recargables.
- **`pantalla-inicio` (7):** `Esqueleto`, `Vacio`, `Dialogo`, `fechas.ts`, Playwright + axe.
- **`pantalla-detalle-viaje` (9) y `pantalla-mis-viajes` (10):** alojan `ConversacionViaje` (y el diálogo de aviso al operador en el detalle de monitoreo).
- **`enlace-publico-seguimiento` (19):** `Toast` de Base UI.
- **Punto de extensión para `motor-reglas` (18):** caso interno `publicar_aviso_regla` (`origen = 'regla'`, `regla_proponente`) y futura invalidación por SSE.

## Huecos de API detectados (documentados en `design.md`)

- `migracion-lectura-viajes` no incluye mensajes ni avisos al operador; esta feature agrega `/api/v2/viajes/{id}/mensajes`, `/api/v2/viajes/{id}/avisos-operador` y `/api/v2/notificaciones/mensajes*`.
- SSE llega en `motor-reglas` (18); hasta entonces la campana usa sondeo de 30 s.

## Preguntas para el humano (con recomendación)

1. **Fase de activación: convivencia vs. `migracion-corte` (`R3`, `R6`, `R8`):** ¿sujetamos las escrituras de `mensajes-viaje` a la capacidad de escritura nativa de `migracion-notificaciones/design.md` §1 (`503 solo_lectura` en convivencia, activo tras el corte) o prefieres habilitarlas desde la convivencia? **Recomendación:** usar la misma capacidad de escritura nativa (activo tras `migracion-corte`).
2. **Respaldo de teléfono del operador en `unidades.telefonos` (`R6`):** si `operadores.telefonos` está vacío o no hay `operador_id`, ¿usamos `unidades.telefonos` como respaldo para `wa.me`? **Recomendación:** sí, `operadores.telefonos` primero y `unidades.telefonos` como respaldo.
3. **Campana en monitoreo (`R12`):** ¿integramos los avisos de mensajes de clientes en el mismo panel de campana de `migracion-notificaciones` («Planificaciones» y «Mensajes») o en una segunda campana? **Recomendación:** integrarlos en el mismo panel.

## Revisión 1

- **Ruta del detalle (`R10`, `R11`, `design.md`):** se actualizó `/viajes/$folio` y `viajes.$folio.tsx` a `/viajes/$viajeId` y `viajes.$viajeId.tsx`.
- **Pregunta 1 (`requirements.md`):** se dejó como confirmación del criterio ya fijado en `12`, `13`, `14` y `19` (escrituras apagadas hasta `migracion-corte` con la capacidad común), sin ofrecer alternativa en convivencia.
- **Dueño de `Toast` (`R10`, `design.md`):** se actualizó la referencia de reutilización a `migracion-escritura-monitoreo` (13).

## Revisión (cruzada API)

- **Dueños y dependencias (`progress/orden-api.md`):** capacidad de escritura nativa y `AppError::SoloLectura` asignados a `migracion-convivencia-lectura` (11); recibos `Idempotency-Key` y `bitacora_eventos` a `migracion-escritura-monitoreo` (13); `Campana` de monitoreo a `migracion-notificaciones` (12); sin número fijo de migración («migración de esta feature»).
- **RLS de `viaje_mensaje_lecturas` (`R8`, `design.md`):** exige propiedad por `usuario_id` **y** viaje visible del cliente activo (probado también con viaje ajeno, papelera y cliente desasignado sin filtro explícito).
- **Idempotencia (`R3`, `R6`, `design.md`):** `Idempotency-Key` UUID con recibos de la 13 para evitar duplicar mensajes, avisos al operador o eventos ante pérdida de respuesta (`409` si cambia el contenido).
- **Ruta `avisos-operador` (`R5`, `R6`):** se retira `GET .../avisos-operador` dejando solo `POST` (`403` cliente, `405` otros métodos), validación de `tramo_id` perteneciente al viaje y exclusión explícita de teléfono/URL `wa.me` en `bitacora_eventos`.
- **Campana y SSE (`R7`, `R12`):** autorización propia de `/notificaciones/mensajes*` para los 4 roles, y sondeo de 30 s mantenido hasta SSE autorizado (nunca SSE interno a clientes).
- **Esperando al humano:** preguntas 1 (confirmación de fase unificada), 2 (respaldo de teléfono en `unidades.telefonos`) y 3 (composición de campana en monitoreo, enlazada con 12 y 18).

## Decisiones (2026-12-16)

- **N38, Técnica y fase unificada (`R3`, `R6`, `R8`, `R12`):** escrituras sujetas a la capacidad de escritura nativa de la 11, respaldo de teléfono en `unidades.telefonos` cuando falte `operadores.telefonos`, e integración de avisos de mensajes en el mismo panel de campana de monitoreo («Planificaciones» y «Mensajes»). Se eliminaron las marcas `(pregunta N)`.
