# Puesta al día del reparto de la 16 (importar e informes)

Alcance: solo lectura. Estado verificado hoy — `main` en `54f0e22`, la 15 en
`8ec3f39` (worktree `portal-15`), la 12+24 en `002eff8` (worktree
`notificaciones-12`). La premisa del encargo es que la 16 arranca sobre un
`main` futuro con 14, 12, 24 y 15 ya unidas: hoy la 14 **ya está** en `main`
(migración `0012_administracion.sql` es la última) y las otras tres están
solo en sus worktrees. Nada de lo de abajo supone merges hechos.

## 1. Dónde está hoy cada pieza que el reparto da por hecha

| Pieza | Dónde está hoy (archivo, línea, firma) | Estado |
|---|---|---|
| `tracker_prog_*` (15) | `portal-15:db/migrations/0015_portal_cliente.sql:116` `tracker_prog_exigir(cliente bigint) RETURNS void`; `:129` `tracker_prog_exigir_viaje(viaje bigint) RETURNS bigint`; `:141` `tracker_prog_insertar_viaje(cliente, unidad, folio_nuevo, inicio, fin) RETURNS bigint`; `:159` `tracker_prog_insertar_tramo(viaje, numero, ruta…, salida_patio_nueva, cita_carga_nueva, salida_carga_nueva, descarga_nueva, requiere_regreso, regreso_nuevo) RETURNS bigint`; `:198` `…_actualizar_folio`, `:208` `…_actualizar_fechas`, `:220` `…_insertar_despacho(tramo, creado)`, `:246` `…_actualizar_despacho`, `:180` `…_actualizar_tramo`, `:288` `tracker_prog_firma(origen, lugar_carga, destino)`, `:327` `…_registrar_ruta`, `:384` `…_ocultar_ruta`. Owner `tracker_programacion` (sin login), `SECURITY DEFINER`, `search_path` fijo, `REVOKE … FROM PUBLIC` y `GRANT EXECUTE … TO tracker_app` al final del archivo. | Existe solo en la 15. No está en `main`. |
| `EnvioDeAlta` | `main:api/src/routes/envio.rs:24` `pub struct EnvioDeAlta { pub clave: String, pub cuerpo: Value }`, extractor en `:36`; `EnvioDeCambio` en `:31` | **Ya está en `main`** (vino con la 14). No hay que portarlo (ver §3, C1). |
| Eventos sin viaje | `main:api/src/db/eventos.rs:51` `pub async fn registrar(tx, operacion, &Evento) -> Result<i64, sqlx::Error>` — exige viaje (JOIN `viajes … WHERE v.id = $5`). En la 15: `portal-15:api/src/db/eventos.rs:128` `pub struct EventoDeCatalogo<'a> { accion, entidad, entidad_id, cliente_id, antes, despues }`, `:138` `pub async fn registrar_en_catalogo(tx, operacion, &EventoDeCatalogo) -> Result<(), sqlx::Error>` (SQL admisible si `tracker_es_monitoreo()` o cliente asignado) y `:110` `registrar_del_editor`. | `registrar_en_catalogo` **no existe en `main`**; llegará con la 15. La política `evento_portal` (0015:453) exige `cliente_editor`. |
| Horarios (dominio) | `main:api/src/domain/horarios.rs:126` `pub fn validar_programacion(&[TramoProgramado]) -> Result<(), MotivoConflicto>`; `:171` `ocupacion(&[TramoProgramado]) -> Option<Ocupacion>`; `:195` `se_empalman(&Ocupacion, &Ocupacion) -> bool`; `:200` `ocupacion_estimada(&[TramoProgramado], desde: Fecha, hasta: Option<Fecha>) -> Option<Ocupacion>`; `:201~` `fechas_del_viaje(&[TramoProgramado]) -> Option<(Fecha, Fecha)>`. En la 15: `domain/programacion.rs:75` `pub fn revisar_tramo(&DatosDeTramo, Option<&DatosDeTramo>, Option<Instante>, hoy: Fecha) -> Result<(), Falla>` y `DatosDeTramo` (campos programados, `:21` aprox.). | El núcleo de la 13 ya está en `main`; `revisar_tramo`/`DatosDeTramo` llegan con la 15. |
| Empalmes y bloqueos | `main:api/src/db/programacion.rs:255` `pub async fn bloquear_viaje(tx, viaje_id)`; `:222` `async fn bloquear_texto(...)` (**privado** en `main`). En la 15: `db/programacion.rs:222` pasa a `pub(crate) async fn bloquear_texto`, y `:478` `pub async fn empalmes(tx, unidad_id: Option<i64>, operador_id: Option<i64>, intervalo: &Ocupacion, excluir_viaje: Option<i64>) -> Result<Vec<Empalme>, AppError>`, más `bloquear_para_solicitud` y `comprobar_operador_de_unidad` en el mismo archivo. Resolvedor: `tracker_destino_edicion(despachos)` en `main:db/migrations/0011_solicitudes.sql:26`. | `empalmes` y el `bloquear_texto` público al crate **no están en `main`**; llegan con la 15. La 16 los necesita tal cual (misma firma) para R12/R16. |
| Catálogos del portal (15) | `portal-15:api/src/casos/catalogos/unidades.rs:15` `pub struct AltaDeUnidad { cliente_id, economico, placas, operador_id, telefonos, equipos }`, `:108` `pub async fn crear(pool, &Usuario, Envio, AltaDeUnidad) -> Result<FilaUnidad, AppError>`; `operadores.rs:65` `crear(pool, &Usuario, Envio, AltaDeOperador)`; `contactos.rs:185` `crear(pool, &Usuario, Envio, cliente: i64, CambioDeContacto)`. Todos abren con `catalogos::abrir` (fase + recibo) y escriben directo con permisos por columna y RLS `alta_del_portal`/`cambio_del_portal` (0015:439-441 aprox.), que exigen `cliente_editor`. | Solo en la 15. Ninguno usable por un admin sin tocar políticas (§2). |
| Detector de la 12 | `notificaciones-12:db/migrations/0014_notificaciones.sql:26` `CREATE FUNCTION tracker_detectar_planificaciones(ahora timestamptz) RETURNS bigint`, `REVOKE … FROM PUBLIC` (`:111`) y `GRANT EXECUTE … TO tracker_servicio` (`:112`). Caso: `api/src/casos/notificaciones/detectar_planificaciones.rs:10` `pub async fn detectar_planificaciones(pool: &PgPool, ahora: SystemTime) -> Result<i64, AppError>` (transacción propia, confirma fase, llama `db::notificaciones::detectar`). | Solo en la 12+24. En `main` no hay `casos/notificaciones/` ni `0014`. Llega con el merge; la prueba de R16 de la parte 1 puede escribirse contra él sin inventar detector (§4). |
| `GET /viajes` | `main:api/src/routes/viajes.rs:550` `pub async fn listar(...)`; caso `main:api/src/casos/viajes/listar_viajes.rs:29` `pub async fn listar_viajes(pool, &Usuario, &ConsultaDeViajes, clientes: Option<&[i64]>, ahora: SystemTime) -> Result<ListaDeViajes, sqlx::Error>`; `ListaDeViajes.facetas: Option<Vec<FacetaUnidad>>` (`:24`, solo unidades vía `facetas_de_unidades`). | La lista base existe. **`vista_informe` no existe** (0 coincidencias en `routes/viajes.rs`) y **`facetas.clientes` tampoco**: son obra de la parte 2, como dice el reparto. |
| KPI | `main:api/src/routes/kpis.rs:62` `pub async fn de_hoy(...)` para `GET /api/v2/kpis/hoy` (`:54`), parámetros en `ParametrosDeKpis` (`:41`, `clientes` por comas). Es el KPI **del día**; el de periodo de la 16 no existe. | Existe el del día; el de periodo lo crea la parte 2 sin tocar este handler. |
| Componentes web | `main:web/src/lib/ui/shadcn/table.tsx` (primitivas `Table…`, las usa `Tabla.tsx:6`); `main:web/src/lib/ui/Toast.tsx` (con `esAviso` desde la 24, ya en el worktree de notificaciones y en `main` vía la 24). `Campo`: `main:web/src/lib/ui/Campo.tsx:13` `TipoCampo = "texto" \| "fecha" \| "hora" \| "seleccion" \| "busqueda"` — **sin `multilinea`**; la 15 lo añade (`portal-15:…/Campo.tsx:13,47,76`). | Las primitivas de tabla ya están; el `multilinea` de `Campo` llegará con la 15 y la parte 3 no debe reañadirlo. |
| Formularios | `portal-15:web/package.json:19` `"@tanstack/react-form": "1.33.6"`, `:29` `"zod": "4.6.7"`; uso en `FormularioViaje.tsx:3` (`useForm`, `useStore`) y `:196`. En `main:web/package.json` no hay `react-form`, `zod` ni **`react-table`** (tampoco está en la 15 ni en la 12). | Form+Zod llegan con la 15 mergeada: la parte 3 no debe reinstalarlos. `react-table` no existe en ninguna rama y ningún texto de la spec lo pide (§3, C3). |

