---
feature: "migracion-notificaciones"
status: approved # draft | approved
tags: [harness, spec]
---

# Requisitos — [[migracion-notificaciones]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§1, §5, §6 y §7) y
> los estados de [[../../docs/visual-direction|visual-direction]] §6.
> Contexto: rama `feat/paginacion-notificaciones` de `legacy/bitacora`
> (`src/notificaciones/planificaciones.php` y `notificaciones_lib.php`),
> tablas de la migración `2026-12-09` en `db/migrations/0001_base.sql`,
> estrategia de convivencia y corte de [[../../docs/stack|stack]] §6.2 y
> base de autenticación/RLS de [[../migracion-auth-roles/requirements|migracion-auth-roles]].

Los requisitos marcados **(pregunta N)** dependen de la respuesta del humano a
esa pregunta (al final). Están escritos según la recomendación; si la respuesta
es otra, el leader los ajusta antes de aprobar.

## Términos

- **Planificación registrada:** notificación agrupada por lote (`tipo = 'planificacion_registrada'`) que avisa a monitoreo que un cliente registró viajes nuevos en el Planificador (`docs/product.md` §5).
- **Lote:** fila de `notificaciones` única por `(tipo, cliente_id, creador_usuario_id, lote_fecha)`.
- **Línea base:** valor `planificacion_baseline_viaje_id` en `notificaciones_estado`, a partir del cual se detectan viajes nuevos sin notificar el histórico previo.
- **Ventana:** los últimos 14 días (`registrado_at >= ahora - 14 días`) respecto al reloj del servidor.
- **Convivencia (`solo_lectura = true`):** fase previa a `migracion-corte` donde MariaDB sigue siendo la fuente de escritura y el importador copia las tablas de notificaciones a PostgreSQL.
- **Corte (`solo_lectura = false`):** fase posterior a `migracion-corte` donde PostgreSQL es la fuente de escritura y la app nueva detecta planificaciones y registra lecturas.
- **Monitoreo:** los roles efectivos `admin` y `monitorista` (`UsuarioMonitoreo`). **Rol cliente:** `cliente_editor` y `cliente_lector`.

## Requisitos funcionales

### Detección periódica de planificaciones registradas (API)

- **R1**: WHEN el detector periódico de planificaciones se ejecuta (en fase post-corte, `solo_lectura = false`) THE SYSTEM SHALL detectar hasta 2,000 viajes por pasada (en orden ascendente de `viajes.id`) que cumplan todas estas condiciones:
  - `viajes.id > max(planificacion_baseline_viaje_id, max(notificacion_viajes.viaje_id) - 10000)` (Enmienda técnica del 2026-12-16 (revisión independiente): margen ampliado de 500 a 10,000 para cubrir hasta cinco lotes simultáneos de 2,000 filas);
  - `viajes.eliminado_at IS NULL`;
  - no existe fila para `viajes.id` en `notificacion_viajes`;
  - el cliente del viaje está activo (`clientes.activo = true`);
  - el creador del viaje no es de monitoreo (`created_by_usuario_id` es nulo, o el usuario creador no tiene `usuarios.role = 'admin'` ni rol efectivo `admin` o `monitorista`).

  Si `planificacion_baseline_viaje_id` no existe en `notificaciones_estado`, lo inicializa atómicamente con `COALESCE(MAX(id), 0)` de `viajes`. Agrupa los candidatos por `(tipo = 'planificacion_registrada', cliente_id, COALESCE(created_by_usuario_id, 0), lote_fecha)`, donde `registrado_at` es `LEAST(viajes.created_at, ahora)` y `lote_fecha` es la fecha calendario de `registrado_at` en `America/Mexico_City`. Hace upsert de cada lote en `notificaciones` (sumando `total_viajes`, tomando `LEAST` de `fecha_viaje_desde` y `GREATEST` de `fecha_viaje_hasta`, `ultimo_viaje_id` y `registrado_at`) e inserta sus viajes en `notificacion_viajes` dentro de la misma transacción. Enmienda técnica del 2026-12-16 (revisión cruzada API): tras la carga final se verifica o inicializa la referencia (conserva la importada si existe); cada pasada y cada confirmación comprueban la capacidad.
