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
| 405 | `metodo_no_permitido` antes de autenticar, con los métodos de la ruta en `Allow` (`GET` en las de solo lectura). Ninguna admite HEAD, que responde sin cuerpo |
| 500 | `error_interno` sin detalles del motor de base de datos |
| 503 | `autenticacion_no_disponible` al no poder verificar la sesión o `base_no_disponible` por falta de conexión |

## Rutas y parámetros

| GET | Parámetros admitidos | Respuesta 200 |
|---|---|---|
| `/viajes` | `clientes`, `unidad`, `desde`, `hasta`, `estado`, `q`, `monitorista`, `solo_activos`, `con_incidencias`, `con_retraso`, `incluir_cancelados`, `con_tramos`, `incluir_resumen`, `orden`, `pagina`, `limite` | `viajes[]`, `total`, `pagina`, `limite`, `orden` y opcionalmente `resumen` y `facetas` |
| `/viajes/{id}` | Id de viaje en la ruta. `pagina_eventos`, `limite_eventos` | `viaje` con sus tramos e incidencias. Cada tramo trae `dia_captura`, nulo sin despacho vinculado. `version` sale para monitoreo y `cliente_editor`, y `eventos` solo para monitoreo |
| `/bitacora` | `desde`, `hasta`, `folio`, `cliente`, `usuario`, `tipo`, `incluir_facetas`, `pagina`, `limite` | Solo monitoreo. `eventos[]`, `total`, `pagina`, `limite` y, si se piden, `facetas` |
| `/unidades` | `cliente` obligatorio. Si falta, 400 | `unidades[]` activas por económico e id, con `operador_id` (nulo si no tiene uno activo del catálogo) y `version`. Un cliente ajeno o inexistente produce lista vacía |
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
(el nombre actual del registro hablado, si sigue existiendo: la cuenta para
`"usuario"`, el económico para `"unidad"`, el nombre para `"operador"` y
`"contacto"`, y la etiqueta —si no viene vacía— para `"ruta"` y
`"tramo_catalogo"`; nunca un teléfono ni un correo). Los campos sin valor viajan como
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
| El detalle de monitoreo agrega versión y bitácora. `cliente_editor` recibe la versión para corregir (feature 15) y `cliente_lector` ninguno de los dos | `lectura_paridad.rs`, prueba `r22_r23_e4…` verifica el formato y la página vacía del escenario. `lectura_recursos.rs`, pruebas `r7_version…` y `r7_r8_r9_eventos…` verifican cambios, notas, orden y privacidad con datos |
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

## Portal del cliente (feature 15)

La feature `migracion-portal-cliente` cubre **21 entradas** del [inventario](api-legacy.md): **16** con ruta nueva y **5** que se sustituyen con rutas que ya existen. Todas las rutas viven bajo `/api/v2`, piden `Authorization: Bearer` y responden con `Cache-Control: no-store`.

### Contrato de las escrituras del portal

- **Quién:** solo `cliente_editor`, y solo sobre sus clientes activos. `cliente_lector`, `monitorista` y `admin` reciben `403 sin_permiso`.
- **Cuándo:** con `capacidad_escritura` apagada, hasta `migracion-corte`, toda escritura responde `503 solo_lectura` antes de leer el cuerpo.
- **Cabeceras:** `Content-Type: application/json` en los envíos con cuerpo e `Idempotency-Key` con un UUID en todos. Los `PATCH`, los `DELETE` y `POST /viajes/{id}/tramos` piden además `If-Match` con la `version` leída, entre comillas dobles.
- **Cuerpo:** un objeto JSON de hasta 64 KiB, o de 1 MiB en `POST /viajes` y `PATCH /viajes/{id}`, donde caben 20 tramos con todos sus textos al tope. Más grande es 413 `cuerpo_demasiado_grande`. Va sin claves repetidas ni campos desconocidos (400 `datos_invalidos` con el nombre del campo, sin repetir el valor). Un campo reservado a monitoreo (`*_real`, `gps_*`, `operador_monitoreo`, incidencias) da `403 sin_permiso` antes que cualquier 400. Un texto vacío equivale a nulo.
- **Repetir un envío:** la misma `Idempotency-Key` con el mismo contenido devuelve el primer resultado sin escribir otra vez. Con otro contenido responde `409 conflicto`.
- **Ajeno e inexistente responden igual:** `404 no_encontrado` con el mismo texto.
- **Bitácora:** cada entidad que cambia deja su evento en la misma transacción. Los teléfonos y los correos solo se anotan como `campos_cambiados`, sin su valor.

