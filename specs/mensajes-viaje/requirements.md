---
feature: "mensajes-viaje"
status: approved        # draft | approved
tags: [harness, spec]
---

# Requisitos — [[mensajes-viaje]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§4 T6, §5, §6 y §9),
> los tokens, estados y accesibilidad de [[../../docs/visual-direction|visual-direction]] (§3–§9),
> las reglas de [[../../docs/security|security]], la capacidad de escritura nativa de
> [[../migracion-convivencia-lectura/requirements|migracion-convivencia-lectura]] (id 11, dueña de la fase),
> los recibos de idempotencia y `bitacora_eventos` de
> [[../migracion-escritura-monitoreo/requirements|migracion-escritura-monitoreo]] (id 13, dueño),
> la campana de [[../migracion-notificaciones/requirements|migracion-notificaciones]] (id 12)
> y el reparto de `progress/orden-api.md` y `progress/pantallas-componentes.md`.

Esta feature implementa: (1) la conversación por viaje entre monitoreo (`admin`,
`monitorista`) y el cliente (`cliente_editor`, `cliente_lector`), con aviso en la
campana para la otra parte y punto de extensión para `motor-reglas` (id 18); y
(2) el aviso al operador por WhatsApp mediante enlace `wa.me` desde monitoreo,
sin API de WhatsApp Business ni SMS. Los mensajes y avisos son inmutables y
quedan registrados en `bitacora_eventos`.

## Términos

- **Conversación del viaje:** hilo único de mensajes (`viaje_mensajes`) asociados a un viaje visible.
- **Otra parte:** para monitoreo (`admin`, `monitorista`), los mensajes con `origen = 'cliente'`; para un usuario cliente (`cliente_editor`, `cliente_lector`), los mensajes con `origen IN ('monitoreo', 'regla')`.
- **Aviso al operador:** registro en `viaje_avisos_operador` y `bitacora_eventos` que genera un enlace `https://wa.me/<telefono>?text=<mensaje>` para que el monitorista abra WhatsApp manualmente.

## Requisitos funcionales

### Conversación por viaje: lectura y escritura (API)

- **R1**: WHEN llega una petición a cualquier ruta de `mensajes-viaje` THE SYSTEM SHALL validar la sesión con el extractor `Usuario` (`migracion-auth-roles`), devolviendo `401 sin_sesion`, `403 sin_acceso` o `403 doble_factor_requerido` según corresponda, y responder con `Cache-Control: no-store`.
- **R2**: WHEN un usuario (`admin`, `monitorista`, `cliente_editor` o `cliente_lector`) pide `GET /api/v2/viajes/{id}/mensajes` THE SYSTEM SHALL:
  - verificar que el viaje es visible y, para roles cliente, pertenece a uno de sus clientes (con filtro explícito y RLS en `viaje_mensajes`), respondiendo `404 no_encontrado` si no existe, está en la papelera o es de otro cliente;
  - aceptar `limite` (1 a 100, 50 por omisión) y `antes_de` (id de un mensaje de ese viaje), y devolver los `limite` mensajes **más recientes**, o los más recientes anteriores a `antes_de`; un `antes_de` de otro viaje o inexistente responde 400 (enmienda técnica del leader tras la revisión cruzada, 2026-12-16);
  - devolver `200` con `{ "mensajes": [...], "total", "hay_anteriores", "limite" }` ordenados cronológicamente dentro de la respuesta (`created_at ASC, id ASC`), incluyendo `id`, `viaje_id`, `autor_nombre`, `origen` (`monitoreo` | `cliente` | `regla`), `cuerpo`, `regla_proponente` y `created_at` en `America/Mexico_City`, sin exponer teléfonos ni datos personales del operador.
- **R3**: WHEN un usuario (`admin`, `monitorista`, `cliente_editor` o `cliente_lector`) envía `POST /api/v2/viajes/{id}/mensajes` con cabecera `Idempotency-Key` (UUID, recibos de `migracion-escritura-monitoreo`, id 13) mediante `EnvioDeAlta` de [[../migracion-administracion/requirements|la 14]] (verificado en su rama, `api/src/routes/envio.rs`) (enmienda técnica del leader, 2026-12-16) y cuerpo `{ "cuerpo" }` THE SYSTEM SHALL:
  - comprobar la capacidad de escritura nativa (`migracion-convivencia-lectura`, id 11) y devolver `503 solo_lectura` si está apagada;
  - validar que el viaje es visible y pertenece a los clientes del usuario si es rol cliente (`404 no_encontrado` en caso contrario);
  - validar que `cuerpo` tiene de 1 a 2 000 caracteres sin contar espacios de los lados (`400 datos_invalidos` si falla);
  - aplicar idempotencia por `(actor, Idempotency-Key)`: si la misma petición confirmada se repite tras pérdida de respuesta, devolver `201` con el mensaje ya guardado sin duplicar el mensaje ni el evento; si se reutiliza la clave con otro cuerpo o ruta, devolver `409 conflicto`;
  - insertar el mensaje en `viaje_mensajes` (asignando `origen = 'cliente'` para `cliente_editor`/`cliente_lector` y `origen = 'monitoreo'` para `admin`/`monitorista`) y registrar en la misma transacción un evento en `bitacora_eventos` (`accion: 'mensaje_enviado'`, con `despues` de campos escalares como el `origen` y **sin el texto del mensaje** (enmienda técnica del leader, 2026-12-16)), devolviendo `201`.