- **R2**: WHEN dos o más ejecuciones del detector intentan correr simultáneamente THE SYSTEM SHALL serializar la detección con un bloqueo asesor de PostgreSQL (`pg_try_advisory_xact_lock`) sin esperar ni fallar: quien no obtiene el bloqueo omite la pasada sin error. Un `viaje_id` ya registrado en `notificacion_viajes` nunca se vuelve a contar en ningún lote, aunque el margen de revisión de 10,000 IDs lo vuelva a evaluar (Enmienda técnica del 2026-12-16 (revisión independiente)).
- **R3**: IF una pasada de la tarea periódica de detección falla por un error de base de datos THEN THE SYSTEM SHALL registrar el fallo en `tracing` y continuar el ciclo en la siguiente iteración sin detener el servidor. Además, `GET /api/v2/notificaciones/planificaciones` SHALL ser una lectura pura sin efectos secundarios: nunca inserta ni actualiza `notificaciones`, `notificacion_viajes` ni `notificaciones_estado`, ni siquiera ante reintentos o prefetch.

### Listado y marcado de lectura (API)

- **R4**: **(pregunta 1)** WHEN llega `GET /api/v2/notificaciones/planificaciones` con sesión válida de monitoreo (`UsuarioMonitoreo`) THE SYSTEM SHALL responder 200 con `Cache-Control: no-store` y `{ "notificaciones": [...], "no_leidas": <entero>, "solo_lectura": <booleano> }`:
  - incluye solo lotes de `tipo = 'planificacion_registrada'` dentro de la ventana de 14 días;
  - ordenados por `registrado_at DESC, id DESC`, con un máximo de 30 elementos en `notificaciones`;
  - cada elemento contiene `id`, `cliente_id`, `cliente`, `creador` (`usuarios.nombre` recortado, o `usuarios.email` recortado si el nombre está vacío, o `null`), `lote_fecha`, `total_viajes`, `viajes_nuevos` (`max(total_viajes - COALESCE(viajes_leidos, 0), 0)`), `leida` (`viajes_nuevos == 0`), `fecha_viaje_desde`, `fecha_viaje_hasta` y `registrado_at` (en `America/Mexico_City`, `-06:00`);
  - `no_leidas` cuenta **todos** los lotes no leídos (`total_viajes > COALESCE(viajes_leidos, 0)`) en la ventana de 14 días, no solo los 30 listados;
  - `solo_lectura` refleja si el servidor está en fase de convivencia. Enmienda técnica del 2026-12-16: se calcula con la misma lectura de la capacidad que `GET /api/v2/fase` de `migracion-convivencia-lectura` (su R20), y si no se puede leer vale `true` (R9).
- **R5**: WHEN llega `POST /api/v2/notificaciones/planificaciones/marcar-leida` con `{ "id": <entero> }` de un usuario de monitoreo en fase post-corte (`solo_lectura = false`) THE SYSTEM SHALL registrar o actualizar `(usuario_id, notificacion_id)` en `notificacion_lecturas` con `viajes_leidos = notificaciones.total_viajes` y `leida_at = ahora`, y responder 200 con el listado actualizado de R4 (si `id` no existe, no inserta fila y responde 200). IF `id` falta o es `<= 0` THEN THE SYSTEM SHALL responder 400 `datos_invalidos` (enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16).
- **R6**: WHEN llega `POST /api/v2/notificaciones/planificaciones/marcar-leidas` con `{ "ids": [<entero>, ...] }` de un usuario de monitoreo en fase post-corte (`solo_lectura = false`) THE SYSTEM SHALL tomar hasta los primeros 100 enteros positivos válidos, marcarlos en `notificacion_lecturas` como en R5, y responder 200 con el listado actualizado de R4. IF `ids` está vacío o no contiene ningún entero positivo THEN THE SYSTEM SHALL responder 400 `datos_invalidos` (enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16).
- **R7**: WHEN llega `POST /api/v2/notificaciones/planificaciones/marcar-todas` de un usuario de monitoreo en fase post-corte (`solo_lectura = false`) THE SYSTEM SHALL marcar en `notificacion_lecturas` todas las notificaciones de `tipo = 'planificacion_registrada'` dentro de la ventana de 14 días (no solo las 30 listadas), y responder 200 con el listado actualizado (`no_leidas = 0`).
- **R8**: WHEN un lote ya leído por un usuario recibe nuevos viajes del mismo cliente, creador y día (`total_viajes` aumenta) THE SYSTEM SHALL calcular `viajes_nuevos > 0`, devolver `leida = false` y contarlo nuevamente en `no_leidas` para ese usuario, sin alterar el estado de lectura de otros usuarios de monitoreo.

