---
feature: "motor-reglas"
status: draft        # draft | approved
tags: [harness, spec]
---

# Diseño — [[motor-reglas]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Referencia de estructura: `docs/referencia/capturas/03-propuesta-motor-reglas.webp`
> (diálogo), panel en `01-inicio.webp`, acciones en `02-despacho.webp`;
> `docs/referencia/prototipo/web/` (`app.js` `review()`/`decision()`, `operacion.js`
> `actions()`, `datos.js` propuestas); reglas visuales en
> [[../../docs/visual-direction|visual-direction]] y detalle en
> [[../../docs/DISENO|DISENO]] («Acción propuesta», «Panel del motor de reglas»,
> «Diálogo», «Toast»). Datos: [[../migracion-lectura-viajes/requirements|migracion-lectura-viajes]];
> escrituras: [[../migracion-escritura-monitoreo/requirements|migracion-escritura-monitoreo]]
> (borrador); conversación: `mensajes-viaje` (23, en spec); reparto de piezas:
> `progress/pantallas-componentes.md`.

## Condiciones exactas de las 4 reglas iniciales (decisión N43, 2026-12-16)

Todas evalúan con el reloj del motor y el desfase de `America/Mexico_City` donde
haya fechas. Cada regla fija su comparador: `>` estricto para retrasos y
conteos, `<` para cercanía de citas (R6); las pruebas cubren debajo, igual y
encima. Severidad y textos en español de México, sin jerga (product §7).

| Clave | Alcance | Dispara si | Acción (`tipo` + parámetros iniciales) |
|---|---|---|---|
| `salida_tarde` | tramos `en_curso` | `salida_carga_real − salida_carga` > U1 (30 min) | `abrir_incidencia` `{tipo: "Salida de carga tardía", severidad: "media", notas: "…+N min…"}` |
| `retraso_acumulado` | viajes `en_curso` con descarga pendiente | Σ(max(0, real − programado) de hitos con real) > U2 (45 min) | `avisar_cliente` `{mensaje: borrador sin ETA, incluir_detalle: true}` |
| `citas_empalmadas` | tramos `pendiente`/`en_curso`, mismo `lugar_carga`, mismo día | existe un par con `\|cita_a − cita_b\|` < U3 (30 min), de clientes o viajes distintos | `avisar_cliente` `{mensaje: borrador con las dos citas}` |
| `monitorista_saturado` | GEO (`operador_monitoreo`) con tramos activos | conteo > U4 (40) | `reasignar_monitorista` `{de: GEO, a: GEO con menos carga (propuesto), tramo_ids: tramos elegibles}` |

Rangos de validación (R2): U1 5–240, U2 15–480, U3 5–120, U4 5–200 (minutos o
tramos según la regla). La `activa` de cada regla también se edita. La migración
de esta feature deja las 4 `activa` con estos umbrales.

## Decisiones técnicas

### Dónde vive cada cosa (capas)

- **Domain puro (`api/src/domain/reglas/`, R4–R7):** `evaluar(entradas) → Vec<Disparo>`,
  una función por regla con su condición y su alcance, sin `sqlx`, `axum` ni
  `tokio` (architecture: se prueban sin base, incluidos los límites de R6).
  `Disparo { regla, viaje_id, tramo_id, datos }`, serializable a `jsonb`.
- **Casos (`api/src/casos/reglas/`, un archivo por caso):** `evaluar_reglas`
  (job), `listar_acciones`, `listar_alertas`, `resumen_alertas`, `aprobar_accion`,
  `editar_accion`, `descartar_accion`, `actualizar_regla`. Llaman a `db/`; cada
  decisión registra su evento (con regla) en la misma transacción.
- **DB (`api/src/db/reglas.rs`, `api/src/db/alertas.rs`):** consultas con
  parámetros, sin SQL armado. La visibilidad y el retraso se reutilizan de
  `db/viajes.rs` (lectura) en vez de reescribirse. El módulo de base de alertas
  se cita siempre como `crate::db::alertas`, para no confundirlo con el emisor
  de Sentry, `crate::alertas` (enmienda técnica del leader, 2026-12-16).
