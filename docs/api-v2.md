# API v2 · Lectura de viajes

Todas las rutas de esta página empiezan por `/api/v2`. El contrato completo se obtiene
con `GET /api/v2/openapi.json` o con `cargo run -- openapi` desde `api/`. Para consultar
los originales en PHP, ver el [inventario](api-legacy.md).

## Contrato común

Las rutas de lectura aceptan GET con `Authorization: Bearer <token de Clerk>`. Devuelven JSON
con `Cache-Control: no-store`. Primero se verifica la sesión, luego los parámetros y
después el acceso en PostgreSQL. Los roles `admin` y `monitorista` requieren segundo factor.
Los roles `cliente_lector` y `cliente_editor` ven únicamente sus clientes activos, incluso
si solicitan otros en los filtros. Si la intersección es vacía, la colección queda vacía.

| Entrada | Formato |
|---|---|
| `cliente`, `usuario`, `unidad` e id de viaje | Solo dígitos, de 1 a 9 223 372 036 854 775 807 |
| `clientes`, `despachos` | De 1 a 100 ids separados por comas. Se deduplican |
| `desde`, `hasta` | Día real `AAAA-MM-DD`, límites inclusivos y en orden |
| `pagina`, `limite` | Página de 1 a 10 000 y tamaño de 1 a 500. Por omisión 1 y 50 |
| Banderas | `true` o `false` |
| `q`, `monitorista`, `folio` | De 1 a 100 caracteres tras quitar los espacios de los extremos |
| `lector` | Correo de 3 a 255 caracteres con una arroba |

En las colecciones paginadas, `total` cuenta todas las coincidencias. Una página posterior
al final conserva el total y devuelve un arreglo vacío. Los instantes usan RFC 3339 con
segundos y el desfase de `America/Mexico_City` en ese instante. Las fechas son días
`AAAA-MM-DD`. Las banderas son booleanos, los ids y conteos son números. Se distinguen
`null`, `""` y una clave omitida.

### Errores en todas las rutas

El cuerpo tiene la forma `{"error":{"code":"sin_sesion","message":"…"}}`.

| Estado | Código y motivo |
|---|---|
| 400 | `datos_invalidos` por un parámetro de consulta desconocido, repetido, vacío, con caracteres de control o de formato inválido. Nombra el primer parámetro inválido y la regla |
| 401 | `sin_sesion` por sesión ausente o inválida |
| 403 | `sin_acceso` para una cuenta sin acceso efectivo, `doble_factor_requerido` para monitoreo sin segundo factor. El filtro de monitorista añade el caso indicado abajo |
| 405 | `metodo_no_permitido` antes de autenticar, con `Allow: GET`. HEAD no lleva cuerpo |
| 500 | `error_interno` sin detalles del motor de base de datos |
| 503 | `autenticacion_no_disponible` al no poder verificar la sesión o `base_no_disponible` por falta de conexión |

## Rutas y parámetros

| GET | Parámetros admitidos | Respuesta 200 |
|---|---|---|
| `/viajes` | `clientes`, `unidad`, `desde`, `hasta`, `estado`, `q`, `monitorista`, `solo_activos`, `con_incidencias`, `con_retraso`, `incluir_cancelados`, `con_tramos`, `incluir_resumen`, `orden`, `pagina`, `limite` | `viajes[]`, `total`, `pagina`, `limite`, `orden` y opcionalmente `resumen` y `facetas` |
| `/viajes/{id}` | Id de viaje en la ruta. `pagina_eventos`, `limite_eventos` | `viaje` con sus tramos e incidencias. Para monitoreo también `version` y `eventos` |
| `/bitacora` | `desde`, `hasta`, `folio`, `cliente`, `usuario`, `tipo`, `incluir_facetas`, `pagina`, `limite` | Solo monitoreo. `eventos[]`, `total`, `pagina`, `limite` y, si se piden, `facetas` |
| `/unidades` | `cliente` obligatorio. Si falta, 400 | `unidades[]` activas por económico e id. Un cliente ajeno o inexistente produce lista vacía |
| `/kpis/hoy` | `clientes` | `fecha` local, `viajes` con el resumen del día, `tramos_en_curso` e `incidencias` con `total`, `alta`, `media`, `baja` |
| `/despachos` | `clientes`, `desde`, `hasta`, `lector`, `pagina`, `limite` | `despachos[]`, `total`, `pagina`, `limite` |
| `/seguimiento` | `clientes`, `despachos`, `desde`, `hasta`, `pagina`, `limite` | `seguimientos[]`, `total`, `pagina`, `limite` |
| `/origen-destino` | `pagina`, `limite` | `registros[]`, `total`, `pagina`, `limite` |
| `/openapi.json` | Ninguno | Documento OpenAPI 3.1 de las rutas v2, incluidas salud y sesión |

### Viajes

El intervalo solicitado debe coincidir al menos un día con el viaje. Si falta
`fecha_fin` se usa `fecha_inicio`. Se combinan los filtros. El estado es
`planificado`, `en_curso`, `completado` o `cancelado`. Los dos primeros son activos.
`q` busca texto literal sin distinguir mayúsculas ni acentos en folio, económico,
placas, operador, cliente, ruta, origen, lugar de carga, destino e instrucciones.
`monitorista` filtra por GEO de un tramo visible. Ambos roles cliente reciben
403 `sin_permiso` al usar ese filtro.

El orden por omisión es `reciente`. También se admite `salida_asc`, `salida_desc`,
`estado` e `incidencias`. El último desempate es el id de viaje. Se excluyen papelera,
clientes y unidades inactivos y viajes sin tramos visibles. `estado=cancelado` o
`incluir_cancelados=true` incluye tramos cancelados. Esta última opción admite además
viajes cancelados sin tramos visibles. `con_tramos=false` omite la clave `tramos`.

El detalle siempre incluye los tramos cancelados y excluye papelera. Calcula sus
agregados sin cancelados. Un id mal formado, inexistente, ajeno o invisible devuelve
el mismo 404 `no_encontrado` con «No encontramos ese viaje.».

El resumen y las facetas se piden con `incluir_resumen=true`. El resumen cuenta
`total`, `planificados`, `en_curso`, `completados`, `cancelados`, `activos`,
`en_curso_con_retraso`, `completados_con_retraso` y `activos_con_incidencias`
sobre el conjunto filtrado antes de paginar. `facetas.unidades` conserva todos los
filtros salvo `unidad` y presenta hasta 2 000 filas con `unidad_id`, `economico`,
`cliente_nombre` y `viajes`. Los KPI de hoy aplican a los viajes que coinciden con
el día local y sus tramos visibles.