### Convivencia y corte

- **R9**: WHILE la capacidad de escritura nativa está apagada (convivencia, [[../../docs/stack|stack]] §6.2 «Fase de escritura») THE SYSTEM SHALL:
  - no iniciar ni ejecutar la tarea periódica de detección en PostgreSQL (los datos de `notificaciones`, `notificacion_viajes`, `notificacion_lecturas` y `notificaciones_estado` provienen exclusivamente del importador);
  - mantener `GET /api/v2/notificaciones/planificaciones` operativo leyendo los datos importados (con `solo_lectura: true`);
  - rechazar cualquier `POST /api/v2/notificaciones/planificaciones/marcar-leida`, `marcar-leidas` o `marcar-todas` (de un usuario de monitoreo autorizado) con **503** `{"error":{"code":"solo_lectura","message":"La aplicación está en modo solo lectura durante la convivencia. Las marcas de lectura se habilitarán tras el corte."}}`, sin modificar `notificacion_lecturas`.

  IF la capacidad de escritura nativa no se puede leer de la base THEN THE SYSTEM SHALL tratarla como apagada (solo lectura) y registrarlo en `tracing`.

  Enmienda técnica del 2026-12-16: la capacidad, su guarda común (extractor antes del cuerpo y relectura con el bloqueo de fase dentro de la transacción), `AppError::SoloLectura` y el bloqueo de fase son de `migracion-convivencia-lectura` (sus R11–R13), dependencia de esta feature. «No iniciar ni ejecutar» la detección se cumple así: la tarea se lanza siempre al arrancar el servidor y cada pasada lee la capacidad de la base (con el lado compartido del bloqueo de fase) y no hace nada si está apagada o no se puede leer; la fase no se copia en la configuración. El mensaje propio de este requisito se conserva: es la excepción aprobada que esa feature respeta en su R12.

### Seguridad, RLS y paridad

- **R10**: **(preguntas 1 y 3)** IF un usuario con rol cliente (`cliente_editor` o `cliente_lector`) llama a `/api/v2/notificaciones/planificaciones` o a sus marcas THEN THE SYSTEM SHALL responder 403 `sin_permiso`, sin modificar `notificacion_lecturas` (incluso si `solo_lectura = true`: la guarda de autorización corre antes). IF la petición no trae token válido THEN THE SYSTEM SHALL responder 401 `sin_sesion`. IF un usuario de monitoreo no tiene segundo factor en la sesión THEN THE SYSTEM SHALL responder 403 `doble_factor_requerido`. Enmienda técnica del 2026-12-16 (revisión cruzada API): el 403 queda acotado a planificaciones y sus marcas para que la familia `/api/v2/notificaciones/mensajes` de `mensajes-viaje` (23) funcione con los cuatro roles; 23 define su autorización.
- **R11**: WHEN se aplican las migraciones THE SYSTEM SHALL conceder a `tracker_app` permisos `SELECT, INSERT, UPDATE` sobre `notificacion_lecturas` (manteniendo su `SELECT` existente en `notificaciones` y `notificacion_viajes`), con políticas RLS `FOR INSERT` y `FOR UPDATE` que solo permitan escribir filas donde `usuario_id = tracker_usuario_actual()` y `tracker_es_monitoreo()` sea verdadero. Un intento con rol cliente o con `usuario_id` distinto al de la sesión falla por RLS (`42501`). Enmienda técnica del 2026-12-16 (revisión cruzada API): el detector escribe sus tablas con operaciones internas acotadas bajo la autorización de servicio de la 11 (dueña de roles); la prueba deniega el mismo DML directo sin sesión.
- **R12**: WHEN se importa el escenario de paridad con la fecha ancla (`2026-12-11 12:00 -06:00`), se ejecuta el detector de R1 una vez en `solo_lectura = false` y se llama `GET /api/v2/notificaciones/planificaciones` con los usuarios `admin`, `editor-un-cliente`, `lector-un-cliente` y sin sesión THE SYSTEM SHALL coincidir con las fotografías de `api/tests/fixtures/paridad/bitacora/src/notificaciones/planificaciones/GET/`, aplicando el mapeo de campos de API v2 y documentando en la prueba las diferencias de contrato de error respecto al PHP (`401 sin_sesion`, `403 sin_permiso` / `sin_acceso` de `migracion-auth-roles`).

