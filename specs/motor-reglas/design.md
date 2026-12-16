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

## Condiciones exactas de las 4 reglas iniciales (pregunta 1)

Todas evalúan con el reloj del motor y el desfase de `America/Mexico_City` donde
haya fechas. `>` es estricto; `== umbral` no dispara (R6). Severidad y textos en
español de México, sin jerga (product §7).

| Clave | Alcance | Dispara si | Acción (`tipo` + parámetros iniciales) |
|---|---|---|---|
| `salida_tarde` | tramos `en_curso` | `salida_carga_real − salida_carga` > U1 (30 min) | `abrir_incidencia` `{tipo: "Salida de carga tardía", severidad: "media", notas: "…+N min…"}` |
| `retraso_acumulado` | viajes `en_curso` con descarga pendiente | Σ(max(0, real − programado) de hitos con real) > U2 (45 min) | `avisar_cliente` `{mensaje: borrador sin ETA, incluir_detalle: true}` |
| `citas_empalmadas` | tramos `pendiente`/`en_curso`, mismo `lugar_carga`, mismo día | existe un par con `\|cita_a − cita_b\|` < U3 (30 min), de clientes o viajes distintos | `avisar_cliente` `{mensaje: borrador con las dos citas}` |
| `monitorista_saturado` | GEO (`operador_monitoreo`) con tramos activos | conteo > U4 (40) | `reasignar_monitorista` `{de: GEO, a: GEO con menos carga (propuesto)}` |

Rangos de validación (R2): U1 5–240, U2 15–480, U3 5–120, U4 5–200 (minutos o
tramos según la regla). La `activa` de cada regla también se edita. El seed de
la migración deja las 4 `activa` con estos umbrales.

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
  `db/viajes.rs` (lectura) en vez de reescribirse.
- **Rutas (`api/src/routes/reglas.rs`, `alertas.rs`, `acciones.rs`, `eventos.rs`):**
  DTOs serde + `validator` + `utoipa`; extractor `UsuarioMonitoreo` en todas
  (401/403/2FA como lectura R1) y `UsuarioAdmin` en `PUT /api/v2/reglas/{clave}`;
  guardas antes de validar el cuerpo; capacidad de escritura antes de escribir
  (orden de `migracion-notificaciones` design §1).
- **Filtro `en_riesgo` en `GET /api/v2/viajes`:** parámetro aditivo
  (`true`/`false`, formato de lectura R2): filtra viajes no `cancelado` con
  (o sin) alertas `activa`. Lo implementa esta feature sobre la consulta del
  listado; coordina R2/R7 y pruebas de `migracion-lectura-viajes` (aún
  `in_progress`), su `docs/api-v2.md` y la regeneración (`pnpm generar:api`).

### Job, idempotencia y reloj

- **Job en `main.rs` (R4):** `tokio::spawn` cada 60 s cuando la capacidad está
  encendida; llama a `evaluar_reglas(&pool, ahora)` fuera de `TransaccionDeUsuario`
  (igual que el detector de notificaciones). `SELECT pg_try_advisory_xact_lock`
  con constante propia: sin bloqueo, omite la pasada.
- **Dedupe (R5, R15):** única parcial en `alertas(regla_id, viaje_id, tramo_id)`
  donde `activa` + única en `acciones_propuestas(alerta_id)`; aprobar usa
  `UPDATE ... WHERE estado = 'pendiente'` y comprueba filas afectadas (409 si 0).
  Las pruebas cubren doble pasada, dos réplicas (lock) y doble clic.
- **Reloj (R6):** `AppState.reloj` (trait de `clerk::verificador`, como en
  lectura): `RelojDelSistema` en `main.rs`, fijo en pruebas (fecha ancla
  2026-12-11 12:00 `-06:00` donde aplique).
- **Auto-resolución (R7):** cada pasada reevalúa las alertas `activa`; la que ya
  no cumple pasa a `resuelta` (`resuelta_por: auto`) con evento de la regla.
- **Tolerancia (R4):** error de base → `tracing::warn!` y siguiente minuto; el
  servidor HTTP no se ve afectado.

### Aprobar ejecuta escrituras ajenas sin duplicarlas (R12)

Cada `tipo` mapea a un caso existente, con sus validaciones y sus eventos; el
motor solo arma sus parámetros y añade la regla:

| `tipo` | Ejecuta (reusado) | Parámetros editables (R13) |
|---|---|---|
| `abrir_incidencia` | `migracion-escritura-monitoreo`: alta `abierta` en el tramo (su R18) | `severidad` (`alta`/`media`/`baja`), `notas` |
| `reasignar_monitorista` | `migracion-escritura-monitoreo`: cambiar `operador_monitoreo` (su R10, GEO-01…GEO-06) | `a` (GEO destino válido y distinto) |
| `avisar_cliente` | `mensajes-viaje` (23): publicar aviso en la conversación del viaje | `mensaje` (1–2000), `incluir_detalle` (bool) |
| `tarea` | nada en la base (constancia humana); aprobar la marca aceptada | `texto` (1–500) — reservado a reglas futuras |

Todo en una transacción: escritura + acción `aprobada` + alerta resuelta +
evento con actor y regla. Si el caso reusado rechaza (409/400), la acción sigue
`pendiente` y el error vuelve tal cual.

### Diálogo, panel y admin (web)

