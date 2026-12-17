---
feature: "migracion-portal-cliente"
status: approved # draft | approved
tags: [harness, spec]
---

# Diseño — [[migracion-portal-cliente]]

> Decisiones técnicas para cumplir [[requirements]]. Las de negocio las decidió el
> humano el 2026-12-16 («Decisiones (2026-12-16)» de [[requirements]], citadas aquí
> como «decisión N»); aquí solo se decide lo técnico, con su alternativa
> descartada al final.
>
> **Dueños de las piezas compartidas** ([[../../progress/orden-api|orden de la API]],
> decisión del leader del 2026-12-16; la API se implementa 5 → 11 → 13 → 14 → 12 → 15
> → 16 → …): esta feature **usa** sin crear la capacidad de escritura, el extractor
> `EscrituraNativa`, `db::fase::confirmar_escritura`, `AppError::SoloLectura`,
> `GET /api/v2/fase` con `useFase()` y los roles `tracker_servicio` y de la API de
> la 11, y `UsuarioEditor`,
> `bitacora_eventos` con `db/eventos.rs`, los recibos (`db/recibos.rs`), la versión
> del viaje, `domain/horarios.rs`, `db/programacion.rs`, el resolvedor de despacho de
> escritura y la grabación de escrituras de la 13. **Es dueña** de las funciones
> `tracker_prog_*` del editor y de `GET /api/v2/unidades` con `version` y
> `operador_id` (más las versiones de operadores y contactos). Si a una pieza ajena
> le falta algo, se le pide a su dueño; no se crea aquí.

## Rutas

Prefijo `/api/v2`. `B` es `legacy/bitacora/src/`, `P` es `legacy/planificador/src/api/`.

| Ruta nueva | Reemplaza | Requisitos |
| --- | --- | --- |
| `POST /viajes` | P `viajes.php?action=crear` (`handle_crear`, L753) | R11–R22 |
| `POST /viajes/{id}/tramos` | P `viajes.php?action=agregar_tramo` (L1366) | R23, R24 |
| `PATCH /viajes/{id}` | P `viajes.php?action=actualizar_despacho` | R25–R27 |
| `GET /empalmes` | P `viajes.php?action=verificar_conflictos` | R28 |
| `GET /rutas-frecuentes` | P `viajes.php?action=buscar_rutas` | R29 |
| `POST /rutas-frecuentes/ocultar` | P `viajes.php?action=ocultar_ruta_historial` | R30 |
| `GET /operadores` | P `viajes.php?action=listar_operadores` | R31 |
| `POST /operadores` | P `viajes.php?action=crear_operador` (L4034) | R32 |
| `PATCH /operadores/{id}` | P `viajes.php?action=actualizar_operador` | R33 |
| `DELETE /operadores/{id}` | P `viajes.php?action=eliminar_operador` | R34 |
| `POST /unidades` | el alta de unidad que P hacía dentro de `crear` (`upsert_unidad`) | R35 |
| `GET /unidades` (ampliada) | la de `migracion-lectura-viajes` | R36 |
| `PATCH /unidades/{id}` | P `viajes.php?action=actualizar_unidad` | R37 |
| `GET /contactos` | B `contactos/obtener_directorio_monitoreo.php` y P `planificador.php?action=read&tipo=directorio_monitoreo` | R38 |
| `POST /contactos`, `PATCH /contactos/{id}` | P `planificador.php?action=write#tipo=directorio_monitoreo` | R39 |
| `DELETE /contactos/{id}` | P `planificador.php?action=delete_contact` | R40 |
| `GET /numeros-emergencia` | B `contactos/obtener_numeros_emergencia.php` | R41 |
| `GET /viajes/{id}` (ampliada) | la de `migracion-lectura-viajes` | R43 |

Retiro sin ruta propia (decisión 11): P `planificador.php` `read` de
`clientes` (fila 47 de la matriz de `migracion-corte`) y de `logistica` (fila 50),
`write` de `logistica` (fila 52), y `viajes.php` `duplicar` (fila 69) y
`actualizar` (fila 71). Cada uno se retira por separado, solo después de probar
su sustitución, con su resolución en el acta de la 17 (pregunta 5 de esa spec).
Así los 21 endpoints de esta feature en el inventario quedan con ruta nueva o con
retiro. La lectura y la escritura de
`usuarios` del Planificador (filas 48 y 51) no están entre ellos: tampoco son de
`migracion-administracion`; las decide la 17 en la misma pregunta 5.

El estado de fase para la web no es ruta de esta feature: es `GET /api/v2/fase` de
la 11 (R20 de esa spec), la única ruta de estado de fase, que cumple la parte de
API de R42; esta feature la consume con `useFase()`.

## Decisiones técnicas

### 1. Fase, guarda y orden de evaluación (R1–R5, R42)

- **Capacidad de escritura nativa (dependencia de la 11, R11–R13 y «Para las
  features siguientes» de esa spec):** la migración que la guarda apagada, el
  bloqueo de fase, `AppError::SoloLectura` (503 `solo_lectura`, mensaje neutro) y
  las dos piezas de cada ruta que escribe son de `migracion-convivencia-lectura`;
  la enciende `migracion-corte`. En cada ruta de escritura de esta feature:
  - el extractor `EscrituraNativa` (`api/src/routes/escritura.rs` de la 11), que
    lee la capacidad con el pool como `tracker_servicio`, va **después** de
    `Usuario` y `UsuarioEditor` y **antes** de `Json<…>`: axum corre los
    extractores en ese orden, así que el 401/403 sale primero y con la capacidad
    apagada o ilegible el cuerpo ni se lee (R2);
  - `db::fase::confirmar_escritura(&mut tx)` dentro de la transacción de
    escritura, antes del primer cambio: toma el lado compartido del bloqueo de
    fase y relee; si la fase se apagó entre la guarda y el `COMMIT`, devuelve el
    503 y se revierte todo. La prueba apaga la fase entre los dos pasos.
  - La prueba de la 11 que recorre las operaciones `post`, `patch` y `delete` del
    OpenAPI con JSON roto cubre sola las rutas de esta feature (esperan 503 con la
    capacidad apagada); no se toca. No hay otra tabla, otra ruta de fase ni otro
    `AppError`.
