---
feature: "mensajes-viaje"
status: draft        # draft | approved
tags: [harness, spec]
---

# Diseño — [[mensajes-viaje]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Sigue el mecanismo de fase de [[../migracion-convivencia-lectura/requirements|migracion-convivencia-lectura]] (id 11, dueño),
> las tablas nativas, recibos y `bitacora_eventos` de [[../migracion-escritura-monitoreo/design|migracion-escritura-monitoreo]] (id 13, dueño),
> la campana de [[../migracion-notificaciones/design|migracion-notificaciones]] (id 12)
> y el reparto de `progress/orden-api.md` y `progress/pantallas-componentes.md`.

## Decisiones técnicas

- **Tablas nativas y RLS (migración de esta feature) (R2–R8):**
  - Siguiendo `migracion-escritura-monitoreo/design.md` §5, `viaje_mensajes`, `viaje_mensaje_lecturas` y `viaje_avisos_operador` no tienen FK física hacia tablas recargables del importador; la existencia y visibilidad de `viaje_id` (y de `tramo_id` en R6) se valida dentro de la transacción de usuario.
  - `viaje_mensajes` guarda `cliente_id` desnormalizado para que la política RLS (`SELECT`, `INSERT` para `tracker_app`) verifique `tracker_es_monitoreo()` o pertenencia del `cliente_id` a `usuario_clientes` activos y coherencia con el viaje padre, restringiendo `origen = 'cliente'` en `WITH CHECK` para roles cliente. Sin `GRANT UPDATE` ni `GRANT DELETE` para `tracker_app`.
  - `viaje_avisos_operador` tiene RLS exclusiva para `tracker_es_monitoreo()` (`SELECT` e `INSERT`), impidiendo que cualquier rol cliente lea teléfonos o avisos incluso si faltara el filtro de la consulta.
  - `viaje_mensaje_lecturas` (`(usuario_id, viaje_id)`) tiene RLS que exige **ambas condiciones**: `usuario_id = tracker_usuario_actual()` **y** que `viaje_id` sea un viaje visible para el usuario (monitoreo o cliente activo de `usuario_clientes` fuera de la papelera).
- **Mecanismo de fase: convivencia vs. corte (R3, R6, R8):**
  - Se reutiliza la capacidad de escritura nativa y `AppError::SoloLectura` de `migracion-convivencia-lectura` (id 11, dueño). En `POST .../mensajes`, `POST .../avisos-operador` y `POST .../marcar-*`, primero corre el extractor `Usuario` (y guarda de rol en avisos al operador: `403 sin_permiso` para clientes) y enseguida se comprueba la capacidad de escritura nativa (`503 solo_lectura` cuando está apagada).
- **Idempotencia ante pérdida de respuesta (R3, R6):**
  - `POST .../mensajes` y `POST .../avisos-operador` exigen cabecera `Idempotency-Key` UUID reutilizando el mecanismo de recibos de `migracion-escritura-monitoreo` (id 13, dueño). Repetir la misma clave y huella devuelve el resultado guardado sin duplicar filas ni eventos en `bitacora_eventos`; reutilizarla con otro cuerpo devuelve `409 conflicto`.
- **Bitácora de eventos (R3, R6, R9):**
  - Extiende las acciones admitidas en `bitacora_eventos` (13) con `mensaje_enviado` y `aviso_operador_whatsapp`. Nunca se registra el teléfono del operador ni la URL `wa.me` en `bitacora_eventos` ni en recibos.
- **Normalización de teléfono y enlace `wa.me` (R6):**
  - Función pura en `api/src/domain/mensajes.rs`: extrae dígitos de `operadores.telefonos` (o `unidades.telefonos` como respaldo; toma el primer número si hay varios separados por coma/barra), exige 10–15 dígitos (si tiene 10 dígitos de México sin código de país, antepone `52` o conserva el prefijo internacional existente — documentado y probado en unit tests) y construye `https://wa.me/<digitos>?text=<percent_encode(mensaje)>`.
- **Punto de extensión para `motor-reglas` (R9):**
  - `api/src/casos/mensajes/publicar_aviso_regla.rs` recibe una transacción activa, inserta en `viaje_mensajes` con `origen = 'regla'` y `regla_proponente = Some(...)`, y registra el evento en `bitacora_eventos`.