## 2. Qué permite y qué rechaza hoy cada `tracker_prog_*` con un admin, y qué necesita la `0017`

La importación la hace un `admin` (R8/R16). Hoy, con una sesión de admin,
**todas** las funciones del portal rechazan, por dos puertas a la vez:

1. **La guarda de la función.** `tracker_prog_exigir(cliente)` (0015:116)
   exige `tracker_rol_actual() = 'cliente_editor'` **y**
   `cliente = ANY(tracker_clientes_del_usuario())` **y** escritura encendida;
   si no, `42501`. Un admin no es `cliente_editor` y además no tiene clientes
   en `usuario_clientes`, así que ni la primera ni la segunda condición se
   cumple. `tracker_prog_exigir_viaje` (0015:129) delega en la anterior.
   Todas las demás (`insertar_viaje` :141, `insertar_tramo` :159,
   `actualizar_tramo` :180, `actualizar_folio` :198, `actualizar_fechas`
   :208, `insertar_despacho` :220, `actualizar_despacho` :246,
   `registrar_ruta` :327, `ocultar_ruta` :384) empiezan llamando a una de
   las dos: **con admin, `42501` siempre, sin escribir nada**.
2. **La RLS del rol dueño.** Las políticas `consultar_programacion` /
   `programar` / `corregir` para `tracker_programacion` (0015:69-110 aprox.)
   exigen también `cliente_editor`, encendida y cliente asignado (en
   `viaje_tramos`, además, estado `pendiente` al insertar y padre
   `planificado`/`en_curso` no en papelera). Aunque se relajara la guarda
   de la función, la RLS seguiría cerrando al admin, y ese rol es
   `NOBYPASSRLS`.

