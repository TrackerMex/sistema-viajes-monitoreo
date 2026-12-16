---
feature: "migracion-lectura-viajes"
status: approved # draft | approved
tags: [harness, spec]
---

# Requisitos — [[migracion-lectura-viajes]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§1 y §6).
> Contexto: `docs/stack.md` §6.3 (paridad y línea base), [[../../docs/api-legacy|el inventario del PHP]]
> (los 7 endpoints con `migracion-lectura-viajes` en la columna Feature),
> las fotografías de `api/tests/fixtures/paridad/`, `docs/verification.md`
> («Paridad con PHP» y «Aislamiento por cliente») y lo que dejó
> [[../migracion-auth-roles/design|migracion-auth-roles]] («Para las features siguientes»).

Esta feature crea las primeras rutas de datos de `/api/v2`: viajes (listado y
detalle con tramos e incidencias), unidades, KPIs del día, despachos,
seguimiento y origen-destino. Todas son de solo lectura y reemplazan a 7
endpoints del PHP (tabla de [[design]], «Rutas»). También publica el contrato
OpenAPI y genera los tipos de la web. No tiene pantallas: la web solo recibe
`web/src/lib/api/` (tipos y cliente); las pantallas son las features 6–10.

Los requisitos marcados **(pregunta N)** dependen de la respuesta del humano a
esa pregunta (al final). Están escritos según la recomendación; si la respuesta
es otra, el leader los ajusta antes de aprobar.

## Términos

- **Rutas de lectura:** las 8 rutas de esta feature: `GET /api/v2/viajes`, `GET /api/v2/viajes/{id}`, `GET /api/v2/unidades`, `GET /api/v2/kpis/hoy`, `GET /api/v2/despachos`, `GET /api/v2/seguimiento`, `GET /api/v2/origen-destino` y `GET /api/v2/openapi.json`.
- **Monitoreo:** los roles efectivos `admin` y `monitorista`. **Roles cliente:** `cliente_editor` y `cliente_lector`.
- **Clientes del usuario:** `Usuario.clientes` (sus clientes activos de `usuario_clientes`), como lo entrega el extractor de `migracion-auth-roles`.
- **Tramo visible:** un tramo fuera de la papelera (`eliminado_at` NULL) que no está `cancelado`. Con `estado=cancelado` o `incluir_cancelados=true` en la petición, también los `cancelado` (como `obtener_viajes.php`).
- **Viaje visible:** un viaje fuera de la papelera, de un cliente activo, con una unidad activa y con al menos un tramo visible; con `incluir_cancelados=true`, también un viaje `cancelado` sin tramos visibles.
- **Tramo con retraso:** un tramo visible que no está `cancelado` y cumple alguna de estas condiciones, donde «ahora» es el reloj de la API y cada real que falta vale «ahora» (regla de `obtener_viajes.php` y de `_calcRetrasoTramo` en `legacy/bitacora/src/index.html`):
  - está `pendiente` o `en_curso`, tiene `salida_patio` y el `salida_patio_real` (o ahora) es posterior;
  - está `en_curso`, tiene `cita_carga` y el `cita_carga_real` (o ahora) es posterior;
  - tiene `descarga_programada` y el `descarga_real` (o ahora) es posterior;
  - requiere regreso a origen, tiene `regreso_origen_programado` y el `regreso_origen_real` (o ahora) es posterior.
- **Viaje con retraso:** un viaje que no está `cancelado` y tiene un tramo con retraso. **Viaje con incidencias:** un viaje con al menos una incidencia en un tramo visible.
- **Orden de salida:** la `salida_patio` más temprana de los tramos visibles del viaje, o su `created_at` si ninguno la tiene.
- **Hoy:** la fecha de «ahora» en `America/Mexico_City`.
- **Reloj de la API:** el reloj que la API usa como «ahora». En producción es el del sistema; en las pruebas se fija (la fecha ancla de las fotografías es el 2026-12-11 12:00 `-06:00`).
- **Fotografía:** la respuesta grabada de un caso de `api/tests/fixtures/paridad/casos.json` para un endpoint PHP.
- **Mapeo:** la tabla de `docs/api-v2.md` que dice, por endpoint PHP, a qué ruta, parámetro y campo nuevo corresponde cada uno, y qué normalización se aplica al comparar.
- **Diferencia intencional:** un caso en que la ruta nueva responde distinto del PHP a propósito (R23). La prueba espera la respuesta corregida, no la del PHP.
- **Volumen sintético:** la base `bitacora_volumen` de `scripts/volumen-sintetico --crear`, importada a la base PostgreSQL `tracker_volumen` (`docs/stack.md` §6.3, nota 2).