Errores comunes de las escrituras: 400 `datos_invalidos`, 401 `sin_sesion`, 403 `sin_permiso` o `sin_acceso`, 404 `no_encontrado`, 409 `conflicto`, 413, 415, 500 `error_interno` y 503 `solo_lectura` o `base_no_disponible`.

| Escritura | Cuerpo | Respuesta | 409 propios |
|---|---|---|---|
| `POST /viajes` | `cliente_id`, `folio`, `unidad_id`, `operador_id` y de 1 a 20 `tramos` con `origen`, `destino`, los cuatro horarios programados y, opcionales, `ruta`, `lugar_carga`, `instrucciones`, `requiere_regreso_origen` y `regreso_origen_programado` | 201 `{ viaje }` y `Location` | `empalme`, `folio_repetido` |
| `POST /viajes/{id}/tramos` | Un tramo como los de arriba | 201 `{ viaje }` | `estado_no_permite`, `empalme`, `folio_repetido` |
| `PATCH /viajes/{id}` | `folio` o `tramos[]`, cada uno con su `id` y solo lo que cambia | 200 `{ viaje }` | `estado_no_permite`, `sin_despacho`, `fuera_de_ventana`, `empalme`, `folio_repetido` |
| `POST /rutas-frecuentes/ocultar` | `cliente_id`, `origen`, `lugar_carga`, `destino` | 204, también si ya estaba oculta | — |
| `POST /operadores` | `cliente_id`, `nombre`, `telefonos` opcional | 201 `{ operador }` | `operador_repetido` |
| `PATCH /operadores/{id}` | `nombre` o `telefonos` | 200 `{ operador }` | `operador_repetido` |
| `DELETE /operadores/{id}` | Sin cuerpo | 204 | `operador_asignado` |
| `POST /unidades` | `cliente_id`, `economico` y, opcionales, `placas`, `operador_id`, `telefonos`, `equipos` | 201 `{ unidad }`. Reactiva la unidad dada de baja con ese económico | `unidad_repetida`, `empalme` |
| `PATCH /unidades/{id}` | Cualquiera de los anteriores menos `cliente_id`. `operador_id` nulo quita el operador | 200 `{ unidad }` | `unidad_repetida`, `empalme`, `operador_requerido` |
| `POST /contactos` | `cliente_id`, `nombre` y al menos un teléfono o correo. Opcionales `cargo`, `area`, `prioridad`, `acciones`, `observaciones` | 201 `{ contacto }` | — |
| `PATCH /contactos/{id}` | Cualquiera de los anteriores menos `cliente_id`. Una lista sustituye a la guardada | 200 `{ contacto }` | — |
| `DELETE /contactos/{id}` | Sin cuerpo | 204 | — |

Los horarios van en RFC 3339 con segundos y zona (`2026-12-17T08:40:00-06:00`). En los 400, `tramos[2].cita_carga` es la cita del segundo tramo.

### Lecturas del portal

| GET | Parámetros | Respuesta 200 |
|---|---|---|
| `/empalmes` | `unidad`, `inicio`, `fin`. Opcionales `operador`, `excluir_viaje` | `empalmes[]` por inicio de ocupación e id, cada uno con `motivo` (`unidad` u `operador`) y `estimada`. Una unidad o un operador no visible, dado de baja o de otro cliente que la unidad da 404 |
| `/rutas-frecuentes` | `cliente`. Opcionales `q` (1 a 100 caracteres) y `limite` (1 a 10) | `rutas[]` y `total`, una por firma. `id` nulo si la ruta no está en el catálogo |
| `/operadores` | `cliente` | `operadores[]` activos por nombre e id, y `total` |
| `/contactos` | `cliente` opcional | `contactos[]` activos por nombre e id, con `telefonos` y `correos` como listas |
| `/numeros-emergencia` | Ninguno | `numeros[]`. Solo monitoreo: los roles cliente reciben `403 sin_permiso` |

Con un cliente ajeno o inexistente, las lecturas por cliente responden 200 con la lista vacía.

### Equivalencias con PHP de las 21 entradas

`B` es `legacy/bitacora/src/` y `P` es `legacy/planificador/src/api/`. Las sustituciones no retiran nada: cada retiro se resuelve por separado en el acta de [`migracion-corte`](../specs/migracion-corte/requirements.md) (pregunta 5).