### Versión y bitácora del viaje (monitoreo R7–R9)

En el detalle, `admin` y `monitorista` reciben dos campos adicionales dentro de
`viaje`. La lectura del viaje, su versión y la página de eventos comparte la
misma instantánea de PostgreSQL.

- `version` es una cadena opaca de 64 dígitos hexadecimales en minúsculas. Al
  guardar en el viaje o sus tramos, se envía entre comillas dobles en `If-Match`.
  Cambia con el viaje, sus tramos, los despachos vinculados, las incidencias,
  las marcas de papelera y los nuevos eventos del viaje, incluidas las notas.
  El reloj, la página y el usuario de monitoreo no la alteran.
- `eventos` contiene `pagina`, `limite`, `total` y `eventos[]`. Los parámetros
  opcionales `pagina_eventos` y `limite_eventos` tienen los mismos límites y
  valores por omisión que `pagina` y `limite`. Solo paginan los eventos.
  Se ordenan por instante descendente y luego por id descendente. Se incluyen
  únicamente acciones operativas del viaje y cliente, incluso si cambió el folio.
  Las de incidencias, solicitudes y despachos requieren el vínculo por id de viaje.
- Cada evento incluye `id`, `instante`, `actor_nombre`, `accion`, `entidad`,
  `tramo_numero`, `antes`, `despues`, `motivo` y `regla_proponente`. Nombre y
  cambios corresponden al momento de la operación. Las altas llevan `antes` nulo.
  En `nota_agregada` el texto está en `despues.texto`. La regla es nula en
  acciones manuales.

Ambos roles de cliente conservan las horas reales y las notas de programación
del viaje. Listado, detalle y seguimiento omiten GEO, observaciones, notas
internas de incidencias y eventos. En el detalle se omite también la versión
de monitoreo. Enviar parámetros válidos de paginación de eventos como cliente
no modifica la respuesta ni revela conteos. El filtro `monitorista` sigue
devolviendo 403 antes de calcular resúmenes y facetas.

### Bitácora general