- **Rutas (`api/src/routes/reglas.rs`, `alertas.rs`, `acciones.rs`, `eventos.rs`):**
  DTOs serde + `validator` + `utoipa`; extractor `UsuarioMonitoreo` en todas
  (401/403/2FA como lectura R1) y `UsuarioAdmin` en `PUT /api/v2/reglas/{clave}`;
  en las que escriben, el extractor `EscrituraNativa` de la 11 va después de la
  guarda de rol y antes del cuerpo, y `db::fase::confirmar_escritura` (11, dueña)
  se llama dentro de la transacción de escritura (11 design §6 «La guarda»):
  la fase se lee de la base vía `GET /api/v2/fase` (11 R20), nunca de una
  variable de entorno ni de otra ruta.
- **Filtro `en_riesgo` en `GET /api/v2/viajes`:** parámetro aditivo
  (`true`/`false`, formato de lectura R2): filtra viajes no `cancelado` con
  (o sin) alertas `activa`. Lo implementa esta feature sobre la consulta del
  listado; `migracion-lectura-viajes` (5) ya está cerrada (`done`), así que esta
  feature agrega el parámetro con sus pruebas, sin cambiar el resto de su
  contrato, y actualiza su `docs/api-v2.md` y la regeneración
  (`pnpm generar:api`) (enmienda técnica del leader, 2026-12-16).

### Job, idempotencia y reloj

- **Job en `main.rs` (R4):** `tokio::spawn` cada 60 s como `tracker_servicio`
  (11), sin `SET LOCAL ROLE tracker_app`; llama a
  `evaluar_reglas(&pool, ahora)` con el pool del servidor (fuera de
  `TransaccionDeUsuario`, igual que el detector de notificaciones y la tarea de
  atraso de la 11). Cada pasada toma el lado compartido del bloqueo de fase
  (`pg_advisory_xact_lock_shared` con `CLAVE_FASE` de la 11), relee la capacidad
  y omite si está apagada; el `pg_try_advisory_xact_lock` propio serializa
  pasadas entre réplicas: sin bloqueo, omite sin error.
- **Funciones acotadas para el job (R4, R26):** la migración de esta feature
  crea las funciones `SECURITY DEFINER` del motor (crear/resolver alerta y
  acción y registrar su evento) propiedad de un rol sin login y ajeno a las
  tablas, `search_path` fijo y sin `EXECUTE` público, con `EXECUTE` solo para
  `tracker_servicio`. El registro del evento sin usuario usa el escritor que
  crea `mensajes-viaje` (23) —`actor_id` nulo y `regla_proponente` con valor,
  solo para `tracker_servicio`—; esta feature lo reutiliza y no crea otro
  escritor para ese evento (enmienda técnica del leader, 2026-12-16). Sin sesión, el mismo DML directo da `42501` (también
  sobre las tablas importadas). `tracker_app` no escribe alertas ni acciones
  por DML directo fuera de los casos de sesión.
- **Dedupe (R5, R15):** clave de alcance estable `alcance` (`viaje:<id>`,
  `tramo:<id>` o `geo:<geo>`, también para tramos nulos); única parcial en
  `alertas(regla_id, alcance)` donde `activa` + única en
  `acciones_propuestas(alerta_id)`; aprobar usa
  `UPDATE ... WHERE estado = 'pendiente'` y comprueba filas afectadas (409 si 0).
  Las filas cerradas se conservan como registro hasta que la condición
  desaparece. Las pruebas cubren doble pasada, dos réplicas (lock) y doble clic.
- **Autorización del job y del detector (R4, R26):** corren como
  `tracker_servicio` (11, design §«Para las features siguientes»): sin
  `SET ROLE tracker_app`, con funciones `SECURITY DEFINER` acotadas y
  `EXECUTE` solo para ese rol; cada pasada toma el lado compartido del bloqueo
  de fase y relee la capacidad antes de confirmar. La prueba deniega el mismo
  DML directo sin sesión (`42501`).
