---
feature: "motor-reglas"
status: approved        # draft | approved
tags: [harness, spec]
---

# Requisitos — [[motor-reglas]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§5 y §6, con las
> decisiones del 2026-12-15 y del 2026-12-16) y respeta su fuera de alcance (§9).
> Si la feature tiene interfaz, añade un requisito por cada estado de
> [[../../docs/visual-direction|visual-direction]] §6 que le aplique, con el
> texto que verá el usuario. Si un requisito se apoya en un **supuesto** de
> product, márcalo `(supuesto)`.
>
> Contexto: `feature_list.json` (id 18), `docs/PLAN.md` §6 (tabla de reglas),
> `docs/product.md` §5 (Alerta y acción propuesta vs. Incidencia), `docs/stack.md`
> §5 (SSE) y §6.2 (capacidad de escritura nativa), `docs/referencia/capturas/`
> (`03-propuesta-motor-reglas.webp`, panel en `01-inicio.webp`, acciones en
> `02-despacho.webp`), `docs/referencia/prototipo/web/` (`datos.js` propuestas,
> `app.js` `review()`/`decision()`, `operacion.js` `actions()`, `panel.js`
> panel de reglas), [[../migracion-escritura-monitoreo/requirements|migracion-escritura-monitoreo]]
> (borrador; `bitacora_eventos` con regla proponente; R10, R12, R18), y
> [[../migracion-lectura-viajes/requirements|migracion-lectura-viajes]] (lecturas
> y cliente tipado). Decisiones del humano del 2026-12-15: sin «desvío sugerido»
> ni rutas alternativas (product §9); «Avisar al cliente» aprobado publica el
> aviso en la conversación del viaje (mensajes-viaje, 23); solo `admin`
> administra las reglas (product §6).
>
> Decisiones del 2026-12-16: el humano aceptó todas las recomendaciones de
> `progress/preguntas-negocio.md` (ver la sección «Decisiones» al final).
> La fase se lee de `GET /api/v2/fase` y el job corre como `tracker_servicio`
> con funciones acotadas, según fijó `migracion-convivencia-lectura` (11, dueña).

## Términos

- **Regla:** fila de `reglas` con `clave` única, nombre, descripción, `umbral`
  editable, unidad, `activa` y severidad. Solo `admin` la edita.
- **Disparo:** el momento en que la evaluación encuentra una condición cumplida
  para un viaje o tramo. Dos evaluaciones de la misma condición persistente son
  el mismo disparo hasta que la condición se limpia.
- **Alerta:** fila de `alertas` por disparo: `regla_id`, `viaje_id`,
  `tramo_id` (o NULL), datos del disparo (`jsonb`), `estado`
  (`activa` o `resuelta`), `resuelta_por` (`auto` o `decision`) y horas.
- **Acción propuesta:** fila de `acciones_propuestas` (0–1 por alerta): `tipo`
  (`abrir_incidencia`, `reasignar_monitorista`, `avisar_cliente` o `tarea`),
  `parametros` (`jsonb` editable), `estado` (`pendiente`, `aprobada` o
  `descartada`), quién decidió y cuándo, y motivo de descarte opcional.
- **En riesgo (motor):** un viaje no `cancelado` con al menos una alerta
  `activa` y sin retraso ya producido. Lo define esta feature; las pantallas
  7–10 lo dejaron fuera esperando esta regla.
- **Capacidad de escritura nativa:** el mecanismo de `docs/stack.md` §6.2
  («Fase de escritura»): apagada en convivencia, solo el rol de despliegue la
  enciende en `migracion-corte` (dueña 11, `progress/orden-api.md`; dependencia
  de esta feature). Su única ruta de estado es `GET /api/v2/fase` (11 R20).
- **Reloj del motor:** el reloj que el job usa como «ahora». En producción es
  el del sistema; en las pruebas se fija.
- **Borrador:** el texto que la acción `avisar_cliente` propone publicar; la
  persona que aprueba puede editarlo antes. Sin ETAs ni distancias (product §9).
- **SSE:** `GET /api/v2/eventos`, implementado por esta feature (dueña,
  `progress/orden-api.md`); lo reusan 12 (campana de planificaciones) y 23
  (conversación).

## Requisitos funcionales

### Reglas (solo `admin`)