- **R4**: WHEN un usuario intenta editar o borrar un mensaje en `viaje_mensajes` (por API o bajo `tracker_app` en PostgreSQL) THE SYSTEM SHALL impedirlo (`405` en API, en JSON con `Allow` y `AppError::MetodoNoPermitido`, con estos valores —enmienda técnica del leader, 2026-12-16—: `Allow: GET, POST` en `/viajes/{id}/mensajes` con `HEAD` rechazado por el patrón `sin_head` de la 14; `Allow: POST` en `/avisos-operador` y en las dos marcas; `Allow: GET` en `/notificaciones/mensajes`; sin rutas `PUT`/`PATCH`/`DELETE` y sin permisos `UPDATE`/`DELETE` en PostgreSQL ni para `admin`).

### Aviso al operador por WhatsApp (`wa.me`)

- **R5**: WHEN un usuario cliente (`cliente_editor` o `cliente_lector`) llama a `POST /api/v2/viajes/{id}/avisos-operador` THE SYSTEM SHALL responder `403 sin_permiso` sin consultar ni exponer el teléfono del operador; y WHEN llega cualquier método distinto de `POST` a `/api/v2/viajes/{id}/avisos-operador` THE SYSTEM SHALL responder `405` en JSON con `Allow: POST` (el patrón de R4) (enmienda técnica del leader, 2026-12-16).
- **R6**: WHEN monitoreo (`admin` o `monitorista`) envía `POST /api/v2/viajes/{id}/avisos-operador` con cabecera `Idempotency-Key` (UUID, recibos de la 13) mediante `EnvioDeAlta` de la 14 (enmienda técnica del leader, 2026-12-16) y cuerpo `{ "mensaje", "tramo_id"? }` THE SYSTEM SHALL:
  - comprobar la capacidad de escritura nativa (`migracion-convivencia-lectura`, id 11) (`503 solo_lectura` si está apagada);
  - verificar que el viaje existe y es visible (`404 no_encontrado` si no) y que, si viene `tramo_id`, pertenece a ese viaje visible (`404 no_encontrado` si no);
  - validar `mensaje` (1 a 1 000 caracteres sin contar espacios de los lados, `400 datos_invalidos` si falla);
  - aplicar idempotencia por `(actor, Idempotency-Key)` para no duplicar `viaje_avisos_operador` ni `bitacora_eventos` ante reintentos (`409 conflicto` si cambia el contenido);
  - obtener el teléfono del operador por la cadena `viajes.unidad_id` → `unidades.operador_id` → `operadores.telefonos`; si no hay operador asignado o no tiene teléfono, usar `unidades.telefonos` como respaldo (enmienda técnica del leader, 2026-12-16), y devolver `400 datos_invalidos` si no hay un número válido de 10 a 15 dígitos (lo que este requisito ya dice para un viaje sin teléfono disponible);
  - normalizar los formatos viejos de México (`+52 1`, `521`, `044`, `045` y `01`) a `52` más 10 dígitos, siempre que después del prefijo queden exactamente 10; cualquier otro número que empiece con 0 responde `400 datos_invalidos`. Una extensión pegada solo con dígitos (`477 123 4567 12`) también: no se adivina. Un número de 11 dígitos que empieza con 1 solo se toma como de Estados Unidos o Canadá si lleva `+`; sin él responde `400 datos_invalidos`, porque `1 477 123 4567` o `Cel 1: 477…` abriría el chat de otra persona (enmienda del leader, 2026-12-17) (enmienda técnica del leader, 2026-12-17: los datos heredados traen estos prefijos y ya no se marcan);
  - en la misma transacción, guardar en `viaje_avisos_operador` (actor, fecha/hora del servidor, operador, teléfono, mensaje) y en `bitacora_eventos` (`accion: 'aviso_operador_whatsapp'`, **sin registrar el teléfono, la URL `wa.me` ni el texto del aviso en la bitácora** (enmienda técnica del leader, 2026-12-16)), y responder `201` con `{ "aviso": ..., "wa_me_url": "https://wa.me/<digitos>?text=<mensaje_codificado>" }` sin enviar ningún mensaje por API externa ni SMS.