- **Fase en la web (R42):** `useFase()` de la 11 (`web/src/lib/api/fase.ts`), la
  consulta compartida de `GET /api/v2/fase` (`{ escritura_nativa, solo_lectura,
  ultimo_refresco, atrasado }`) que `MarcoApp` pide al montar, cada 60 s y al
  volver el foco (R20 y R24 de esa spec). La web deja escribir solo con
  `escritura_nativa: true` de una respuesta válida; cargando, con error o con la
  fase desconocida, la trata como apagada. El cliente de la 11
  (`web/src/lib/api/cliente.ts`) ya vuelve a pedir la fase ante un 503
  `solo_lectura`; esta feature además invalida sus consultas en ese caso y
  cuando cambia `escritura_nativa`. Sin consulta propia de fase.
- **Guarda `UsuarioEditor`:** la agrega la 13 sobre el extractor de la 4 (§1 de
  su diseño); esta feature la reutiliza con el mismo cuerpo 403 `sin_permiso` de
  R12 de `migracion-auth-roles`.
- **Orden en cada ruta de escritura:** `Usuario` (401/403/503 de sesión) →
  `UsuarioEditor` (403) → `EscrituraNativa` (503 `solo_lectura`) → cabeceras
  `Idempotency-Key` e `If-Match` (400) → cuerpo: primero se busca cualquier campo
  reservado (R4, 403) en la raíz y en cada tramo, después se deserializa al DTO
  con `deny_unknown_fields` y se aplican formatos y límites (R5, 400) → recibo
  (R8) → caso de uso en la transacción de usuario, que empieza con
  `confirmar_escritura`. Las claves repetidas en el
  JSON se rechazan con un deserializador propio (serde_json se queda con la última
  sin avisar). Los campos reservados se buscan en el texto recibido, antes de
  leerlo: un decimal o una clave repetida, que no se pueden leer, también dan 403
  si el cuerpo trae uno. Solo en las rutas del portal (`SinCamposDeMonitoreo` en
  `routes/mod.rs`): monitoreo usa los mismos extractores y sí escribe esos campos.
- **Acceso que cambia a media petición (R1, R3, R6):** si la escritura falla con un
  500 o con el 409 de un cambio que no tocó filas, `catalogos::del_editor` vuelve a
  leer el rol y los clientes en otra transacción. Sin rol responde 403
  `sin_acceso`; con otro rol, 403 `sin_permiso`; sin uno de sus clientes, el 404
  de R3. Con el mismo acceso, el error se queda como estaba. El `42501` de
  PostgreSQL no sirve para decidirlo: es el mismo si el usuario perdió su rol que
  si a una migración le faltó un permiso, y ese segundo caso es un 500 nuestro.

### 2. Contrato de escritura (R5, R8, R9, R11, R25, R35, R39)

- **Horarios:** RFC 3339 con zona explícita (`2026-12-17T08:40:00-06:00`); sin
  zona es 400. Se guardan como `timestamptz` y salen con el desplazamiento de
  `America/Mexico_City`, como en `migracion-lectura-viajes` (R4 de esa spec).
  Enmienda técnica del 2026-12-16: un horario nuevo o cambiado cuyo día en Ciudad
  de México no está entre los años 1 y 9999 es 400 `datos_invalidos` de ese campo.
- **Nombres de campo en los errores:** como en el contrato, con los tramos
  contados desde 1, igual que su número (`tramos[2].cita_carga` es la cita de
  carga del tramo 2).
- **Textos:** se recortan los espacios a los lados; un opcional vacío se guarda
  como `NULL`. Ningún texto admite caracteres de control salvo el salto de línea
  en `instrucciones`, `acciones` y `observaciones`.
- **Límites** (los de la columna más corta en que termina cada dato):

  | Campo | Regla |
  | --- | --- |
  | cuerpo | 64 KiB como máximo; 1 MiB en `POST /viajes` y `PATCH /viajes/{id}`, para que 20 tramos con sus textos al tope no den 413 (Enmienda técnica del 2026-12-16) |
  | ids | enteros positivos de 64 bits |
  | `folio` | 1–100 caracteres |
  | `tramos` | 1–20 por viaje (también al agregar) |
  | `ruta` | 0–100 (`tramos_catalogo.ruta` es `varchar(100)`) |
  | `origen`, `destino` | 1–255 |
  | `lugar_carga` | 0–255 |
  | `instrucciones`, `observaciones` | 0–2 000 |
  | `economico`, `placas` | 1–100 y 0–100 |
  | `telefonos` y `equipos` de una unidad, `telefonos` de un operador | 0–255 |
  | `nombre` de operador o contacto, `cargo`, `area` | 1–150, 0–150 y 0–150 |
  | `prioridad` | 0–190 |
  | `acciones` | 0–500 |
  | `telefonos` de un contacto | 0–10, cada uno de 7 a 20 caracteres entre dígitos, espacios, `+`, `-`, `(` y `)`, con al menos 7 dígitos |
  | `correos` de un contacto | 0–10, cada uno de hasta 254 caracteres, con una sola `@`, sin espacios y con un punto en el dominio |
  | `q`, `limite` | 0–100 caracteres; 1–10 |