- **Reloj (R6):** `AppState.reloj` (trait de `clerk::verificador`, como en
  lectura): `RelojDelSistema` en `main.rs`, fijo en pruebas (fecha ancla
  2026-12-11 12:00 `-06:00` donde aplique). En las pruebas se usa el `RelojFijo`
  ya existente (`api/tests/comun/clerk.rs`, con `reloj_en_fecha_ancla`), sin
  crear otro (enmienda técnica del leader, 2026-12-16).
- **Auto-resolución (R7):** cada pasada reevalúa las alertas `activa`; la que ya
  no cumple pasa a `resuelta` (`resuelta_por: auto`) con evento de la regla.
- **Tolerancia (R4):** error de base → `tracing::warn!` y siguiente minuto; el
  servidor HTTP no se ve afectado.

### Aprobar ejecuta escrituras ajenas sin duplicarlas (R12)

Cada `tipo` mapea a un caso existente, con sus validaciones y sus eventos; el
motor solo arma sus parámetros y añade la regla:

| `tipo` | Ejecuta (reusado) | Parámetros editables (R13) |
|---|---|---|
| `abrir_incidencia` | `db::incidencias::alta` de `migracion-escritura-monitoreo` (recibe la transacción; no su caso `guardar`, que abre la suya): alta `abierta` en el tramo (su R18) (enmienda técnica del leader, 2026-12-16) | `severidad` (`alta`/`media`/`baja`), `notas` |
| `reasignar_monitorista` | `casos::monitoreo::aplicar` de `migracion-escritura-monitoreo` (recibe la transacción de sesión): cambiar `operador_monitoreo` (su R10, GEO-01…GEO-06) (enmienda técnica del leader, 2026-12-16) | `a` (GEO destino válido y distinto), `tramo_ids` (tramos elegibles de la propuesta, activos del GEO `de`) |
| `avisar_cliente` | `mensajes-viaje` (23 R9 `publicar_aviso_regla`): publicar aviso en la conversación del viaje | `mensaje` (1–2000, solo datos de ese viaje), `incluir_detalle` (bool) |
| `tarea` | nada en la base (constancia humana); aprobar la marca aceptada | `texto` (1–500) — reservado a reglas futuras |

Todo en una transacción: escritura + acción `aprobada` + alerta resuelta +
evento con actor y regla (el `avisar_cliente` de `citas_empalmadas` se parte en
una acción por viaje, cada una solo con sus datos). El evento de la aprobación
lleva a la persona que aprueba y la regla: como el escritor de la 23 solo admite
`actor_id` nulo para `tracker_servicio`, esta feature lo amplía si hace falta
para aceptar actor y regla dentro de la transacción de sesión (enmienda técnica
del leader, 2026-12-16). Aprobar acepta
`Idempotency-Key` UUID y reutiliza los recibos de la 13 (dueña): repetir el
mismo UUID devuelve el resultado sin duplicar. Antes de ejecutar se revalidan
condición, estado, papelera y versión; propuesta caducada → 409 sin efectos. El
409 `conflicto` de aprobar, editar y descartar usa el mensaje sin «viaje» de la
15 (su R9) —«Alguien cambió estos datos mientras los editabas. Vuelve a
cargarlos y revisa tus cambios.»—, no el genérico de `AppError::Conflicto`
(enmienda técnica del leader, 2026-12-16). Si
el caso reusado rechaza (409/400), la acción sigue
`pendiente` y el error vuelve tal cual. Editar y descartar exigen `If-Match`
con la `version` de la acción (sube en 1 con cada edición); desactualizada →
409. La propuesta de `reasignar_monitorista` lista sus tramos elegibles y al
aprobar se valida que cada uno siga activo y con el GEO `de`.

### Diálogo, panel y admin (web)

