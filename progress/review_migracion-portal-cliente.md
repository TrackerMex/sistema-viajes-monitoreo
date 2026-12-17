# review: migracion-portal-cliente

Fecha: 2026-12-16
Versión revisada: `e235366`, rama `feat/migracion-portal-cliente` (base `570a849`)
**Veredicto del paso 1: CAMBIOS** (2 hallazgos bloquean, 6 medios, 9 bajos)

Alcance del paso 1: código de esta rama. `./init.sh` completo, Playwright completo y
la unión con la 14, la 24 y la 12 son del paso 2 y **no se han corrido**.

Las pruebas y sondas corrieron en una copia del commit fuera del worktree, contra
el PostgreSQL de `localhost:5435`. En el worktree solo se escribió este archivo.

## Resumen

La API resiste lo que más importaba. Por HTTP no encontré forma de que un
`cliente_editor` escriba lo real ni toque datos de otro cliente; la idempotencia,
los bloqueos, la fase y los cruces de medianoche tienen pruebas que fallan al
romper el código. Los dos bloqueos están en la pantalla «Planificar viaje»: programa
viajes en un día distinto del elegido y borra lo capturado.

| # | Gravedad | Requisito | Hallazgo |
|---|---|---|---|
| 1 | **Bloquea** | R53, R56, R57 | La «Fecha de inicio» no mueve las fechas de los horarios: el viaje se envía para hoy |
| 2 | **Bloquea** | R58, R9, R59, R62 | «Volver a cargar», una recarga fallida o un 503 borran lo capturado |
| 3 | Medio | R58 | El aviso del envío fallido queda fuera de la pantalla y sin foco |
| 4 | Medio | R48 | Con SQL como `tracker_app`, una tabla temporal engaña a las guardas de rol y cliente |
| 5 | Medio | R7, R25 | Corregir solo el folio pisa otros datos del despacho y el evento no lo dice |
| 6 | Medio | R52 | Si fallan los catálogos, dice «Este cliente no tiene unidades activas.» |
| 7 | Medio | R51, R60 | De «Corregir» a «Planificar viaje» por el riel se conserva el viaje anterior |
| 8 | Medio | R25, R47 | Dos protecciones sin prueba que las cuide: la cita del despacho y la política de alta |
| 9–17 | Bajo | varios | Ver abajo |

## Hallazgos que bloquean

### 1. La «Fecha de inicio» no mueve las fechas de los horarios (R53, R56, R57)

- **Dónde:** `web/src/routes/_cliente/-planificar/FormularioViaje.tsx:106` (el
  formulario nace con `tramoVacio(hoy)`, o sea con las cuatro fechas puestas) y
  `:408-425` (`alCambiarFechaInicio` solo propone si la fecha de salida de patio está
  vacía, y nunca lo está). `ResumenViaje.tsx:62-76` muestra solo horas.
- **Reproducción (ejecutada, con la ruta real):** hoy es 2026-12-16. Abrir
  `/planificar`, poner «Fecha de inicio» 18/12/2026, llenar folio, unidad, origen y
  destino, capturar solo las cuatro horas y elegir «Enviar a monitoreo». El `POST` sale
  con los cuatro horarios del **2026-12-16**, sin error. El resumen dice «Fecha de inicio
  18/12/2026» y horas sin fecha.
- **Por qué bloquea:** monitoreo recibe el viaje para otro día y nadie ve el aviso. R53
  pide que la fecha de cada horario se proponga con la fecha de inicio.
- **Por qué no lo vio la prueba:** la de R53 vacía las fechas a mano antes de cambiar la
  de inicio; lo dice su comentario (`FormularioViaje.test.tsx:1388`).
- **Corrección sugerida:** al cambiar la fecha de inicio, mover las fechas propuestas que
  la persona no haya tocado; avisar si la fecha de inicio no coincide con la primera
  salida; mostrar la fecha junto a las horas en el resumen. Probarlo sin vaciar campos.