### Interfaz web (barra superior de monitoreo)

- **R13**: **(preguntas 1, 2 y 3)** WHILE un usuario de monitoreo navega dentro del layout `_monitoreo` THE SYSTEM SHALL mostrar en la barra superior (`MarcoDeUsuario`) el botón de campana con el badge de `no_leidas` (`99+` si supera 99, oculto si es 0) y `aria-label` «Planificaciones registradas por clientes: N sin leer» (o «Planificaciones registradas por clientes» cuando es 0). WHILE el usuario tiene rol cliente (`_cliente`), la campana no se renderiza ni se realizan peticiones a `/api/v2/notificaciones/…`.
- **R14**: **(pregunta 2)** WHEN el usuario de monitoreo abre el panel de la campana THE SYSTEM SHALL mostrar los lotes de los últimos 14 días (hasta 30) con cliente, cantidad de viajes, chip «N nuevos» cuando `0 < viajes_nuevos < total_viajes`, creador (si existe), tiempo relativo y rango de fechas de viajes en `America/Mexico_City`, indicador visual y texto accesible («Sin leer») para los no leídos, el botón «Marcar todas» (deshabilitado cuando `no_leidas === 0` o `solo_lectura === true`) y el pie con la opción de avisos de escritorio:
  - **Solo lectura (convivencia):** WHILE `solo_lectura === true` THE SYSTEM SHALL mostrar el aviso «Modo solo lectura: las notificaciones se actualizan con la sincronización y aún no se pueden marcar como leídas.» y deshabilitar «Marcar todas».
  - **Vacío:** WHILE no hay planificaciones en los últimos 14 días THE SYSTEM SHALL mostrar «Sin planificaciones registradas en los últimos 14 días.»
  - **Cargando:** WHILE carga la primera consulta THE SYSTEM SHALL reservar el espacio sin saltos de layout con `aria-busy="true"`.
  - **Error:** IF falla la consulta o el marcado THE SYSTEM SHALL mostrar «No se pudieron cargar las planificaciones. Reintenta en un momento.» junto al panel con el botón «Reintentar», conservando los lotes ya cargados si existían.
  - **Contenido largo y éxito:** los nombres largos de cliente o creador se truncan sin desbordar el panel (`min-w-0`), y «Marcar todas» actualiza el badge a 0 y muestra confirmación accesible.
- **R15**: **(pregunta 4)** WHEN el usuario de monitoreo hace clic en un lote del panel THE SYSTEM SHALL:
  - si `solo_lectura === false`, marcarlo como leído (`marcar-leida`), cerrar el panel y navegar a `/despacho` con los parámetros de búsqueda `cliente_id`, `desde` (`fecha_viaje_desde`) y `hasta` (`fecha_viaje_hasta`);
  - si `solo_lectura === true`, cerrar el panel y navegar a `/despacho` con los mismos parámetros sin llamar a `marcar-leida`.
- **R16**: **(pregunta 2)** WHILE la sesión de monitoreo está activa THE SYSTEM SHALL refrescar el listado cada 30 segundos (pausado cuando la pestaña está oculta) y al recuperar el foco de la ventana; WHEN llegan lotes con `viajes_nuevos` mayores a los ya vistos en la sesión THE SYSTEM SHALL mostrar un aviso discreto (toast) con el resumen y, si la pestaña está oculta y el navegador tiene permiso concedido de `Notification`, emitir un aviso de escritorio. Enmienda técnica del 2026-12-16 (revisión cruzada API): con la pestaña oculta, el sondeo solo sigue si el permiso de avisos de escritorio está concedido; al migrar a SSE (18, dueña) se quita el sondeo.

## Fuera de alcance