- **Reuso (pantallas-componentes):** `Dialogo` de 7; `Toast` y `Casilla` de 13;
  `Interruptor` de 19 — la parte web de esta feature se implementa **después de la
  12, la 14, la 19 y la 23** (la 19 es dueña del `Interruptor` del admin; la 12,
  de la campana, y la 14, del layout y guardas del admin) (enmienda técnica del
  leader, 2026-12-16).
  Las primitivas de `shadcn/table` que usa la `Tabla` de 8 (enmienda técnica del
  leader, 2026-12-16), `Esqueleto`/`Vacio` de 7, `ChipEstado`/`Boton`/`Campo`/`Aviso`/
  `Tarjeta` de 6, cliente tipado y `useEventos` propio en `web/src/lib/tiempo-real/`
  (carpeta ya prevista en architecture).
- **Panel (R20):** `PanelReglas` en `lib/ui/` (tarjeta `acento`, sin degradado ni
  esfera): titular, «Por aprobar · N», filas (folio + título + chip `neutro`
  con el dato) que abren el diálogo, «Revisar propuestas» (principal → Despacho)
  y sin «Ver bitácora» hasta `pantalla-bitacora` (24). Reemplaza al «Resumen de
  hoy» provisional (7 R9): Inicio lo monta en su lugar cuando hay pendientes;
  sin pendientes, el `Vacio` de R20.
- **Diálogo (R21, captura 03):** `DialogoPropuesta` sobre `Dialogo`: miga
  `MOTOR DE REGLAS · <folio>`, título, explicación, comparativa y filas clave
  según `tipo` (sin rutas, km ni ventanas: product §9), aviso informativo «La
  decisión quedará guardada en la bitácora.», acciones «Descartar»
  (destructivo), «Ver viaje» (borde, enlace al detalle) y «Aprobar» (negro);
  «Editar» (enlace) alterna los campos del `tipo` (`Campo` de texto —con
  `inputMode="numeric"` donde el parámetro es un número, y validación de rango;
  `Campo` no cambia— y
  `Casilla` «incluir el detalle» para `avisar_cliente`) con errores junto al
  campo. `Esc` cierra y devuelve el foco; X con nombre accesible. Decisión →
  `Toast` negro con el nombre de la acción y «registrada en la bitácora».
- **Acción en Despacho (R20):** `AccionPropuesta` (folio con ícono, título,
  explicación, dato en chip `neutro`, «Revisar» negro, «Ubicar» borde → detalle
  del viaje en v1, mapa con 20, «Descartar» destructivo); resuelta: «… ·
  registrada en la bitácora».
- **Admin (R22):** `_monitoreo/admin/reglas.tsx` sobre el layout y las guardas
  de 14 (dependencia): tabla con las primitivas de `shadcn/table` de regla,
  condición (texto fijo), umbral (`Campo` de texto con `inputMode="numeric"` +
  unidad, con validación de rango por fila; `Campo` no cambia),
  `activa` (`Interruptor`); «Guardar» por fila (PUT), error junto al
  campo, `Toast` «Regla guardada.». Sin venue para crear tipos (fuera de alcance).
  (enmiendas técnicas del leader, 2026-12-16).
- **En riesgo en pantallas (R16):** `estados.ts` (7) gana entrada opcional
  `alertasActivas` (0 por omisión; no rompe a 7–9): con > 0 y sin retraso →
  «En riesgo» (`riesgo`/`TriangleAlert`). Las pantallas 7–9 piden
  `alertas/resumen` para sus viajes visibles y lo pasan al mapper; el SSE lo
  mantiene fresco. El KPI «En riesgo» de Inicio navega a
  `/despacho?en_riesgo=true` (filtro nuevo, arriba) y se agrega al arreglo
  `indicadores` de `FilaKpis` (componente de la 7), no en otro lugar (enmienda
  técnica del leader, 2026-12-16). Su número es el `total` de
  `GET /api/v2/viajes?en_riesgo=true&limite=1` con la fecha de Inicio: el mismo
  filtro que abre, así que el número y la lista nunca difieren. No se amplía
  `KpisDeHoy` (enmienda técnica del leader, 2026-12-16).