### 2. Se pierde lo capturado al recargar el viaje o con un 503 (R58, R9, R59, R62)

R58 pide «conservar lo capturado» ante un error del envío. Hay tres caminos que lo borran,
los tres reproducidos:

- **2a.** En «Agregar tramo», un 409 `conflicto` ofrece «Volver a cargar». Al pulsarlo, el
  tramo nuevo (origen, horarios, instrucciones) queda vacío sin preguntar. Basta que
  monitoreo registre un real mientras el cliente captura.
  `FormularioViaje.tsx:740-760` (`form.reset(nuevos)`).
- **2b.** Si esa recarga falla por la red, `planificar.tsx:118` desmonta el formulario
  aunque ya había datos. «Reintentar» trae el viaje, pero la captura ya no existe.
- **2c.** Con un 503 `solo_lectura`, si el viaje cambió entretanto,
  `alResponderSoloLectura` (`planificar.tsx:147`) vuelve a pedir el viaje, llega otra
  versión y se borran la captura **y el aviso**, sin que la persona pulse nada.
- **Corrección sugerida:** al cambiar la versión, conservar el tramo nuevo (agregar) o los
  campos tocados (corregir) y refrescar solo lo demás; no desmontar si la consulta ya
  tiene `data`; no recargar el viaje por un 503. Una prueba por camino.
- `progress/migracion-portal-cliente/revision-web.md` dio por bueno el reinicio, pero solo
  consideró «Corregir».

## Hallazgos medios

### 3. El aviso del envío fallido no se ve (R58)

- **Dónde:** `FormularioViaje.tsx:819-829`, al principio de un formulario muy alto; el botón
  está al final.
- **Reproducción (Chromium):** enviar con la red caída. El aviso con «Reintentar» queda en
  y = −460 px a 1440×900 y en y = −1466 px a 390×844, y el foco cae en `BODY`.
- **Nota:** las pruebas de R58 solo comprueban que el texto exista.
- **Corrección:** poner el aviso junto al botón, o llevarle el foco y el desplazamiento.

### 4. Una tabla temporal engaña a las guardas (R48)

- **Dónde:** `db/migrations/0004_auth_roles.sql:197,205,219,240,248`. Las cinco funciones de
  las que depende la 0015 tienen `search_path = pg_catalog, public`, sin `pg_temp` al
  final, así que PostgreSQL busca primero en las tablas temporales. Nadie revoca `TEMP`.
- **Reproducción (SQL como `tracker_app`, sesión de un `cliente_lector`):** crear
  `accesos_efectivos` y `usuario_clientes` temporales y dar `SELECT` a `PUBLIC`.
  `tracker_rol_actual()` pasa a `cliente_editor` y los clientes a `[1,2]`; funcionan
  `tracker_prog_insertar_viaje` y `tracker_prog_actualizar_folio` sobre el cliente 1, y
  el `INSERT` en sus `unidades`. Con un `admin` falso, `UPDATE viaje_tramos SET
  salida_patio_real` cambia una fila.
- **Alcance real:** exige SQL arbitrario como `tracker_app`; ninguna ruta lo permite. Quien
  lo tuviera también podría cambiar `tracker.usuario_id` (comprobado). Es código de la
  feature 4, pero R48 promete que la base lo impide «aunque la API tuviera un error». Las
  funciones propias de la 0015 sí llevan `pg_temp` al final.
- **Corrección:** en la 0015, `ALTER FUNCTION … SET search_path = pg_catalog, public,
  pg_temp` para esas cinco y para `tracker_origen_visible` (`0005_lectura_viajes.sql:52`);
  revisar `tracker_huella_papelera` (`0010_papelera.sql:26`), y revocar `TEMP` a `PUBLIC`.
  Agregar la prueba. Corregir `design.md:263`, que describe el valor sin `pg_temp`.

