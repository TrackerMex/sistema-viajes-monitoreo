# Informe de unión: la 15 (portal del cliente) con la 14, la 24 y la 12

Worktree `portal-union` (rama `integracion/portal`), unión de
`feat/migracion-portal-cliente` (`8ec3f39`) sobre el árbol que ya traía la
14, la 24 y la 12. Sin commit (lo hace el leader); los 22 archivos en
conflicto quedaron resueltos y marcados con `git add`. Base de pruebas:
`tracker_dev_portal` en `localhost:5433`, creada y migrada aquí
(0001–0015 aplicadas en orden sin errores: las políticas de `bitacora_eventos`
de 0012, 0013, 0014 y 0015 conviven).

## Resolución por archivo (22 en conflicto)

| Archivo | Resolución |
|---|---|
| `api/src/casos/mod.rs` | Unión: quedan `bitacora` y `catalogos` (ambos módulos). |
| `api/src/db/mod.rs` | Unión: quedan `notificaciones`, `operador` y `operadores`. |
| `api/src/db/eventos.rs` | Unión de imports (`Arguments`, `BoxDynError`, `PgArguments`, `Postgres`, `QueryBuilder`); `registrar` (exige viaje) + `registrar_del_editor` + `registrar_en_catalogo` conviven sin duplicar definiciones. |
| `api/src/error.rs` | Unión de variantes y mensajes de ambos lados (portal + administración); el mensaje de `CuerpoGrande` queda el de la 15 («supera el tamaño permitido», sin fijar 64 KiB porque el portal admite 1 MiB). |
| `api/src/routes/envio.rs` | Unión: `EnvioDeBaja` (15) y `EnvioDeCambio` (14) conviven; un solo `exigir_json`; `contenido` usa `LimiteDelCuerpo` de la 15 (64 KiB común por defecto = el de la 14; 1 MiB vía `Extension` en POST/PATCH de viajes). Los `From<…> for catalogos::Envio` de la 15 se conservan. |
| `api/src/routes/mod.rs` | Unión de módulos `notificaciones` y `numeros_emergencia`; el registro auto-fusionado ya dejaba GET de viajes/unidades solo en `portal()` y el resto de lecturas en `lectura`. |
| `api/src/routes/respuestas.rs` | Unión de variantes de `CodigoDeError` (portal + administración); quedan `solo_get` (ya con `Allow: GET` de la 15) y el ayudante `solo(permitidos, …)` de la 15. |
| `api/tests/auth_rls.rs` | Unión de las tres listas: permisos INSERT/UPDATE por columna de catálogos del portal (0015) y de `notificacion_lecturas` (0014), y la lista de tablas sin DELETE con ambas. |
| `api/tests/convivencia_rol_api.rs` | Unión: la lista de roles propios incluye `administracion` y `programacion`; el chequeo de cesión de funciones recorre los tres roles (`tracker_solicitudes` 3, `tracker_programacion` 9, `tracker_administracion` 8) y se conserva el ensayo de administración de la otra rama. |
| `api/tests/fixtures/paridad/casos.json` | Fusión JSON por endpoint: casos de ambos lados (237 de un lado y 234 del otro; ninguno se perdió, verificado por nombre de caso). |
| `db/migrations/README.md` | Secciones en orden numérico: `0013_bitacora_global`, `0014_notificaciones`, `0015_portal_cliente`. |
| `db/produccion/arranque.sql` | Unión de la lista de grupos del perfil: `tracker_programacion` y `tracker_administracion` quedan admitidos a la vez. |
| `docs/api-v2.md` | Fila `/viajes/{id}` fusionada (con `dia_captura` y versión de la 15) + fila `/bitacora` de la otra rama; secciones «Portal del cliente» y «Administración» conservadas en orden, seguidas de «Planificaciones registradas por clientes» (ya fusionada fuera del conflicto). |
| `docs/security.md` | Filas de la 15 conservadas (con `POST`/`PATCH` del portal donde aplica) más las de `/bitacora`, administración y notificaciones de la otra rama. |
| `progress/current.md` | Versión de la 15, como manda el encargo. |
| `scripts/grabar-fixtures.mjs` | Se conservan las dos normalizaciones de la 15 (`normalizarCapturadoHoy`, `normalizarEtiquetaOculta`) antes del chequeo JWT, con el nombre `texto` de la otra rama. |
| `web/src/lib/api/openapi.json` / `tipos.ts` | Se tomó un lado y se regeneró con `generar:api` tras compilar; ya no son copia de ninguna rama. |
| `web/src/lib/auth/pantallas-existentes.test.tsx` | Estructura de tabla `esperados` de la otra rama, con las listas de la 15 para clientes (Unidades y Contactos; editor con «Planificar viaje»). Ver «Pruebas cambiadas». |
| `web/src/lib/navegacion.test.ts` | Unión de los dos bloques: destinos del portal por rol (R50) y destino Administración (R19), con un solo import. |
| `web/src/lib/navegacion.ts` | Unión de iconos (BookOpen, CalendarPlus, Contact, ShieldCheck, Truck…) en orden alfabético; destinos de monitoreo, admin y cliente intactos. |
| `web/src/routeTree.gen.ts` | Se tomó un lado y se regeneró con `pnpm build`. |