| Entrada PHP | Ruta nueva | Lo que cambia de nombre o de forma |
|---|---|---|
| `GET B:contactos/obtener_directorio_monitoreo.php` | `GET /contactos` | `data` → `contactos`. `departamento` → `area`. El cliente va por id. Texto vacío → nulo. Agrega `version` |
| `GET B:contactos/obtener_numeros_emergencia.php` | `GET /numeros-emergencia` | `data` → `numeros`. `tel` → `telefono` |
| `GET P:planificador.php?action=read&tipo=directorio_monitoreo` | `GET /contactos` | Las filas posicionales pasan a objetos. Teléfonos y correos pasan de texto a listas. Orden por nombre, no por cliente |
| `POST P:planificador.php?action=write#tipo=directorio_monitoreo` | `POST /contactos`, `PATCH /contactos/{id}` | Un contacto por petición, por su `id` |
| `POST P:planificador.php?action=delete_contact` | `DELETE /contactos/{id}` | El `id` pasa a la ruta |
| `GET P:viajes.php?action=verificar_conflictos` | `GET /empalmes` | `unidad_id` → `unidad`. Las fechas pasan a `inicio` y `fin` con hora y zona. `excluir_viaje_id` → `excluir_viaje`. `tiene_conflicto` es que la lista no esté vacía |
| `GET P:viajes.php?action=buscar_rutas` | `GET /rutas-frecuentes` | `cliente_id` → `cliente`, `limit` → `limite`. `id` 0 → nulo. Agrega `instrucciones`, `es_favorito` y `es_ruta_frecuente` |
| `DELETE P:viajes.php?action=ocultar_ruta_historial` | `POST /rutas-frecuentes/ocultar` | La ruta va por sus lugares, también la del catálogo |
| `GET P:viajes.php?action=listar_operadores` | `GET /operadores` | `cliente_id` → `cliente`. Agrega `version` |
| `POST P:viajes.php?action=crear_operador` | `POST /operadores` | — |
| `PUT P:viajes.php?action=actualizar_operador` | `PATCH /operadores/{id}` | `operador_id` pasa a la ruta |
| `DELETE P:viajes.php?action=eliminar_operador` | `DELETE /operadores/{id}` | `operador_id` pasa a la ruta |
| `PUT P:viajes.php?action=actualizar_unidad` | `PATCH /unidades/{id}` | `unidad_id` pasa a la ruta. `economico_nuevo` → `economico` |
| `POST P:viajes.php?action=crear` | `POST /viajes`, y `POST /unidades` para la unidad nueva | Sin `fecha_inicio`. La unidad va por id. Horarios con zona y banderas booleanas |
| `POST P:viajes.php?action=agregar_tramo` | `POST /viajes/{id}/tramos` | `viaje_id` pasa a la ruta. Responde el viaje completo |
| `PUT P:viajes.php?action=actualizar_despacho` | `PATCH /viajes/{id}` | El tramo va por su `id`, no por el de su despacho. Responde el viaje completo |
| `GET P:planificador.php?action=read&tipo=clientes` | Sustitución: `clientes` de `GET /auth/yo` | Prueba: `auth_usuario.rs::r1_yo_devuelve…` |
| `GET P:planificador.php?action=read&tipo=logistica` | Sustitución: `GET /viajes`, `GET /viajes/{id}` y `GET /despachos` | Prueba: `lectura_paridad.rs::r22_r23_e4…` |
| `POST P:planificador.php?action=write#tipo=logistica` | Sustitución: `POST /viajes`, que crea los despachos | Prueba: `portal_cliente_programar.rs::r11_r20_r21_r22…`. La carga por lote es de la 16 |
| `POST P:viajes.php?action=duplicar` | Sustitución: «Duplicar viaje» abre Planificar ya lleno y envía `POST /viajes` | Pruebas: `FormularioViaje.test.tsx` («R61: duplicar viaje») y `planificar.spec.ts` («R50 R61») |
| `PUT P:viajes.php?action=actualizar` | Sustitución: `PATCH /viajes/{id}`, y `PUT /viajes/{id}/estado` y `POST /viajes/{id}/notas` para monitoreo | Pruebas: `portal_cliente_tramos.rs::r25_corrige…` y `monitoreo_escritura.rs` |

### Diferencias intencionales del portal (R46)