Lo mismo les pasa a las vías laterales que la importación necesitaría
reusar: el alta de unidad de catálogos escribe directo contra
`unidades` con la política `alta_del_portal` (solo `cliente_editor`), y los
eventos (`evento_portal`, 0015:453) exigen `cliente_editor` + cliente
asignado: `registrar_en_catalogo` deja pasar al monitoreo en su SQL
`WHERE`, pero la RLS lo detiene para el admin. El caso de uso
`programar_viaje` de la 15 tampoco sirve tal cual para admin:
`exigir_cliente` pide que el cliente esté en `usuario.clientes` y el admin
no tiene clientes asignados (404 «No encontramos ese cliente.»).

**Qué necesita la `0017`** (exactamente lo que design §5.5 ya anticipa,
aquí cerrado a funciones y políticas):

- Una **función restringida propia de altas del lote**, con dueño nuevo sin
  login (patrón `tracker_solicitudes` de la 0011: rol `NOLOGIN NOINHERIT
  NOBYPASSRLS`, sin propiedad de tablas), p. ej. `tracker_importacion` con:
  - `tracker_imp_exigir(cliente)`: rol `admin` + escritura encendida +
    cliente activo (sin exigir membresía: el admin ve todos los clientes
    activos, como en Administración).
  - `tracker_imp_insertar_viaje`, `tracker_imp_insertar_tramo`,
    `tracker_imp_insertar_despacho`, `tracker_imp_actualizar_fechas` y
    `tracker_imp_registrar_ruta` calcadas de las `tracker_prog_*`
    homólogas pero llamando a su propia guarda; `search_path` fijo,
    `REVOKE … FROM PUBLIC`, `GRANT EXECUTE … TO tracker_app` solo a las de
    escritura. Con eso, un `cliente_editor` queda fuera por la guarda y el
    admin no puede usar las del portal ni viceversa.
  - Permisos por columna iguales a los de `tracker_programacion` (§1 de la
    0015) pero para el rol nuevo, **incluido** `origen, lugar_carga,
    destino` en el `UPDATE` de `tramos_catalogo` si se quiere completar
    campos de ruta activa al importar (la 0015 ya los trae tras corregir
    el hallazgo R21: `GRANT UPDATE (ruta, origen, lugar_carga, destino,
    instrucciones, activo)` en `:61`; copiar ese texto, no el anterior).
  - Políticas para ese rol en `viajes`, `viaje_tramos`, `despachos` y
    `tramos_catalogo`: `tracker_rol_actual() = 'admin'` + encendida
    (+ cliente activo donde aplique), sin rama de editor.