## Duplicados entre la 14 y la 15 (y lo del 405)

- `EnvioDeAlta`/`EnvioDeCambio`: **no había duplicado que quitar.** La 15
  ya usaba los de la 14 (no definió los suyos); lo que la unión juntó fue
  `EnvioDeBaja` (solo de la 15, para `DELETE` del portal) conviviendo con
  `EnvioDeCambio` (solo de la 14). Quedan los tres extractores, cada uno
  con sus rutas.
- Ayudantes de cabeceras (`clave`, `version`, `unica`, `cabeceras`,
  `leer_json`): git los fusionó una sola vez; verificado por grep (una
  definición de cada uno). `exigir_json` quedó una sola (eran idénticos).
- Escritores de eventos: no se duplicó ninguno; `registrar` (con viaje),
  `registrar_del_editor` y `registrar_en_catalogo` (sin viaje) conviven.
  La política `evento_portal` de la 0015 no pisa a las de la 0012/0013/0014:
  las migraciones 0012–0015 aplicaron en orden sobre la base nueva sin
  error, y las suites de eventos (bitácora global, administración,
  portal, notificaciones) pasan juntas.
- **405/`Allow`:** se conservan las tres formas porque cada ruta conserva
  lo que piden sus pruebas: la 15 usa `solo(...)` con `Allow` explícito por
  ruta (y `solo_get` con `Allow: GET`); la 14 usa
  `method_not_allowed_fallback` sin `Allow` salvo HEAD en sus GET+POST
  (`sin_head`, con su `Allow: GET,POST`); la 12 usa `solo_get` en su GET y
  fallback sin `Allow` en el resto. No se unificó a la fuerza.
- Choque silencioso que git no marcó: `rutas_frecuentes.rs` (15) usaba
  `Formato::Texto` como variante unitaria, pero `parametros.rs` fusionado
  (de la 14) lo define con `{maximo, regla}`. Se pasó a la constante
  compartida `parametros::TEXTO` (100 caracteres, la regla de R29).

## Pruebas cambiadas y por qué

1. `web/src/lib/auth/pantallas-existentes.test.tsx` — la lista esperada del
   `cliente_editor` ahora incluye «Planificar viaje»: es el comportamiento
   correcto de R50 y lo que el marco fusionado ya renderiza; la lista de la
   15 en este archivo había quedado vieja frente a `destinosDeCliente`.
2. `web/e2e/bitacora.spec.ts:93` — `getByLabel("Cliente", { exact: true })`:
   es el B6 ya conocido de la revisión de la 12; sin el `exact`, la campana
   («Planificaciones registradas por **clientes**…») vuelve ambiguo el
   selector y el recorrido de teclado falla en los cuatro anchos. Es la
   prueba, no la pantalla (en la revisión se comprobó que con el exacto
   pasan las 20).
3. `web/src/lib/dominio/bitacora.ts` + su prueba — etiquetas nuevas para
   las acciones del portal (`viaje_creado`, `tramo_corregido`,
   `despacho_creado`, `unidad_reactivada`, `operador_baja`, `ruta_oculta`,
   etc.): la bitácora general y la del viaje ahora las muestran legibles,
   sin JSON ni códigos con guion bajo crudos.
4. `api/tests/portal_union_notificaciones.rs` (nueva) — un `cliente_editor`
   crea un viaje por `POST /viajes` (ruta real de la 15); tras fijar la
   referencia con una primera pasada del detector, la segunda pasada lo
   detecta y la campana de monitoreo lo lista una sola vez (y una tercera
   pasada no lo duplica). Pasa: la campana ve las altas del portal.

