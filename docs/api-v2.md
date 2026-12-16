# API v2 · Lectura de viajes

Todas las rutas de esta página empiezan por `/api/v2`. El contrato completo se obtiene
con `GET /api/v2/openapi.json` o con `cargo run -- openapi` desde `api/`. Para consultar
los originales en PHP, ver el [inventario](api-legacy.md).

## Contrato común

Las ocho rutas aceptan GET con `Authorization: Bearer <token de Clerk>`. Devuelven JSON
con `Cache-Control: no-store`. Primero se verifica la sesión, luego los parámetros y
después el acceso en PostgreSQL. Los roles `admin` y `monitorista` requieren segundo factor.
Los roles `cliente_lector` y `cliente_editor` ven únicamente sus clientes activos, incluso
si solicitan otros en los filtros. Si la intersección es vacía, la colección queda vacía.

| Entrada | Formato |
|---|---|
| `cliente`, `unidad` e id de viaje | Solo dígitos, de 1 a 9 223 372 036 854 775 807 |
| `clientes`, `despachos` | De 1 a 100 ids separados por comas. Se deduplican |
| `desde`, `hasta` | Día real `AAAA-MM-DD`, límites inclusivos y en orden |
| `pagina`, `limite` | Página de 1 a 10 000 y tamaño de 1 a 500. Por omisión 1 y 50 |
| Banderas | `true` o `false` |
| `q`, `monitorista` | De 1 a 100 caracteres tras quitar los espacios de los extremos |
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
| `/viajes/{id}` | Id de viaje en la ruta. Sin consulta | `viaje` con sus tramos e incidencias |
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
  `id`, `tramo_id`, `tipo`, `severidad`, `fecha`, `direccion`, `notas` y `created_at`.
  Las únicas claves para cliente son `tipo`, `severidad` y `fecha`.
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
  por `;;` a objetos con `tipo`, `severidad`, `fecha` y, para monitoreo, `direccion`,
  separados antes por ` | `. El valor nulo da un arreglo vacío.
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
la importación. Compara el estado HTTP y el JSON completo. La transformación se
aplica exclusivamente a las fotografías.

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
| El detalle excluye viajes y tramos en papelera e incluye los tramos cancelados | `lectura_paridad.rs`, prueba `r13_r23_papelera…`. El viaje 6 conserva los tramos 14 y 15 |
| Despachos 16, 17 y 18 en papelera excluidos. El correo del lector del despacho 6 solo se muestra al propio lector y a monitoreo | `obtener_despachos`, casos `admin`, `lector-un-cliente`, `editor-un-cliente` |
| Se conservan creación y actualización del viaje 10 a las 18:00, aunque sean posteriores al ancla | `obtener_viajes/admin-kpis` y `listar/admin` |
| Las incidencias de cliente solo llevan tipo, severidad y fecha. Se omiten `operador_monitoreo` y `observaciones`. Se conservan las notas del viaje e instrucciones | `lector-un-cliente` y `editor-un-cliente` en `obtener_viajes`, `obtener` y `obtener_seguimiento`. La prueba `r22_r23_e4…` verifica las claves antes de mapear la foto |
| `con_tramos=false` omite el campo que el PHP dejaba como arreglo vacío. La búsqueda trata `%`, `_` y la barra inversa como texto | `admin-busqueda` y prueba `r7_cada_filtro…` en `viajes_listado.rs` |
| Límite fuera de rango, estado desconocido, fecha en formato día/mes/año, lista de clientes vacía y parámetro `ahora` devuelven 400 | `lectura_paridad.rs`, prueba `r13_r23_papelera…`. La foto `admin-orden-incidencias` usa el reloj fijo en vez de enviar `ahora` |
| La consulta equivalente a `vista=kpis` sin clientes explícitos devuelve a admin el conjunto autorizado. Los KPI del día usan el resumen y los conteos de los tramos de hoy | `r15_r22_r23_kpis…` compara con `admin-kpis`, `admin` y `lector-un-cliente` de `obtener_viajes` |
| El error de base no revela el SQL ni los nombres de tablas | `lectura_comun.rs`, prueba `r3_una_tabla_que_falta…` |

A la hora ancla, los tramos con retraso son 4, 6, 9, 11, 12 y 20. El viaje 4
está cancelado y por ello solo los viajes 2, 3, 5 y 10 cuentan como retrasados.
Los viajes 2, 3 y 5 tienen incidencias. Estos valores del escenario completan las
banderas que PHP no devolvía. Las pruebas de R10 ejercitan por separado los cambios
de horario y estado que alteran esos resultados.