- **Respuestas:** `{ "viaje": … }` con la forma de `GET /viajes/{id}`, con la
  `version` de la 13 y `dia_captura` (R43); `{ "operador": … }`, `{ "unidad": … }` y
  `{ "contacto": … }` con los campos de su lista (R31, R36, R38). Las bajas y
  `ocultar` responden 204 sin cuerpo.
- **Errores nuevos** (todos con `{ "error": { "code", "message" } }`):

  | Código | Estado | Cuándo |
  | --- | --- | --- |
  | `empalme` | 409 | R17, R18, R37 |
  | `folio_repetido` | 409 | R19, R20 |
  | `estado_no_permite` | 409 | R24, R26 |
  | `sin_despacho` | 409 | R26, R27 |
  | `fuera_de_ventana` | 409 | R26 |
  | `operador_repetido` | 409 | R32, R33 |
  | `operador_asignado` | 409 | R34 |
  | `operador_requerido` | 409 | R37 |
  | `unidad_repetida` | 409 | R35, R37 |
  | `conflicto` | 409 | R8, R9 (el de la 13, R7 de esa spec) |
  | `solo_lectura` | 503 | R2 (el de la 11, R12 de esa spec) |

- **Idempotencia (R8), con los recibos de la 13 (`db/recibos.rs`, §5 de su
  diseño):** todas las rutas de escritura exigen `Idempotency-Key`; las que actúan
  sobre un recurso o un padre existente (`PATCH` y `DELETE` de viaje, unidad,
  operador y contacto, y `POST /viajes/{id}/tramos`) exigen además `If-Match`.
  Recibo único por actor y clave; huella SHA-256 de método, ruta con ids, versión
  de `If-Match` si la hay y cuerpo normalizado. Tras R1 y R2 se serializa por actor
  y clave; con una confirmación previa de la misma huella se vuelve a autorizar
  (R1–R3 con los permisos vigentes) y se devuelve el estado y el resultado
  originales **antes** de comprobar la versión, aunque el recurso haya cambiado
  después; otra huella da 409 `conflicto`. El recibo guarda solo el estado y los
  ids (referencia inmutable): el cuerpo de la repetición se vuelve a leer con la
  autorización vigente, sin copias de teléfonos, correos ni instrucciones. Recibo,
  cambios y eventos se confirman juntos, con RLS por actor. Esta feature solo
  documenta sus operaciones en `docs/api-v2.md`.
- **Versiones (R9, R36, R38, R43):**
  - **Viaje:** la `version` de la 13 en `GET /viajes/{id}` (§5 de su diseño:
    derivada del agregado con tramos, despachos vinculados, marcas de papelera,
    estado y último evento pertinente; sin reloj ni indicadores calculados). Las
    respuestas de R11, R23 y R25 la devuelven ya recalculada.
  - **Unidad, operador y contacto (de esta feature):** con la misma convención que
    la 13 (texto opaco, calculado bajo bloqueo con el mismo criterio para leer y
    escribir), derivada del estado persistido de la fila en orden estable. La de
    la unidad incluye `operador_id` y el nombre de su operador, así que cambia al
    reasignarlo o al renombrarlo (R18, R33, R37). La del operador y la del contacto
    incluyen `activo`, así que una baja la cambia.

### 3. Reglas de dominio puras (R12–R17, R22, R27, R28)

- **Dependencia de la 13 («Contrato de programación», §7 de su diseño):**
  `api/src/domain/horarios.rs` con el orden dentro y entre tramos, `ocupacion`,
  `se_empalman` (`a.inicio < b.fin && b.inicio < a.fin`) y `fechas_del_viaje`
  (R22), y los casos compartidos de Rust y Zod en
  `api/tests/fixtures/programacion/casos.json`. La 13 los crea con este contrato;
  esta feature los usa y le aporta casos del alta, del tramo agregado y de la
  corrección.
- **Lo que aporta esta feature** (como caso de uso o restricción de alta, no como
  invariante del dominio, que la 13 separa): el orden de los errores para la
  pantalla (obligatorios R12, orden dentro del tramo R13, tramos encadenados R14,
  regreso R15, fechas pasadas R16, tramo por tramo) y la regla de fechas pasadas
  solo sobre tramos nuevos y horarios que cambian de valor (R16, decisión 12), de
  modo que corregir un dato de hoy no invalide un horario de ayer que no cambia.
- **Viaje que se escribe contra vecinos:** el viaje que se crea o cambia tiene
  horarios completos en sus tramos nuevos o cambiados (R12, R27); sus tramos
  heredados sin horarios y los viajes vecinos incompletos usan la estimación por
  días completos de «Ocupación», marcada como `estimada`, que solo deja pasar lo
  que no puede empalmarse (decisión 5, con 13 P9 y 17 P11).

### 4. Empalmes, despachos vinculados y concurrencia (R10, R17, R18, R20, R26–R28, R37, R43)

- **Consulta de ocupación (dependencia de la 13, `db/programacion.rs`):** viajes
  activos de la unidad o de unidades con el mismo `operador_id`, sin el viaje
  excluido, con la ocupación del término «Ocupación» (como
  `rango_ocupacion_desde_tramos`, L411, para lo heredado). Unidades y operadores
  son de un solo cliente, así que RLS por cliente no esconde ningún viaje que
  importe. `GET /empalmes` (R28) la usa sin bloquear; cada escritura la repite bajo
  bloqueo.