### SSE (R17–R19)

- **`GET /api/v2/eventos`:** `text/event-stream`, `no-store`, latido `: ping`
  cada 15 s, evento `{"tipo":"alerta"|"accion"|"planificacion",...ids}` con
  invalidación mínima (sin el contenido). Sesión solo en cabecera
  `Authorization: Bearer`; credenciales en la URL responden 400. Sin
  `Last-Event-ID`: al conectar o reconectar, la web recarga sus queries (el
  evento solo avisa). Ante baja de rol (14 R12) el flujo se cierra.
- **Emisión:** casos publican tras confirmar la transacción (alerta
  creada/resuelta, acción decidida, lote de notificaciones) con `NOTIFY` de
  PostgreSQL; cada réplica escucha y emite a sus suscriptores por su
  `broadcast::channel` en `AppState` (distribuye entre réplicas). Capacidad de
  emisión acotada; receptor lento pierde eventos viejos y recarga (documentado,
  no es error). El canal vive en `AppState`; en las pruebas el estado se
  construye con ese canal vacío, sin envíos (enmienda técnica del leader,
  2026-12-16). El flujo SSE se apoya en `tokio-stream` con su feature `sync` y
  en la feature `sync` de `tokio`, en la versión ya resuelta en `api/Cargo.lock`
  (`tokio-stream 0.1.19` pasa a dependencia directa; registrado en
  `docs/stack.md` §5) (enmienda técnica del leader, 2026-12-16).
- **Cliente:** `useEventos(mapaTipo→queryKeys)` con `fetch` y streaming
  (`ReadableStream`, no `EventSource`: no admite cabeceras) y
  `Authorization: Bearer` del `obtenerToken`; reconexión con retroceso, recarga
  al (re)conectar y revalidación de sesión y rol en cada (re)conexión (el flujo
  se cierra si el rol deja de ser monitoreo); 401 cierra la sesión una sola vez.
  La campana deja el sondeo
  para planificaciones (sustituye R16 de notificaciones, con motivo en `impl`);
  los mensajes de 23 mantienen su sondeo.
- **Fase (11):** el SSE no publica la fase. La web la lee solo de
  `GET /api/v2/fase` vía `useFase()` (11, dueña; clave `["fase"]`), que es la
  única consulta de fase de `MarcoApp` y de las pantallas que escriben
  (diálogo y admin de esta feature deshabilitan sus controles con ella).

### Seguridad: qué dispara y quién aprueba (para `docs/security.md`)

- Disparan datos, no personas: el job con el reloj del servidor sobre viajes y
  tramos visibles; ningún parámetro del usuario entra a la evaluación.
- Ninguna acción se aplica sola: toda ejecución nace de aprobar con sesión de
  monitoreo y deja evento con actor y regla; el descarte también queda.
- Entradas nuevas: `PUT reglas/{clave}` (umbral por rango, solo admin),
  `PATCH acciones/{id}` (parámetros por tipo), `motivo` (≤500), filtros de
  listado y `viajes=` del resumen (formato de lectura R2),
  `Idempotency-Key` en aprobar y `If-Match` con `version` en editar/descartar.
  El SSE no acepta credenciales en URL (400).
  Nada se concatena en SQL; `q` no existe aquí.

### Supuestos

- (supuesto) `gps_timestamp`/`gps_estado` de lectura no bastan para reglas de
  silencio: sin posiciones en vivo el dato es ruidoso; por eso `gps_silencio`
  se difiere a 20 aunque el campo exista. El proveedor GPS es un **dato
  pendiente antes del despliegue** (N39/N42): no bloquea esta spec.
- Eventos del motor: el escritor con regla lo crea `mensajes-viaje` (23) —
  `actor_id` nulo y `regla_proponente` con valor, solo para `tracker_servicio` —
  y esta feature lo reutiliza para los eventos sin usuario (job, R5/R7). Para
  los eventos de una persona (aprobar, editar, descartar), que llevan actor y
  regla, esta feature lo amplía si el escritor no lo permite (enmienda técnica
  del leader, 2026-12-16).