### 5. Corregir solo el folio pisa el despacho sin decirlo (R7, R25)

- **Dónde:** `db/migrations/0015_portal_cliente.sql:270-282` escribe todas las columnas del
  despacho con los datos del tramo; `api/src/casos/viajes/corregir_programacion.rs:380-398`
  calcula el evento comparando el tramo, no el despacho.
- **Reproducción:** con un despacho que difería de su tramo (lugar de carga «Andén 4»,
  instrucciones «Llamar antes», cita 15 min después), `PATCH {"folio":"F-2"}` da 200. El
  despacho queda sin lugar ni instrucciones y con la cita del tramo. El evento
  `despacho_corregido` y `planificador_campos_editados` solo nombran `folio`.
- **Corrección:** escribir en el despacho solo los campos que cambian, o leer el despacho
  antes y registrar su antes y después reales.

### 6. Un fallo de red se presenta como catálogo vacío (R52)

- **Dónde:** `DatosGenerales.tsx:51-52,136,162`; `FormularioViaje.tsx:858` pasa
  `cargandoCatalogos` en falso también cuando la consulta falla.
- **Reproducción:** con `GET /unidades` en 500, dice «Este cliente no tiene unidades
  activas.» y enlaza a «Unidades», sin «Reintentar». Igual con operadores.
- **Corrección:** distinguir el error y ofrecer «Reintentar».

### 7. El formulario conserva el viaje anterior al cambiar de modo (R51, R60)

- **Dónde:** `planificar.tsx:138` (sin `key`) y `FormularioViaje.tsx:1010,1046`
  (`permitirRef` queda en verdadero).
- **Reproducción:** en `/planificar?viaje=201&modo=corregir`, elegir «Planificar viaje» en
  el riel. La dirección pasa a `/planificar`, pero siguen el folio TN-48340 y sus tramos,
  ahora en modo crear. Si había cambios y se eligió «Salir sin enviar», también se
  conservan, y la siguiente salida con cambios **ya no pregunta**.
- **Corrección:** `key` con modo e id del viaje.

### 8. Dos protecciones sin prueba que las cuide (R25, R47)

Al romper el código, las pruebas siguieron en verde y el efecto se confirmó con una sonda:

- **R25:** quitar `cita_carga` de `tracker_prog_actualizar_despacho` deja 21/21 en
  `portal_cliente_tramos`. El despacho conserva la cita vieja (09:00 contra 09:30 del
  tramo). La prueba compara el evento, no las columnas del despacho.
- **R47:** quitar el filtro de cliente de la política de alta de los catálogos deja 11/11.
  Sin ese filtro, un editor del cliente 2 inserta unidades y operadores del cliente 1. La
  prueba no lo nota porque su `INSERT … RETURNING` falla por la política de lectura.
- **Corrección:** comparar las cuatro columnas de horario del despacho con las del tramo, e
  intentar el alta ajena sin `RETURNING`.

## Hallazgos bajos

Los 9 a 16 se reprodujeron; el 17 agrupa lo que solo leí.

9. **R4/R5. Un decimal en un campo reservado da 400 en vez de 403.**
   `{"vacio_real":12.5}`, `{"gps_latitud":19.43}` o `{"estado":1.5}` responden «no puede
   ser un número decimal»; una clave reservada repetida también da 400. R4 dice que el 403
   prevalece. No se escribe nada. `api/src/routes/envio.rs:253-283`.
10. **R1/R6. 500 si cambian el rol a media petición.** Si la persona pasa a
    `cliente_lector` mientras su petición espera un bloqueo, responde 500 `error_interno`.
    Revierte todo. Al quitarle el cliente o desactivar la cuenta da 404 limpio. Convertir
    el `42501` en 403. `api/src/error.rs:322`.
11. **R58. En «crear», «Volver a cargar» pide `GET /api/v2/viajes/undefined`** y no
    refresca unidades ni operadores. `planificar.tsx:146`.