- **Bloqueos (orden común de la 13, §5 de su diseño):** para cada operación se
  reúnen los recursos anteriores y nuevos y se toman bloqueos consultivos de
  transacción por económico normalizado con cliente, unidad, operador (el
  anterior y el nuevo al reasignar) y folio normalizado con cliente, en ese orden
  y ordenados por clave dentro de cada grupo; después viajes, tramos, despachos,
  solicitudes e incidencias por id ascendente. Luego se releen relaciones, estado,
  versión y permisos; si cambió el conjunto (otro operador, otro viaje activo de
  la unidad), se deshace y se reinicia la adquisición completa. Las claves y la
  normalización de folio y económico son las de `db/programacion.rs`; esta feature
  no define otras.
- **Operador de la unidad (R18, R33, R37):** reasignar revisa todos los viajes
  activos de la unidad contra los del operador nuevo. Una unidad sin operador solo
  se acepta si no tiene viajes activos (R37, `operador_requerido`), así que
  ninguna ocupación nueva queda sin operador identificable. El texto
  `unidades.operador` se copia del catálogo para que `GET /unidades` y Mis viajes
  muestren el nombre vigente. Los viajes heredados de unidades sin operador son
  excepción heredada de la 17 (R5 y pregunta 11 de esa spec).
- **Despacho vinculado (R20, R26, R27, R43):** el resolvedor de escritura de la 13
  (§7 de su diseño, «Identidad»): fecha local de la salida de patio del tramo, unicidad en los
  dos sentidos y fuera de la papelera; nunca por folio solo. El mismo cálculo da
  `dia_captura` en la lectura (R43) y decide la corrección directa (R26). Un tramo
  sin vínculo único o con su despacho en la papelera no se corrige aquí: responde
  `sin_despacho`.
- **Matriz de corrección por tramo (R26, R62):** abierto, con despacho vinculado
  y día de captura hoy → corrección directa (R25); abierto, vinculado y capturado
  otro día → solicitud de edición de la 13 (`fuera_de_ventana`); cerrado →
  `estado_no_permite`; sin despacho vinculado, ambiguo o en la papelera →
  `sin_despacho`. El folio solo se corrige directo si todos los tramos abiertos
  califican. La API decide con la hora de su reloj al confirmar: si el día cambió
  con el formulario abierto, responde 409 y la pantalla vuelve a cargar (prueba
  con el reloj fijado a las 23:59 y a las 00:00).

### 5. Escritura en la base (R4, R7, R47, R48)

- **Programación (viajes, tramos, despachos y catálogo de rutas), de esta
  feature:** `tracker_app` no recibe `INSERT` ni `UPDATE` directos en estas
  tablas, como pide la 13 (§5 de su diseño). Se escriben con funciones
  `SECURITY DEFINER` pequeñas, una por operación de fila, que son de esta feature:
  `tracker_prog_insertar_viaje`, `tracker_prog_insertar_tramo`,
  `tracker_prog_actualizar_tramo`, `tracker_prog_actualizar_folio`,
  `tracker_prog_actualizar_fechas`, `tracker_prog_insertar_despacho`,
  `tracker_prog_actualizar_despacho`,
  `tracker_prog_registrar_ruta` y `tracker_prog_ocultar_ruta`. Su dueño es un rol
  `NOLOGIN` sin `BYPASSRLS` ni propiedad de tablas, con los privilegios de columna
  justos; `search_path` fijo (`pg_catalog, public, pg_temp`, con `pg_temp` al
  final para que una tabla temporal no reemplace a una real) y `EXECUTE` solo para
  `tracker_app`. Cada una comprueba
  `tracker_rol_actual() = 'cliente_editor'`, que el cliente esté en
  `tracker_clientes_del_usuario()`, que el viaje o tramo no esté en la papelera y
  su estado, y solo recibe columnas programadas y de ruta: la regla de oro queda
  en la base aunque la API fallara (R48). Hay tres entradas restringidas y
  separadas: estas del editor, la de `admin` de la 13 al aplicar una solicitud y
  la de `admin` de la 16 ligada al lote validado, que reutiliza estas
  operaciones; ninguna acepta la autorización de otra ni deja suplantar al
  editor. El orden y los empalmes los valida Rust (§3) antes de llamarlas, dentro
  de la misma transacción y con los bloqueos de §4.
- **Catálogos del cliente (unidades, operadores y directorio de monitoreo):** no
  tienen columnas de monitoreo, así que reciben `INSERT` y `UPDATE` por columna
  para `tracker_app` y políticas nuevas de inserción y actualización con
  `USING`/`WITH CHECK (tracker_rol_actual() = 'cliente_editor' AND cliente_id = ANY (tracker_clientes_del_usuario()))`.
  Monitoreo y `cliente_lector` no tienen política de escritura: la base les niega
  el cambio. Sin `DELETE`: las bajas son `activo = false`.
- **Eventos (R7), dependencia de la 13:** `bitacora_eventos` y su escritor
  `db/eventos.rs` son de la 13 (§5 de su diseño), con sus columnas (`operacion_id`,
  `instante`, `actor_id`, `actor_nombre`, `accion`, `entidad`, `entidad_id`,
  `cliente_id`, `viaje_id`, `folio`, `tramo_numero`, `antes`, `despues`, `motivo`
  y `regla_proponente`). La migración de esta feature solo habilita, para el
  origen sesión de un `cliente_editor` como actor y de sus clientes, las acciones
  del portal: `viaje_creado`, `viaje_corregido` (las fechas del viaje, si un
  tramo agregado o corregido las mueve: R22), `tramo_creado`, `tramo_corregido`,
  `folio_corregido`, `despacho_creado`, `despacho_corregido`, `unidad_creada`,
  `unidad_reactivada`, `unidad_cambiada`, `operador_creado`, `operador_cambiado`,
  `operador_baja`, `contacto_creado`, `contacto_cambiado`, `contacto_baja`,
  `ruta_agregada`, `ruta_cambiada` y `ruta_oculta`. Sin eventos de recibos ni de
  versiones; teléfonos y correos se anotan como cambiados, sin su valor. El
  cliente no lee eventos.