## Requisitos funcionales

### Reglas comunes de las rutas de lectura

- **R1**: WHEN llega una petición a una de las rutas de lectura THE SYSTEM SHALL:
  - verificar el token con `SesionClerk` y, tras validar la URL, resolver el mismo `Usuario` de `migracion-auth-roles` con `usuario_de_la_sesion`, con sus mismas respuestas (401 `sin_sesion`, 403 `sin_acceso`, 403 `doble_factor_requerido`, 503 `autenticacion_no_disponible`) y sin consultar los datos;
  - dejar pasar a los cuatro roles efectivos: monitoreo ve todos los clientes y los roles cliente solo los suyos (R19);
  - responder con `Content-Type: application/json` y `Cache-Control: no-store`;
  - responder 405 a cualquier método que no sea GET, sin consultar la base.
- **R2**: IF una petición a una ruta de lectura trae un parámetro de URL desconocido, repetido, vacío o fuera de su formato THEN THE SYSTEM SHALL responder 400 con `{"error":{"code":"datos_invalidos","message":"Revisa «<parámetro>»: <regla>."}}`, que nombra el primer parámetro inválido y su regla sin repetir el valor recibido, y no consultar la base. Los formatos son:
  - un id (`unidad`, `cliente`): entero de 1 a 9 223 372 036 854 775 807, solo dígitos;
  - una lista de ids (`clientes`, `despachos`): de 1 a 100 ids separados por comas, sin elementos vacíos; los repetidos se toman una vez;
  - una fecha (`desde`, `hasta`): `AAAA-MM-DD` de un día que existe; si vienen las dos, `desde` no es posterior a `hasta`;
  - una bandera (`con_tramos`, `incluir_resumen`, `incluir_cancelados`, `solo_activos`, `con_incidencias`, `con_retraso`): `true` o `false`;
  - `estado`: `planificado`, `en_curso`, `completado` o `cancelado`; `orden`: `reciente`, `salida_asc`, `salida_desc`, `estado` o `incidencias`;
  - un texto (`q`, `monitorista`): de 1 a 100 caracteres sin contar los espacios de los lados; `lector`: un correo de 3 a 255 caracteres con una `@`;
  - `limite`: entero de 1 a 500; `pagina`: entero de 1 a 10 000.

  La prueba cubre, por ruta, un parámetro desconocido (incluido `ahora`), uno repetido, uno vacío y cada formato con un valor fuera de rango.
- **R3**: IF PostgreSQL no responde o una consulta falla mientras se atiende una ruta de lectura THEN THE SYSTEM SHALL responder como `AppError::de_la_base`: 503 `base_no_disponible` si no hay conexión y 500 `error_interno` en otro caso, con un mensaje que no trae texto de la base, SQL ni nombres de tablas, y dejar el detalle solo en la traza. La prueba cubre la base cerrada (503) y una tabla que falta (500).
- **R4**: WHILE arma la respuesta de una ruta de lectura THE SYSTEM SHALL escribir:
  - los instantes (`timestamptz`) en RFC 3339 con segundos y el desfase de `America/Mexico_City` en ese instante, p. ej. `2026-12-11T05:00:00-06:00`;
  - las fechas (`date`) como `AAAA-MM-DD`;
  - las banderas como booleanos JSON (`requiere_regreso_origen`, `es_multi_dia`…) y los ids y conteos como números;
  - un NULL de la base como `null` y un texto vacío como `""`, sin convertir uno en otro.

### Listado de viajes

- **R5**: WHEN un usuario pide `GET /api/v2/viajes` THE SYSTEM SHALL responder 200 con `{ "viajes": [...], "total", "pagina", "limite", "orden" }`. Cada viaje es visible y trae:
  - `id`, `folio`, `cliente_id`, `cliente_nombre`, `unidad_id`, `economico`, `placas`, `operador`, `telefonos` y `equipos` (estos cuatro, de la unidad);
  - `fecha_inicio`, `fecha_fin`, `es_multi_dia` (`fecha_fin` existe y es distinta de `fecha_inicio`), `estado` y `notas`;
  - sobre sus tramos visibles: `total_tramos`, `tramos_completados`, `primera_salida` (la menor `salida_patio`) y `ultima_descarga` (la mayor `descarga_programada`);
  - `con_retraso` y `con_incidencias` (R10), `created_at` y `updated_at` tal como están guardados;
  - salvo con `con_tramos=false`, `tramos`: sus tramos visibles por `tramo_numero` (R12). Con `con_tramos=false` el campo no viene.