### Campana de avisos y punto de extensión para `motor-reglas`

- **R7**: WHEN un usuario pide `GET /api/v2/notificaciones/mensajes` (con autorización propia para los cuatro roles, independiente de `/api/v2/notificaciones/planificaciones*` de la 12) THE SYSTEM SHALL devolver `200` con `{ "conversaciones": [...], "no_leidos", "solo_lectura" }`: los viajes visibles del usuario (filtrados por `usuario_clientes` y RLS para roles cliente) que tienen mensajes de la **otra parte** posteriores a su `viaje_mensaje_lecturas.ultimo_mensaje_id`, ordenados por último mensaje descendente. Cada conversación trae `viaje_id`, `folio`, `cliente` (nombre del cliente), `ultimo_mensaje` (`id`, `autor_nombre`, `origen`, `cuerpo`, `created_at`) y `no_leidos` de ese viaje. `solo_lectura` lo deriva el servidor de la fase en la misma transacción (con la capacidad apagada o la fase ilegible vale `true`), como en la 12 (enmienda técnica del leader, 2026-12-16). Las notificaciones de planificación de `migracion-notificaciones` (12) siguen siendo exclusivas de monitoreo (`403` para clientes).
- **R8**: WHEN un usuario envía `POST /api/v2/notificaciones/mensajes/marcar-leida` (`{ "viaje_id", "hasta" }`) o `marcar-todas` (`{ "hasta" }`) THE SYSTEM SHALL comprobar la capacidad de escritura nativa con `EscrituraDeNotificaciones` de [[../migracion-notificaciones/requirements|la 12]] (mismo código `solo_lectura`, con el mensaje de las marcas de la 12: «La aplicación está en modo solo lectura durante la convivencia. Las marcas de lectura se habilitarán tras el corte.»), sin clave de idempotencia ni recibo, igual que las marcas de la 12 (`503 solo_lectura` si está apagada); un campo de más, o `hasta` ausente o menor que 1, es `400 datos_invalidos`, validar que `viaje_id` es un viaje visible del usuario (`404 no_encontrado` si no) y actualizar únicamente su propio registro en `viaje_mensaje_lecturas`, reforzado por RLS que exige **ambas condiciones**: `usuario_id = tracker_usuario_actual()` **y** viaje visible del cliente activo (para roles cliente) o `tracker_es_monitoreo()` (enmienda técnica del leader, 2026-12-16: `EscrituraDeNotificaciones`, sin clave ni recibo). `hasta` es el `id` del mensaje más nuevo que la persona tenía en pantalla: la marca llega hasta el último mensaje de cada viaje que no lo pase, nunca retrocede y nunca alcanza uno posterior, que sigue sin leer (enmienda técnica del leader tras la revisión independiente, 2026-12-17: un mensaje llegado entre dos sondeos se marcaba sin haberse visto).
- **R9**: WHILE `motor-reglas` (id 18) aprueba una acción «Avisar al cliente» THE SYSTEM SHALL disponer del caso de uso interno `publicar_aviso_regla` que inserta el mensaje en `viaje_mensajes` con `origen = 'regla'` y `regla_proponente`, registra el evento en `bitacora_eventos` —con `actor_id` nulo y `regla_proponente` con valor; esta feature crea su escritor y su política, solo para `tracker_servicio` (enmienda técnica del leader, 2026-12-16)— y genera aviso en la campana del cliente. Recibe del llamador la clave de la regla y su nombre visible, sin consultar la tabla `reglas` (la crea la 18): `regla_proponente` guarda la clave y `autor_nombre` el nombre visible. La inserción se ejecuta con la conexión del pool sin `SET LOCAL ROLE` (rol de servicio), dentro de la transacción del llamador (enmienda técnica del leader, 2026-12-16). Cómo abre la transacción el motor es de la 18 (enmienda técnica del leader, 2026-12-16).

### Interfaz web en Detalle del viaje, Mis viajes y campana