- **Migración de esta feature:** una sola, con funciones, permisos, políticas e
  índices. Los permisos de tablas y el `EXECUTE` de `tracker_prog_*` van solo a
  `tracker_app`, nunca a `tracker_servicio` ni al rol de la API, que solo llegan a
  ellos con `SET LOCAL ROLE tracker_app` dentro de la transacción de cada
  petición con sesión (R25 de la 11). Las lecturas nuevas se prueban también con
  el rol de la API, como pide esa R25. Las pruebas de permisos y políticas de `migracion-auth-roles` (R14–R17
  de esa spec) se actualizan con cada permiso nuevo y su motivo.
- **Tablas temporales (R48):** si `search_path` no nombra `pg_temp`, PostgreSQL lo
  busca antes que nada, así que con SQL directo una tabla temporal
  `accesos_efectivos` daba otro rol y otros clientes a la sesión. Se cierra dos
  veces: la migración pone `pg_temp` al final en las guardas de las migraciones
  anteriores que no lo tenían (las cinco de la 0004, `tracker_origen_visible` de la
  0005 y `tracker_huella_papelera` de la 0010) y retira `TEMPORARY` a `PUBLIC` en la
  base en que corre. Solo el importador usa tablas temporales, y corre como el
  dueño de la base, que conserva el permiso.
- **R48 por rol:** la prueba entra con SQL directo en la transacción de usuario
  de cada rol y comprueba que cada uno falla fuera de su camino: `monitorista` y
  `admin` reciben `42501` al llamar a `tracker_prog_*`; `cliente_lector`, `42501`
  o cero filas en todo; el `cliente_editor` no puede usar la entrada de `admin` de
  la 13 ni la de la 16, ni escribir columnas reservadas o filas de otro cliente;
  y el rol de la API sin `SET ROLE` (`tracker_servicio`) recibe `42501` en todo
  `INSERT` o `UPDATE` directo sobre estas tablas y al llamar a `tracker_prog_*`.
  Esta feature no tiene tareas de fondo, así que no concede nada a
  `tracker_servicio`.

### 6. Despachos, catálogo y fechas (R20–R22, R25, R29, R30)

- **Despacho de un tramo:** `fecha_programada` es la fecha de su salida de patio
  en `America/Mexico_City`, no la `fecha_inicio` del viaje (el PHP), porque R12 de
  `migracion-lectura-viajes` y el despacho del día buscan el tramo por esa fecha.
  En un viaje de un día da lo mismo que el PHP. `legacy_key` queda nula (solo la
  usaba el upsert del PHP) y `created_by` es el usuario. Al corregir, se ponen
  `planificador_editado_at`, `planificador_editado_por_usuario_id` y
  `planificador_campos_editados` (la lista de campos, como el PHP); si cambia la
  fecha de la salida de patio, cambia `fecha_programada` con la revisión de R20 y
  se vuelve a resolver el vínculo (R27).
- **Un despacho que difiere de su tramo (R25):** monitoreo y el PHP también cambian
  el despacho. `tracker_prog_actualizar_despacho` recibe los nombres de las
  columnas que la petición cambia y solo escribe esas. El evento y
  `planificador_campos_editados` salen de comparar el despacho consigo mismo, no
  con el tramo; si el despacho ya tenía esos valores, no se toca ni deja evento.
  `fecha_programada` va en el evento si cambia, pero no en
  `planificador_campos_editados`, que solo lista lo que se captura (como el PHP).
- **Catálogo:** la etiqueta es «<origen> → <destino>» recortada a 100 caracteres,
  como el PHP; si otra firma del cliente ya la tiene (es `UNIQUE` por cliente), se
  le agrega « · <lugar de carga>» y después « (2)», « (3)»…, siempre dentro de
  100 caracteres. El PHP pisaba la otra ruta con su `ON DUPLICATE KEY`.
- **Uso de una ruta (R21):** al guardar un tramo solo se registra la firma: se
  agrega con `veces_usada` 0, los valores no vacíos del tramo reemplazan a los
  de una activa (Enmienda técnica del 2026-12-16: manda R21), también `origen`,
  `lugar_carga` y `destino`, que pueden cambiar de mayúsculas o acentos con la
  misma firma, y una oculta sigue oculta (el PHP la reactivaba: diferencia de
  R46). Una firma de más de 700 caracteres o de 2 600 bytes no entra al
  catálogo. Cada alta o cambio de una fila del catálogo deja su evento
  (`ruta_agregada`, `ruta_cambiada`). La suma de `veces_usada` no la hace esta
  feature (ver «Para las features siguientes»).
- **Rutas frecuentes (R29):** la misma consulta de
  `handle_buscar_rutas_historial` (catálogo más tramos agregados por firma) con
  sus prioridades, sin tramos en la papelera. `q` se busca como texto (sin
  comodines), como R7 de `migracion-lectura-viajes`.

### 7. Lecturas (R28, R31, R36, R38, R41, R43)

- Las rutas de lectura de esta feature siguen R1 de `migracion-lectura-viajes`
  (sesión, los cuatro roles, `Cache-Control: no-store` y 405) y validan sus
  parámetros a mano en `routes/parametros.rs`, con los mismos 400.