- **Reuso (pantallas-componentes):** `Dialogo` de 7; `Toast` y `Casilla` de 13;
  `Interruptor` de 19 — la parte web de esta feature se implementa **después de 19**
  (dueña del `Interruptor` del admin).
  `Tabla` de 8, `Esqueleto`/`Vacio` de 7, `ChipEstado`/`Boton`/`Campo`/`Aviso`/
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
  «Editar» (enlace) alterna los campos del `tipo` (`Campo` numérico/texto y
  `Casilla` «incluir el detalle» para `avisar_cliente`) con errores junto al
  campo. `Esc` cierra y devuelve el foco; X con nombre accesible. Decisión →
  `Toast` negro con el nombre de la acción y «registrada en la bitácora».
- **Acción en Despacho (R20):** `AccionPropuesta` (folio con ícono, título,
  explicación, dato en chip `neutro`, «Revisar» negro, «Ubicar» borde → detalle
  del viaje en v1, mapa con 20, «Descartar» destructivo); resuelta: «… ·
  registrada en la bitácora».
- **Admin (R22):** `_monitoreo/admin/reglas.tsx` sobre el layout y las guardas
  de 14: `Tabla` con regla, condición (texto fijo), umbral (`Campo` numérico +
  unidad), `activa` (`Interruptor`); «Guardar» por fila (PUT), error junto al
  campo, `Toast` «Regla guardada.». Sin venue para crear tipos (fuera de alcance).
- **En riesgo en pantallas (R16):** `estados.ts` (7) gana entrada opcional
  `alertasActivas` (0 por omisión; no rompe a 7–10): con > 0 y sin retraso →
  «En riesgo» (`riesgo`/`TriangleAlert`). Las pantallas piden
  `alertas/resumen` para sus viajes visibles y lo pasan al mapper; el SSE lo
  mantiene fresco. El KPI «En riesgo» de Inicio navega a
  `/despacho?en_riesgo=true` (filtro nuevo, arriba).

### SSE (R17–R19)

- **`GET /api/v2/eventos`:** `text/event-stream`, `no-store`, latido `: ping`
  cada 15 s, evento `{"tipo":"alerta"|"accion"|"planificacion","viaje_id":…,
  ...ids}`. Sesión por `Authorization: Bearer` o `?token=` (verificado igual;
  el token no se registra en trazas; fila en `docs/security.md`). Sin `Last-Event-ID`:
  al conectar o reconectar, la web recarga sus queries (el evento solo avisa).
- **Emisión:** un `broadcast::channel` en `AppState`; casos publican tras
  confirmar la transacción (alerta creada/resuelta, acción decidida, lote de
  notificaciones). Capacidad de emisión acotada; receptor lento pierde eventos
  viejos y recarga (documentado, no es error).
- **Cliente:** `useEventos(mapaTipo→queryKeys)` con `EventSource` y `?token=`
  del `obtenerToken`; reconexión con retroceso; 401 cierra la sesión una sola
  vez. La campana deja el sondeo (sustituye R16 de notificaciones, con motivo en
  `impl`).

### Seguridad: qué dispara y quién aprueba (para `docs/security.md`)

- Disparan datos, no personas: el job con el reloj del servidor sobre viajes y
  tramos visibles; ningún parámetro del usuario entra a la evaluación.
- Ninguna acción se aplica sola: toda ejecución nace de aprobar con sesión de
  monitoreo y deja evento con actor y regla; el descarte también queda.
- Entradas nuevas: `PUT reglas/{clave}` (umbral por rango, solo admin),
  `PATCH acciones/{id}` (parámetros por tipo), `motivo` (≤500), filtros de
  listado y `viajes=` del resumen (formato de lectura R2), `?token=` del SSE.
  Nada se concatena en SQL; `q` no existe aquí.

### Supuestos

- (supuesto) `gps_timestamp`/`gps_estado` de lectura no bastan para reglas de
  silencio: sin posiciones en vivo el dato es ruidoso; por eso `gps_silencio`
  se difiere a 20 aunque el campo exista.
- (supuesto) `bitacora_eventos` de 13 acepta eventos del motor con usuario NULL
  y `regla_id`: el job no tiene sesión. Si 13 (borrador) lo cierra de otra
  forma, se ajusta este diseño antes de implementar.
- (supuesto) `mensajes-viaje` (23, en spec) expone caso o ruta para publicar el
  aviso con regla; 18 lo reusa sin duplicarlo. Orden recomendado: 23 antes de
  probar `avisar_cliente`.

### Variables de entorno nuevas

Ninguna.

### Cambios a documentos y pruebas aprobados

- `docs/conventions.md`: nada nuevo (códigos reusados); el hook SSE en
  `web/src/lib/tiempo-real/`.
- `docs/security.md`: filas de las rutas nuevas (con `?token=` y «ninguna
  acción se aplica sola»); sin riesgos nuevos que aceptar.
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
- **resto API:** `api/src/main.rs` (job 60 s + canal), `api/tests/{reglas_evaluacion,reglas_acciones,reglas_aislamiento,reglas_sse}.rs`, `api/tests/comun/reloj.rs` (reloj fijo, si no existe).
- **migraciones:** `db/migrations/NNNN_motor_reglas.sql` (número al implementar) + `README.md`.
- **web:** `web/src/lib/tiempo-real/{useEventos.ts,useEventos.test.ts}` (nuevo),
  `web/src/lib/ui/{PanelReglas,AccionPropuesta,DialogoPropuesta}.tsx` (+ pruebas),
  `web/src/routes/_monitoreo/{inicio,despacho}.tsx` (panel real + columna real),
  `web/src/routes/_monitoreo/admin/reglas.tsx` (nueva), `web/src/lib/dominio/estados.ts`
  (parámetro opcional `alertasActivas`), pantallas 7–10 (chip En riesgo + resumen),
  `web/src/lib/notificaciones/CampanaNotificaciones.tsx` (SSE, sin sondeo),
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
  duplicarlas partiría la regla de oro y la bitácora en dos. Se reusan sus casos.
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
