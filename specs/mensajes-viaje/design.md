---
feature: "mensajes-viaje"
status: approved        # draft | approved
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
  - Se reutiliza la capacidad de escritura nativa de `migracion-convivencia-lectura` (id 11, dueño). En `POST .../mensajes` y `POST .../avisos-operador` corre la capacidad genérica (`AppError::SoloLectura`); en las dos marcas de lectura corre `EscrituraDeNotificaciones` de la 12 (mismo código `solo_lectura`, mensaje de las marcas de la 12), verificado en su rama (`api/src/routes/escritura.rs`, `api/src/error.rs`) (enmienda técnica del leader, 2026-12-16). En estas rutas, primero corre el extractor `Usuario` (y guarda de rol en avisos al operador: `403 sin_permiso` para clientes) y enseguida se comprueba la capacidad de escritura nativa (`503 solo_lectura` cuando está apagada).
- **Método no permitido (R4, R5):** el 405 sale en JSON con `Allow` y `AppError::MetodoNoPermitido`, con los valores de R4 —`GET, POST` en mensajes (con `sin_head` de la 14 para `HEAD`), `POST` en avisos y marcas, `GET` en la campana— comprobados contra la 12 y la 14 ya fusionadas: ni `solo_get` ni el `method_not_allowed_fallback` de la 12 ponen esos valores en rutas POST o GET+POST, así que los pone esta feature con handler propio (enmienda técnica del leader, 2026-12-16).
- **Idempotencia ante pérdida de respuesta (R3, R6, R8):**
  - `POST .../mensajes` y `POST .../avisos-operador` usan `EnvioDeAlta` de la 14 (verificado en su rama, `api/src/routes/envio.rs`): solo `Idempotency-Key` UUID, sin `If-Match`, reutilizando el mecanismo de recibos de `migracion-escritura-monitoreo` (id 13, dueño) (enmienda técnica del leader, 2026-12-16). Repetir la misma clave y huella devuelve el resultado guardado sin duplicar filas ni eventos en `bitacora_eventos`; reutilizarla con otro cuerpo devuelve `409 conflicto`.
  - Marcar como leído (`marcar-leida`, `marcar-todas`) no lleva clave ni recibo, igual que las marcas de la 12 (enmienda técnica del leader, 2026-12-16). `marcar-todas` admite cuerpo vacío o `{}`; un campo de más es `400 datos_invalidos` (enmienda técnica del leader, 2026-12-16).
- **Bitácora de eventos (R3, R6, R9):**
  - La migración agrega las políticas `INSERT` de `bitacora_eventos` de esta feature, acotadas a sus acciones como en las demás migraciones: `mensaje_enviado` para monitoreo y roles cliente (la política de monitoreo de la 0007 no los admite ni incluye la acción) y `aviso_operador_whatsapp` solo para monitoreo. Los payloads llevan solo campos escalares: el evento de un mensaje **no lleva el texto** y el del aviso **no lleva teléfono, URL `wa.me` ni texto** (enmienda técnica del leader, 2026-12-16). Nunca se registra el teléfono del operador ni la URL `wa.me` en `bitacora_eventos` ni en recibos.
  - El evento de una regla lleva `actor_id` nulo y `regla_proponente` con valor. Esta feature crea su escritor y su política, solo para `tracker_servicio` (enmienda técnica del leader, 2026-12-16).
- **Normalización de teléfono y enlace `wa.me` (R6):**
  - Función pura en `api/src/domain/mensajes.rs`: el teléfono se obtiene por la cadena `viajes.unidad_id` → `unidades.operador_id` → `operadores.telefonos`; si no hay operador asignado o no tiene teléfono, se usa `unidades.telefonos` (enmienda técnica del leader, 2026-12-16); si tampoco hay, aplica el `400 datos_invalidos` de R6. Extrae dígitos (toma el primero si hay varios separados por coma/barra), exige 10–15 dígitos (si tiene 10 dígitos de México sin código de país, antepone `52` o conserva el prefijo internacional existente — documentado y probado en unit tests), normaliza `+52 1`, `521`, `044`, `045` y `01` a `52` más 10 dígitos si después quedan exactamente 10, y rechaza lo demás que empieza con 0 (enmienda técnica del leader, 2026-12-17: los datos heredados traen estos prefijos y ya no se marcan). Sin `+` solo reconoce números de México y los de 11 dígitos que empiezan con 1 (Estados Unidos y Canadá): cualquier otro largo puede ser una extensión pegada. Luego construye `https://wa.me/<digitos>?text=<percent_encode(mensaje)>`.
- **Punto de extensión para `motor-reglas` (R9):**
  - `api/src/casos/mensajes/publicar_aviso_regla.rs` recibe una transacción activa, inserta en `viaje_mensajes` con `origen = 'regla'` y `regla_proponente = Some(...)`, y registra el evento en `bitacora_eventos` con `actor_id` nulo y `regla_proponente` con valor, con el escritor y la política que crea esta feature solo para `tracker_servicio` (enmienda técnica del leader, 2026-12-16). Recibe del llamador la clave y el nombre visible de la regla, sin consultar la tabla `reglas` (la crea la 18): guarda la clave en `regla_proponente` y el nombre en `autor_nombre`, y se ejecuta con la conexión del pool sin `SET LOCAL ROLE` dentro de la transacción del llamador (enmienda técnica del leader, 2026-12-16). Cómo abre la transacción el motor es de la 18 (enmienda técnica del leader, 2026-12-16).