- `GET /contactos`: teléfonos y correos se parten por salto de línea, `,`, `;`,
  `|` y `/`, sin vacíos, como `obtener_directorio_monitoreo.php`. Las escrituras
  nuevas los guardan unidos con salto de línea. `area` sale también como
  `departamento` solo en el mapeo de paridad, no en la respuesta.
- **Opciones del formulario de contacto (R67)**, las del Planificador: «Área» en
  `Monitoreo`, `Seguridad`, `Emergencias` o `Mantenimiento`; «Prioridad» con una
  o varias de `Critica` (se muestra «Crítica»), `Relevante` y `Ordinaria`, unidas
  con «, » como el PHP; «Acciones» con una o varias de `Realizar Llamada Telefónica`,
  `Enviar Correo` y `Generar Informe`, unidas igual. La API acepta cualquier texto
  dentro de los límites de §2, porque los contactos importados traen otros valores
  («Alta», «Normal»), y la pantalla muestra el valor guardado aunque no sea una
  de las opciones.
- `GET /numeros-emergencia`: lectura de `numeros_emergencia_estado` con el orden
  del PHP, con la guarda de monitoreo de `migracion-auth-roles` (decisión 9).
- `dia_captura` (R43) usa el resolvedor de escritura de la 13 (§4), no el de
  lectura de R12 de `migracion-lectura-viajes`, para que la pantalla y la API
  decidan igual la corrección directa.
- `GET /empalmes` devuelve `estimada` para que la pantalla diga que la ocupación
  de un viaje heredado se tomó por días completos (R56).

### 8. Paridad (R44–R46)

- **Lecturas:** como `migracion-lectura-viajes` (R22 de esa spec). El mapeo
  traduce parámetros que cambiaron de forma: en `verificar_conflictos`,
  `fecha_inicio` y `fecha_fin` sin hora pasan a `inicio` (00:00) y `fin` (23:59:59)
  en `America/Mexico_City`, y `inicio_ocupacion`/`fin_ocupacion` a `inicio`/`fin`.
- **Escrituras:** la grabación de escrituras es de la 13 (§9 de su diseño; extensión de
  `scripts/grabar-fixtures` que restaura la base antes de cada caso y guarda,
  además de la respuesta, las filas que cambiaron con ids y horas normalizados).
  Esta feature solo le agrega sus casos a `casos.json` sobre las siete tablas de
  R45. El PHP de las fotografías tiene el reloj de su sistema, no el de la fecha
  ancla, y `crear` rechaza fechas pasadas: los casos de escritura usan fechas de
  2030, y la prueba de Rust fija el reloj de la API en la fecha ancla.
- **Límites:** casos con 20 tramos (se acepta) y 21 (400) al crear y al agregar.
- **Concurrencia (R10):** alta del portal contra confirmación de Excel de la 16
  sobre la misma unidad, reasignación de operador contra reapertura de la 13, y
  alta contra restauración de la papelera de la 13; en cada par solo confirma el
  que no se empalma.

### 9. Huecos de API

| Hueco | Lo cubre |
| --- | --- |
| `GET /unidades` no trae `operador_id` ni versión | esta feature (R36) |
| `GET /viajes/{id}` no trae versión | la 13 (§3 de su diseño, «Fase y versión de escritura») |
| `GET /viajes/{id}` no trae día de captura | esta feature (R43), con el resolvedor de la 13 |
| La web no puede saber si la escritura está encendida | la 11 (`GET /api/v2/fase` y `useFase()`, R20 y R24 de esa spec); esta feature lo usa (R42) |
| Catálogo de operadores, rutas frecuentes, directorio y números de emergencia | esta feature (R29, R31, R38, R41) |
| Pantalla de monitoreo con contactos y números de emergencia | la feature que haga ese diálogo (en el PHP, el modal de contactos de emergencia de Bitácora) |
| Solicitudes de edición fuera del día de captura | `migracion-escritura-monitoreo` (R25–R27) |

### 10. Web (R50–R67)

- **Rutas:** `web/src/routes/_cliente/planificar.tsx` (búsqueda validada con Zod:
  `duplicar`, `viaje` y `modo`), `_cliente/unidades.tsx` y `_cliente/contactos.tsx`,
  delgadas; la composición de Planificar vive en
  `web/src/routes/_cliente/-planificar/` (TanStack Router no hace rutas de las
  carpetas con `-`). `/planificar` comprueba el rol en `beforeLoad` y muestra el
  estado sin permiso de R50.
- **Formularios:** TanStack Form y Zod los incorpora la 13 (con su versión en
  `docs/stack.md` §5); esta feature los usa. El esquema de programación vive en
  `web/src/lib/dominio/programacion.ts` y se prueba con los casos compartidos de
  la 13 (§3).
- **Horas:** la pantalla captura fecha y hora por separado (`Campo` fecha y hora) y
  arma el RFC 3339 con el desplazamiento de `America/Mexico_City` de esa fecha,
  calculado con `Intl.DateTimeFormat` (`timeZoneName: "longOffset"`), en
  `web/src/lib/dominio/fechas.ts` (lo amplía; ya existe con la 11). Sin
  dependencias nuevas de fechas.
- **Componentes** (solo de `web/src/lib/ui/`, nunca shadcn directo, con el
  dueño de [[../../progress/pantallas-componentes|reparto web]]): `Campo`, `Boton`,
  `EnlaceBoton`, `Tarjeta` (hoja para el formulario, acento para el resumen),
  `Aviso`, `EncabezadoPagina`, `ChipEstado` y el marco de `sistema-de-diseno` (6);
  `Dialogo`, `Vacio` y `Esqueleto` de `pantalla-inicio` (7); `Tabla` de
  `pantalla-despacho` (8); `Toast`, `Casilla` y `Campo` multilínea de la 13. Esta
  feature no crea componentes base; si le falta una variante, se la pide a su
  dueño.