Ninguna prueba de la 15 en `api/tests/portal_cliente_*` ni su migración
`0015` se adelantaron ni se tocaron, como manda el encargo.

## Resultados reales (en este orden)

1. `git diff --check` limpio; cero marcas de conflicto en el árbol (fuera
   de `legacy/`), cero archivos en estado `U`.
2. `cargo clippy --all-targets -- -D warnings`: **limpio**. `cargo fmt --check`:
   **exit 0**.
3. `cargo test` completo (base `tracker_dev_portal`): **744 pasadas,
   0 fallidas, 6 ignoradas**.
4. `pnpm typecheck`: exit 0. `pnpm lint`: exit 0.
   `pnpm test`: **904/904 en 89 archivos** (el presupuesto de bundle de la
   14 también pasa ahora: chunk principal ≈ 489 kB < 500 kB).
   `pnpm build`: ok (regeneró `routeTree.gen.ts`).
5. Playwright con `E2E_PUERTO=4183`:
   `administracion`, `bitacora`, `notificaciones`, `mis-viajes`,
   `planificar` y `portal-catalogos`: **todo en verde** salvo la primera
   corrida de `bitacora.spec.ts`, que dio el B6 de arriba (4 fallos, uno
   por ancho); corregido el selector, `bitacora.spec.ts` repite **20/20**.
   Totales de la corrida conjunta: 117 pasadas + 20 de bitácora al repetir,
   27 omitidas (los `test.skip` por ancho son propios de cada spec).
6. `bash scripts/format --check`: **exit 0** («OK formato al día»; el aviso
   de Dockerfile/SQL sin formateador automático es informativo, como en
   el resto de ramas).

## Lo que no quedó resuelto / a tener en cuenta al commitear

- **Sin commit ni `git add` de la unión completa hecho por mí más allá de
  los archivos resueltos:** los 22 conflictos están resueltos y marcados
  (`git add` por archivo), pero el índice conserva el resto de la fusión tal
  como la dejó git; el commit de cierre es del leader.
- **La rama de la 15 seguirá recibiendo cambios** en
  `0015_portal_cliente.sql`, su README, `api/tests/portal_cliente_*` y su
  spec; al unirlos habrá que re-fusionar al menos `db/migrations/README.md`,
  `docs/api-v2.md`, `docs/security.md`, `api/tests/auth_rls.rs` y
  `api/tests/fixtures/paridad/casos.json` si vuelven a tocarse. Si esos
  cambios tocan políticas de `bitacora_eventos`, hay que re-verificar que
  las de 0012–0015 siguen conviviendo (hoy aplican en orden limpio).
- **405 sin unificar a propósito** (regla 3 del encargo): conviven tres
  formas. Si el leader quiere una sola, es un cambio de comportamiento en
  las rutas de la 12 y la 14 y hay que hacerlo con sus pruebas delante,
  no como limpieza de merge.
- Las capturas `progress/migracion-notificaciones/campana-*.png` quedaron
  regeneradas por la corrida e2e (figuran modificadas en el árbol).

---

## Comprobación final

Sobre la unión ya confirmada (`eaa6fd2`) más los últimos arreglos de la 15
(`3a89f0c`) y la versión final de la 24 y la 12 (`ea5444f`), que git unió sin
conflictos. Sin commits; no se corrió `cargo test` completo ni Playwright
(los hace el revisor, bases de 5433 ocupadas).

1. **Contrato:** `CARGO_BUILD_JOBS=3 pnpm --dir web generar:api` no dejó
   cambios en `openapi.json` ni `tipos.ts` (el contrato ya generado de la
   unión sigue siendo el mismo con el código de la 24 y la 12 finales).