- **Web (`ConversacionViaje`, `DialogoAvisoOperador`, `CampanaMensajes`) (R10–R13):**
  - El área de texto es un componente propio de esta feature dentro de `ConversacionViaje`, sobre `web/src/lib/ui/shadcn/textarea.tsx` (vía `pnpm exec shadcn`, solo el registro oficial), **sin tocar `Campo.tsx`** (enmienda técnica del leader, 2026-12-16).
  - `web/src/lib/ui/ConversacionViaje.tsx`: compuesto reutilizado en `web/src/routes/_monitoreo/viajes.$viajeId.tsx` (feature 9, en la columna principal) y `web/src/routes/_cliente/mis-viajes.tsx` (feature 10, debajo de `ResumenMisViajes` y no en su slot `acciones`), usando `Tarjeta`, `Avatar`, `Boton`, `Aviso`, `Esqueleto`, `Vacio` y `Toast` (reusado de `migracion-escritura-monitoreo`, 13) (enmienda técnica del leader, 2026-12-16).
  - `web/src/routes/_monitoreo/viajes.$viajeId.tsx` agrega el botón y `Dialogo` (reusado de `pantalla-inicio`) para «Avisar al operador por WhatsApp».
  - `web/src/lib/ui/CampanaMensajes.tsx` montada para el grupo cliente pasando la prop `campana` de `MarcoApp` desde `web/src/lib/auth/marco.tsx` (sondeo 30 s en primer plano con TanStack Query; nunca SSE interno de monitoreo), y extensión del panel de `CampanaNotificaciones.tsx` de `migracion-notificaciones` (12) con la sección «Mensajes» para monitoreo (enmienda técnica del leader, 2026-12-16).
- **Pruebas:**
  - Rust (`api/tests/mensajes_viaje.rs`): `cliente_lector` y `cliente_editor` leen y escriben solo en sus clientes (404 en viaje ajeno, RLS sin filtro también en `viaje_mensaje_lecturas` con viaje ajeno/papelera/cliente desasignado); imposibilidad de UPDATE/DELETE en `viaje_mensajes`; `403` para cliente en `POST .../avisos-operador` y `405` en otros métodos; validación de `tramo_id` del viaje; idempotencia ante timeout tras commit (`Idempotency-Key`, 409 con otra huella); generación de `wa.me` y registro en `bitacora_eventos` sin teléfono; campana de no leídos por «otra parte»; `503 solo_lectura` en convivencia; `publicar_aviso_regla`.
  - Web (`ConversacionViaje.test.tsx`, `CampanaMensajes.test.tsx` y `web/e2e/mensajes-viaje.spec.ts`): envío de mensaje, escape de HTML, flujo `wa.me` con mock de `window.open`, campana cliente solo mensajes, estados vacío/cargando/error y Playwright + axe.

## Huecos de API detectados

- `migracion-lectura-viajes` no incluye mensajes ni avisos al operador; esta feature agrega las rutas `/api/v2/viajes/{id}/mensajes`, `/api/v2/viajes/{id}/avisos-operador` y `/api/v2/notificaciones/mensajes*`.
- El envío en tiempo real por SSE llega en `motor-reglas` (18); hasta entonces la campana usa sondeo cada 30 s como `migracion-notificaciones`.

## Archivos afectados

- **domain / application / db / routes (API):** `api/src/domain/mensajes.rs`, `api/src/casos/mensajes/{listar_mensajes,enviar_mensaje,publicar_aviso_regla,avisar_operador,notificaciones_mensajes}.rs`, `api/src/db/mensajes.rs`, `api/src/db/eventos.rs` (solo el escritor con regla adicional; `registrar` no cambia), `api/src/domain/mod.rs`, `api/src/db/mod.rs`, `api/src/casos/mod.rs`, `api/src/routes/{mensajes,mod,openapi}.rs` (enmienda técnica del leader, 2026-12-16).
- **migraciones y pruebas API:** migración `0018_mensajes_viaje.sql` (reserva fija en `progress/orden-api.md`) en `db/migrations/`, `db/migrations/README.md`, `api/tests/mensajes_viaje.rs`. (enmienda técnica del leader, 2026-12-16).
- **contrato:** `web/src/lib/api/{openapi.json,tipos.ts}`.
- **web:** `web/src/lib/ui/{ConversacionViaje,DialogoAvisoOperador,CampanaMensajes}.tsx`, `web/src/lib/ui/shadcn/textarea.tsx`, `web/src/lib/auth/marco.tsx`, `web/src/routes/_cliente/mis-viajes.tsx`, `web/src/routes/_monitoreo/viajes.$viajeId.tsx`, pruebas Vitest y `web/e2e/mensajes-viaje.spec.ts`. `Campo.tsx` no se toca (enmienda técnica del leader, 2026-12-16).

## Alternativas descartadas

- **Usar WhatsApp Business API o envío automático desde el servidor:** descartado por costo, complejidad y decisión explícita del humano del 2026-12-15 (`docs/product.md` §9).
- **Permitir que `cliente_lector` sea solo lectura también en mensajes:** descartado por decisión del humano del 2026-12-15 (`feature_list.json` id 23, `docs/product.md` §6).
- **Mezclar las notificaciones de planificación con la campana del cliente:** descartado porque las planificaciones son internas de monitoreo (`feature_list.json` id 23).