- **R1**: WHEN un `admin` con segundo factor pide `GET /api/v2/reglas` THE SYSTEM
  SHALL responder 200 con `{ "reglas": [...] }` (una por `clave`, con nombre,
  descripción, `umbral`, unidad, `activa` y severidad) y `Cache-Control: no-store`.
  Un `monitorista` recibe 403 `sin_permiso`; un rol cliente, 403 `sin_permiso`;
  sin sesión, 401 `sin_sesion`.
- **R2**: WHEN un `admin` pide `PUT /api/v2/reglas/{clave}` con
  `umbral` o `activa` THE SYSTEM SHALL validar el umbral contra el rango de esa
  regla ([[design]]), guardarlo, registrar un evento en `bitacora_eventos`
  (actor, antes, después, sin regla proponente) y responder 200 con la regla.
  Un umbral fuera de rango, un cuerpo vacío o una `clave` desconocida responden
  400 `datos_invalidos` o 404 `no_encontrado` sin guardar nada.
- **R3**: WHILE la capacidad de escritura nativa está apagada THE SYSTEM SHALL
  responder a `PUT /api/v2/reglas/{clave}` con 503 `solo_lectura` y mensaje
  claro, sin validar el cuerpo; `GET /api/v2/reglas` sigue disponible.

### Evaluación periódica (job cada minuto)

- **R4**: WHILE la capacidad de escritura nativa está encendida THE SYSTEM SHALL
  evaluar cada 60 s las reglas `activa` sobre su alcance, con el reloj del motor
  y comprobando la capacidad en cada pasada. El job corre como
  `tracker_servicio` (11), sin `SET LOCAL ROLE tracker_app`: cada pasada toma el
  lado compartido del bloqueo de fase, relee la capacidad y escribe solo con
  funciones acotadas concedidas a `tracker_servicio` (sin `UPDATE` de negocio
  directo; el mismo DML sin sesión da `42501`).
  Dos ejecuciones no se pisan (bloqueo asesor de PostgreSQL: quien no lo obtiene
  omite la pasada sin error). IF una pasada falla por la base THEN THE SYSTEM
  SHALL dejarlo en la traza y seguir en el siguiente minuto sin detener el servidor.
- **R5**: WHEN la evaluación encuentra una condición cumplida sin alerta `activa`
  igual por clave de alcance estable (`regla_id` y `alcance`: `viaje:<id>`,
  `tramo:<id>` o `geo:<geo>`, también para tramos nulos) THE SYSTEM SHALL crear la alerta
  `activa` y, si la regla lo pide, su acción `pendiente`, más un evento en
  `bitacora_eventos` con la regla (sin usuario), escrito con el escritor de la 23 —
  `actor_id` nulo, `regla_proponente` con valor, solo `tracker_servicio` — que esta
  feature reutiliza (enmienda técnica del leader, 2026-12-16). El mismo disparo persistente no
  crea una segunda alerta ni una segunda acción, aunque el job corra dos veces o
  en dos réplicas.
- **R6**: IF el valor medido no cumple la condición de su regla THEN THE SYSTEM
  SHALL no disparar; WHEN la cumple según el comparador de esa regla en
  [[design]] (`>` para retrasos y conteos, `<` para cercanía de citas) THE SYSTEM
  SHALL disparar. Cada regla inicial tiene pruebas debajo, igual y encima de su
  límite, con el reloj fijo.
- **R7**: WHEN una evaluación encuentra que la condición de una alerta `activa`
  ya no se cumple THE SYSTEM SHALL marcarla `resuelta` (`resuelta_por: auto`)
  con un evento con la regla (sin usuario, con el mismo escritor de la 23 de R5),
  sin borrar su historial ni tocar su acción.
- **R8**: WHILE la capacidad de escritura nativa está apagada THE SYSTEM SHALL no
  correr el job. `GET /api/v2/alertas`, `GET /api/v2/acciones` y el resumen
  responden 200 con listas vacías; la web mantiene el aviso de que las acciones
  propuestas llegan con el motor.

### Alertas y acciones (solo monitoreo)

- **R9**: WHEN un usuario de monitoreo pide `GET /api/v2/acciones` THE SYSTEM
  SHALL responder 200 paginado (`limite`/`pagina` como en lectura, por omisión
  50/1) con las `pendiente` primero (por `creada_en` asc, desempate por `id`),
  filtros opcionales `estado`, `regla` y `viaje`, y cada acción con su alerta,
  folio, tramo, `tipo`, `parametros`, `estado` y decisión. Un rol cliente recibe
  403 `sin_permiso`.