- Dependencia: `mensajes-viaje` (23) expone `publicar_aviso_regla` (su R9);
  18 lo reusa sin duplicarlo. Orden: la 18 va **después de la 12, la 14, la 19 y
  la 23** (enmienda técnica del leader, 2026-12-16); en `progress/orden-api.md`
  la secuencia de API es … → 14 → 12 → 19 → 23 → 18, así 23 va antes de probar
  `avisar_cliente`.

### Variables de entorno nuevas

Ninguna.

### Cambios a documentos y pruebas aprobados

- `docs/conventions.md`: nada nuevo (códigos reusados); el hook SSE en
  `web/src/lib/tiempo-real/`.
- `docs/security.md`: filas de las rutas nuevas (SSE con Bearer por streaming,
  rechazo de credenciales en URL con 400, revalidación al reconectar y cierre
  ante baja de rol; «ninguna acción se aplica sola»); sin riesgos nuevos que
  aceptar.
- `docs/stack.md` §6.3: nota de medición si el job lo pide (no se prevé).
- Pruebas: las de notificaciones R16 (sondeo → SSE) y, si comparan parámetros,
  las de listado de lectura (`en_riesgo` nuevo). Cada cambio con su motivo en
  `progress/impl_motor-reglas.md`.

### Para las features siguientes

- `mapa-en-vivo` (20): activa H1–H3 (reglas con posiciones/ETA); el mapa mini
  del panel y «Ubicar» al mapa llegan ahí; los minutos de retraso en etiquetas
  también.
- `mensajes-viaje` (23): expone publicar-aviso con regla (lo usa `avisar_cliente`).
- `pantalla-bitacora` (24): muestra las decisiones del motor sin cambios (ya
  están en `bitacora_eventos`); el enlace «Ver bitácora» del panel llega ahí.
- `migracion-corte` (17): enciende la capacidad (el motor arranca solo); retira
  el aviso provisional.
- Tipos de regla nuevos: otra feature (con condición, acción y pruebas en el
  límite); el admin no los crea desde la UI.

## Archivos afectados

- **domain:** `api/src/domain/reglas/{mod,evaluar,salida_tarde,retraso_acumulado,citas_empalmadas,monitorista_saturado}.rs`, `api/src/domain/reglas.rs`, `api/src/domain/mod.rs`.
- **application:** `api/src/casos/reglas/{evaluar_reglas,listar_acciones,listar_alertas,resumen_alertas,aprobar_accion,editar_accion,descartar_accion,actualizar_regla}.rs` (+ `mod.rs`).
- **db:** `api/src/db/{reglas,alertas}.rs`, `api/src/db/mod.rs`, `api/src/db/viajes.rs` (filtro `en_riesgo` aditivo + reuso de visibilidad).
- **routes:** `api/src/routes/{reglas,alertas,acciones,eventos}.rs`, `api/src/routes/mod.rs` (rutas + canal SSE en `AppState`), `api/src/error.rs` (nada nuevo: códigos reusados), `api/src/routes/viajes.rs` (parámetro `en_riesgo`, anotación utoipa).
- **resto API:** `api/src/main.rs` (job 60 s + canal en `AppState`; en las
  pruebas ese canal se construye vacío), `api/Cargo.toml` (dependencia directa
  `tokio-stream` con feature `sync` y feature `sync` de `tokio`; enmienda
  técnica del leader, 2026-12-16),
  `api/tests/{reglas_evaluacion,reglas_acciones,reglas_aislamiento,reglas_sse}.rs`,
  `api/tests/comun/clerk.rs` (se reusa su `RelojFijo` existente; no se crea
  `reloj.rs`) (enmienda técnica del leader, 2026-12-16).