`cargo test --test portal_cliente_paridad` compara los 36 casos de lectura y los 25 de escritura con sus fotografías, por respuesta y por filas finales. Cada diferencia se corrige en su prueba. Si no se dice otro archivo, la prueba está en `portal_cliente_paridad.rs`.

| Decisión | Prueba o caso |
|---|---|
| Sin sesión, 401 `sin_sesion`. Sin clientes activos, 403 `sin_acceso` | `r44_cada_fotografia…`, casos `sin-sesion` y `lector-sin-clientes` de las seis lecturas |
| Un lector no escribe contactos, aunque el PHP lo dejaba. Monitoreo tampoco escribe en el portal | `r45_r46_un_lector_no_escribe_contactos`, `r45_un_lector_no_crea_viajes` y `portal_cliente_catalogos.rs::r1_r2_solo_el_editor…` |
| Los números de emergencia son solo de monitoreo | `r44_cada_fotografia…`, casos de los dos roles cliente, y `portal_cliente_lecturas.rs::r41_los_numeros…` |
| Un cliente ajeno da la lista vacía, y una unidad ajena, 404. El PHP daba 403 | `r44_cada_fotografia…`, casos `…-ajeno`, y `portal_cliente_catalogos.rs::r3_un_id_ajeno…` |
| Una unidad dada de baja da 404. El PHP la editaba | `r45_r46_una_unidad_dada_de_baja_no_se_cambia` |
| Horarios en orden, tramos encadenados y fecha mínima | `portal_cliente_programar.rs::r13_r14_r15…` y `r16_hoy_es…` |
| El empalme cuenta por unidad y por operador, también al agregar, al corregir y al reasignar, y no se salta con `permite_viajes_simultaneos` | `r45_r46_crear_con_el_operador_de_otra_unidad`, `r45_r46_asignar_un_operador…`, `portal_cliente_programar.rs::r17_un_empalme…`, `portal_cliente_tramos.rs::r23_valida…` y `r27_el_viaje_corregido…` |
| Un folio que ya tiene otro viaje del cliente da 409 `folio_repetido` | `r45_r46_crear_con_un_folio_repetido_responde_409` |
| Quitar el operador a una unidad con viajes activos da 409 `operador_requerido` | `portal_cliente_catalogos.rs::r37_el_operador…` |
| `fecha_inicio` sale de la primera salida de patio | `portal_cliente_programar.rs::r11_r20_r21_r22…` |
| El despacho de un tramo lleva la fecha de su salida, no la del viaje. Va sin `legacy_key` y nunca pisa uno existente | `r45_r46_agregar_un_tramo…`, `r45_crear_un_viaje` y `portal_cliente_programar.rs::r19_r20…` |
| Corregir solo se puede el día de captura. Otro día da 409 `fuera_de_ventana`, no 403 | `r45_r46_corregir_otro_dia_responde_409` |
| El folio nuevo marca todos los despachos vinculados que cambió. El PHP solo marcaba el del cuerpo y también cambiaba los de otros viajes de la unidad | `r45_r46_corregir_el_folio…` |
| Corregir una ruta también la guarda en el catálogo | `r45_r46_corregir_un_tramo…` |
| Las rutas frecuentes no cuentan tramos en la papelera | `r44_cada_fotografia…`, casos de `buscar_rutas` (`ZAC-LEO`, `QRO-CEL` y `LEO-AGS`) |
| Usar una ruta oculta no la vuelve a mostrar | `r45_r46_agregar_un_tramo_no_reactiva_su_ruta` |
| Ocultar una ruta que no estaba en el catálogo la guarda con su firma y deja de salir | `r45_r46_ocultar_una_ruta_del_historial…` |
| Renombrar un operador cambia el nombre en sus unidades | `r45_r46_cambiar_un_operador_renombra_sus_unidades` |
| Un operador asignado no se da de baja: 409 `operador_asignado` | `r45_r46_dar_de_baja_un_operador_asignado_responde_409` |
| El económico de otra unidad, aunque esté dada de baja, da 409 y no 500 | `r45_r46_el_economico_de_una_unidad_dada_de_baja…` |
| Un contacto se guarda por `id`, sin `legacy_key`: guardar otra vez no lo duplica. Los teléfonos van uno por línea | `r45_r46_cambiar_un_contacto_no_lo_duplica` y `r45_crear_un_contacto` |
| Estado y municipio van en mayúsculas también con acentos («QUERÉTARO»). El PHP dejaba «QUERéTARO» | `r44_cada_fotografia…`, casos de `obtener_numeros_emergencia` |
| Los errores no dicen nada de MariaDB, de PostgreSQL ni del valor recibido | `r45_r46_el_economico…` y `portal_cliente_catalogos.rs::r4_r5_r6…` |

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