- **R10**: WHEN un usuario de monitoreo pide `GET /api/v2/alertas` THE SYSTEM
  SHALL responder 200 paginado con filtros opcionales `estado` (`activa` por
  omisión), `regla` y `viaje`, y cada alerta con su regla, viaje, tramo, datos
  del disparo y estado. Un rol cliente recibe 403 `sin_permiso`.
- **R11**: WHEN un usuario de monitoreo pide `GET /api/v2/alertas/resumen`
  con `viajes=<ids>` (1–100, como en lectura) THE SYSTEM SHALL responder 200 con
  `{ "<viaje_id>": { "activas": <n>, "en_riesgo": <bool> } }` solo para viajes
  visibles y no `cancelado`. Sin `viajes` responde 400 `datos_invalidos`.
- **R12**: WHEN un usuario de monitoreo pide
  `POST /api/v2/acciones/{id}/aprobar` con una acción `pendiente` y
  `Idempotency-Key` UUID THE SYSTEM SHALL, en una sola transacción: revalidar
  condición, estado, papelera y versión; ejecutar la escritura que pide su `tipo`
  reutilizando `db::incidencias::alta` y `casos::monitoreo::aplicar` de
  `migracion-escritura-monitoreo` —que reciben la transacción— dentro de esa sola
  transacción (no los casos que abren la suya), o el caso de `mensajes-viaje`
  (23 R9, aviso en la conversación) (enmienda técnica del leader, 2026-12-16);
  marcar la acción `aprobada` y su alerta resuelta (`resuelta_por: decision`); y
  registrar el evento en `bitacora_eventos` con actor y regla (reutiliza los
  recibos de la 13, dueña: repetir el mismo UUID devuelve el resultado sin
  duplicar). El evento de la aprobación lleva a la persona que aprueba y la
  regla: el escritor de la 23 solo admite `actor_id` nulo con `regla_proponente`
  para `tracker_servicio`, así que si no lo permite, esta feature lo amplía para
  aceptar actor y regla en la transacción de sesión (enmienda técnica del leader,
  2026-12-16). Una acción no `pendiente` o una propuesta caducada responde 409
  `conflicto` sin escribir nada, con el mensaje sin «viaje» de la 15 (su R9):
  «Alguien cambió estos datos mientras los editabas. Vuelve a cargarlos y revisa
  tus cambios.», no el de `AppError::Conflicto` (enmienda técnica del leader,
  2026-12-16). Si un disparo involucra dos viajes
  (`citas_empalmadas`), se genera una acción por viaje con solo sus datos
  (mensaje, parámetros y evento nunca mezclan clientes; prueba con dos clientes
  en el mismo lugar). `reasignar_monitorista` trae los tramos elegibles en la
  propuesta y al aprobar valida el GEO actual y el destino. Con la capacidad
  apagada responde 503 `solo_lectura`.
- **R13**: WHEN un usuario de monitoreo pide
  `PATCH /api/v2/acciones/{id}` con `parametros` e `If-Match` con la `version`
  de una acción `pendiente` THE SYSTEM SHALL validarlos según su `tipo`
  ([[design]]), guardarlos (la `version` sube en 1), registrar
  el evento de edición con actor y regla, y responder 200 con la acción todavía
  `pendiente`. Parámetros inválidos responden 400 `datos_invalidos`; versión
  desactualizada o acción no `pendiente`, 409 `conflicto` con el mensaje sin
  «viaje» de la 15 definido en R12 (enmienda técnica del leader, 2026-12-16).
- **R14**: WHEN un usuario de monitoreo pide
  `POST /api/v2/acciones/{id}/descartar` con `motivo` opcional (hasta 500
  caracteres) e `If-Match` con la `version` de la acción THE SYSTEM SHALL marcar
  la acción `descartada` y cerrar su alerta
  (no vuelve a disparar hasta que la condición se limpie y reaparezca),
  registrar el evento con actor y regla, y responder 200. Un motivo más largo
  responde 400 `datos_invalidos`; versión desactualizada, 409 `conflicto` con el
  mensaje sin «viaje» de la 15 definido en R12 (enmienda técnica del leader,
  2026-12-16).