- **migraciones:** migración prevista `0019_motor_reglas` de esta feature
  (tablas, funciones acotadas `SECURITY DEFINER` para `tracker_servicio` y RLS
  de R26) + `README.md`
  (dueñas 13 de `bitacora_eventos` y 11 de capacidad, `GET /api/v2/fase`,
  `tracker_servicio` y `SoloLectura`; dependencias).
- **web:** `web/src/lib/tiempo-real/{useEventos.ts,useEventos.test.ts}` (nuevo),
  `web/src/lib/ui/{PanelReglas,AccionPropuesta,DialogoPropuesta}.tsx` (+ pruebas),
  `web/src/routes/_monitoreo/{inicio,despacho}.tsx` (panel real + columna real),
  `web/src/routes/_monitoreo/admin/reglas.tsx` (nueva, sobre layout y guardas de
  14, dependencia), `web/src/lib/dominio/estados.ts`
  (parámetro opcional `alertasActivas`), pantallas 7–9 (chip En riesgo + resumen),
  `web/src/lib/api/fase.ts` de la 11 (`useFase()`, reusado sin pedir la fase por
  cuenta propia), `web/src/lib/ui/FilaKpis.tsx` (KPI «En riesgo» en su arreglo
  `indicadores`) (enmienda técnica del leader, 2026-12-16),
  `web/src/lib/notificaciones/CampanaNotificaciones.tsx` (SSE para
  planificaciones, sin sondeo),
  `web/e2e/motor-reglas.spec.ts` (1440/390 sobre config de 7).
- **docs:** `docs/api-v2.md`, `docs/security.md`, `docs/conventions.md`,
  `docs/architecture.md`; `AGENTS.md` §9.4 lo edita el leader si hay comando nuevo.
- **No toca:** `legacy/`, importador, `api/src/clerk/`, contratos de lectura
  salvo el parámetro aditivo.

## Alternativas descartadas

- **Evaluar en el `GET` o en triggers:** el `GET` lo consumen prefetch y reintentos
  (contención y escrituras fantasma, como en notificaciones); los triggers
  acoplan y no sirven en convivencia. Job Tokio cada 60 s, como el detector.
- **Motor en la escritura del viaje o en el importador:** 15/16 no existen y el
  importador es convivencia; desacoplar evita que un fallo de reglas bloquee
  altas o importaciones.
- **Una acción por tipo de escritura duplicada:** 13 y 23 ya validan y registran;
  duplicarlas partiría la regla de oro y la bitácora en dos. Se reusa la capa que
  recibe la transacción de la 13 (`db::incidencias::alta`,
  `casos::monitoreo::aplicar`) y el caso de la 23, no los casos que abren la
  suya (enmienda técnica del leader, 2026-12-16).
- **Resolver `avisar_cliente` por correo/WhatsApp Business/SMS directo:**
  product §9 lo deja fuera; sale por la conversación de 23 (y al operador por
  wa.me manual de 23). El borrador no promete ETAs ni distancias.
- **Rutas alternativas / desvío / ventanas de entrega:** descartados por el
  humano (product §9); ni siquiera como opción editable.
- **ETA calculada en la web (`ahora − descarga_programada`):** confunde retraso
  acumulado con predicción (criterio de `pantalla-inicio`); la ETA llega con 20.
- **SSE con cookie o con `Last-Event-ID` y reenvío:** la API ignora cookies
  (CSRF-free por diseño) y el reenvío obliga a guardar historial; el evento es
  aviso, la query es la verdad.
- **WebSocket en vez de SSE:** un tablero solo recibe; SSE es más simple y es
  lo que decidió el stack.
- **Campana con sondeo para siempre:** «hasta motor-reglas» (notificaciones,
  fuera de alcance): el sondeo gasta y llega tarde; SSE invalida al instante.
- **Crear tipos de regla desde el admin:** sin condición ni acción conocidas no
  hay pruebas en el límite; cada tipo nuevo es una feature.
- **En riesgo calculado en cada pantalla con `con_retraso`:** eso es retraso ya
  ocurrido, no riesgo (criterio de `pantalla-inicio`); el riesgo lo marca la
  alerta activa del motor.