## Mensajes del viaje y aviso al operador (`mensajes-viaje`)

Cada viaje tiene una conversación entre monitoreo y su cliente. Escriben los cuatro roles, también `cliente_lector`;
`admin` y `monitorista` con segundo factor. Un mensaje no se edita ni se borra: los demás métodos dan 405, con `Allow`.
El orden de las comprobaciones es: sesión, rol, fase, viaje, cabeceras y cuerpo. Las lecturas siguen abiertas en
convivencia; las escrituras contestan 503 `solo_lectura`.

| Método y ruta | Parámetros o cuerpo | Cabecera | Éxito |
|---|---|---|---|
| `GET /viajes/{id}/mensajes` | `limite` (1 a 100, 50 por omisión), `antes_de` (`id` de un mensaje del viaje) | — | 200 `{mensajes, total, hay_anteriores, limite}` |
| `POST /viajes/{id}/mensajes` | `{cuerpo}`, de 1 a 2000 caracteres | `Idempotency-Key` | 201 con el mensaje |
| `POST /viajes/{id}/avisos-operador` | `{mensaje, tramo_id?}`, `mensaje` de 1 a 1000 caracteres | `Idempotency-Key` | 201 `{aviso, wa_me_url}`. Solo monitoreo |
| `GET /notificaciones/mensajes` | — | — | 200 `{conversaciones, no_leidos, solo_lectura}` |
| `POST /notificaciones/mensajes/marcar-leida` | `{viaje_id, hasta}` | — | 200 con lo que queda sin leer. `hasta` (obligatorio, ≥1) es el último mensaje visto: la marca llega hasta ahí y nunca lo pasa (R8) |
| `POST /notificaciones/mensajes/marcar-todas` | `{hasta}` | — | 200 con lo que queda sin leer, con el mismo `hasta` por viaje |

- **Conversación.** Trae los mensajes más recientes en orden cronológico. Si `hay_anteriores`, pide los demás con
  `antes_de` igual al `id` del primero. `origen` es `monitoreo`, `cliente` o `regla`; sale del rol de quien escribe. Solo
  con `regla` viene `regla_proponente`, y `autor_nombre` es el nombre visible de la regla.
- **Aviso al operador.** Tracker no envía nada: guarda el aviso y devuelve el enlace `https://wa.me/<digitos>?text=…`
  para abrirlo en WhatsApp. Usa el primer número del operador asignado a la unidad. Si no hay operador o no tiene
  teléfono, el primero de la unidad. Un número de México queda en `52` y 10 dígitos, también si trae `044`, `045`, `01` o
  `+52 1`. Uno de otro país lleva `+` (uno de 11 dígitos que empieza con 1 sin `+` da 400, R6). Una extensión escrita con letras
  (`ext. 12`) se descarta; pegada solo con dígitos da 400. Un teléfono del operador que no sirve da 400; no se cambia por
  el de la unidad. `aviso` no repite el teléfono.
- **Campana.** Cuenta los mensajes de la otra parte: para monitoreo, los del cliente; para un cliente, los de monitoreo
  y los de una regla. Trae hasta 50 conversaciones, y `no_leidos` suma también las que no caben. Solo aparecen viajes que
  se pueden abrir en el detalle.
- **Marcas.** Son por usuario y nunca retroceden. Llegan hasta el `hasta` pedido (el último mensaje visto) y nunca lo pasan; un mensaje que llega después vuelve a contar.
- **Reintentos.** Repetir la clave con los mismos datos devuelve el mismo mensaje o aviso, sin otro evento.

| Estado | `code` | Cuándo |
|---|---|---|
| 400 | `datos_invalidos` | Campo desconocido, nulo o de otro tipo, texto vacío o largo, `antes_de` de otro viaje, sin teléfono de 10 a 15 dígitos, clave ausente o que no es UUID |
| 403 | `sin_permiso` | Un rol cliente en `avisos-operador`, o quien perdió su acceso a media petición |
| 404 | `no_encontrado` | El viaje no existe, es de otro cliente, está en la papelera o no se ve en el detalle; o `tramo_id` no es un tramo vigente de ese viaje |
| 409 | `conflicto` | La clave se usó con otros datos |
| 413, 415 | `cuerpo_demasiado_grande`, `tipo_no_admitido` | Más de 64 KiB, o un cuerpo que no es JSON |