- **R15**: WHEN dos aprobaciones de la misma acción llegan a la vez THE SYSTEM
  SHALL ejecutar la escritura una sola vez: la primera confirma y la segunda
  responde 409 `conflicto` con la acción ya `aprobada` —con el mensaje sin
  «viaje» de R12 (enmienda técnica del leader, 2026-12-16)—, sin duplicar filas
  ni eventos.
- **R16**: WHILE un viaje no `cancelado` tiene al menos una
  alerta `activa` y no tiene retraso (`con_retraso` de lectura es falso) THE
  SYSTEM SHALL marcarlo `en_riesgo` en el resumen (R11), en los eventos SSE y
  en las pantallas 7–9 (chip «En riesgo», tono `riesgo`, ícono `TriangleAlert`).
  Mis viajes (10) no muestra el indicador: las alertas son internas de
  monitoreo y no se expone una proyección al cliente.
  Con retraso ya producido manda «Con retraso»: el retraso ocurrido gana a la
  predicción.

### Tiempo real (SSE para todos)

- **R17**: WHEN un usuario de monitoreo abre `GET /api/v2/eventos` con sesión
  en la cabecera `Authorization: Bearer` THE SYSTEM SHALL mantener un flujo SSE
  (`text/event-stream`, `Cache-Control: no-store`) con eventos `alerta`,
  `accion`, `planificacion` y `ping` (latido cada 15 s) en JSON con su tipo y
  sus ids (invalidación mínima, sin el contenido). Sin sesión válida responde
  401 antes de abrir el flujo; un rol cliente recibe 403; credenciales en la URL
  responden 400. No hay reenvío: al recibir un evento —y al (re)conectar— la
  web recarga la query que corresponda. Ante baja de rol (14 R12) el flujo se
  cierra. La fase no viaja por el SSE: la web la lee de `GET /api/v2/fase` con
  `useFase()` (11, dueña), que es la única consulta de fase de las pantallas que
  escriben.
- **R18**: WHILE la sesión de monitoreo está activa THE SYSTEM SHALL mantener
  un hook `useEventos` (`web/src/lib/tiempo-real/`) que ante `alerta` o `accion`
  invalida las queries de alertas, acciones, resumen, viajes y KPIs, y ante
  `planificacion` invalida las de notificaciones. La campana de
  `migracion-notificaciones` deja el sondeo de 30 s para planificaciones y usa
  este hook (su R16 queda sustituido; el motivo va en
  `progress/impl_motor-reglas.md`). Los mensajes de 23 mantienen su sondeo hasta
  existir evento y flujo autorizados.
- **R19**: WHEN el detector de `migracion-notificaciones` crea o amplía un lote (post-corte)
  THE SYSTEM SHALL publicar un evento `planificacion` con invalidación mínima
  (`tipo` + `lote_id`); la web recarga el `GET`. En convivencia no hay eventos (no corre ningún detector).

### Web de monitoreo

- **R20**: WHEN existe al menos una acción `pendiente` THE SYSTEM SHALL mostrar
  el panel del motor donde lo pone cada pantalla (Inicio, Despacho, detalle):
  tarjeta `acento` con el titular que corresponda («Riesgo de entrega» o el
  título de la propuesta), conteo «Por aprobar · N», filas que abren el diálogo
  y «Revisar propuestas» (principal, a Despacho). Este panel reemplaza al
  «Resumen de hoy» provisional de `pantalla-inicio` R9; sin pendientes muestra
  el `Vacio` «No hay acciones propuestas.».
- **R21**: WHEN el usuario abre una acción propuesta THE SYSTEM
  SHALL mostrar el `Dialogo` (reusado de `pantalla-inicio`) con miga
  `MOTOR DE REGLAS · <folio>`, título, explicación, los datos de la propuesta
  (comparativa y filas clave según su `tipo`), el aviso «La decisión quedará
  guardada en la bitácora.» y las acciones «Descartar» (destructivo), «Ver
  viaje» (borde) y «Aprobar» (negro), más «Editar» (enlace) que abre los campos
  editables del `tipo` (con `Casilla` de 13 donde aplique). `Esc` cierra y
  devuelve el foco; aprobar o descartar muestra el `Toast` (de 13)
  «Propuesta aprobada · registrada en la bitácora.» (o «descartada»).