- **Compuestos de Planificar** (en `-planificar/`): `FormularioViaje`,
  `DatosGenerales`, `TarjetaTramo`, `BuscadorRutaFrecuente` (búsqueda con lista de
  resultados, no `select`, porque busca en el servidor y cada resultado tiene
  «Ocultar ruta»), `ResumenViaje` y `ListaValidaciones` (ícono `CircleCheck` o
  `CircleAlert` con su texto, `aria-live="polite"`).
- **Destinos del riel:** «Unidades» con `Truck` y «Contactos» con `Contact` de
  Lucide (visual-direction §4 no les fija ícono); «Planificar viaje» con
  `CalendarPlus`.
- **Fase (R42, R59):** `useFase()` de la 11 en `Planificar`, `Unidades` y
  `Contactos`; sin consulta propia. Los botones deshabilitados llevan el texto
  neutro de R59 y ningún texto dice dónde capturar mientras tanto (como R22 de la
  11; decisión 8). La prueba de Vitest simula `useFase()` cargando, con error,
  con `escritura_nativa` en `false` y en `true`, y un 503 `solo_lectura` al
  enviar.
- **Datos:** queries de TanStack Query sobre el cliente de openapi-fetch
  (`web/src/lib/api/`); tras una escritura confirmada se invalidan las de viajes,
  unidades, operadores, contactos o rutas que cambió.
- **Salir sin enviar (R60):** `useBlocker` de TanStack Router con el diálogo.
- **Pruebas:** Vitest + Testing Library por pantalla, con el cliente tipado
  simulado; Playwright a 1440 y 390 px para R64 (el arnés llega con
  `pantalla-inicio`).

## Seguridad

- Las 21 entradas del inventario dejan de tener sus fallas: el `write` del
  Planificador ya no deja escribir al lector ni toma el cliente de la fila (R1,
  R3; falla Alta de `docs/security.md`); ninguna lectura sale sin filtro de cliente
  (R47); los errores no traen texto de la base (R6); un id ajeno da 404 igual que
  uno inexistente (R3). La lectura y la escritura de `usuarios` del Planificador
  (filas 48 y 51 de la matriz de la 17; la escritura es la escalada Grave) no son
  de esta feature ni las retira `migracion-administracion`, que solo da la
  administración restringida que las sustituye en lo necesario: su retiro se
  decide por separado en la pregunta 5 de `migracion-corte`.
- La regla de oro está en tres capas: la API (R4), las funciones de §5 y RLS
  (R47, R48).
- No se repite ningún valor recibido en un error (R5). Correos y teléfonos de
  contactos son datos personales: no van a las trazas.
- Ninguna variable de entorno nueva.

## Piezas que la 13 no entregó (enmienda técnica del 2026-12-16)

Aprobada por el leader con la aprobación general del humano del 2026-12-16. Este
diseño las da por hechas, pero al comprobar el código no existen. Las crea esta
feature, con el contrato que describe cada sección:

- la guarda `UsuarioEditor` en `api/src/routes/auth.rs` (§1), junto a
  `UsuarioMonitoreo`, `UsuarioAdmin` y `UsuarioCliente`;
- `api/tests/fixtures/programacion/casos.json`, los casos compartidos por
  `domain/horarios.rs` y el esquema de Zod (§3);
- el `Campo` multilínea en `web/src/lib/ui/Campo.tsx` (§10): hoy cada pantalla usa su propio `textarea`;
- `@tanstack/react-form` 1.33.6 y `zod` 4.6.7 en `web/package.json` (§10), ya
  aprobados en `docs/stack.md` §5.

`domain/horarios.rs`, `db/programacion.rs`, `db/recibos.rs`, `db/eventos.rs`,
`Toast`, `Casilla` y la grabación de escrituras sí existen.

## Supuestos

- Todos los viajes de una unidad son del mismo cliente que la unidad (el PHP lo
  asegura al crear). La consulta de empalmes lo comprueba y, si no, ignora el viaje
  ajeno.
- Producción no usa `permite_viajes_simultaneos` para operar en paralelo de forma
  habitual; si lo hiciera, R17 se lo impide desde el corte (producto §6).
- Mexico City no tiene horario de verano desde 2022; aun así, el desplazamiento se
  calcula por fecha (§10).

## Variables de entorno nuevas

Ninguna.

## Cambios a documentos y pruebas aprobados

- `docs/api-v2.md`, `docs/api-legacy.md`, `docs/security.md`, `docs/conventions.md`
  y `db/migrations/README.md`, según «Entregables» de [[requirements]]
  (`docs/stack.md` §5 y `docs/verification.md` los actualiza la 13 con TanStack
  Form, Zod y la grabación de escrituras).
- Pruebas de `migracion-auth-roles` (listas de permisos y políticas) y de
  `migracion-lectura-viajes` (forma de `GET /unidades` y `GET /viajes/{id}`), con su
  motivo en `progress/impl_migracion-portal-cliente.md`.
- Pruebas de `pantalla-mis-viajes`: el encabezado y el viaje seleccionado ganan
  los botones de R50, R61 y R62 solo para `cliente_editor`.

## Para las features siguientes

- `migracion-importar-informes` reutiliza las funciones `tracker_prog_*` con su
  propia entrada de `admin` ligada al lote, la identificación de operador activo
  por cliente y el caso de alta (§5 de su diseño).