- **Web (`ConversacionViaje`, `DialogoAvisoOperador`, `CampanaMensajes`) (R10–R13):**
  - `web/src/lib/ui/shadcn/textarea.tsx` y soporte `textarea` en `web/src/lib/ui/Campo.tsx` (reusando lo que deje `migracion-escritura-monitoreo`, 13).
  - `web/src/lib/ui/ConversacionViaje.tsx`: compuesto reutilizado en `web/src/routes/_monitoreo/viajes.$viajeId.tsx` (feature 9) y `web/src/routes/_cliente/mis-viajes.tsx` (feature 10), usando `Tarjeta`, `Avatar`, `Campo`, `Boton`, `Aviso`, `Esqueleto`, `Vacio` y `Toast` (reusado de `migracion-escritura-monitoreo`, 13).
  - `web/src/routes/_monitoreo/viajes.$viajeId.tsx` agrega el botón y `Dialogo` (reusado de `pantalla-inicio`) para «Avisar al operador por WhatsApp».
  - `web/src/lib/notificaciones/CampanaMensajes.tsx` en `_cliente.tsx` (sondeo 30 s en primer plano con TanStack Query; nunca SSE interno de monitoreo) y extensión del panel de campana de `migracion-notificaciones` (12) en `_monitoreo.tsx`.
- **Pruebas:**
  - Rust (`api/tests/mensajes_viaje.rs`): `cliente_lector` y `cliente_editor` leen y escriben solo en sus clientes (404 en viaje ajeno, RLS sin filtro también en `viaje_mensaje_lecturas` con viaje ajeno/papelera/cliente desasignado); imposibilidad de UPDATE/DELETE en `viaje_mensajes`; `403` para cliente en `POST .../avisos-operador` y `405` en otros métodos; validación de `tramo_id` del viaje; idempotencia ante timeout tras commit (`Idempotency-Key`, 409 con otra huella); generación de `wa.me` y registro en `bitacora_eventos` sin teléfono; campana de no leídos por «otra parte»; `503 solo_lectura` en convivencia; `publicar_aviso_regla`.
  - Web (`ConversacionViaje.test.tsx`, `CampanaMensajes.test.tsx` y `web/e2e/mensajes-viaje.spec.ts`): envío de mensaje, escape de HTML, flujo `wa.me` con mock de `window.open`, campana cliente solo mensajes, estados vacío/cargando/error y Playwright + axe.

## Huecos de API detectados

- `migracion-lectura-viajes` no incluye mensajes ni avisos al operador; esta feature agrega las rutas `/api/v2/viajes/{id}/mensajes`, `/api/v2/viajes/{id}/avisos-operador` y `/api/v2/notificaciones/mensajes*`.
- El envío en tiempo real por SSE llega en `motor-reglas` (18); hasta entonces la campana usa sondeo cada 30 s como `migracion-notificaciones`.

## Archivos afectados

- **domain / application / db / routes (API):** `api/src/domain/mensajes.rs`, `api/src/casos/mensajes/{listar_mensajes,enviar_mensaje,publicar_aviso_regla,avisar_operador,notificaciones_mensajes}.rs`, `api/src/db/mensajes.rs`, `api/src/routes/{mensajes,mod,openapi}.rs`.
- **migraciones y pruebas API:** migración de esta feature en `db/migrations/`, `db/migrations/README.md`, `api/tests/mensajes_viaje.rs`.
- **contrato:** `web/src/lib/api/{openapi.json,tipos.ts}`.
- **web:** `web/src/lib/ui/{Campo,ConversacionViaje}.tsx`, `web/src/lib/notificaciones/CampanaMensajes.tsx`, `web/src/routes/_cliente.tsx`, `web/src/routes/_cliente/mis-viajes.tsx`, `web/src/routes/_monitoreo.tsx`, `web/src/routes/_monitoreo/viajes.$viajeId.tsx`, pruebas Vitest y `web/e2e/mensajes-viaje.spec.ts`.

## Alternativas descartadas

- **Usar WhatsApp Business API o envío automático desde el servidor:** descartado por costo, complejidad y decisión explícita del humano del 2026-12-15 (`docs/product.md` §9).
- **Permitir que `cliente_lector` sea solo lectura también en mensajes:** descartado por decisión del humano del 2026-12-15 (`feature_list.json` id 23, `docs/product.md` §6).
- **Mezclar las notificaciones de planificación con la campana del cliente:** descartado porque las planificaciones son internas de monitoreo (`feature_list.json` id 23).