- **R22**: WHEN un `admin` abre Administración THE SYSTEM SHALL
  mostrar la sección «Reglas» (ruta `_monitoreo/admin/reglas.tsx`, sobre el
  layout y las guardas de `migracion-administracion`) con una tabla construida
  con las primitivas de `shadcn/table` que usa la `Tabla` de 8, de regla,
  condición, umbral (con `Campo` de texto con `inputMode="numeric"` y su unidad,
  con validación de rango por regla; `Campo` no cambia) y `activa` (con
  `Interruptor` de 19) (enmiendas técnicas del leader, 2026-12-16); «Guardar»
  valida por fila, muestra el error junto al
  campo y confirma con `Toast` «Regla guardada.». Mientras `useFase()` (11)
  reporta solo lectura, umbral e `activa` quedan deshabilitados (sin pedir la
  fase por su cuenta). Un `monitorista` recibe el
  aviso sin permiso de Administración sin montar consultas.
- **R23**: WHEN se verifican Inicio, Despacho y el detalle a 1440 y 390 px con
  Playwright (config de `pantalla-inicio`) THE SYSTEM SHALL comprobar estructura
  contra `03-propuesta-motor-reglas.webp` (diálogo), el panel de `01-inicio.webp`
  y las acciones de `02-despacho.webp`, sin comparar píxeles: regiones, contraste
  AA con axe, sin desbordamiento horizontal y objetivos de 44 × 44. Las capturas
  quedan como artefacto (C11).
- **R24**: WHILE cargan panel, acciones o reglas THE SYSTEM SHALL mostrar
  `Esqueleto` sin saltos de layout; IF falla una consulta o un guardado THEN THE
  SYSTEM SHALL mostrar qué pasó junto a donde ocurrió con «Reintentar»,
  conservar lo capturado en el diálogo y en el admin, y no perder el foco.

### Seguridad y convivencia

- **R25**: WHILE la capacidad de escritura nativa está apagada THE SYSTEM SHALL
  responder 503 `solo_lectura` con mensaje claro a `PUT /api/v2/reglas/{clave}`,
  aprobar, editar y descartar, sin validar cuerpos ni abrir transacciones de
  escritura. Los `GET` de reglas, alertas, acciones, resumen y eventos siguen
  disponibles (listas vacías fuera del corte). El mecanismo es el de la 11
  (dueña): extractor `EscrituraNativa` tras la guarda de sesión/rol y antes del
  cuerpo, y `db::fase::confirmar_escritura` dentro de la transacción de
  escritura; `GET /api/v2/fase` es la única ruta de estado de fase. El
  importador y `tracker-api clerk sincronizar` se niegan con la capacidad
  encendida (mecanismo común de la 11, dueña, `progress/orden-api.md`).
- **R26**: WHEN se aplican las migraciones THE SYSTEM SHALL dar a `tracker_app`
  solo los permisos que necesita en `reglas`, `alertas` y `acciones_propuestas`
  (`SELECT` en las tres; `INSERT`/`UPDATE` donde el job y los casos escriben),
  con políticas RLS que, además de `tracker_usuario_actual()`, exigen monitoreo
  efectivo (y `admin` efectivo para escribir `reglas`). La prueba cubre
  `cliente_lector`, `cliente_editor`, `monitorista` y sesión sin filtro: ningún
  cliente lee ni escribe una fila ajena ni administra reglas. El job corre como
  `tracker_servicio`, sin `SET LOCAL ROLE tracker_app`: escribe solo mediante
  funciones acotadas `SECURITY DEFINER` de esta feature con `EXECUTE` concedido
  a `tracker_servicio`; la prueba deniega el mismo DML directo sin sesión
  (`42501`), también sobre tablas importadas.

## Entregables sin requisito EARS (los revisa el reviewer)

- **Migración prevista `0019_motor_reglas`** de esta feature + `db/migrations/README.md`:
  tablas `reglas` (con las 4 iniciales decididas, N43, y sus umbrales),
  `alertas` (columna `alcance` estable; única parcial en (`regla_id`, `alcance`)
  donde `activa`), `acciones_propuestas` (única por `alerta_id`; columna
  `version` para `If-Match`), funciones acotadas para `tracker_servicio`
  (R4/R26), grants y RLS de R26.