2. **Bitácora con eventos del portal:** la 24 reescribió la lectura de
   eventos en `web/src/lib/dominio/bitacora.ts` (GPS interpretado, valores
   que vienen como texto JSON, líneas «— → —» omitidas). Se agregó la
   prueba `unión 15: las formas reales de los eventos del portal se leen sin
   llaves, corchetes, guiones bajos ni «— → —»` en
   `web/src/lib/dominio/bitacora.test.ts`, con las 20 formas reales que
   escriben `api/src/casos/viajes/programacion.rs` (`viaje_creado`,
   `tramo_creado`, `despacho_creado`, `viaje_corregido` por fechas),
   `corregir_programacion.rs` (`folio_corregido`, `tramo_corregido`,
   `despacho_corregido`), `api/src/casos/catalogos/*` (`unidad_*`,
   `operador_*`, `contacto_*` vía el acumulador de `catalogos/mod.rs`) y
   las funciones `tracker_prog_registrar_ruta`/`_ocultar_ruta` de la 0015
   (`ruta_agregada`, `ruta_cambiada`, `ruta_oculta` nueva y existente),
   tal como quedaron tras la corrección de la ruta activa de la 15. La
   prueba exige, por evento: etiqueta de acción sin guion bajo, al menos
   una línea de cambios, y ninguna línea con `{`, `[`, `]`, códigos
   `a_b` ni el texto `— → —`. Todo pasa con las etiquetas de acción de la
   unión anterior; para los nombres de campo se agregaron las etiquetas
   que faltaban (`Lugar de carga`, `Requiere regreso a origen`,
   `Fecha programada`, `Económico`, `Placas`, `Equipos`, `Operador`,
   `Activo`, `Nombre`, `Cargo`, `Área`, `Prioridad`, `Acciones`,
   `Observaciones`, `Etiqueta`, `Ruta`, `Origen`, `Destino`,
   `Instrucciones`, `Folio`) — sin ellas salían legibles por el respaldo
   («Lugar carga») pero incompletos.
3. **`entidad_nombre` (24) y los eventos de catálogo de la 15.** La API
   solo lo rellena para `entidad = 'usuario'`
   (`api/src/db/eventos.rs`, `LEFT JOIN usuarios`), y la pantalla lo muestra
   junto a la acción cuando llega. Sin él, hoy se entiende qué registro es
   solo cuando el propio evento trae el nombre en sus cambios:
   - Se entiende: `viaje_*`/`tramo_*`/`despacho_*` (la fila trae folio
     enlazado y «· Tramo N»), `unidad_creada` (trae `economico`),
     `operador_creado`/`operador_cambiado` (traen `nombre`),
     `contacto_creado` (trae `nombre`), `ruta_agregada`/`ruta_oculta`
     (traen `etiqueta`) y `ruta_cambiada` (se identifica por
     origen→destino).
   - **No se entiende del todo** (queda descrito, sin cambiar la API, como
     pide el encargo): `operador_baja` y `contacto_baja` (el evento solo
     trae `activo: true → false`; la fila dice «Operador dado de baja»
     sin decir cuál), `unidad_reactivada` (trae placas y operador, pero no
     el económico), `unidad_cambiada` cuando no cambia el económico, y
     `contacto_cambiado` cuando no cambia el nombre. En todos esos casos
     la fila muestra la acción y el cambio, pero no de qué registro se
     trata; haría falta que la API devolviera un nombre para estas
     entidades (como ya hace con `usuario`) o que los eventos guardaran
     el económico/nombre/etiqueta también en la baja, que es texto de la
     15 y no se adelantó aquí.
4. **Campana y navegación tras los cambios de la 12:** la prueba de unión
   `api/tests/portal_union_notificaciones.rs::union_un_viaje_del_portal_aparece_una_sola_vez_en_la_campana`
   sigue en verde (corrida sola, contra la base de pruebas de otro puerto,
   sin tocar las de 5433), y las suites web de navegación/marco
   (`navegacion.test.ts`, `pantallas-existentes.test.tsx`,
   `misViajes.test.tsx`, `MarcoApp.test.tsx`) pasan: 66/66.
5. **Comprobaciones corridas, con resultado real:**
   - `cargo clippy --all-targets -- -D warnings`: limpio.
   - `cargo fmt --check`: exit 0.
   - `pnpm typecheck`: exit 0. `pnpm lint`: exit 0.
   - `pnpm test`: **920/920 en 89 archivos** (incluye la prueba nueva de
     formas del portal y la del ícono de éxito de la corrección anterior).
   - `pnpm build`: ok; paquete principal `index-*.js` **489,33 kB** (< 500 000).
   - `bash scripts/format --check`: exit 0 («OK formato al día»; el aviso de
     SQL/Dockerfile sin formateador es el informativo habitual).
   - No se corrió `cargo test` completo ni Playwright, por instrucción
     expresa (bases ocupadas; los hará el revisor).