- **Políticas de eventos para el admin** en la `0017`: una política de
  inserción en `bitacora_eventos` para `tracker_app` con rol `admin` que
  cubra las entidades de la importación (plantilla, lote, informe) y las
  que crea el lote (viaje, tramo, despacho, unidad, ruta), con el mismo
  patrón de comprobaciones de la `evento_portal` (actor de la sesión,
  nombre, `motivo`/`regla_proponente` nulos salvo donde la spec pida
  motivo). Sin esto, `registrar_en_catalogo` (que ya admite monitoreo en
  su `WHERE`) inserta cero filas para el admin y el caso devuelve error.
- **Alta de unidad auxiliar por el admin:** o una política admin acotada en
  `unidades` (INSERT/UPDATE con rol `admin` + encendida, mismo patrón que
  las del portal pero sin membresía de cliente), o una función
  `tracker_imp_crear_unidad` del rol nuevo. Preferible la función: deja
  la escritura de catálogos del portal cerrada al admin fuera del lote.
- **Recibos:** el escritor de la 13 (`db/recibos.rs`) no exige rol de
  editor; la confirmación del lote puede reusar `EnviarArchivo`/recibo de
  la parte 1 sin cambios de políticas ahí. Lo que sí hay que comprobar en
  la prueba de la 0017 es que el editor/lector quedan fuera de las
  `tracker_imp_*` igual que el admin queda fuera de las `tracker_prog_*`
  (mismo test de `portal_cliente_permisos.rs` pero al revés).

Nótese que design §5.5 ya lo deja así («función de ejecución restringida a
la operación, comprobación de admin, fase, lote y cliente, propietario sin
login… Las entradas `tracker_prog_*` del editor … no son entradas de
Excel»). Lo que falta es solo que R16 lo diga sin ambigüedad (§3, C2).

## 3. Contradicciones entre spec, reparto y código actual (con el texto exacto)

- **C1 — `EnvioDeAlta` ya está en `main`; el reparto aún manda portarlo.**
  Hoy `main:api/src/routes/envio.rs:24` ya trae `EnvioDeAlta` y
  `EnvioDeCambio` (la 14 está unida). Texto actual de `encargo-1.md:13`:
  «`EnvioDeAlta` y los ayudantes de cabeceras:
  `feat/migracion-administracion:api/src/routes/envio.rs` (verificado). En
  `main` solo está `Envio`; porta lo que falta…». Reemplazo exacto:
  «`EnvioDeAlta` y `EnvioDeCambio` ya están en `main`
  (`api/src/routes/envio.rs:24,31`, desde la 14): no se portan. La parte 1
  solo agrega `EnvioArchivo` en `api/src/routes/archivo.rs` y no toca
  `Envio` ni `EnvioDeAlta`.» Y en `reparto.md:7`, «`api/src/routes/envio.rs`
  (incorporar `EnvioDeAlta` de la 14 si falta en `main`, sin cambiar
  `Envio`)» por «`api/src/routes/archivo.rs` (`EnvioArchivo` nuevo;
  `EnvioDeAlta` ya está en `main` desde la 14 y no se toca)». Borrar
  también la condicional de `envio.rs` en el reparto de la 23 si se
  reabre (allí ya es «si ya está fusionada, no se toca», que es lo correcto).
- **C2 — R16 dice «con el alta de la 15» y design §5.5 dice lo contrario.**
  `requirements.md` R16: «Crea un despacho por tramo nuevo con el alta de
  la 15». Como se muestra en §2, el alta de la 15 rechaza al admin siempre.
  Reemplazo exacto en R16: «Crea un despacho por tramo nuevo con la función
  restringida de altas del lote de la `0017` (rol admin, no las
  `tracker_prog_*` del editor), sin aviso de planificación del cliente.»
  El `encargo-1.md:41` ya lo dice bien («por la entrada restringida de la
  0017»); solo hay que alinear el requisito.