- **`docs/api-v2.md`** (de `migracion-lectura-viajes`): las rutas nuevas con
  parámetros, respuestas y errores; el parámetro nuevo `en_riesgo` de
  `GET /api/v2/viajes` (lo implementa esta feature; `migracion-lectura-viajes`
  (5) ya está cerrada (`done`), así que esta feature agrega el parámetro aditivo
  con sus pruebas, sin cambiar el resto de su contrato (enmienda técnica del
  leader, 2026-12-16)) y la regeneración de
  `web/src/lib/api/openapi.json` y `tipos.ts` (`pnpm generar:api`).
- **`docs/security.md`**, «Entradas externas»: una fila por ruta nueva (SSE con
  Bearer por streaming, sin registro del token y sin reenvío) y la
  nota de que ninguna acción se aplica sola: toda ejecución pasa por aprobar con
  sesión de monitoreo y queda en `bitacora_eventos` con actor y regla.
- **`docs/conventions.md`**: códigos nuevos si los hay (se reusan
  `datos_invalidos`, `conflicto`, `solo_lectura`, `sin_permiso`); el evento SSE
  y su hook en `web/src/lib/tiempo-real/`.
- **`docs/architecture.md`**: `domain/reglas/` (evaluar → disparos),
  `routes/reglas.rs` + `alertas.rs` + `acciones.rs` + `eventos.rs`, `db/reglas.rs`
  + `db/alertas.rs` (el módulo de base de alertas se escribe siempre
  `crate::db::alertas`, para no confundirlo con el emisor de Sentry,
  `crate::alertas`; enmienda técnica del leader, 2026-12-16), el job en `main.rs`,
  el canal SSE en `AppState` —en las pruebas ese canal se construye vacío
  (enmienda técnica del leader, 2026-12-16)— y `web/src/lib/tiempo-real/`.
- **`progress/impl_motor-reglas.md`**: el cambio a `migracion-notificaciones`
  R16 (sondeo → SSE), el parámetro `en_riesgo` agregado sobre
  `migracion-lectura-viajes` (5, ya cerrada), y la comparación de capturas con
  sus diferencias.
- **Pruebas aprobadas cuya expectativa cambia**, cada una con su motivo en
  `progress/impl_motor-reglas.md`: las de `migracion-notificaciones` R16
  (campana por SSE solo para planificaciones; mensajes mantienen sondeo) y, si
  comparan parámetros, las de listado de
  `migracion-lectura-viajes` (`en_riesgo` nuevo).

## Fuera de alcance

- Proponer rutas alternativas o «desvíos sugeridos» (descartado por el humano,
  product §9): ninguna regla, diálogo ni borrador habla de rutas, libramientos,
  kilómetros ahorrados ni ventanas de entrega (también fuera de alcance en §9).
- Posiciones GPS en vivo, mapa, velocidad, ETA y geocercas: `mapa-en-vivo` (20).
  Las reglas que los necesitan (`gps_silencio`, `detenido`, `cita_por_eta`)
  quedan definidas como huecos H1–H3 de [[design]], no implementadas.
- La conversación del viaje y su interfaz, y el aviso al operador por WhatsApp:
  `mensajes-viaje` (23). Aquí solo la ejecución de `avisar_cliente` contra su
  caso (23 R9 `publicar_aviso_regla`).
- La página Bitácora con filtros (`pantalla-bitacora`, 24): las decisiones del
  motor aparecen ahí solas porque quedan en `bitacora_eventos`.
- Crear tipos de regla nuevos desde el admin: el admin solo edita `umbral` y
  `activa` de las 4 reglas iniciales decididas (N43). Un tipo nuevo es otra feature.
- Campaña de avisos a clientes (`cliente_editor`/`cliente_lector`) y
  notificaciones push: solo monitoreo ve y decide; el cliente recibe el aviso
  en su conversación (23).
- Informes, KPIs históricos y comparativas («vs. la semana pasada»): sin
  histórico real no hay variaciones (visual-direction §7).
- Cambiar lecturas existentes salvo el parámetro aditivo `en_riesgo` (arriba):
  el resto del contrato de `migracion-lectura-viajes` no se toca.

## Decisiones (2026-12-16)