Cada envío deja `mensaje_enviado` (con el `origen`) o `aviso_operador_whatsapp` (con el tramo) en `bitacora_eventos`, sin
el texto, el teléfono ni la URL. Salen en la bitácora general. No salen en la del viaje ni cambian su versión: un mensaje
no invalida un formulario abierto. Marcar como leído no deja evento.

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


## Informes (16): operaciones v2

- `GET /viajes?vista_informe=kpis|ejecutivo&desde&hasta&clientes&unidad&estado&categoria`:
  la vista del periodo devuelve `informe` (indicadores de R18, desglose por
  tipo de incidencia y detalle paginado) y `facetas.clientes` con el mismo
  alcance. Es **solo de monitoreo**: un rol cliente recibe 403 `sin_permiso`,
  también sin `formato`. El KPI selecciona por viajes que cruzan el periodo
  inclusivo (también cancelados, sin papelera); el ejecutivo, por la fecha
  local de `salida_patio` programada dentro del periodo (sin salida, fuera).
- Descarga del periodo: el mismo `GET` con `formato=pdf|csv` exige
  `If-Match` con la `version_consulta` que vio la persona (400 sin ella, 409
  si cambió); el CSV solo existe para el ejecutivo. Límites: 10 000 filas,
  500 páginas PDF, 25 MiB y 30 s de generación (413/503), una sola plaza de
  archivo compartida (429 con `Retry-After`); selección vacía, 422 sin
  archivo parcial. El nombre lleva tipo y fechas ISO, nunca un id.
- `/informes`: lista y detalle congelado por rol (R21/R23), alta que
  recalcula en el servidor y compara la versión (R22), reemplazo con
  `If-Match` y retiro lógico con versión (R25). El PDF de una copia lleva la
  **hora de la copia** como referencia, los filtros por nombre y el desglose
  por tipo; el de una consulta, su hora de cálculo.
- PDF y CSV comparten visibilidad con la vista: para roles cliente solo la
  proyección (título «Informe ejecutivo», sin autor, título libre, teléfonos,
  notas, instrucciones, texto libre de incidencias, `operador_monitoreo` ni
  JSON interno). El texto del usuario se trata como texto: sin contenido
  activo en el PDF y con las fórmulas neutralizadas en el CSV (R28).

## Informes (16): diferencias deliberadas con el PHP fotografiado

Paridad ejecutable en `api/tests/informes_paridad.rs` contra las fotografías
de escrituras de `informe-4.md`. Cada diferencia va por id, con su motivo;
ninguna es aceptación general: son los cambios que la spec de la 16 manda
sobre el comportamiento heredado.

| Id | PHP (fotografiado) | v2 | Motivo |
|---|---|---|---|
| `inf-guardar-contadores` | `guardar_informe.php` guarda los contadores, el autor y las filas que manda el navegador (`total_despachos`, `a_tiempo`, `datos_informe` como texto) | `POST /informes` solo recibe título, cliente, periodo, filtros y `version_consulta`; el servidor recalcula y compara la versión (409 si cambió) | R22: la copia no puede imponer filas ni contadores; un contador del cliente no es evidencia |
| `inf-guardar-identidad` | Actualiza «el último» informe de la misma fecha, cliente y creador, sin versión | Identidad por autor, cliente, periodo y filtros con unicidad vigente; reemplazar exige `If-Match` con la versión de la copia | R22/P9: sin identidad estable, dos guardados pisarían la misma copia ajena |
| `inf-eliminar-fisico` | `eliminar_informe.php` borra la fila (`DELETE`) | `DELETE /informes/{id}` retira con marca, fecha y actor; la fila y sus descargas quedan fuera de lista, detalle y archivos | R25: el retiro lógico conserva la auditoría y los viajes intactos |
| `inf-detalle-cliente` | El detalle devuelve el JSON guardado tal cual, también a un lector (con autor y texto libre) | El cliente solo ve la proyección: título «Informe ejecutivo», sin autor, teléfonos, notas, instrucciones ni JSON interno | R21: la copia interna no es visible para roles de cliente en ningún campo |
| `inf-sheet-descargar` | `sheet_descargar` baja un Google Sheet por URL a XLSX en base64 | No existe ninguna ruta de descarga desde Sheets ni por URL; el archivo entra solo como `.xlsx` local (`POST /importaciones/hojas`) | R8/R9 y retiro de la fila 28 de la 17: sin peticiones salientes ni credenciales ajenas |
| `inf-periodo-gps` | La validación GPS del ejecutivo se infiere al dibujar; una fecha de validación sola puede leerse como validado | Se clasifica por conceptos (`ok`/`pending`/`na`, con la forma legada de solo seleccionados): «Validado», «Validación parcial», «No aplica», «Pendiente de validación» | R19: la fecha sola no valida; el caso «con fecha pero sin validar» queda «Pendiente de validación» |
| `inf-pdf-sustituciones` | El carácter que la fuente no tiene impedía el archivo o salía sin avisar | No impide la descarga: se dibuja como «?» y el PDF termina con el aviso «Algunos caracteres no se pueden mostrar en este archivo y aparecen como “?”. En pantalla se ven completos.» (enmienda técnica del leader, 2026-12-17) | R26: un emoji en un folio no debe impedir la descarga completa, pero la sustitución no se calla |