12. **R58. El error de empalme no se quita al cambiar de unidad.** Tras «El operador Juan
    Pérez ya tiene…», elegir otra unidad cambia el operador a Ana Torres y el error de Juan
    Pérez sigue en el campo. `FormularioViaje.tsx:461`. Además, ninguna prueba web cuida
    que ese 409 caiga en «Operador»: al forzarlo a «Unidad» pasaron las 272.
13. **R56. Si falla `GET /empalmes`, «Comprobando disponibilidad…» no termina.** Seguía
    igual tras 9.5 s. Con respuesta normal funciona. `FormularioViaje.tsx:329`.
14. **R63, C11. La lista de rutas tiene una falla seria de axe («list»).**
    `<ul aria-label="Rutas guardadas">` contiene `<p>` (`BuscadorRutaFrecuente.tsx:98-102,149`)
    y los resultados no se anuncian. El e2e corre axe con la lista cerrada.
15. **R63. Al quitar un tramo, el foco cae en `BODY`.** Llevarlo al tramo anterior o a
    «Agregar tramo».
16. **R60. El navegador frena al recargar o cerrar aunque no haya cambios.** `useBlocker`
    activa `beforeunload` siempre. `FormularioViaje.tsx:1013`.
17. **Solo por lectura:**
    - al quitar un tramo intermedio, los errores y los campos tocados quedan en el número
      equivocado (`FormularioViaje.tsx:114,117,908`, `key={indice}`);
    - Mis viajes ofrece «Agregar tramo» en viajes terminados (`mis-viajes.tsx:166`) y la API
      lo rechaza después de capturar;
    - el envío de Planificar no tiene tope de tiempo, y el de catálogos sí (20 s);
    - en los diálogos de catálogo, «Recargar datos» tras un 409 descarta lo escrito;
    - `viaje_corregido` no está en la lista de eventos de `design.md` §5;
    - `traceability.md` y `design.md` siguen en `status: draft`.

## Qué comprobé ejecutando

**Pruebas de la feature, en la copia:**

| Archivo | Resultado |
|---|---|
| `portal_cliente_aislamiento` | 4/4 |
| `portal_cliente_catalogos` | 21/21 |
| `portal_cliente_cobertura` | 12/12 |
| `portal_cliente_concurrencia` | 12/12 |
| `portal_cliente_contrato` | 1/1 |
| `portal_cliente_lecturas` | 7/7 |
| `portal_cliente_paridad` | 27/27 |
| `portal_cliente_permisos` | 7/7 |
| `portal_cliente_programar` | 17/17 |
| `portal_cliente_tramos` | 21/21 |
| Vitest: portal, `lib/api`, `lib/dominio` y Mis viajes | 272/272 |
| Playwright: solo las dos pruebas de R60 a 1440 px | 2/2 |

**Código roto a propósito: 27 cambios (16 en la API y la 0015, 11 en la web).**

| Resultado | Cambios |
|---|---|
| Su prueba falla, como debe (22) | API: R2 fase en la transacción, R4 campo `gps_*`, R4/R48 permiso sobre `salida_patio_real`, R8 huella del recibo, R9 versión, R10 bloqueos, R14 enlace de tramos, R16 fecha pasada, R17 operador, R19 folio, R26 ventana, R26/R43 día en UTC. Web: R50 lector, R53 fecha propuesta, R57 foco, R57/R58 clave repetida, R59 botón, R60 preguntar al salir (solo Playwright; Vitest no lo nota), R61 duplicar, R62 ventana, R62 cuerpo mínimo, R66 reintento |
| Pasa en verde: prueba insuficiente (3) | R25 cita del despacho y R47 política de alta (hallazgo 8); R58 empalme del operador (hallazgo 12) |
| Pasa en verde: queda otra barrera (2) | R48 sin la guarda de `tracker_prog_exigir`, porque las políticas RLS también exigen al editor; R47 sin el filtro explícito en unidades, porque RLS lo cubre. Ninguna prueba cuida esa primera barrera |