1. **Decidido el 2026-12-16 (recomendación aceptada, N43): el conjunto inicial
   son estas 4 reglas con estos umbrales.** Cada regla trae su alcance, su
   condición exacta y su acción (detalle en [[design]]); los umbrales se editan
   por admin después. Las marcadas «diferida» llegan con `mapa-en-vivo` (20),
   que trae posiciones y ETA.

   | Regla | Condición (comparador según [[design]]) | Acción propuesta | Decisión |
   |---|---|---|---|
   | `salida_tarde` | `salida_carga_real − salida_carga` > 30 min, tramo en curso | Abrir incidencia media «Salida de carga tardía» | **Incluir** (U = 30 min; es la de PLAN §6) |
   | `retraso_acumulado` | suma de retrasos de hitos reales > 45 min, viaje en curso con descarga pendiente | Avisar al cliente (borrador sin ETA) | **Incluir** (U = 45 min; sin ETA: usa retrasos ocurridos, no predicción) |
   | `citas_empalmadas` | 2+ citas de carga en el mismo lugar el mismo día con < 30 min entre ellas | Avisar al cliente (borrador con las citas) | **Incluir** (U = 30 min; sale de programados) |
   | `monitorista_saturado` | tramos activos de un GEO > 40 | Reasignar al GEO con menos carga (propuesto, editable) | **Incluir** (U = 40; es la de PLAN §6 y la del prototipo) |
   | `gps_silencio` (diferida) | `ahora − gps_timestamp` > 45 min, tramo en curso | Tarea: llamar al operador y validar el equipo | **Diferida** a 20 (sin posiciones en vivo el dato es ruidoso) |
   | `detenido` (diferida) | velocidad 0 fuera de geocerca > 20 min | Tarea: llamar al operador | **Diferida** a 20 (pide posiciones y geocercas) |
   | `cita_por_eta` (diferida) | ETA > fin de la ventana de entrega | Avisar nueva ETA al cliente | **Diferida** a 20 (pide ETA; la ventana además está fuera de alcance en product §9) |

2. **Decidido el 2026-12-16 (recomendación aceptada, N6): solo monitoreo ve y
   decide, y solo `admin` edita reglas** (R1–R2, R9–R14, R22). Un rol cliente
   recibe 403 en rutas y no ve panel, acciones ni admin; el `monitorista`
   decide acciones pero no toca umbrales (product §6).
3. **Decidido el 2026-12-16 (recomendación aceptada, N7): «Avisar al cliente»
   aprobado publica el aviso en la conversación del viaje** (R12). Al aprobar,
   el borrador (editable, con `Casilla` «incluir el detalle de los hitos») se
   publica vía `mensajes-viaje` (su R9 `publicar_aviso_regla`) y queda en
   `bitacora_eventos` con la regla. Sin ETAs, distancias ni ventanas
   (product §9). `mensajes-viaje` (23) se implementa antes de probar este tipo;
   el resto de la feature no depende de 23.
4. **Decidido el 2026-12-16 (recomendación aceptada, N8): el admin solo edita
   umbral y `activa` de las 4 iniciales, sin crear tipos nuevos** (R2, R22);
   un tipo nuevo es otra feature (con su regla, su acción y sus pruebas en el
   límite).
5. **Decidido el 2026-12-16 (recomendación aceptada, N44): editar cambia
   parámetros y descartar cierra con motivo opcional** (R13–R14). Editar guarda
   mensaje, GEO destino o severidad según el `tipo`, valida y la acción sigue
   `pendiente`; descartar pide motivo opcional (500) y la condición no vuelve a
   disparar hasta limpiarse y reaparecer.
6. **Decidido el 2026-12-16 (recomendación aceptada): «En riesgo» es alerta
   activa sin retraso, ganando «Con retraso»** (R11, R16). Viaje no cancelado
   con ≥1 alerta `activa` y sin retraso → «En riesgo»; con retraso ya producido
   → «Con retraso» (el retraso ocurrido manda). El indicador vive en las
   pantallas 7–9; Mis viajes (10) no muestra el indicador.

## Dato pendiente antes del despliegue (no bloquea esta spec)

- **Proveedor GPS (N39/N42):** qué proveedor entrega las posiciones, por qué
  canal y con qué costo/credenciales son datos que solo tiene el humano.
  Mientras tanto, las reglas que los necesitan (`gps_silencio`, `detenido`,
  `cita_por_eta`) quedan diferidas a `mapa-en-vivo` (20) y esta feature no las
  implementa ni falla por su ausencia.

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-16) — aprobada por el leader con la aprobación general del humano del 2026-12-16 (AGENTS.md §3): las preguntas quedaron decididas con la recomendación de `progress/preguntas-negocio.md`