## Importación desde Excel (16): operaciones v2 y diferencias deliberadas con el PHP fotografiado

Paridad ejecutable en `api/tests/importaciones_paridad.rs` contra las
fotografías de `plantillas_listar`, `preview`, `plantilla_guardar` y `commit`.
Cada diferencia va por id, con su motivo; ninguna es aceptación general.

- Operaciones: `GET /api/v2/importaciones/plantillas?cliente=`,
  `PUT /api/v2/importaciones/plantillas` (JSON, `Idempotency-Key` y
  `If-Match` al cambiar una activa), `POST /api/v2/importaciones/hojas`,
  `POST /api/v2/importaciones/vistas-previas`,
  `POST /api/v2/importaciones/vistas-previas/{id}/confirmaciones` (el mismo
  libro y opciones otra vez, `Idempotency-Key` e `If-Match`) y
  `GET /api/v2/importaciones/lotes/{id}/errores.csv`. Todo es exclusivo de
  `admin` con segundo factor, y las escrituras respetan la fase.

| Id | PHP (fotografiado) | v2 | Motivo |
|---|---|---|---|
| `imp-plantillas-lista` | `POST importar_viajes.php?action=plantillas_listar` con `cliente_id`; `data[]` con `id`, `cliente_id`, `nombre`, `mapeo`, `encabezados` y `updated_at` | `GET /importaciones/plantillas?cliente=`; `plantillas[]` con los mismos datos (`actualizado_en` en RFC 3339 de México), más `version` y `solo_lectura` | R7 y el contrato de la v2: lectura con método GET, y la versión opaca que el `If-Match` necesita |
| `imp-preview-libro` | `preview` recibe `rows` ya parseadas por el navegador | `POST /vistas-previas` recibe el libro `.xlsx` real en multipart y lo lee en el servidor con calamine | R8/R10 y C16-11: el servidor no confía en las filas que manda el navegador; la paridad alimenta el libro `preview-rows.xlsx` |
| `imp-preview-mas-estricta` | El PHP dio por válidas las filas 2 y 3 del libro, sin operador ni horarios (la 3 sin folio) | La v2 exige operador activo identificable, los cuatro horarios y folio: esas filas quedan con error (R11/R12) | R11/R12: el PHP importaba viajes imposibles de operar; el folio obligatorio no se genera |
| `imp-preview-duplicado-doble` | El PHP solo marcó la fila 5 como duplicada | La v2 marca las dos filas implicadas del mismo número de tramo (2 y 5) (R13) | R13: las filas implicadas, aunque difieran las rutas |
| `imp-preview-conteos` | `summary`: `total_rows`, `valid_rows`, `error_rows`, `duplicate_rows` | `totales`: `seleccionadas`, `nuevas`, `omitidas`, `con_errores`, `avisos`, `fuera_de_fecha`, `viajes`; los tres estados suman `seleccionadas` | R14: conteos disjuntos y una fila con errores cuenta una vez |
| `imp-preview-lote` | `lote_id` del PHP, sin versión | `lote_id` y `version` de la v2 para confirmar con `If-Match` | R15: la confirmación revalida el mismo archivo y opciones |
| `imp-plantilla-guarda` | `plantilla_guardar` devuelve solo `{id}` y da de alta otra fila con el mismo nombre | `PUT` devuelve la plantilla completa; crea o actualiza por cliente y nombre, reactiva y registra al último autor; 201 si creó o reactivó y 200 si cambió. Acepta mapeos incompletos con al menos una correspondencia válida (enmienda del 2026-12-17); los destinos obligatorios se exigen al usarla en la vista previa | R7: una activa por cliente y nombre, con versión |
| `imp-commit` | `commit` aplica las `rows` y devuelve `summary` con `viajes_creados`, `tramos_creados` y `viajes_afectados`; la foto creó 2 viajes y 2 tramos | La v2 confirma una vista previa propia por id, con el mismo libro y opciones y `If-Match`; devuelve `lote_id` nuevo, `viajes_creados`, `viajes_afectados`, `tramos_creados`, `desde` y `hasta`. Con este libro no hay filas nuevas válidas y responde 400 | R15/R16: la confirmación revalida y no aplica nada de filas con error |
| `inf-sheet-descargar` | `sheet_descargar` bajaba un Google Sheet por URL | Sin ruta de descarga externa; el archivo entra como `.xlsx` local | Ya documentada en la sección de informes (R8/R9) |