- `veces_usada`: esta feature no la suma (R21). Un solo hecho suma el uso, sin
  doble conteo (pregunta 4 de la 13 y 5 de la 16, decididas el 2026-12-16): la
  revisión cruzada propone el primer cierre efectivo del tramo, como el PHP, que
  la suma cuando monitoreo completa el tramo; lo implementa la 13, dueña del
  cierre, y la 16 no la suma al importar.
- `migracion-corte` resuelve uno por uno los retiros de la decisión 11 (filas 47,
  50, 52, 69 y 71 de su matriz) y enciende la capacidad; lista los viajes
  heredados sin operador o con horarios incompletos (R5 de esa spec).
- La pantalla de monitoreo de contactos usa `GET /contactos` y
  `GET /numeros-emergencia`.

## Archivos afectados

- **Domain:** `api/src/domain/roles.rs` (campos reservados por rol) y las
  restricciones de alta de §3 (`domain/horarios.rs` es de la 13).
- **Casos:** `api/src/casos/viajes/{programar,agregar_tramo,corregir_programacion}.rs`,
  `api/src/casos/catalogos/{operadores,unidades,contactos,rutas}.rs`.
- **DB:** `api/src/db/{operadores,unidades,contactos,rutas}.rs` y `.sqlx/` si
  cambia (usa `programacion`, `eventos` y `recibos` de la 13); la migración de
  esta feature y su sección en `db/migrations/README.md`.
- **Rutas:** `api/src/routes/{viajes,unidades,operadores,contactos,rutas_frecuentes,empalmes,numeros_emergencia,parametros}.rs`,
  `api/src/error.rs` (códigos nuevos) y el OpenAPI.
- **Pruebas API:** `api/tests/portal_cliente_*.rs` (escrituras, aislamiento, RLS,
  paridad, concurrencia), casos nuevos en `api/tests/fixtures/programacion/casos.json`
  y casos y fotografías nuevas en `api/tests/fixtures/paridad/`.
- **Web:** `web/src/routes/_cliente/{planificar,unidades,contactos}.tsx`,
  `web/src/routes/_cliente/-planificar/`, `web/src/routes/_cliente.tsx` (destinos),
  `web/src/routes/_cliente/mis-viajes.tsx` (botones), `web/src/lib/dominio/{programacion,fechas}.ts`,
  y `web/src/lib/api/{openapi.json,tipos.ts}`.
- **Docs:** los de «Cambios a documentos».

## Alternativas descartadas

- **Dar a `tracker_app` `UPDATE` de columnas programadas con una política solo
  para `cliente_editor`:** los permisos de columna son del rol de la base, no del
  rol de la app; monitoreo podría escribir lo programado con su política de
  reales, y choca con `migracion-escritura-monitoreo` §5. Un trigger que revise
  columnas por rol sería otra lógica más difícil de probar que funciones pequeñas.
- **Una función grande que reciba el viaje entero en JSON:** movería las reglas
  de orden y empalme a PL/pgSQL, lejos de `domain` y de sus pruebas rápidas.
- **Duplicar en el servidor (como `duplicar` del PHP):** copia con «-COPIA» y no
  valida horarios ni empalme por hora; abrir Planificar ya lleno reutiliza el alta
  con todas sus reglas (decisión 7).
- **Aceptar `fecha_inicio` del cuerpo:** podía no coincidir con la primera salida
  de patio; derivarla (R22) evita viajes con fecha y horarios distintos.
- **Fecha del despacho igual a la del viaje (PHP):** en viajes de varios días el
  tramo 2 no encontraba su despacho en `migracion-lectura-viajes` R12.
- **Horas locales sin zona en el contrato:** obligarían a la API a adivinar la
  zona; RFC 3339 con desplazamiento es explícito y lo arma la web.
- **`428`/`412` para versiones (como `migracion-administracion`):** el cliente web
  comparte el manejo de errores con `migracion-escritura-monitoreo`, que usa 409
  `conflicto`; se elige lo mismo para no tener dos formas.
- **Versión por el mayor `updated_at` (primera versión de esta spec):** no
  cambia si se elimina un hijo y no ve cambios de papelera o eventos; se usa la
  versión del agregado de la 13, y para unidades, operadores y contactos la misma
  convención.
- **Una ruta de fase propia de esta feature (primera versión) o `GET /api/v2/refresco`
  (revisión 1):** la 11, dueña de la fase, fijó una sola ruta, `GET /api/v2/fase`,
  con `escritura_nativa` y `solo_lectura`, y una sola consulta en la web,
  `useFase()`; otra ruta o consulta podría contradecirla.
- **Crear aquí las piezas compartidas si esta feature llegaba primero:** con el
  orden de la API fijo, cada pieza tiene un dueño; crearlas en dos lugares
  produce dos contratos.
- **Guardar en el recibo el cuerpo completo de la respuesta:** copiaría
  teléfonos, correos e instrucciones fuera de su tabla; se guarda la referencia y
  se vuelve a leer con la autorización vigente.
- **Corregir un tramo cuyo despacho se encuentra solo por folio:** podría tocar
  el despacho de otro viaje; sin vínculo único no hay corrección directa.
- **`GET /viajes/empalmes`:** compartiría segmento con `GET /viajes/{id}`; una ruta
  propia evita depender de la prioridad del enrutador.
- **`select` nativo para «Ruta frecuente» (como la captura):** no busca en el
  servidor ni deja ocultar una ruta.
- **`date-fns-tz` o Temporal para las horas:** una dependencia más o una API sin
  soporte en todos los navegadores; `Intl` basta.
- **Guardar borradores en `localStorage` (prototipo):** dato del cliente en el
  navegador sin aviso y descartado por la decisión 8.