**Intentos que la API y la base rechazaron bien:**

- Papelera, viaje ajeno e inexistente dan el mismo 404, con el mismo cuerpo.
- Por SQL directo, el editor no puede poner un operador ajeno, cambiar `cliente_id`,
  insertar en otro cliente, borrar, leer `usuarios`, cambiar la fase, borrar recibos ni
  registrar `estado_cambiado`. `salida_patio_real` cambia 0 filas.
- `tracker_prog_*` sobre otro cliente, o una unidad ajena o dada de baja, da `42501`.
- Nota: por SQL directo el editor sí puede dar de baja una unidad de su cliente
  (`UPDATE unidades SET activo = false`). Ninguna ruta lo ofrece.

**Solo por lectura:** los textos de las pantallas, el diseño a 390 px (salvo la posición del
aviso del hallazgo 3) y los diálogos de Unidades y Contactos.

## Checklist C2 — Estado coherente
- [x] Solo 1 feature `in_progress` (la 15)
- [x] `progress/current.md` actualizado

## Checklist C3 — Arquitectura
- [x] `domain` sin imports de SQLx, Axum ni Tokio
- [x] Los casos no usan Axum ni escriben SQL; el SQL está en `db/`
- [x] Las rutas no consultan la base por su cuenta

## Checklist C4 — TDD
- [x] Cada R<n> tiene al menos una prueba citada (67 filas, 0 citas inexistentes)
- [ ] Las pruebas protegen lo que dicen: fallan R53 (hallazgo 1), R25 y R47 (hallazgo 8)
- [ ] 68 citas llevan en el nombre otro R-id, no el de su fila (p. ej. R7, R17, R65–R67)
- [ ] Prueba primero en el historial: no se puede comprobar, porque pruebas y código van
      en los mismos commits. Las casillas de `tasks.md` siguen sin marcar

## Checklist C5 — Trazabilidad
- [x] Sin filas «pendiente»; los 20 commits citados están en la rama
- [x] Commits con formato y R-ids

## Checklist C6 — Spec aprobada
- [x] `requirements.md` con `status: approved` y casilla marcada (aprobación delegada)

## Checklist C7 — Sin código huérfano
- [x] N/A: no reemplaza código de la app nueva

## Checklist C8 — Seguridad
- [x] `audit-deps`: 0 hallazgos en Cargo y pnpm. Los dos `composer.lock` de `legacy/` no
      se auditaron porque falta `composer`
- [x] Sin secretos en el diff
- [x] Entradas nuevas validadas y anotadas en `docs/security.md`
- [x] Autorización y pruebas de acceso denegado en las operaciones nuevas
- [ ] Guardas de la base: hallazgo 4

## Checklist C9 — Stack y dependencias
- [x] `@tanstack/react-form` 1.33.6 y `zod` 4.6.7, previstas en `AGENTS.md` §9.2, con
      versión exacta y lockfile
- [x] `stack-check` sin avisos

## Checklist C10 — Formato del código
- [x] `scripts/format --check`: formato al día. El SQL no tiene formateador; la 0015 se lee bien

## Checklist C11 — Producto y diseño propios
- [x] Sin colores sueltos ni valores fuera de los tokens en las líneas añadidas
- [x] Estados con ícono y texto; textos en español de México
- [ ] Estados de la spec: hallazgos 3, 6 y 13
- [ ] Accesibilidad: hallazgos 3, 14 y 15

## Pendiente para el paso 2
- `./init.sh` y Playwright completos sobre la unión.
- Repetir las reproducciones de los hallazgos 1 a 8 sobre la versión corregida.
- Que la 0015 no choque con las migraciones y permisos de la 14, la 24 y la 12.

## Output de ./init.sh

No se corrió: es del paso 2.