El contrato publicado (`web/src/lib/api/openapi.json`) incluye estas operaciones
con los errores nuevos `limite_excedido` (413), `archivo_invalido` (422) y el
429 `limite` de la variante `Limite`.

## Motor de reglas (18): operaciones v2

Reglas con umbral editable, alertas del job (cada minuto) y acciones
propuestas que una persona aprueba, edita o descarta; ninguna acción se
aplica sola. La parte 1 publica el contrato con manejadores provisionales
(guardas 401/403 ya efectivas; el contenido llega con la parte 2):

| Operación | Rol | Respuesta |
|---|---|---|
| `GET /api/v2/reglas` | solo `admin` (R1) | `200 {reglas[]}` con `Cache-Control: no-store` |
| `PUT /api/v2/reglas/{clave}` | solo `admin` (R2/R3) | `EditarRegla {umbral?, activa?}` → `200 Regla`; fuera de rango o cuerpo vacío, `400 datos_invalidos`; clave desconocida, `404 no_encontrado`; en convivencia, `503 solo_lectura` |
| `GET /api/v2/alertas` | monitoreo (R10) | `200 {alertas[], total}`; filtros `estado` (activa por omisión), `regla`, `viaje`, `limite`, `pagina` |
| `GET /api/v2/alertas/resumen?viajes=` | monitoreo (R11) | `200 {"<viaje_id>": {activas, en_riesgo}}` solo para viajes visibles no cancelados; sin `viajes`, `400` |
| `GET /api/v2/acciones` | monitoreo (R9) | `200 {acciones[], total}`; pendientes primero por `creada_en` asc (desempate `id`); filtros `estado`, `regla`, `viaje`, `limite`, `pagina` |
| `PATCH /api/v2/acciones/{id}` | monitoreo (R13) | `EditarAccion {parametros}` + `If-Match` con la `version` → `200 Accion` (sigue pendiente, versión +1); inválido, `400`; versión vieja o no pendiente, `409 conflicto` |
| `POST /api/v2/acciones/{id}/aprobar` | monitoreo (R12) | `Idempotency-Key` UUID → `200 Accion` aprobada y alerta resuelta por decisión; no pendiente o caducada, `409`; en convivencia, `503 solo_lectura` |
| `POST /api/v2/acciones/{id}/descartar` | monitoreo (R14) | `DescartarAccion {motivo?}` (≤500) + `If-Match` → `200 Accion` descartada y alerta cerrada; motivo largo, `400`; versión vieja, `409` |
| `GET /api/v2/eventos` | monitoreo (R17) | SSE `text/event-stream` con `no-store`: `alerta`, `accion`, `planificacion` y latido `ping` cada 15 s, solo invalidación mínima (`EventoMotor {tipo, alerta_id?, accion_id?, viaje_id?, lote_id?}`); sin sesión, `401` antes de abrir; cliente, `403`; credenciales en la URL, `400` |

El parámetro `en_riesgo` de `GET /api/v2/viajes` y el contenido de estas
rutas llegan con la parte 2. Los esquemas del contrato son `Regla`,
`ListaReglas`, `EditarRegla`, `Alerta`, `ListaAlertas`, `ResumenPorViaje`,
`Accion`, `ListaAcciones`, `EditarAccion`, `DescartarAccion` y `EventoMotor`.