- **C3 — `react-table` en la lista de la parte 3 sin ningún uso en la spec.**
  `reparto.md` parte 3 incluye `@tanstack/react-table` entre las
  dependencias «solo si faltan», pero ni `requirements.md` ni `design.md`
  (§10, pantallas) piden TanStack Table: la tabla de informes es propia
  sobre primitivas `shadcn/table` (que ya están en `main`), y la paginación
  de informes va en servidor (design §7, `pagina_detalle`). Reemplazo
  exacto: quitar `@tanstack/react-table` de la lista de la parte 3 y dejar
  solo `@tanstack/react-form` y `zod` «solo si la base mergeada no los
  trae» (con la 15 unida ya vienen: `portal-15:web/package.json:19,29`).
- **C4 — `dudas.md` presenta como abiertas dos comprobaciones ya resueltas.**
  Los puntos 1 (printpdf) y 5 (calamine) siguen redactados como
  recomendación pendiente, aunque al pie ya constan las decisiones del
  leader (krilla 0.8.2/skrifa 0.42.1 y el resultado de la sonda de
  calamine). Encargos y reparto ya están actualizados (krilla en
  `encargo-2.md:37`, sonda en `dudas.md` al pie); solo sobra el tono.
  Reemplazo exacto: titular los puntos 1 y 5 «**1 (resuelta):** …» y
  «**5 (resuelta):** …» con una línea a la decisión, o moverlos bajo
  «Decisiones del leader». Si no, la parte 1/2 puede repetir una
  comprobación ya hecha (sondas en `sonda-calamine.md` y `sonda-pdf.md`,
  ambas ya en `main`).
- **C5 — La numeración de migraciones no necesita renumerarse al unir, pero
  sí hay que fijar el orden de creación.** Hoy `main` llega a `0012`; la 12
  trae la `0014` y la 24 la `0013` en su worktree, la 15 la `0015` y la 19 la
  `0016`. Como `sqlx::migrate!("../db/migrations")` ordena por versión del
  nombre de archivo (`api/src/db/mod.rs:37` en todas las ramas), que la
  `0017` de la 16 se una antes o después de la `0016` de la 19 no rompe
  nada en bases nuevas. El riesgo real es otro: si dos ramas crean la
  **misma** versión. Hoy solo la 16 reclama la `0017` y solo la 23 la
  `0018`. Reemplazo exacto en `dudas.md` punto 10: «Numeración: la 16 crea
  la `0017` y la 23 la `0018`; se unen en cualquier orden (el migrador
  ordena por nombre). Solo se renumera si otra rama reclama la misma
  versión antes del merge.»
- Sin contradicción (verificado): el contrato de la parte 1 con
  `routes/informes.rs` provisional y la extensión posterior de
  `GET /viajes` por la parte 2 están bien repartidos en `reparto.md:16-17`
  y en los encargos 1 y 2, a condición de respetar la secuencia de §4.

## 4. Qué puede empezar ya, qué se pisa y cómo evitarlo

Puede empezar sin esperar a nadie (tras el merge de 12/15/24 en la base):

- **Parte 3 (web)** entera sobre el contrato de design §2 con tipo local y
  respuestas simuladas propias en su e2e, incluido el soporte de archivo
  en `Campo.tsx` (reparto:17.3). Es la menos bloqueada.
- **Parte 4 (paridad):** grabar fotos PHP que faltan, crear el generador
  del libro de prueba y las fotografías nuevas (reparto:17.4), sin API.
- **Parte 2, dominio puro:** clasificador de informes (R18) y modelo
  PDF/CSV contra datos sintéticos, en archivos nuevos que no toca nadie
  más (`domain/informes.rs`, `pdf.rs`), sin esperar a la parte 1
  (reparto:17.2, último inciso).
- **Parte 1, núcleo:** dominio de importaciones, inspección XML del libro
  y proceso hijo en `api/src/excel/` (siguiendo `sonda-calamine.md`:
  barrido `<f>` en orden de libro + `calculatedColumnFormula`, valores en
  flujo, errores de hoja propagados), y la `0017` en borrador. Lo que no
  puede publicar aún es el contrato v1 ni cerrar la confirmación hasta
  tener rutas y `EnvioArchivo`.

Archivos que tocarían dos partes a la vez, y el orden que lo evita:

| Archivo | Partes | Secuencia segura |
|---|---|---|
| `api/Cargo.toml` + `Cargo.lock` | 1 (calamine, multipart) → 2 (krilla, skrifa) | 1 mergea primero; la 2 agrega las suyas sobre eso. Nadie más toca el manifiesto. |
| `api/src/routes/informes.rs` | 1 (provisional) → 2 (implementación) | Único archivo que cambia de manos, y solo tras el merge de la 1 (reparto:17.1). La 2 no lo toca antes. |
| `api/src/db/viajes.rs` y `api/src/casos/viajes/` | 2 (solo «si la vista exige tocarlos») | La 1 los usa **tal cual** (lecturas de empalmes/viajes vía `db::programacion` y casos existentes) y no los edita; cualquier cambio ahí va en la ventana de la 2 tras su merge. Si la 1 descubre que los necesita, lo pide en su informe en vez de tocarlos. |
| `web/src/lib/api/openapi.json` y `tipos.ts` | 1 → 2 → 3 → integración | Regenerar y commitear por nombre en cada publicación de contrato (v1 de la 1, v2 de la 2); la 3 solo consume. Nunca regenerar «a mano» en paralelo. |
| `api/src/routes/mod.rs`, `api/src/routes/openapi.rs` | 1 (registra rutas) | La 2 no los toca: sus rutas ya quedaron registradas por los provisionales de la 1. Si la 2 necesitara una ruta nueva fuera del contrato v1, va tras merge y avisando. |
| `api/src/main.rs` | 1 (modo proceso hijo) | Solo la 1. La 2 y la 3 no lo tocan. |
| `api/src/error.rs` | 1 (variantes nuevas) | Solo la 1; ver choque con la 19 en §5. |
| `docs/conventions.md`, `docs/security.md`, `docs/api-v2.md` | 4 (textos) sobre códigos/contrato de 1 y 2 | 4 escribe al final, con el contrato ya publicado; no bloquea a nadie. |

## 5. Choques al unir con la 19 y la 23, y trampas ya encontradas

**Con la 19 (enlace público).** La 19 ya creó en su rama la variante
`Limite` (`enlace-19:api/src/error.rs:76`, 429 con `Retry-After` en
`:112,145,189`) y la migración `0016_enlaces.sql`. En `main` esa variante
todavía no existe. Choques concretos:

- `api/src/error.rs`: si la 16 crea su `Limite` antes del merge de la 19,
  al unir hay dos definiciones. La regla ya está en `dudas.md` punto 4
  («la crea quien llegue primero y la otra la adopta»): al integrar se
  conserva la de la 19 (ya trae el header y sus pruebas) y la 16 solo
  conserva `limite_excedido` (413) y `archivo_invalido` (422) como
  variantes propias, verificando que el `match` de `into_response` no
  duplique brazos.
- Numeración: `0016` (19) y `0017` (16) conviven sin renumerar (§3, C5).
- `routes/mod.rs` y el contrato generado: ambos registran rutas nuevas;
  la regeneración de `openapi.json`/`tipos.ts` se hace una sola vez al
  integrar, por nombre.

**Con la 23 (mensajes del viaje).** Su reparto
(`specs-16-23:progress/mensajes-viaje/reparto.md:7`) reclama la `0018`, y
toca también `api/src/db/eventos.rs` (escritor con regla), `routes/mod.rs`,
`routes/openapi.rs`, `api/tests/auth_rls.rs` y el contrato generado.
Choques:

- `db/eventos.rs`: la 16 necesita `registrar_en_catalogo` (de la 15) y la
  23 agrega su escritor con regla en el mismo archivo. Son funciones
  distintas y append-only en la práctica, pero el merge puede chocar en
  imports/estructuras compartidas (`Evento`): al integrar, una sola
  pasada de formato y `cargo clippy` sobre el archivo unido.
- Políticas de eventos: `0017` y `0018` agregan cada una las suyas sobre
  `bitacora_eventos`. Los nombres de política deben ser distintos por
  feature (p. ej. `evento_importacion` / `evento_solicitud` ya existe en
  la 0011) y ningún `CREATE POLICY` se edita después de mergeado sin
  migración nueva.
- `auth_rls.rs` lo tocan ambas partes 1 (listas de permisos/RLS nuevas):
  al unir, las listas se fusionan a mano; no vale el «gana una rama».