`GET /api/v2/bitacora` da a `admin` y `monitorista` la misma vista de todos los eventos.
Ambos roles de cliente reciben `403 sin_permiso`. El orden es `instante DESC, id DESC`.
Los filtros se combinan. `desde` y `hasta` abarcan días completos de Ciudad de México.
`folio` busca un fragmento literal sin distinguir mayúsculas ni acentos. Los caracteres
`%`, `_` y `\` son literales. `cliente` y `usuario` comparan los ids del cliente y del
actor. `tipo` compara la acción exacta (de 1 a 80 caracteres).

Cada evento contiene `id`, `instante`, `actor_id`, `actor_nombre`, `accion`, `entidad`,
`entidad_id`, `cliente_id`, `cliente_nombre`, `viaje_id`, `folio`, `tramo_numero`,
`antes`, `despues`, `motivo`, `regla_proponente` y, opcionalmente, `entidad_nombre`
(solo cuando `entidad` es `"usuario"` y la cuenta sigue existiendo: devuelve su nombre
actual, nunca el correo). Los campos sin valor viajan como
`null`, incluidos `viaje_id` y `folio` en eventos administrativos. Se conserva el
nombre histórico del actor. El nombre del cliente es el actual, si existe.

Solo `incluir_facetas=true` añade `facetas`. Cada lista contiene hasta 500 opciones
distintas de todo el historial, con independencia de la página y los filtros.
`clientes` y `usuarios` llevan `id` y `nombre`, ordenados por nombre e id. Para un
usuario con varios nombres se toma el del último evento. `tipos` contiene las acciones
en orden alfabético. Se excluyen los ids nulos de los selectores.

### Incidencias

`GET /api/v2/incidencias` requiere monitoreo. El parámetro `origen` elige entre
`viaje` (por omisión) y `seguimiento`. El filtro `estado` admite `activas` (por omisión),
`abiertas`, `en_seguimiento`, `resueltas` y `todas`. La respuesta incluye `incidencias`,
`pagina`, `limite`, `total` del filtro y `activas` del origen. El orden es fecha e id
descendentes, con las fechas nulas al final.

Las importadas sin estado propio aparecen abiertas. Las anuladas se excluyen del
detalle, los listados y los KPI. Las resueltas siguen contando en los KPI.
Para registrar se usa la versión del viaje. Para avanzar o anular se usa la
versión de la incidencia identificada por origen e id.

### Despachos y seguimiento

Los filtros de fechas operan sobre `fecha_programada`. Los despachos excluyen papelera
y exigen cliente y unidad activos. El correo de lector se compara sin distinguir
mayúsculas. Un usuario cliente solo recibe su propio correo en `lectores`.

En seguimiento manda el cliente de la fila. Cuando falta, se toma el de su despacho.
Sin ambos, la fila es exclusiva de monitoreo. Un vínculo ajeno no aporta a un cliente
ni id ni número de tramo. En origen y destino se comprueban folio, día, económico y
cliente del despacho. Si hay id de despacho, se exige ese mismo despacho. Sin cliente
explícito se exige al menos una coincidencia y que todas sean visibles. En esta ruta
no se expone el id de despacho.

## Equivalencias con PHP

Los directorios son relativos a `src/` de cada aplicación. Las acciones del
Planificador se consultaban en `api/viajes.php?action=…`.

| Fuente | Ruta nueva | Parámetros que cambian | Fotos |
|---|---|---|---:|
| Bitácora `despachos/obtener_viajes.php` | `/viajes` | `cliente_ids` → `clientes`, `unidad_id` → `unidad`, `fecha_desde/hasta` → `desde/hasta`, `vista=kpis` → `incluir_cancelados=true` | 11 |
| Planificador `listar` | `/viajes?con_tramos=false` | `cliente_id` → `clientes`, `unidad_id` → `unidad`, `fecha_desde/hasta` → `desde/hasta` | 8 |
| Planificador `obtener` | `/viajes/{id}` | `viaje_id` pasa al segmento de la ruta | 8 |
| Planificador `unidades` | `/unidades` | `cliente_id` → `cliente` | 6 |
| Bitácora `despachos/obtener_despachos.php` | `/despachos` | `cliente_ids` → `clientes`, `lector_email` → `lector` | 7 |
| Bitácora `seguimiento/obtener_seguimiento.php` | `/seguimiento` | `cliente_ids` → `clientes`, `despacho_ids` → `despachos` | 7 |
| Bitácora `origen_destino/obtener_origen_destino.php` | `/origen-destino` | Sin filtros heredados | 5 |

En ambos listados `limit` pasa a `limite` y `offset` a `pagina = 1 + offset / limit`
para las páginas completas de las fotos. Las banderas pasan de `0/1` a `false/true`.
`orden`, `estado`, `q`, `con_tramos`, `incluir_resumen`, `solo_activos`, `con_retraso`
y `con_incidencias` mantienen el nombre. El reloj de la API sustituye a `ahora`.
La vista histórica de KPI con un intervalo se compara con el listado ampliado de
viajes. `/kpis/hoy` y `/openapi.json` son nuevas.

### Campos y normalización por recurso

Se quitan las envolturas `ok`, `success`, `message` y `count`. El arreglo `data` de
Bitácora toma el nombre indicado en la tabla de rutas. Se conserva `total` de viajes
o se recalcula tras las exclusiones. Las colecciones sin paginar del PHP caben en la
primera página del escenario. Salvo las conversiones siguientes, los campos comunes
conservan nombre y valor.

- **Viaje.** En Bitácora `viaje_id` → `id`, `cliente` → `cliente_nombre`,
  `unidad` → `economico`, `telefono` → `telefonos` e `id_equipos` → `equipos`. Los dos
  nombres de cliente y económico también cambian en las facetas. Se conservan
  `folio`, `cliente_id`, `unidad_id`, `placas`, `operador`, `fecha_inicio`, `fecha_fin`,
  `es_multi_dia`, `estado`, `notas`, `total_tramos`, `tramos_completados`,
  `primera_salida`, `ultima_descarga`, `created_at` y `updated_at`. Se añaden
  `con_retraso` y `con_incidencias`. Para Planificador se elimina `created_by_usuario_id`
  y se completan placas, teléfonos, equipos, indicador de varios días, tramos
  completados e indicadores desde la foto `admin-kpis` de Bitácora. En el detalle
  también se completan total y extremos de horario con esa foto.
- **Tramo.** Conserva `id`, `viaje_id`, `tramo_numero`, `origen`, `lugar_carga`,
  `destino`, `ruta`, `instrucciones`, `gps_estado`, `gps_timestamp`, `estado`, horarios
  programados y reales y `requiere_regreso_origen`. Esta última bandera pasa de número
  a booleano. Se agrega `con_retraso`. Bitácora omite `created_at` y `updated_at`
  de tramo, que son la hora ancla en el escenario. El detalle del Planificador se
  completa desde Bitácora con `despacho_id`, `veces_usada`, `es_favorito`,
  `es_ruta_frecuente` y, para monitoreo, `operador_monitoreo`.
- **Incidencia de tramo.** Se quitan `tramo_numero`, `tramo_origen`, `tramo_destino`
  y `ruta_tramo` de Bitácora porque ya figuran en el tramo. Monitoreo recibe
  `id`, `tramo_id`, `tipo`, `severidad`, `fecha`, `direccion`, `notas`, `created_at`,
  `estado`, `importada` y `version`. Los clientes reciben solo `tipo`, `severidad`,
  `fecha` y `estado`.
- **Unidad.** Se conservan `id`, `economico`, `placas`, `operador`, `telefonos` y `equipos`.
- **Despacho.** Comparte los alias de cliente y unidad de Bitácora. Cambian
  `despacho_id` → `id`, `fecha` → `fecha_programada`, `salida_prog` → `salida_patio_programada`,
  `carga_prog` → `cita_carga`, `salida_carga_prog` → `salida_carga_programada`,
  `descarga_prog` → `descarga_programada` e `instrucciones_especiales` → `instrucciones`.
  `lector_emails` separado por coma y espacio pasa a `lectores[]` con el filtro por rol.
  El texto vacío da un arreglo vacío.
- **Seguimiento.** `tramo_numero` pasa de texto a número y de `"0"` sin despacho a
  `null`. `requiere_regreso_origen` pasa a booleano. Se incorporan `real_salida_unidad`
  y `cita_salida_unidad` del escenario. `incidencias` pasa de texto con filas separadas
  por `;;` a objetos con `tipo`, `severidad`, `fecha` y `estado`. Monitoreo recibe
  también `id`, `direccion`, `importada` y `version`. El valor nulo da un arreglo vacío.
- **Origen y destino.** Se agrega el `id` del INSERT de `escenario.sql` a `folio`,
  `unidad`, `fecha_programada`, `origen`, `lugar_carga` y `destino`.

Las fotos de diciembre de 2026 usan horas locales. Se sustituye el espacio por `T`
y se agrega `-06:00` a creación y actualización, horas de salida, carga, descarga,
vacío, regreso, primeras y últimas horas del viaje, marcas GPS, citas y fecha de
incidencia. Las fechas sin hora no cambian. Solo se reconstruye `null` desde el
texto vacío de Bitácora para `telefono` en viajes y despachos, `instrucciones`
en tramos e `instrucciones_especiales` en despachos, según el escenario grabado.

## Verificación de la paridad

Desde `api/`, `cargo test --test lectura_paridad` importa el escenario anclado al
11 de diciembre de 2026 a mediodía en Ciudad de México. Coteja las siete lecturas
del inventario con los 52 casos de `tests/fixtures/paridad/casos.json`, sus usuarios
y parámetros. Usa firmas locales para las sesiones y el usuario correspondiente de
la importación. Compara el estado HTTP y el JSON completo. En el detalle de
monitoreo se comprueban por separado las dos extensiones de la 13 antes de
comparar con PHP. Las demás transformaciones se aplican a las fotografías.

Solo se reordenan grupos contiguos empatados en las claves del PHP. El id desempata
en orden descendente en `listar` (inicio y creación) y seguimiento (día y unidad).
En origen y destino (día y unidad), despachos (día, cliente, económico y tramo),
unidades (económico), facetas (económico y cliente) e incidencias de tramo (fecha)
se usa el id ascendente. El listado de Bitácora ya desempataba por id.

### Diferencias intencionales y evidencia

| Decisión | Fotografía o prueba |
|---|---|
| Sesión ausente devuelve 401 con el cuerpo de v2 | `sin-sesion` en los siete endpoints |
| Cuenta sin clientes devuelve 403 `sin_acceso`. Se omite el antiguo centinela `cliente_ids=0` de despachos. El id cero literal es inválido en v2 | `lector-sin-clientes` en los siete endpoints |
| Cliente ajeno recibe lista vacía en `listar` y `unidades` y 404 en `obtener`, igual que un id inexistente | `lector-cliente-ajeno` del Planificador y `admin-no-existe` |
| Se excluyen viajes 7 y 8 en papelera y 11 con unidad inactiva. El tramo 16 deja de influir en el viaje 6. La última descarga visible pasa de las 19:00 a las 02:00 del 12 de diciembre | `listar/admin`, `listar/lector-un-cliente` y `listar/editor-un-cliente`. En `listar/admin-pagina-2` se comprueba primero la página original y luego se repagina el listado completo filtrado, de `[8, 2]` a `[2, 6]` |
| El detalle de monitoreo agrega versión y bitácora. Los clientes no reciben ninguno de esos campos | `lectura_paridad.rs`, prueba `r22_r23_e4…` verifica el formato y la página vacía del escenario. `lectura_recursos.rs`, pruebas `r7_version…` y `r7_r8_r9_eventos…` verifican cambios, notas, orden y privacidad con datos |
| El detalle excluye viajes y tramos en papelera e incluye los tramos cancelados | `lectura_paridad.rs`, prueba `r13_r23_papelera…`. El viaje 6 conserva los tramos 14 y 15 |
| Despachos 16, 17 y 18 en papelera excluidos. El correo del lector del despacho 6 solo se muestra al propio lector y a monitoreo | `obtener_despachos`, casos `admin`, `lector-un-cliente`, `editor-un-cliente` |
| Se conservan creación y actualización del viaje 10 a las 18:00, aunque sean posteriores al ancla | `obtener_viajes/admin-kpis` y `listar/admin` |
| Las incidencias de cliente solo llevan tipo, severidad, fecha y estado. Se omiten `operador_monitoreo` y `observaciones`. Se conservan las notas del viaje e instrucciones | `lector-un-cliente` y `editor-un-cliente` en `obtener_viajes`, `obtener` y `obtener_seguimiento`. La prueba `r22_r23_e4…` verifica las claves antes de mapear la foto |
| `con_tramos=false` omite el campo que el PHP dejaba como arreglo vacío. La búsqueda trata `%`, `_` y la barra inversa como texto | `admin-busqueda` y prueba `r7_cada_filtro…` en `viajes_listado.rs` |
| Límite fuera de rango, estado desconocido, fecha en formato día/mes/año, lista de clientes vacía y parámetro `ahora` devuelven 400 | `lectura_paridad.rs`, prueba `r13_r23_papelera…`. La foto `admin-orden-incidencias` usa el reloj fijo en vez de enviar `ahora` |
| La consulta equivalente a `vista=kpis` sin clientes explícitos devuelve a admin el conjunto autorizado. Los KPI del día usan el resumen y los conteos de los tramos de hoy | `r15_r22_r23_kpis…` compara con `admin-kpis`, `admin` y `lector-un-cliente` de `obtener_viajes` |
| El error de base no revela el SQL ni los nombres de tablas | `lectura_comun.rs`, prueba `r3_una_tabla_que_falta…` |

A la hora ancla, los tramos con retraso son 4, 6, 9, 11, 12 y 20. El viaje 4
está cancelado y por ello solo los viajes 2, 3, 5 y 10 cuentan como retrasados.
Los viajes 2, 3 y 5 tienen incidencias. Estos valores del escenario completan las
banderas que PHP no devolvía. Las pruebas de R10 ejercitan por separado los cambios
de horario y estado que alteran esos resultados.

## Escrituras de monitoreo y matriz de paridad (R43)

La feature `migracion-escritura-monitoreo` cubre **26 entradas** del [inventario](api-legacy.md): **15** de `legacy/bitacora/src/` (`B`) y **11** de `legacy/planificador/src/` (`P`), repartidas en **4 lecturas** (`4 + 7 + 4 + 4 = 19` fotografías en `tests/fixtures/paridad/`) y **22 escrituras** (20 portadas en `/api/v2` y 2 retiros aprobados verificados en `migracion-corte`). Todas las rutas v2 siguientes viven bajo `/api/v2`, exigen `Authorization: Bearer` y devuelven `Cache-Control: no-store`.

### Contrato común de escritura v2

- **Monitoreo (`admin`, `monitorista` con doble factor):** seguimiento, GPS, estado de tramo y viaje, reaperturas, notas, incidencias, papelera y restauraciones. Ambos roles cliente reciben `403 sin_permiso`.
- **Solicitudes de edición:** `cliente_editor` crea y consulta las propias; solo `admin` lista la bandeja administrativa, cambia estado de revisión o aplica cambios programados.
- **Cabeceras y convivencia:** las escrituras exigen `Idempotency-Key` (UUID) e `If-Match` (versión de 64 hexadecimales entre comillas dobles), rechazan `_method` con `405` y responden `503 solo_lectura` cuando `capacidad_escritura` está apagada.
- **Estado de implementación:** las rutas de monitoreo, incidencias, papelera y solicitudes de edición (`/viajes/{id}/tramos/{tramo_id}/seguimiento`, `/gps`, `/estado`, `/viajes/{id}/estado`, `/notas`, `/reaperturas`, `/incidencias*`, `/papelera*`, `/solicitudes-edicion*` y `/despachos/{id}/solicitudes-edicion`) están declaradas en `api/src/routes/` (`monitoreo.rs`, `incidencias.rs`, `papelera.rs`, `solicitudes.rs`, `mod.rs`) y publicadas en `web/src/lib/api/{openapi.json,tipos.ts}`. La verificación de integración corre con `cargo test` (`monitoreo_paridad.rs`, `monitoreo_escrituras_php.rs`, `monitoreo_escritura.rs`, `monitoreo_incidencias.rs`, `monitoreo_papelera.rs`, `monitoreo_solicitudes.rs`).

### Matriz de las 26 entradas legado

| # | Entrada legado (`src/`) | Roles legado → v2 | Equivalente / retiro v2 | Divergencias y motivo | Resultado esperado |
|---:|---|---|---|---|---|
| 1 | `POST B:api/viajes.php?action=contar_solicitudes_edicion` | `admin` → `admin` | `GET /api/v2/solicitudes-edicion` (resumen) | Pasa a `GET` y reutiliza el total por atender (`pendiente` + `en_revision`) del resumen administrativo aunque el filtro sea más estrecho (`design` §2). | `200` con conteo exacto igual a las 4 fotos de `contar_solicitudes_edicion`; `403` para `monitorista` y clientes. |
| 2 | `POST B:api/viajes.php?action=listar_solicitudes_edicion` | `admin` → `admin` | `GET /api/v2/solicitudes-edicion` | Pasa a `GET` paginado (`pagina`, `limite`), con resumen y valores vigentes en servidor; se separa de la vista cliente (`design` §2, P8). | `200` equivalente a las 7 fotos (orden pendiente → en revisión → atendidas); `403` para no `admin`. |
| 3 | `POST B:api/viajes.php?action=aplicar_solicitud_edicion` | `admin` → `admin` | `POST /api/v2/solicitudes-edicion/{id}/aplicaciones` | No sustituye valores ni fuerza conflictos (`confirmar_conflicto`); exige vínculo inequívoco por despacho y originales vigentes (P8, P9). | `200` aplicando solo campos propuestos y evento; `409` ante cambio de originales, ambigüedad, cierre, papelera o folio duplicado. |
| 4 | `POST B:api/viajes.php?action=cambiar_estado_solicitud_edicion` | `admin` → `admin` | `PUT /api/v2/solicitudes-edicion/{id}/estado` | Requiere `If-Match` e `Idempotency-Key`; comentario hasta 500 caracteres y bloqueo de concurrencia. | `200` cambiando a `en_revision` o `rechazada`; `409` si ya fue aplicada o cambió de versión. |
| 5 | `POST B:api/viajes.php?action=agregar_incidencia` | `admin, editor` → `admin, monitorista` | `POST /api/v2/viajes/{id}/tramos/{tramo_id}/incidencias` | Reserva el alta a monitoreo (regla de oro); conserva rechazo en cerrados y autor de `B`, rechaza severidad inválida como `P` (P6). | `201` con incidencia `abierta` y evento; `400` con severidad inválida; `409` en tramo cerrado; `404` si está en papelera o no existe; `403` a clientes. |
| 6 | `POST B:api/viajes.php?action=eliminar_incidencia` | `admin, editor` → `admin, monitorista` | `POST /api/v2/incidencias/{origen}/{incidencia_id}/anulaciones` | Sustituye el borrado físico por anulación motivada (1–255) conservando historial; verifica tramo y viaje (P6). | `201` marcando anulación y decrementando `activas`; `400` sin motivo; `403` a clientes; `404` si no existe. |
| 7 | `POST B:api/viajes.php?action=guardar_gps` | `admin, editor` → `admin, monitorista` | `PUT /api/v2/viajes/{id}/tramos/{tramo_id}/gps` | Reserva GPS a monitoreo; exige los 6 pares estructurados (`ok`/`pending`/`na`) y usa reloj del servidor, sin guardar lista vacía sin entrada (P4). | `200` persistiendo `gps_estado` y `gps_timestamp` del servidor + evento `gps`; `400` con claves/estados inválidos; `403` a clientes. |
| 8 | `POST B:api/viajes.php?action=actualizar_tramo` | `admin, editor` → `admin, monitorista` | `PATCH /api/v2/viajes/{id}/tramos/{tramo_id}/seguimiento` + `PUT …/estado` | Separa seguimiento (6 reales y `operador_monitoreo`) de cambio de estado; devuelve fila y versión actuales, nunca el GEO anterior (P1, P3, P4). | `200` con reales/GEO actualizados y avance inferido (`pendiente` ↔ `en_curso`); `409` en tramo cerrado o al intentar cambiar programación; `403` a clientes. |
| 9 | `POST B:api/viajes.php?action=completar_tramo` | `admin, editor` → `admin, monitorista` | `PUT /api/v2/viajes/{id}/tramos/{tramo_id}/estado` (`completado`) | Rechaza tramos cerrados/papelera como `P`, activa solo el siguiente `pendiente` si no hay otro `en_curso` como `B`, suma 1 uso en primer cierre sin reactivar rutas ocultas (P4). | `200` cerrando tramo, recalculando viaje y devolviendo `tramo_activado`; `409` si ya estaba cerrado. |
| 10 | `POST B:despachos/cambiar_estado_viaje.php` | `admin, editor` → `admin, monitorista` | `PUT /api/v2/viajes/{id}/estado` | Reserva el estado de ejecución a monitoreo; conserva tramos completados y filas en papelera (P1, P4). | `200` actualizando abiertos y recalculando; `409` al salir de cierre, volver a `planificado` con avance o cancelar con todo completado; `403` a clientes. |
| 11 | `GET B:despachos/obtener_papelera.php` | `admin` → `admin, monitorista` | `GET /api/v2/papelera` | Amplía lectura a `monitorista`, incluye tramos aislados eliminados, `version`, conjunto afectado y `bloqueo` sin exponer correos (P7). | `200` paginado (`limite=25`/`50`) coherente con las 4 fotos de `obtener_papelera`; `403` para clientes. |
| 12 | `POST B:despachos/reabrir_viaje.php` | `admin` → `admin, monitorista` | `POST /api/v2/viajes/{id}/reaperturas` | Habilita también a `monitorista`; exige motivo (10–500) y selección válida, registrando `viaje_reaperturas` y evento (P4). | `201` reabriendo completados a `en_curso` y cancelados sin reales a `pendiente`; `400` motivo/selección vacía; `409` selección inválida. |
| 13 | `POST B:origen_destino/actualizar_origen_destino.php` | `admin, editor` → retiro | Retirado en `migracion-corte` | Modificaba programación compartible por folio/económico/día reescribiendo histórico; se reemplaza por portal (`15`) o solicitudes (`R25–R29`, P3, P9). | Retiro verificado en `17` (sin ruta en v2; en PHP legacy bloqueado tras corte). |
| 14 | `POST B:seguimiento/actualizar_fecha_programada.php` | `admin, editor` → retiro | Retirado en `migracion-corte` | Solo movía fecha en seguimiento histórico; se reemplaza por edición en portal (`15`) o solicitudes (`R25–R29`, P3, P9). | Retiro verificado en `17` (sin ruta en v2; en PHP legacy bloqueado tras corte). |
| 15 | `POST B:seguimiento/guardar_seguimiento.php` | `admin, editor` → `admin, monitorista` | `PATCH T/seguimiento` + `PUT T/gps` + `POST T/incidencias` + `PUT I/estado` + `POST V/notas` | Sustituye el upsert ambiguo por folio/económico/día (sin filtro de cliente y que pisaba incidencias) por operaciones acotadas por tramo; `seguimiento_despacho` queda histórico (P3). | Cada operación persiste por `viaje_id`/`tramo_id` con evento propio sin sobrescribir clientes ajenos; `403` a clientes. |
| 16 | `POST P:api/viajes.php?action=crear_solicitud_edicion` | `admin, editor` → `cliente_editor` | `POST /api/v2/despachos/{id}/solicitudes-edicion` | Reserva la solicitud al `cliente_editor` sobre despachos propios **después del día de captura** en CDMX; serializa 1 abierta por despacho (R25, P8). | `201` creando solicitud `pendiente` y evento; `403` a `cliente_lector` y monitoreo; `404` en despacho ajeno o inexistente; `409` en el día de captura, sin vínculo único, tramo cerrado o solicitud abierta. |
| 17 | `GET P:api/viajes.php?action=listar_solicitudes_edicion` | `admin, editor, lector` → `cliente_editor, cliente_lector` | `GET /api/v2/solicitudes-edicion/propias` | Separa la vista cliente de la de `admin` y añade filtro de cliente activo vigente además de usuario solicitante (P8). | `200` paginado equivalente a las 4 fotos de `P` (traduciendo `100` de primera página en paridad); excluye clientes revocados. |
| 18 | `DELETE P:api/viajes.php?action=eliminar_despacho` | `admin, editor` → `admin, monitorista` | `POST /api/v2/viajes/{id}/papelera` o `POST /api/v2/viajes/{id}/tramos/{tramo_id}/papelera` | Reserva papelera a monitoreo, exige motivo (1–255) y guarda operación reversible con restauración (`R22–R24`, P7; la revocación de enlaces queda para la feature 19). | `200` marcando eliminación lógica reversible de conjunto inequívoco; `405` a `DELETE` o `?_method=DELETE`; `403` a clientes. |
| 19 | `DELETE P:api/viajes.php?action=eliminar_registro` | `admin, editor` → `admin, monitorista` | `POST /api/v2/viajes/{id}/papelera` o `POST /api/v2/viajes/{id}/tramos/{tramo_id}/papelera` | Sustituye el borrado agrupado por cliente/unidad/folio de `P` por selección explícita por id y motivo, sin cancelar silenciosamente viajes (P7). | Misma salida reversible que #18; `405` a `DELETE`/`?_method=DELETE`; `403` a clientes. |
| 20 | `PUT P:api/viajes.php?action=actualizar_tramo` | `admin, editor` → `admin, monitorista` | `PATCH /api/v2/viajes/{id}/tramos/{tramo_id}/seguimiento` | Separa la programación (de `15`) de los reales/GEO (solo monitoreo) y sincroniza estado del viaje; rechaza `?_method=PUT` (P1, P3, P4). | `200` actualizando solo reales/GEO; `403` si cliente envía reales o a clientes en monitoreo; `405` con `?_method=PUT`. |
| 21 | `PUT P:api/viajes.php?action=completar_tramo` | `admin, editor` → `admin, monitorista` | `PUT /api/v2/viajes/{id}/tramos/{tramo_id}/estado` (`completado`) | Solo activa siguiente tramo si no hay otro `en_curso`, no reactiva rutas ocultas y restringe a monitoreo (P4). | Igual que #9; `405` con `?_method=PUT`; `403` a clientes. |
| 22 | `PUT P:api/viajes.php?action=guardar_gps` | `admin, editor` → `admin, monitorista` | `PUT /api/v2/viajes/{id}/tramos/{tramo_id}/gps` | Ignora hora enviada por cliente y exige objeto estructurado de 6 claves; sin hora explícita, la fotografía PHP normaliza `date()` como `<hora-php>` (regla `hora-php`, verificando en `monitoreo_escrituras_php.rs` que el valor guardado cambia y v2 sella con `clock_timestamp()`). | Igual que #7; `405` con `?_method=PUT`; `403` a clientes. |
| 23 | `POST P:api/viajes.php?action=agregar_incidencia` | `admin, editor` → `admin, monitorista` | `POST /api/v2/viajes/{id}/tramos/{tramo_id}/incidencias` | Rechaza tramos cerrados como `B` y guarda `actor_id` de sesión (P6). | Igual que #5; `409` en tramo cerrado. |
| 24 | `DELETE P:api/viajes.php?action=eliminar_incidencia` | `admin, editor` → `admin, monitorista` | `POST /api/v2/incidencias/{origen}/{incidencia_id}/anulaciones` | Anula con motivo en vez de `DELETE` físico; comprueba relación completa de tramo y viaje (P6). | Igual que #6; `405` a `DELETE`/`?_method=DELETE`. |
| 25 | `DELETE P:api/viajes.php?action=eliminar_tramo` | `admin, editor` → `admin, monitorista` | `PUT /api/v2/viajes/{id}/tramos/{tramo_id}/estado` (`cancelado`) o `POST …/papelera` | En `P` «eliminar» cancelaba incluso completados sin papelera; en v2 cancelación y papelera se separan y preservan completados (P1, P4, P7). | `200` cancelando solo si está abierto (si era el último no cancelado, cancela el viaje) o enviando a papelera con motivo; `409` en cerrado al cancelar. |
| 26 | `DELETE P:api/viajes.php?action=eliminar_viaje` | `admin, editor` → `admin, monitorista` | `PUT /api/v2/viajes/{id}/estado` (`cancelado`) o `POST /api/v2/viajes/{id}/papelera` | En `P` sobrescribía tramos completados; en v2 conserva tramos completados y papelera (P1, P4, P7). | `200` cancelando abiertos (o `409` si todo completado) o enviando viaje y abiertos a papelera con motivo; `405` a `DELETE`. |

## Administración (`migracion-administracion`)

Rutas bajo `/api/v2/admin`, solo para el rol efectivo `admin` con segundo factor. El orden de las
comprobaciones es: sesión, rol, fase, cabeceras, cuerpo y estado guardado. Todas contestan con
`Cache-Control: no-store`. Los GET siguen abiertos en convivencia; las escrituras contestan 503 `solo_lectura`.

| Método y ruta | Cuerpo | Cabecera | Éxito |
|---|---|---|---|
| `GET /admin/resumen` | — | — | 200: totales activos, `despachos_hoy` (hoy en Ciudad de México, con la papelera) y hasta cinco altas recientes de cada catálogo |
| `GET /admin/clientes` | — | — | 200: `clientes[]` por nombre e id, también inactivos, con sus dos conteos |
| `POST /admin/clientes` | `{nombre}` | `Idempotency-Key` | 201 con la ficha |
| `PATCH /admin/clientes/{id}` | Uno de `{nombre}` o `{activo}` | `If-Match` | 200 con la ficha |
| `GET /admin/usuarios` | — | — | 200: `usuarios[]` por alta e id descendentes, con rol efectivo, origen o motivo, `vinculado` y sus clientes |
| `POST /admin/usuarios` | `{nombre, correo, rol, cliente_ids}` | `Idempotency-Key` | 201 con la ficha, sin acceso hasta vincularse |
| `PATCH /admin/usuarios/{id}` | `{nombre?, rol?}` o solo `{activo}` | `If-Match` | 200 con la ficha |
| `PUT /admin/usuarios/{id}/clientes` | `{cliente_ids}`, el conjunto completo | `If-Match` | 200 con la ficha |
| `POST /admin/cliente-usuario` | `cliente_id` o `cliente_nombre`, más `nombre`, `correo` y `rol` cliente | `Idempotency-Key` | 201 con `cliente_id` y `usuario_id` |

Los tres GET incluyen `escritura_nativa`. `rol` es `monitorista`, `cliente_editor` o `cliente_lector`. `cliente_ids`
va vacío para `monitorista` en el alta.

- **Altas.** Repetir la clave con los mismos datos devuelve la ficha vigente sin duplicarla; con otros datos, 409
  `conflicto`. El alta combinada guarda todo o nada.
- **Cambios.** `If-Match` lleva la `version` de la ficha entre comillas dobles. Sin ella, 428 `version_requerida`;
  con una vieja, 412 `ficha_actualizada`. Un cambio que deja la ficha igual no registra evento. Reenviar el mismo
  conjunto de clientes devuelve la ficha aunque la versión sea vieja: es el reintento de una respuesta perdida.
- **Versión de la cuenta.** Cambia con el nombre, el correo, el estado, el rol, los clientes asignados y el vínculo,
  también si los cambia el operador. No cambia con el baneo en Clerk ni con el nombre de un cliente.
- **Clientes de una cuenta.** Un rol cliente activo conserva al menos un cliente activo. Un cliente inactivo puede
  conservarse o retirarse, no añadirse. Una cuenta de `monitorista` o sin rol decidido también puede recibir
  clientes, sin cambiar lo que ve, para pasarla después a un rol cliente. La excepción es un `lector` heredado sin
  decisión: su primer cliente activo le da el acceso automático de `cliente_lector`.

| Estado | `code` | Cuándo |
|---|---|---|
| 400 | `datos_invalidos` | Campo desconocido, nulo o de otro tipo, nombre vacío, de más de 150 caracteres o con saltos de línea, correo inválido o de más de 190, rol fuera del catálogo, id de cliente inexistente en el cuerpo, id de ruta no positivo. Nombra el campo y su regla, nunca el valor |
| 404 | `no_encontrado` | Id de ruta válido sin ficha |
| 409 | `cliente_ya_existe` | Nombre repetido según la comparación del catálogo: sin mayúsculas, acentos ni espacios al final |
| 409 | `correo_ya_registrado` | Correo de otra ficha, activa o no. Esa ficha no cambia |
| 409 | `cliente_inactivo`, `sin_cliente_activo` | Se añade un cliente inactivo, o un rol cliente se quedaría sin ninguno activo |
| 409 | `reservado_al_operador` | Conceder `admin`, o cambiar rol, estado o clientes de un `admin` o de la cuenta propia |
| 409 | `ultimo_admin` | Quitaría el último `admin` efectivo, activo, vinculado y sin baneo registrado |
| 409 | `conflicto` | Cambiar el rol de una cuenta inactiva, o repetir una clave con otros datos |
| 412, 428 | `ficha_actualizada`, `version_requerida` | Versión vieja o ausente |
| 413, 415 | `cuerpo_demasiado_grande`, `tipo_no_admitido` | Más de 64 KiB, o un cuerpo que no es JSON |

Cada cambio guarda su evento en `bitacora_eventos` en la misma transacción, con ids y valores de negocio y sin
correos. Esos eventos los leen `admin` y `monitorista`, nunca un rol cliente.

### Equivalencia con `src/admin/*.php`

Las fotografías están en `api/tests/fixtures/paridad/bitacora/src/admin/` y
`api/tests/fixtures/escrituras/bitacora/src/admin/`. `api/tests/administracion_paridad.rs` repite cada caso.

| PHP | v2 | Campos y diferencias intencionales |
|---|---|---|
| `GET clientes.php` | `GET /admin/clientes` | `total_unidades` → `unidades_activas`, `total_usuarios` → `usuarios_asignados`, `activo` booleano, fechas RFC 3339. El empate de nombre se resuelve por id |
| `GET usuarios.php` | `GET /admin/usuarios` | `email` → `correo`, `role` → `rol` efectivo, nombres de cliente → objetos. Se retira `tabs` |
| `GET resumen.php` | `GET /admin/resumen` | `clientesActivos`, `usuariosActivos`, `unidadesActivas`, `despachosHoy`, `ultimosClientes` y `ultimosUsuarios` pasan a `snake_case` y a `*_recientes`. «Hoy» es el de Ciudad de México |
| `POST clientes.php` sin `id` | `POST /admin/clientes` | Con un nombre existente el PHP reactivaba ese cliente: ahora es 409 y no cambia. El slug sigue la misma regla, con sufijos `-2`, `-3` |
| `POST clientes.php` con `id` | `PATCH /admin/clientes/{id}` | Un id ausente contestaba 200: ahora es 404. Nombre y estado se cambian por separado |
| `POST usuarios.php` alta | `POST /admin/usuarios` | Con un correo existente el PHP sobrescribía la cuenta: ahora es 409. Un cliente inexistente se descartaba: ahora es 400. Sin contraseña temporal |
| `POST usuarios.php` cambio | `PATCH /admin/usuarios/{id}` y `PUT …/clientes` | Por id, no por correo. Las asignaciones se reemplazan: el PHP solo las añadía. El correo lo cambia el operador |
| `POST cliente_usuario.php` | `POST /admin/cliente-usuario` | Reactivaba el cliente por su nombre y sobrescribía la cuenta: ahora los dos casos son 409 y no queda nada a medias |

## Enlace público de un viaje (`enlace-publico-seguimiento`)

Un viaje tiene como mucho un enlace activo. Lo administran `admin`, `monitorista` (con segundo factor) y
`cliente_editor` en los viajes de sus clientes. `cliente_lector` recibe 403. El orden de las comprobaciones es: sesión,
rol, fase, ruta, cabeceras, cuerpo y viaje. El GET sigue abierto en convivencia; las escrituras contestan 503
`solo_lectura`.

| Método y ruta | Cuerpo | Cabecera | Éxito |
|---|---|---|---|
| `POST /viajes/{id}/enlaces` | `{mostrar_mapa?, mostrar_horarios?, mostrar_operador?, vigencia?}`; `{}` usa `true`, `true`, `false` y `24h` | `Idempotency-Key` | 201 `{enlace}`. Si había uno activo, deja de funcionar |
| `GET /viajes/{id}/enlaces` | — | — | 200 `{enlace}` |
| `PATCH /viajes/{id}/enlaces` | Al menos uno de los mismos campos; lo omitido no cambia | `Idempotency-Key` | 200 `{enlace}`, con la misma URL |
| `DELETE /viajes/{id}/enlaces` | — | — | 204 sin cuerpo |
| `GET /s/{token}` | — | — (sin sesión) | 200 con la vista recortada por los permisos |

`enlace` es `{url, mostrar_mapa, mostrar_horarios, mostrar_operador, vence_el}`. `url` es la ruta relativa `/s/<token>`.

- **Vigencia.** `24h`, `7d` o `30d` son 24, 168 o 720 horas desde que se creó el enlace, también al cambiarla con
  `PATCH`. Si ese plazo ya pasó, 400 y el enlace no cambia. Envía `vigencia` solo si la persona la cambió.
- **Reintentos.** Repetir la clave con los mismos datos devuelve el mismo enlace sin crear otro ni aplicar dos veces el
  cambio. Si ese enlace ya se desactivó, se reemplazó o venció, 409: un reintento nunca recupera una URL apagada.
- **Papelera.** Enviar el viaje, o su último tramo vigente, apaga el enlace en la misma transacción. Restaurarlo no lo
  revive.
- **Vista pública.** Folio, económico, estado, retraso y tramos. `operador` y `horarios` solo con su permiso. Un viaje
  cancelado se ve como cancelado. No abre si el viaje no es visible en el detalle (cliente o unidad inactivos).

| Estado | `code` | Cuándo |
|---|---|---|
| 400 | `datos_invalidos` | Campo desconocido, nulo o de otro tipo, vigencia fuera del catálogo o ya pasada, `PATCH` vacío, clave ausente o que no es UUID |
| 404 | `no_encontrado` | El viaje no existe, es de otro cliente o está en la papelera, o no tiene enlace activo (salvo en `POST`). En `/s/{token}`, cualquier enlace que no abre, con el mismo cuerpo |
| 409 | `conflicto` | La clave se usó con otros datos, o el enlace de ese envío ya no está activo |
| 413, 415 | `cuerpo_demasiado_grande`, `tipo_no_admitido` | Más de 64 KiB, o un cuerpo que no es JSON |
| 429 | `limite` | Solo en `/s/{token}`: más de 120 peticiones por minuto desde la misma IP, con `Retry-After` |

Cada cambio deja `enlace_creado`, `enlace_actualizado` o `enlace_revocado` en `bitacora_eventos`, con permisos y
vencimiento, sin el token ni la URL. Guardar lo mismo y abrir el enlace no dejan evento.

## Planificaciones registradas por clientes

Las cuatro rutas de `/notificaciones/planificaciones` requieren una sesión de
`admin` o `monitorista` con segundo factor. No admiten parámetros de consulta.
Responden con `Cache-Control: no-store`. Las marcas son por usuario y no requieren
`If-Match` ni `Idempotency-Key`.

| Método y sufijo | Cuerpo y efecto |
|---|---|
| GET sin sufijo | Devuelve los lotes de los últimos 14 días. Nunca detecta viajes ni modifica lecturas. |
| POST `/marcar-leida` | `{"id":42}` marca un lote. Si el id positivo no existe, devuelve 200 sin insertar una lectura. |
| POST `/marcar-leidas` | `{"ids":[42,43]}` toma los primeros 100 enteros positivos. Un id repetido se marca una sola vez. |
| POST `/marcar-todas` | Sin cuerpo o con `{}` marca todos los lotes de la ventana, incluidos los que no aparecen en la lista. |

Cada respuesta 200 contiene `notificaciones`, `no_leidas` y `solo_lectura`.
Las marcas devuelven el listado actualizado. Se muestran hasta 30 lotes de
`planificacion_registrada`, del más reciente al más antiguo por `registrado_at`,
con desempate por id descendente. El contador incluye todos los lotes sin leer
desde hace 14 días, con el instante inicial incluido.

Cada lote lleva `id`, `cliente_id`, `cliente`, `creador` (nombre, correo o
`null`), `lote_fecha`, `total_viajes`, `viajes_nuevos`, `leida`,
`fecha_viaje_desde`, `fecha_viaje_hasta` y `registrado_at`. Los extremos del
intervalo pueden ser `null` en datos importados. Al marcar se guarda el total
del momento. Si crece, la diferencia vuelve a aparecer como viajes nuevos
y el lote queda sin leer para quien aún no conoce esos viajes.

La API responde 401 `sin_sesion` o 403 `sin_acceso`, `sin_permiso` (roles
cliente) o `doble_factor_requerido` antes de comprobar la fase. En convivencia
o ante una fase desconocida el listado indica `solo_lectura: true`. Las tres
marcas devuelven 503 `solo_lectura` antes de leer el cuerpo. Con escritura activa,
un id ausente o inválido, una lista sin enteros positivos o un cuerpo incorrecto
producen 400 `datos_invalidos`. Se acepta JSON de hasta 64 KiB (413 al excederlo,
415 para otro tipo de contenido).

En la paridad con `src/notificaciones/planificaciones.php`, `data` pasa a
`notificaciones`, `registrado_at` usa RFC 3339 en Ciudad de México y la fase
se añade a la respuesta. Se conservan los estados HTTP de las cuatro fotografías.
El detector corre por separado cada 30 segundos. Los POST reemplazan las acciones
`marcar_leida`, `marcar_leidas` y `marcar_todas` del PHP.