- **R6**: WHILE arma el listado, los KPI (R15) y sus conteos THE SYSTEM SHALL incluir solo viajes visibles y, dentro de ellos, solo tramos visibles: un viaje o tramo que no lo es no aparece, no cuenta en `total`, `resumen` ni `facetas`, y no interviene en filtros ni en el orden.
- **R7**: WHEN la petición de `GET /api/v2/viajes` trae filtros THE SYSTEM SHALL devolver solo los viajes que cumplen todos a la vez:
  - `clientes`: de uno de esos clientes (para un rol cliente, cruzados con los suyos, R19);
  - `unidad`: de esa unidad;
  - `desde`: con `fecha_fin` igual o posterior, o sin `fecha_fin` y con `fecha_inicio` igual o posterior;
  - `hasta`: con `fecha_inicio` igual o anterior;
  - `estado`: en ese estado;
  - `q`: el texto aparece, sin distinguir mayúsculas ni acentos, en el folio, el económico, las placas, el operador de la unidad, el nombre del cliente, o la ruta, el origen, el lugar de carga, el destino o las instrucciones de un tramo visible (`q=bajio` encuentra «Logística Bajío»). `%`, `_` y `\` se buscan como caracteres, no como comodines;
  - `monitorista`: tiene un tramo visible cuyo `operador_monitoreo` es ese texto, sin distinguir mayúsculas ni espacios de los lados (filtro nuevo, sin equivalente en el PHP);
  - `solo_activos=true`: `planificado` o `en_curso`; `con_incidencias=true`: viaje con incidencias; `con_retraso=true`: viaje con retraso;
  - `incluir_cancelados=true`: amplía lo visible (Términos); `false` o ausente no filtra nada más.
- **R8**: WHEN la petición de `GET /api/v2/viajes` trae `orden` (o no lo trae) THE SYSTEM SHALL ordenar así, siempre con el `id` como último criterio, y devolver en `orden` el que aplicó:
  - `reciente` (si no viene): `fecha_inicio` desc, `created_at` desc, `id` desc;
  - `salida_asc`: orden de salida asc, los viajes con retraso primero, más incidencias en tramos visibles primero, `created_at` asc, `id` asc;
  - `salida_desc`: orden de salida desc, con retraso primero, más incidencias primero, `id` desc;
  - `estado`: `en_curso`, `planificado`, `completado`, `cancelado`; luego orden de salida desc e `id` desc;
  - `incidencias`: más incidencias primero, con retraso primero, orden de salida desc, `id` desc.
- **R9**: WHEN la petición de `GET /api/v2/viajes` trae `limite` y `pagina` (por omisión 50 y 1) THE SYSTEM SHALL devolver los viajes de las posiciones `(pagina − 1) × limite + 1` a `pagina × limite` del orden de R8, y en `total` el número de viajes que cumplen los filtros en todas las páginas. Una página más allá del final responde 200 con `viajes: []` y el mismo `total`. Con la base sin cambios, recorrer todas las páginas con los mismos parámetros devuelve cada viaje exactamente una vez; la prueba lo comprueba con `limite` 1, 2 y 3 sobre el escenario y en los cinco órdenes.
- **R10**: WHILE calcula retrasos e incidencias THE SYSTEM SHALL usar el reloj de la API y las definiciones de «Tramo con retraso», «Viaje con retraso» y «Viaje con incidencias» de Términos, y devolver `con_retraso` en cada tramo y en cada viaje y `con_incidencias` en cada viaje. Los filtros (R7), el orden (R8), el resumen (R11) y los KPI (R15) usan la misma regla. La prueba recorre cada condición de la regla con el reloj fijo, incluido un tramo `cancelado` y un viaje `cancelado` que no cuentan como retrasados.
- **R11**: WHEN la petición de `GET /api/v2/viajes` trae `incluir_resumen=true` THE SYSTEM SHALL agregar a la respuesta, calculados sobre todos los viajes que cumplen los filtros (no solo la página):
  - `resumen`: `total`, `planificados`, `en_curso`, `completados`, `cancelados`, `activos` (`planificado` o `en_curso`), `en_curso_con_retraso`, `completados_con_retraso` y `activos_con_incidencias`: (supuesto) son las definiciones de `obtener_viajes.php`; si el PHP calcula alguno de otra forma, manda el PHP y se corrige este requisito antes de implementar;
  - `facetas.unidades`: una fila `{ "unidad_id", "economico", "cliente_nombre", "viajes" }` por unidad con viajes, contando con todos los filtros menos `unidad`, ordenadas por `economico`, `cliente_nombre` y `unidad_id`, y como mucho 2 000 filas.
- **R12**: WHILE arma un tramo del listado o del detalle THE SYSTEM SHALL incluir:
  - `id`, `viaje_id`, `tramo_numero`, `origen`, `lugar_carga`, `destino`, `ruta`, `instrucciones`, `operador_monitoreo`, `gps_estado`, `gps_timestamp`, los programados y reales (`salida_patio`, `salida_patio_real`, `cita_carga`, `cita_carga_real`, `salida_carga`, `salida_carga_real`, `descarga_programada`, `descarga_real`, `vacio_real`, `requiere_regreso_origen`, `regreso_origen_programado`, `regreso_origen_real`), `estado`, `con_retraso`, `created_at` y `updated_at`;
  - `despacho_id`: el despacho del mismo cliente, unidad, folio y `tramo_numero` cuya `fecha_programada` es la fecha (en `America/Mexico_City`) de la `salida_patio` del tramo o, sin ella, la `fecha_inicio` del viaje; `null` si no hay. Como el PHP, no mira si ese despacho está en la papelera;
  - del catálogo de tramos (`tramos_catalogo` del cliente del viaje, buscado por la firma `origen|lugar_carga|destino` en minúsculas Unicode y sin espacios a los lados; sin firma si los tres están vacíos): `veces_usada` (0 si no está), `es_favorito` y `es_ruta_frecuente` (5 usos o más);
  - `incidencias`: las del tramo, por `fecha` y luego `id`, cada una con `id`, `tramo_id`, `tipo`, `severidad`, `fecha`, `direccion`, `notas` y `created_at`.

### Detalle de un viaje

- **R13**: WHEN un usuario pide `GET /api/v2/viajes/{id}` **(pregunta 1)** THE SYSTEM SHALL:
  - si el viaje sería visible con `incluir_cancelados=true` y es de un cliente que el usuario puede ver (R19), responder 200 con `{ "viaje": … }`: los campos de R5, con `tramos` siempre presente y con todos sus tramos fuera de la papelera, también los `cancelado`, por `tramo_numero` (R12). `total_tramos`, `tramos_completados`, `primera_salida` y `ultima_descarga` se calculan sobre los tramos no cancelados fuera de la papelera;
  - si no existe, está en la papelera, no es visible, es de un cliente que el usuario no puede ver, o `{id}` no es un id válido (R2), responder 404 con el mismo cuerpo en todos los casos: `{"error":{"code":"no_encontrado","message":"No encontramos ese viaje."}}`.

### Unidades

- **R14**: WHEN un usuario pide `GET /api/v2/unidades?cliente=<id>` THE SYSTEM SHALL responder 200 con `{ "unidades": [...] }`: las unidades activas de ese cliente, ordenadas por `economico` e `id`, cada una con `id`, `economico`, `placas`, `operador`, `telefonos` y `equipos`. Sin `cliente` responde 400 `datos_invalidos` (R2). Con un cliente que el usuario no puede ver, o que no existe, responde 200 con `unidades: []`.

### KPIs del día

- **R15**: WHEN un usuario pide `GET /api/v2/kpis/hoy` (con `clientes` opcional, como en R7) THE SYSTEM SHALL responder 200 con:
  - `fecha`: hoy;
  - `viajes`: el `resumen` de R11 de los viajes que `GET /api/v2/viajes?desde=<hoy>&hasta=<hoy>` devuelve al mismo usuario con los mismos `clientes`;
  - `tramos_en_curso`: cuántos tramos visibles de esos viajes están `en_curso`;
  - `incidencias`: `{ "total", "alta", "media", "baja" }`, las incidencias de los tramos visibles de esos viajes por severidad.

### Despachos, seguimiento y origen-destino

- **R16**: WHEN un usuario pide `GET /api/v2/despachos` THE SYSTEM SHALL responder 200 con `{ "despachos": [...], "total", "pagina", "limite" }` (paginado como R9):
  - solo despachos fuera de la papelera **(pregunta 2)**, de un cliente activo y con una unidad activa;
  - filtros opcionales: `clientes` (como R7), `desde` y `hasta` sobre `fecha_programada`, y `lector` (despachos que tienen como lector al usuario de ese correo, sin distinguir mayúsculas);
  - orden: `fecha_programada` desc, `cliente_nombre`, `economico`, `tramo_numero` e `id`;
  - cada despacho con `id`, `cliente_id`, `cliente_nombre`, `unidad_id`, `economico`, `placas`, `equipos`, `operador`, `telefonos`, `folio`, `fecha_programada`, `tramo_numero`, `ruta`, `origen`, `lugar_carga`, `destino`, `instrucciones`, `salida_patio_programada`, `cita_carga`, `salida_carga_programada`, `descarga_programada` y `lectores`: los correos de sus lectores, ordenados. Un rol cliente solo ve su propio correo en `lectores` **(pregunta 2)**.
- **R17**: WHEN un usuario pide `GET /api/v2/seguimiento` THE SYSTEM SHALL responder 200 con `{ "seguimientos": [...], "total", "pagina", "limite" }` (paginado como R9):
  - el cliente de una fila es su `cliente_id` o, si no tiene, el del despacho de su `despacho_id`; una fila sin ninguno de los dos solo la ve monitoreo;
  - filtros opcionales: `clientes` (sobre ese cliente), `despachos` (su `despacho_id`) y `desde` y `hasta` sobre `fecha_programada`;
  - orden: `fecha_programada` desc, `unidad` e `id` desc;
  - cada fila con `id`, `cliente_id` y `despacho_id` (los de la regla anterior), `tramo_numero` (el del despacho, o `null`), `folio`, `unidad`, `fecha_programada`, `operador_monitoreo`, `gps_estado`, `gps_timestamp`, `real_salida_unidad`, `real_carga`, `real_salida`, `real_descarga`, `real_vacio`, `requiere_regreso_origen`, `regreso_origen_programado`, `regreso_origen_real`, `cita_salida_unidad`, `cita_carga`, `cita_salida`, `cita_descarga`, `confirmacion_entrega`, `estatus`, `estatus_especial`, `observaciones` e `incidencias`: `[{ "tipo", "severidad", "fecha", "direccion" }]` por `fecha` e `id`.
- **R18**: WHEN un usuario pide `GET /api/v2/origen-destino` THE SYSTEM SHALL responder 200 con `{ "registros": [...], "total", "pagina", "limite" }` (paginado como R9), ordenados por `fecha_programada` desc, `unidad` e `id`, cada uno con `id`, `folio`, `unidad`, `fecha_programada`, `origen`, `lugar_carga` y `destino`. Un rol cliente solo ve los registros para los que existe un despacho de uno de sus clientes con el mismo folio, la misma fecha programada y una unidad con ese económico (como el PHP, sin mirar la papelera del despacho).

### Aislamiento por cliente

- **R19**: WHILE atiende una ruta de lectura para un rol cliente THE SYSTEM SHALL filtrar en la consulta por los clientes del usuario, además de RLS:
  - `clientes` se cruza con los suyos; si no queda ninguno, la lista es vacía (200), sin 403;
  - un viaje de otro cliente responde 404 (R13) y una lista de otro cliente, vacía (R14);
  - monitoreo no se filtra por cliente salvo que pida `clientes`.

  La prueba usa dos clientes con datos en las 7 rutas de datos y comprueba, por ruta y para `cliente_lector` y `cliente_editor`, que nunca aparece una fila, un conteo ni una faceta del otro cliente, también pidiendo su id en `clientes`, `cliente`, `despachos` o `{id}`.
- **R20**: WHILE una consulta de esta feature corre en la transacción de usuario de un rol cliente sin el filtro explícito de R19 THE SYSTEM SHALL devolver solo filas de sus clientes, por RLS. La prueba llama a cada función de `api/src/db/` de esta feature con el filtro «todos los clientes» dentro de la transacción de un `cliente_lector` y comprueba que no sale ninguna fila del otro cliente.
- **R21**: WHILE un rol cliente lee `seguimiento_despacho` o `despacho_origen_destino` THE SYSTEM SHALL aplicar una política RLS que, además de `cliente_id`, deja ver la fila cuyo despacho es visible para el usuario: en seguimiento, el de su `despacho_id` cuando `cliente_id` es NULL; en origen-destino, un despacho con el mismo folio, fecha programada y económico (R18). Las 26 tablas con RLS de `migracion-auth-roles` siguen siendo las mismas.

### Paridad con el PHP

- **R22**: WHEN corre la prueba de paridad THE SYSTEM SHALL, por cada caso de `casos.json` de los 7 endpoints PHP de esta feature:
  - cargar el escenario en MariaDB con la fecha ancla (`BaseMaria::en_fecha_ancla(maria::CON_ESCENARIO)`) e importarlo completo a PostgreSQL, como `api/tests/legacy_fotografias.rs::r24_el_escenario_con_la_fecha_ancla_se_importa_completo`;
  - preparar al mismo usuario: `admin` con la decisión de rol `admin` y un token con segundo factor; `editor-un-cliente` con la decisión `cliente_editor`; `lector-un-cliente` sin decisión (pasa solo a `cliente_lector`);
  - pedir la ruta nueva con los parámetros que da el mapeo y el reloj de la API en la fecha ancla;
  - convertir la fotografía con el mapeo (nombres, envoltura y normalizaciones de `docs/api-v2.md`) y comparar los dos JSON como valores, sin importar el orden de las llaves. Donde el PHP no desempataba, la prueba reordena los empates de la fotografía con el desempate por `id` de la ruta nueva, así que no depende de un orden que el PHP no garantizaba.

  Todos los casos dan igual salvo las diferencias intencionales de R23, que la prueba espera corregidas. La prueba falla si `casos.json` tiene un caso de estos endpoints sin comparar.
- **R23**: WHERE la ruta nueva difiere del PHP a propósito THE SYSTEM SHALL responder lo que dice esta lista, que también queda en `docs/api-v2.md` con el caso que la prueba:
  - sin sesión: 401 `sin_sesion` (R1), no el cuerpo del PHP;
  - `lector-sin-clientes`: 403 `sin_acceso`, como decidió `migracion-auth-roles` (R13 de esa spec), no 200 vacío ni 403 con el cuerpo del PHP;
  - cliente ajeno **(pregunta 2)**: `listar` y `unidades` del Planificador respondían 403 y ahora es una lista vacía (R19); `obtener` respondía 403 y ahora es 404 `no_encontrado`, igual que un viaje que no existe, así que ya no confirma que existe;
  - papelera **(pregunta 2)**: `listar` y `obtener` del Planificador y `obtener_despachos.php` mostraban viajes, tramos y despachos en la papelera (en el escenario, los viajes 7 y 8, el tramo 16 y los despachos 16, 17 y 18); ya no salen;
  - `listar` del Planificador: aplica la visibilidad de Bitácora (R6): no salen viajes de clientes o unidades inactivos (viaje 11) ni viajes sin tramos visibles, y su `total` cuenta solo los visibles;
  - `lectores` de un despacho: un rol cliente solo ve su propio correo **(pregunta 2)**;
  - `created_at` y `updated_at` salen como están guardados: no se les restan 6 h cuando caen en el futuro (viaje 10);
  - parámetros sin fotografía: lo que el PHP acotaba en silencio (`limit` fuera de 1–500, `estado` desconocido, fechas `DD/MM/AAAA`, `cliente_ids` vacío) responde 400 (R2); `ahora` ya no se acepta (el reloj es el de la API); `vista=kpis` sin `cliente_ids` ya no responde vacío a `admin`; `%` y `_` en `q` ya no son comodines;
  - errores 500 sin texto de MariaDB ni de PostgreSQL (R3).

### Índices y rendimiento

- **R24**: WHEN se aplica la migración `db/migrations/0005_lectura_viajes.sql` THE SYSTEM SHALL dejar:
  - un índice cuya primera columna es la columna de la clave foránea en toda clave foránea del esquema; las 4 de `0003` que faltan llevan el nombre que tienen en producción: `idx_despachos_created_by`, `idx_origen_destino_cliente`, `fk_viajes_created_by` (sobre `viajes.created_by_usuario_id`) e `idx_informes_cliente`;
  - sin `idx_viaje_tramos_viaje_numero`, que repite a `uq_viaje_tramo`;
  - las políticas de R21, y los índices que R25 necesite, cada uno justificado en `db/migrations/README.md` con la consulta que sirve y su `EXPLAIN`.

  Una prueba nueva recorre todas las claves foráneas de PostgreSQL y falla si alguna no tiene ese índice.
- **R25**: WHEN se mide con el volumen sintético en PostgreSQL, la API compilada en `--release` en la misma máquina y el método de `docs/stack.md` §6.3 nota 2 (una petición de calentamiento y 200 secuenciales; p50 y p95 por rango más cercano) THE SYSTEM SHALL dar:
  - en `GET /api/v2/viajes?desde=2026-12-11&hasta=2026-12-11&incluir_resumen=true&limite=50` (con tramos) como `admin`, un p95 menor que 122 ms;
  - en `GET /api/v2/viajes/{id}` sobre 200 viajes distintos del 2026-12-11, un p95 menor que 4 ms.

  Los números, la fecha y la máquina quedan en `docs/stack.md` §6.3 como nota nueva.

### OpenAPI y tipos de la web

- **R26**: WHEN se genera el contrato THE SYSTEM SHALL producir un documento OpenAPI 3.1 con utoipa que describe todas las rutas de `/api/v2` (`salud`, `auth/yo` y las de lectura): parámetros con su formato (R2), esquemas de respuesta, y las respuestas de error con su `code` posible. Ese documento sale igual por dos caminos:
  - `tracker-api openapi` lo escribe en la salida estándar sin leer el entorno ni conectarse a nada;
  - `GET /api/v2/openapi.json` lo devuelve con sesión (R1).
- **R27**: WHILE el repositorio tiene `web/src/lib/api/openapi.json` y `web/src/lib/api/tipos.ts` THE SYSTEM SHALL mantenerlos al día: una prueba de Rust falla si `openapi.json` no es igual a lo que genera la API, y una de Vitest falla si `tipos.ts` no es igual a lo que genera openapi-typescript desde `openapi.json`. `pnpm generar:api` (en `web/`) regenera los dos.
- **R28**: WHEN la web llama a `/api/v2` THE SYSTEM SHALL usar un cliente de openapi-fetch tipado con `tipos.ts`, cuyo middleware pone el token de Clerk en `Authorization: Bearer` y, ante un 401, cierra la sesión una sola vez, como el cliente de `web/src/lib/auth/api.ts` de `migracion-auth-roles`. La sesión (`GET /api/v2/auth/yo`) pasa a usarlo, y las pruebas de R27 de `migracion-auth-roles` siguen pasando sin cambiar su expectativa.

### Enmienda del 2026-12-16 (decisión del leader con la aprobación general del humano)

Sale de `progress/revision-temprana_migracion-lectura-viajes.md` (hallazgos 1, 2 y 5) y de la
decisión de negocio del 2026-12-16 en `docs/product.md` §6 («Qué ve el cliente»). Los R-ids no
cambian; estas reglas mandan sobre el texto de R5, R7, R12, R13, R17, R18 y R21 donde choquen.

- **E1 (aislamiento por encima de la equivalencia con el PHP):** WHILE un rol cliente lee
  `seguimiento_despacho` o `despacho_origen_destino` THE SYSTEM SHALL dejar ver una fila solo si
  su `cliente_id` es de un cliente del usuario, o si su `cliente_id` es nulo **y** su despacho
  asociado es visible y del mismo cliente. Una fila con `cliente_id` de otro cliente no se ve
  aunque su despacho coincida. Lo aplican la política RLS de R21 y las consultas de R17 y R18.
- **E2 (vínculos inconsistentes):** WHEN para un rol cliente el despacho asociado a una fila de
  seguimiento u origen-destino no es visible o es de otro cliente THE SYSTEM SHALL responder
  `despacho_id` y los campos tomados del despacho como `null` (nunca el id de un despacho
  invisible). Monitoreo sigue viendo el vínculo tal cual. La unidad solo se asocia si es del
  mismo cliente que el viaje o el despacho.
- **E3 (campos internos):** WHILE el rol es `cliente_editor` o `cliente_lector` THE SYSTEM SHALL
  omitir de las respuestas (listas, detalle, seguimiento, origen-destino y KPI): `operador_monitoreo`,
  las notas de las incidencias (`viaje_incidencias.notas`) y las `observaciones` de seguimiento.
  El filtro `monitorista` responde 403 `sin_permiso` a los roles cliente, y las facetas y totales
  no lo cuentan. Se conservan `viajes.notas` e `instrucciones`: las captura el cliente en el
  Planificador. Ocultarlo en la pantalla no basta: el dato no sale en el JSON.
- **E4 (paridad):** las fotografías del PHP para roles cliente se comparan sin esos campos; la
  desviación queda anotada en el caso de paridad y en `progress/impl_migracion-lectura-viajes.md`.

### Precisión de R1, E1–E4 del 2026-12-16

Aprobada por el leader con la aprobación general del humano del 2026-12-16.
Prevalece sobre las descripciones de campos anteriores y sigue `docs/product.md` §6.

- Se rechaza todo método distinto de GET antes de autenticar. Para GET se valida el token,
  luego la URL y solo después se resuelven los permisos en PostgreSQL.
- R18 conserva su proyección sin id de despacho. Si existe `despacho_id`, se exige ese mismo
  despacho con folio, fecha, económico y cliente compatibles. Sin id se permite la asociación
  textual heredada. Sin cliente explícito, todos los despachos coincidentes deben ser visibles
  y debe existir al menos uno. El filtro explícito y RLS protegen el vínculo. Ninguna función
  accesible a la aplicación devuelve ids de terceros.
- En listado, detalle y seguimiento, cada incidencia para ambos roles cliente incluye solo
  `tipo`, `severidad` y `fecha`. La 13 añade el estado cuando exista. E4 verifica la lista de
  claves antes de normalizar la comparación. Monitoreo conserva sus campos.

## Entregables sin requisito EARS (los revisa el reviewer)

- **`docs/api-v2.md`** (nuevo): por cada ruta nueva, sus parámetros, su respuesta y sus errores; y por cada endpoint PHP reemplazado, el mapeo de parámetros y campos (incluidos los omitidos, como `tramo_origen`, `tramo_destino` y `ruta_tramo` de las incidencias de Bitácora, y `created_by_usuario_id` del Planificador), las normalizaciones de la comparación y las diferencias intencionales de R23 con el caso que las prueba.
- **`docs/security.md`**, «Entradas externas» (C8): una fila por ruta de lectura con sus parámetros, formatos y límites (R2), su autorización (R1, R19) y la nota de que `q` se busca como texto (R7). La fila «Demás rutas…» dice `validación a mano en routes/` en vez de `validator`, que no se agrega ([[design]]). Sin riesgos nuevos que aceptar.
- **`docs/conventions.md`**: en «Manejo de errores», los códigos `no_encontrado` (`AppError::NoEncontrado`) y `datos_invalidos` (`AppError::Invalido`), y que un parámetro desconocido es 400. En «DTOs / validación de entrada», que los parámetros de URL se validan a mano en `routes/` ([[design]]). Ninguna variable de entorno nueva.
- **`docs/stack.md`**: en §5, la fila «Dependencias añadidas en `migracion-lectura-viajes`» con `utoipa`, `openapi-typescript` y `openapi-fetch` en las versiones de la tabla y sus licencias; en §6.3, la nota con las mediciones de R25.
- **`docs/verification.md`**, «Paridad con PHP»: cómo se prepara a cada usuario del escenario (R22) y la regla de los empates.
- **`db/migrations/README.md`**: la sección de `0005` (R21, R24).
- **`AGENTS.md` §9.4** (lo edita el leader): `cd api && cargo run -- openapi`, `cd web && pnpm generar:api` y el comando de medición de R25.
- **Pruebas aprobadas cuya expectativa cambia**, cada una con su motivo en `progress/impl_migracion-lectura-viajes.md`: las listas de `api/tests/esquema_paridad.rs` (índices añadidos y el que se quita, R24) y, si comparan el texto de las políticas, las pruebas de RLS de `migracion-auth-roles` (R21).

## Fuera de alcance

- Las pantallas (features 6–10). La web solo recibe `web/src/lib/api/`.
- Toda escritura, la papelera como pantalla y su listado, reaperturas y solicitudes de edición (`migracion-escritura-monitoreo`).
- El catálogo de rutas del cliente (`GET planificador:src/api/viajes.php?action=buscar_rutas`), que el inventario asigna a `migracion-portal-cliente`. Aquí el catálogo de tramos solo enriquece cada tramo (R12).
- La pestaña de KPIs de Bitácora (periodo, tramos a tiempo y gráfica por tipo de incidencia), que va con informes en `migracion-importar-informes`. Aquí solo los KPI del día (R15).
- «En riesgo» y la variación contra la semana pasada de la fila de KPIs del prototipo: «en riesgo» es del motor de reglas, y la comparación la decide `pantalla-inicio`.
- Tiempo real (SSE), el mapa y las posiciones GPS.
- La paginación por cursor: R9 pagina por número de página ([[design]]).
- Corregir los `created_at` guardados en UTC por el PHP (R23): se muestran como están.
- Retirar los endpoints PHP: es de `migracion-corte`. Desplegar y el proxy de `/api/v2`: `migracion-convivencia-lectura`.

## Preguntas para el humano

1. **¿El detalle va por `id` y no por folio?** (R13) La feature dice «detalle por folio», pero el folio no es único: el Planificador solo impide repetirlo para la misma unidad del mismo cliente, y la base no tiene restricción. **Recomiendo `GET /api/v2/viajes/{id}`.** La búsqueda por folio queda en el listado (`q`). Cada pantalla decide su URL: el portal del cliente puede no mostrar el `id` (`docs/product.md`).
2. **¿Aceptas que un cliente vea menos que en el PHP?** (R16, R19, R23) Son tres cambios:
   - no ve viajes, tramos ni despachos que monitoreo mandó a la papelera. Hoy el Planificador sí se los muestra;
   - en los lectores de un despacho solo ve su propio correo, no los de otros usuarios;
   - si pide un cliente o un viaje que no es suyo, recibe una lista vacía o «No encontramos ese viaje» (404), en vez del 403 que confirma que existe.

   **Recomiendo aceptar los tres.**

## Respuestas (2026-12-15)

1. **Detalle por `id`:** sí (decisión técnica del leader, aprobación delegada). Por folio se busca en el listado (`q`).
2. **Un cliente ve menos que en el PHP:** el humano acepta los tres cambios (papelera, lectores de un despacho y 404 en vez de 403).

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-15) — pregunta 2 respondida por el humano en el chat de Claude Code; pregunta 1 (técnica) y el resto, aprobados por el leader con la aprobación general del humano del 2026-12-15 (AGENTS.md §3)

Al aprobar: marca la casilla con la fecha y cambia `status: draft` por `status: approved` en el frontmatter.