- `web/src/lib/navegacion.ts`: la parte 3 de la 16 agrega destinos de
  importar/informes; la 23 agrega los suyos de mensajes. Si la 16 trabaja
  sobre la base ya unida con la 23, no hay conflicto; si no, la fusión es
  de dos listas en el mismo archivo y conviene que la haga quien integre.

**Trampas de revisores que la 16 puede repetir** (todas ya encontradas y
descritas en `progress/review_*.md` y en las prerrevisiones de la 15):

1. **Chequeo sin bloqueo en simultáneo** — el hallazgo H1 de
   `prerevision-api.md` de la 15 (dos operadores con el mismo nombre
   normalizado porque `crear` comprobaba e insertaba sin
   `bloquear_texto`). La 16 tiene el mismo patrón en tres sitios: folio
   repetido, económico de unidad nueva del lote y empalmes. Todo chequeo
   de unicidad/empalme debe ir bajo los bloqueos de `db/programacion.rs`
   con relectura, y con prueba simultánea intercalada (modelo:
   `portal_cliente_concurrencia.rs`), no solo secuencial.
2. **Respuesta tardía que pisa la caché de otra sesión** — B5/B8 de las
   notificaciones: las pruebas que afirman «antes de que la respuesta se
   procese» pasan sin la guarda. En la 16: la vista previa y la
   confirmación son dos vuelos del mismo archivo; la confirmación debe
   revalidar contra la base (ya lo pide R15) y las pruebas deben esperar a
   que la respuesta tardía se procese antes de afirmar, revisando también
   la caché/datos de la sesión vigente.
3. **«Reintentar» que repite una acción ya olvidada** — B7 de la segunda
   revisión de la 12: cualquier reintento de la 16 (re-subir el archivo,
   re-confirmar) debe repetir solo lo que el error visible dice, y la
   acción fallida se olvida en cuanto su error deja de mostrarse.
4. **Fechas imposibles y bordes de año que se convierten en 500 o en
   huecos** — H1 de `prerevision-programar.md`: horarios cuyo día CDMX cae
   en el año 0 o 10000+ no deben llegar a `fechas_del_viaje` como
   `Interno`; en la 16 se suma el serial de Excel (incluido el falso
   1900-02-29, que calamine devuelve tal cual) y las fechas `AAAA-MM-DD`/
   `DD/MM/AAAA` del archivo: todo valor fuera de calendario es 400/422 con
   campo, nunca hueco ni 500.
5. **Confiar en el valor cacheado de una fórmula** — la sonda de calamine
   (ya en `main`): `worksheet_range` entrega el caché sin decir que hubo
   fórmula, y ni `dataTable` ni la columna calculada de tabla se ven por
   la API de rangos. El rechazo de R9 va por XML en orden de libro
   (`<f>` de cualquier tipo + `ref` de matriciales/`dataTable` +
   `calculatedColumnFormula` de `xl/tables/`), y los valores se leen en
   flujo (`worksheet_cells_reader`), propagando el error de cada hoja
   (el ayudante `worksheets()` de calamine descarta hojas en silencio).
6. **ZIP y XML hostiles sin topes antes de descomprimir** — design §4 ya
   lo exige (contadores reales, rutas ascendentes, duplicados, DTD,
   cifrado, VBA, objetos incrustados, vínculos externos, todo antes de
   calamine, en proceso hijo con 512 MiB/15 s). Las trampas concretas ya
   vistas: un `zip` 2.x fijado a mano trajo 6 avisos `cargo audit` (las
   versiones buenas son las que trae calamine 0.40: `zip 9.1`,
   `quick-xml 0.42`); y una sola celda en `XFD1048576` es barata, pero dos
   celdas en esquinas opuestas piden el rectángulo completo — por eso los
   topes propios (fila ≤ 10 000, columna ≤ 100, 1 M de celdas) se
   comprueban sobre las coordenadas reales **antes** de materializar
   cualquier rango.
7. **Permisos de columna que no alcanzan para la función nueva** — al
   extender `tracker_prog_registrar_ruta` en la 15 hubo que ampliar el
   `GRANT UPDATE` por columna o la función moría con 500. La `0017` debe
   pedir los permisos de columna exactos de su rol nuevo en la misma
   migración en que crea las funciones, y probarse con un admin de verdad
   (no solo que «no da error de sintaxis»).