- **R10**: WHEN se abre un viaje en `/viajes/$viajeId` (monitoreo, feature 9) o se selecciona en `/mis-viajes` (cliente, feature 10) THE SYSTEM SHALL mostrar el panel `ConversacionViaje` —en el detalle, en la columna principal; en Mis viajes, debajo de `ResumenMisViajes` y no en su slot `acciones` (enmienda técnica del leader, 2026-12-16)— con:
  - lista de mensajes mostrando `Avatar` de iniciales, `autor_nombre`, etiqueta de origen («Monitoreo», «Cliente» o «Aviso de monitoreo»), hora en `America/Mexico_City` y cuerpo renderizado como texto literal (sin interpretar HTML);
  - al abrir se ve el mensaje más reciente; si `hay_anteriores`, un botón «Ver mensajes anteriores» los agrega arriba sin mover lo que se está leyendo, y los mensajes nuevos que trae el sondeo se anuncian con un resumen («1 mensaje nuevo»), sin leer toda la lista (enmienda técnica del leader tras la revisión cruzada, 2026-12-16);
  - al cambiar de viaje o de sesión, el borrador, el error y el envío pendiente del anterior se descartan: nunca se envían al viaje nuevo (enmienda técnica del leader tras la revisión cruzada, 2026-12-16);
  - formulario con área de texto largo (1 a 2 000 caracteres, con etiqueta visible y conteo; el área es un componente propio de esta feature dentro de `ConversacionViaje`, sobre el `textarea` de shadcn, **sin tocar `Campo.tsx`** (enmienda técnica del leader, 2026-12-16)) y `Boton` (variante `principal`) «Enviar mensaje»;
  - `Toast` (reusado de `migracion-escritura-monitoreo`, 13) al confirmar el envío, o `Aviso` de error junto al formulario si falla (y si `solo_lectura === true`, aviso informativo deshabilitando el envío).
- **R11**: WHEN monitoreo visualiza un viaje en `/viajes/$viajeId` (nunca en `/mis-viajes` ni para roles cliente) THE SYSTEM SHALL ofrecer el `Boton` (variante `borde`) «Avisar al operador por WhatsApp», que abre un `Dialogo` (reusado de `pantalla-inicio`) para redactar el texto (1 a 1 000 caracteres), al confirmar llama a `POST /api/v2/viajes/{id}/avisos-operador`, muestra `Toast` «Aviso registrado en la bitácora» y abre la URL `wa.me` en una nueva pestaña con `noopener,noreferrer`.
- **R12**: WHILE un usuario cliente está en `_cliente` THE SYSTEM SHALL mostrar en `MarcoApp` la campana de notificaciones **solo para mensajes** (`GET /api/v2/notificaciones/mensajes`, sondeo cada 30 s en primer plano; ningún cliente accede al flujo SSE interno de monitoreo en `motor-reglas`, 18); y WHILE un usuario de monitoreo está en `_monitoreo` THE SYSTEM SHALL mostrar los mensajes no leídos dentro del mismo panel de campana de monitoreo (dos secciones: «Planificaciones» y «Mensajes»), conservando el sondeo de mensajes hasta existir evento SSE autorizado. Al abrir un aviso, navega a la conversación del viaje, también si el viaje no está entre los ya cargados en Mis viajes. Una conversación se marca como leída cuando se ve en pantalla, se llegue o no desde la campana, y solo hasta el último mensaje mostrado; si no se puede mostrar, no se marca y el aviso sigue (enmienda técnica del leader tras la revisión independiente, 2026-12-17).
- **R13**: WHILE los paneles de conversación o campana están cargando, vacíos, con error o con textos largos THE SYSTEM SHALL cubrir todos los estados de `visual-direction` §6 (`Esqueleto`, `Vacio` «Aún no hay mensajes en este viaje.», `Aviso` de error con «Reintentar», texto partido en líneas sin truncar con «…»), objetivos de 44 × 44 px, foco visible de 2 px en `acento` y validación con Playwright + axe a 1440 y 390 px.

## Fuera de alcance

- Envío automático de mensajes por WhatsApp Business API o SMS (`docs/product.md` §9).
- Edición o borrado de mensajes o avisos al operador (`docs/product.md` §6).
- Adjuntos, imágenes o archivos en mensajes.
- Tiempo real por SSE (la campana y conversación usan sondeo de 30 s / refresco de TanStack Query hasta `motor-reglas`, id 18).
- Exponer datos o teléfono del operador en la vista del cliente o en el enlace público.

## Decisiones (2026-12-16)

1. **Decidido el 2026-12-16** (criterio unificado de `docs/stack.md` §6.2 y `progress/preguntas-negocio.md`): las escrituras de `mensajes-viaje` usan la capacidad de escritura nativa común de `migracion-convivencia-lectura` (11), devolviendo `503 solo_lectura` en convivencia y habilitándose tras `migracion-corte`.
2. **Decidido el 2026-12-16** (recomendación aceptada, `progress/preguntas-negocio.md` N38): para el enlace `wa.me` se toma `operadores.telefonos` primero y `unidades.telefonos` como respaldo si el primero está vacío.
3. **Decidido el 2026-12-16** (recomendación aceptada, `progress/preguntas-negocio.md` Técnicas): en monitoreo los avisos de mensajes se integran en el mismo panel de campana («Planificaciones» y «Mensajes»); en el portal del cliente la campana muestra solo mensajes.

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-16) — aprobada por el leader con la aprobación general del humano del 2026-12-16 (AGENTS.md §3): las preguntas quedaron decididas con la recomendación de `progress/preguntas-negocio.md`