- **Tiempo real por SSE:** la entrega por Server-Sent Events llega con `motor-reglas` (feature 18, dueña del SSE); aquí la actualización periódica usa sondeo con TanStack Query. Enmienda técnica del 2026-12-16 (revisión cruzada API): la 18 es la dueña del SSE y su dependencia para esta migración.
- **Otros tipos de notificaciones** (alertas de reglas, incidencias, solicitudes de edición): solo se porta `planificacion_registrada`.
- **La pantalla completa de `/despacho`:** la construye `pantalla-despacho`; aquí solo se navega a la ruta con sus filtros en la URL.
- **El acabado final de componentes con tokens de `sistema-de-diseno`:** esta feature deja componentes accesibles en `web/src/lib/notificaciones/` listos para recibir los estilos definitivos cuando `sistema-de-diseno` exista.
- **Notificaciones hacia clientes** (`cliente_editor` / `cliente_lector`) o envío por correo/WhatsApp.

## Preguntas para el humano

1. **¿Quién recibe las notificaciones de «planificación registrada»?** (R4, R10, R13)
   - En el PHP (`planificaciones.php:33`) solo entraba `admin`, porque en Bitácora legacy los monitoristas compartían cuenta o no usaban otro rol. En Tracker existen `admin` y `monitorista` (GEO-01…GEO-06), y `docs/product.md` §5 define «Planificación registrada» como «Notificación a monitoreo de que un cliente registró viajes nuevos».
   - **Recomiendo habilitarlas para todo monitoreo (`admin` y `monitorista`, guarda `UsuarioMonitoreo`)**, con estado de lectura independiente por usuario en `notificacion_lecturas`. La alternativa es restringirlo solo a `admin` (`UsuarioAdmin`), dejando a los monitoristas sin aviso.
2. **¿Por qué canales se avisa y qué tan intrusivo es el aviso?** (R13, R14, R16)
   - En el PHP había: (a) campana con badge y panel desplegable en la barra superior, (b) un modal emergente bloqueante al entrar y al llegar viajes nuevos, (c) avisos nativos de escritorio (`Notification` API, opt-in) y (d) sondeo periódico.
   - **Recomiendo campana con badge y panel desplegable + sondeo cada 30 s + toast discreto al llegar viajes nuevos + avisos de escritorio opcionales (opt-in)**, **eliminando el modal emergente bloqueante** para mantener un centro de control tranquilo (`docs/visual-direction.md`). Si prefieres conservar el modal emergente al entrar o al llegar lotes nuevos, se agrega como requisito explícito.
3. **¿Qué ve el cliente (`cliente_editor` y `cliente_lector`)?** (R10, R13)
   - En el PHP el cliente no ve estas notificaciones (403).
   - **Recomiendo que el cliente no vea nada**: sin campana en su interfaz y 403 `sin_permiso` en la API.
4. **¿A dónde lleva el clic en una notificación mientras `pantalla-despacho` no está implementada?** (R15)
   - En el PHP seleccionaba el cliente y filtraba el listado por `fecha_viaje_desde`..`fecha_viaje_hasta`.
   - **Recomiendo navegar a `/despacho?cliente_id=<id>&desde=<fecha>&hasta=<fecha>`** (en la ruta de monitoreo correspondiente), para que quede conectado automáticamente cuando `pantalla-despacho` se implemente.

## Respuestas (2026-12-15)

1. **Quién recibe:** todo monitoreo (`admin` y `monitorista`), con lecturas por usuario (humano).
2. **Cómo se avisa:** campana con contador y panel, sondeo cada 30 s, aviso discreto y avisos de escritorio opcionales; sin el modal bloqueante del PHP (humano).
3. **Qué ven los clientes:** nada; la API responde `403 sin_permiso` (humano).
4. **Clic en un lote:** a `/despacho` con los filtros del lote; se marca leído solo fuera de la convivencia (leader, aprobación delegada).
5. **Revisión del leader:** la fase no sale de una variable de entorno sino de la capacidad de escritura nativa guardada en la base, común con `migracion-administracion` ([[../../docs/stack|stack]] §6.2 «Fase de escritura»). Se instala apagada, así que un olvido en producción no activa escrituras durante la convivencia. Enmienda técnica del 2026-12-16: la instala `migracion-convivencia-lectura` (dueña única, `progress/orden-api.md`), no esta feature.

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-15) — preguntas 1–3 respondidas por el humano en el chat de Claude Code; pregunta 4 (técnica) y el resto, aprobados por el leader con la aprobación general del humano del 2026-12-15 (AGENTS.md §3)
- [x] Enmiendas técnicas del 2026-12-16 (revisión cruzada de la API y dueños de `progress/orden-api.md`) reaprobadas por el leader con la aprobación general del humano del 2026-12-16 (AGENTS.md §3)
