# Revisión temprana de migracion-lectura-viajes (5)

16 de diciembre de 2026 · Revisión estática de `feat/migracion-lectura-viajes` en `.claude/worktrees/agent-a4af3c2366888aa7a/`. Las rutas y líneas de código corresponden a `d2a057a`. El implementer sigue trabajando. Sin ejecutar pruebas, Cargo ni Docker. El veredicto final corresponde al reviewer al entregar.

**Corregir primero las dos asociaciones entre clientes** y probarlas por SQL y HTTP. La primera puede entregar origen y destino ajenos. La segunda revela una referencia a un despacho ajeno incluso cuando RLS oculta el despacho. Son casos deducidos del esquema y las consultas. No comprobé que existan esos datos en producción.

Revisé R21 y R24 (`3c11c5e`), R1–R4 (`1863a29`) y las pruebas nuevas de R6 (`146f1cf`), R10 (`bed13b8`) y R7 (`d2a057a`). Distingo los hallazgos sobre esos cambios de los anticipos sobre código ya escrito para requisitos pendientes. Sigo la secuencia de `specs/migracion-lectura-viajes/tasks.md:18–29`. Las referencias R sin otro prefijo y los nombres abreviados de documentos de la spec corresponden a `specs/migracion-lectura-viajes/`.

## Aislamiento y campos de cliente

### 1. bloquea · R21, R18–R20 · Un despacho puede dar acceso a un origen y destino de otro cliente

`db/migrations/0005_lectura_viajes.sql:45–54` y `api/src/db/origen_destino.rs:25–35,49,65`. La política acepta cliente propio **o** coincidencia por folio, fecha y económico, aunque haya un `cliente_id` explícito ajeno. La consulta de página y total comprueba el cliente del despacho y omite el de la fila. Si el registro pertenece a A y coincide con un despacho de B, ambas barreras lo dejan pasar a B. Con cliente nulo también puede haber dos dueños candidatos. El económico es único por cliente y la clave del despacho incluye cliente y unidad (`db/migrations/0001_base.sql:110,324–325,432`). Que históricamente el campo sea nulo no garantiza la unicidad.

`api/tests/lectura_aislamiento.rs:81–103` anuncia que el registro 2 pasa al cliente 1. En realidad asigna el registro 3, sin despacho, al cliente 2 y espera ver 2 y 3. Solo en seguimiento se ejercita la contradicción descrita en el nombre de la prueba.

**Corrección propuesta**. Escalar al leader la tensión entre la equivalencia aprobada de R18/R21 y el aislamiento de R19/R20 (`requirements.md:143–154`). En RLS limitar la inferencia por despacho a filas sin cliente. En la API conservar el despacho requerido por R18 y exigir que pertenezca al cliente explícito si existe. Para filas nulas verificar el dueño único al importar o mediante una asociación confiable que detecte colisiones entre clientes antes del filtrado por RLS. Contar candidatos visibles para un usuario de un solo cliente no detecta la ambigüedad. Reservar los casos ambiguos a monitoreo hasta resolverlos con el leader. Separar en `r21_…` el caso de cliente propio sin despacho del de cliente ajeno con despacho propio. Añadir la colisión sin cliente y verificar filas y total por HTTP en `r19_…` para lector y editor, y por RLS con `Todos` en `r20_…`.

### 2. bloquea · R17, R19–R21 · Seguimiento conserva el id de un despacho invisible

`api/src/db/seguimiento.rs:61–75,94–96,129–137` y `db/migrations/0005_lectura_viajes.sql:33–39`. En el propio caso de `api/tests/lectura_aislamiento.rs:83–98`, el seguimiento 3 queda con cliente 1 y despacho 12 de cliente 2. Solo se comprueba el lado de 2. Para el lector de 1, RLS deja ver el seguimiento y oculta el despacho. El `LEFT JOIN` queda vacío, pero se proyecta y filtra por `s.despacho_id`. Así aparece 12 y pedir ese despacho produce una coincidencia en el total. Una sesión de ambos clientes que filtre solo 1 puede recibir además `d.tramo_numero` de 2.

**Corrección propuesta**. Mantener la precedencia de `s.cliente_id` de R17. Para roles cliente, asociar solo el despacho visible y compatible con ese cliente cuando esté informado. Usar el mismo `d.id` autorizado en la proyección y en `despachos` para página y total. Si el vínculo es inconsistente, ocultar la referencia y el número, y acordar la excepción de paridad. Probar las dos direcciones, el filtro por id ajeno y la sesión multicliente en `r17_…` y `r19_…`. Conservar la herencia válida cuando el cliente sea nulo.

### 3. importante · R19–R20 en curso · Cuatro consultas secundarias solo reciben ids

`api/src/casos/viajes/mod.rs:29–52`, `api/src/db/viajes.rs:455–461,488–494,501–506,532–552,560–575` y `api/src/db/seguimiento.rs:141–153`. La carga de viajes por id, tramos y las dos cargas de incidencias omiten `FiltroDeCliente`. Hoy los ids vienen de una selección acotada dentro de la misma transacción y las políticas de hijas siguen vigentes (`db/migrations/0004_auth_roles.sql:305–329`). No deduzco una fuga HTTP por esos ids. Falta la barrera explícita de cada consulta exigida por `docs/security.md:68`, AGENTS §9.5 y `design.md:70–75`.

**Corrección propuesta**. Propagar la intersección de `FiltroDeCliente::para` a las cuatro funciones. Filtrar por el viaje padre o por el cliente efectivo del seguimiento y mantener la concordancia tramo–viaje. Probar cada función con ids mezclados, primero con una sesión que pueda ver ambos y filtro de uno, después con `Todos` bajo el lector de uno. Así los dos controles se verifican por separado.

### 4. importante · R5, R16, R18–R20 en curso · La unidad se une solo por id

`api/src/db/viajes.rs:224–226`, `api/src/db/despachos.rs:47–55`, `api/src/db/origen_destino.rs:29–31` y `db/migrations/0005_lectura_viajes.sql:50–54`. Las claves foráneas de `db/migrations/0001_base.sql:172,330` permiten que la unidad pertenezca a otro cliente. RLS protege al usuario de un solo cliente, pero una sesión de A y B que pide A puede obtener económico, operador y teléfonos de B bajo A si se importó una referencia inconsistente.

**Corrección propuesta**. Exigir igualdad de cliente de la unidad y del viaje o despacho en las asociaciones de cliente, también en la política por despacho. Probar esa inconsistencia con usuario multicliente y filtro de A en listado, facetas, despachos y origen-destino. Registrar las discrepancias de origen para su revisión.

### 5. importante · R5, R7, R12, R13 y R17 · El JSON de cliente incluye GEO y textos libres

`api/src/routes/viajes.rs:96,172,259,547–548`, `api/src/routes/seguimiento.rs:98,116` y `api/src/db/viajes.rs:311–318`. Lector y editor reciben `operador_monitoreo`, notas del viaje y de incidencias, y observaciones de seguimiento en registros visibles. El filtro `monitorista` también permite distinguir asignaciones. La 5 pide expresamente esos campos (`requirements.md:81,93,108–111,116,142`). AGENTS §9.1 restringe su escritura. La cuestión de privacidad sigue abierta en `specs/pantalla-detalle-viaje/requirements.md:119,256–259` y `specs/migracion-escritura-monitoreo/requirements.md:100`.

**Corrección propuesta**. Confirmar con el leader qué campos son internos antes de cerrar la proyección. Si GEO es privado, excluirlo en API y cubrir también filtro, totales y facetas. Alinear contrato, tipos, paridad y pruebas de campos permitidos para ambos roles cliente. Mantener las futuras notas manuales y eventos de la 13 separados de `viajes.notas`, `viaje_incidencias.notas` y `observaciones`. Ocultar el texto en la pantalla deja el dato en la respuesta.

## Contrato HTTP y pruebas

### 6. importante · R1 · HEAD entra a GET y el 405 queda fuera de AppError

`api/src/routes/mod.rs:38–49`, `api/src/routes/respuestas.rs:10–17,23–33` y `api/tests/lectura_comun.rs:141–160`. Axum atiende HEAD con el handler GET si no se define uno específico. Puede autenticar y consultar la base en lugar de responder 405. El 405 predeterminado de otros métodos tampoco construye el JSON de `AppError`. La prueba solo comprueba el estado en POST, PUT, PATCH y DELETE.

**Corrección propuesta**. Resolver HEAD explícitamente y centralizar el rechazo de métodos no registrados antes de extraer `Usuario`, con `Allow`, `no-store` y error uniforme, respetando HEAD sin cuerpo. Probar las ocho rutas con `r1_…`, token válido y base inaccesible, incluyendo HEAD y OPTIONS. Comprobar cabeceras y cuerpo cuando corresponda. Limitar la regla a cada ruta para que la 11 pueda servir HEAD fuera de la API y los futuros escritores registren sus propios métodos.

### 7. importante · R2 · La prueba permite consultar PostgreSQL antes del 400

`api/src/routes/viajes.rs:458–463,532–538`, `api/src/routes/unidades.rs:70–76`, `api/src/routes/openapi.rs:97–101`, `api/src/routes/auth.rs:44–51` y `api/src/db/sesion.rs:30–38`. El extractor `Usuario` busca el vínculo y el rol antes de `parametros::leer`. Con token válido y base caída se puede obtener 503 antes de detectar una URL inválida. `api/tests/lectura_comun.rs:360–384` renombra tablas de negocio, pero la consulta de acceso sigue disponible. R2 dice «no consultar la base» (`requirements.md:60`).

**Corrección propuesta**. Separar verificación del token, validación de URL y resolución del acceso, reutilizando los controles de sesión. Probar en `r2_…` token válido, parámetro inválido y pool sin conexión. Fijar junto con R1 la precedencia de errores cuando falla también la sesión. Si se exige resolver el rol antes de validar, acordar con el leader que la excepción de R2 se limite a esa consulta y documentarla.

### 8. importante · R2 · Orden del primer error y textos que PostgreSQL no admite

`api/src/routes/parametros.rs:105–127,144–160,303–327`. El rango de fechas se comprueba al terminar el recorrido. Un rango invertido seguido de `limite=0` informa `limite` aunque el par de fechas ya era inválido. Además, los validadores de texto y correo aceptan el carácter nulo, incompatible con `text` de PostgreSQL. El error puede llegar a SQLx como fallo interno.

**Corrección propuesta**. Validar la relación al recibir la segunda fecha, conservar el mensaje de `desde` y rechazar el carácter nulo antes de enviar el parámetro. Añadir `r2_…` con ambos órdenes de las fechas, un error posterior y textos inválidos en `q`, `monitorista` y `lector`. Verificar regla exacta y ausencia del valor recibido.

### 9. importante · R26 en curso · Un error de serialización de OpenAPI sale como éxito

`api/src/routes/openapi.rs:78–83,97–105` y `api/src/main.rs:33–35`. Si falla `to_pretty_json`, se interpola el error sin escapar en una cadena que la ruta entrega como 200 y la CLI imprime con salida exitosa. Puede revelar detalle interno, generar JSON inválido y sustituir el contrato por un mensaje.

**Corrección propuesta**. Devolver un resultado falible común. En HTTP usar `AppError::Interno` y dejar el detalle en la traza. En CLI fallar con código distinto de cero sin emitir un contrato por stdout. Probar la rama de fallo con `r26_…` y comparar las dos salidas válidas.

### 10. menor · R3 · Falta cubrir el pool cerrado

`api/src/error.rs:134–143` y `api/tests/lectura_comun.rs:510–528`. La prueba de conexión rechazada sí cubre PostgreSQL inaccesible. El caso distinto `sqlx::Error::PoolClosed` cae en 500 aunque tampoco hay conexión disponible. Es un comportamiento heredado del mapeo común.

**Corrección propuesta**. Cubrirlo con `r3_…` y mapearlo a 503 `base_no_disponible` si se atienden peticiones durante el cierre. Mantener 500 para la tabla ausente.

### 11. menor · R4 · Las aserciones de null aceptan claves ausentes

`api/tests/lectura_comun.rs:558–576`. Indexar `serde_json::Value` por una clave inexistente también devuelve `Null`. Las comprobaciones de `descarga_real` y `notas` pasarían si se omitieran esos campos.

**Corrección propuesta**. En `r4_…` usar `get` y exigir `Some(Null)`. Conservar los casos de texto vacío y los desfases históricos de −05:00 y −06:00.

### 12. importante · R6 y R10 · Falta probar la regla compartida en KPI y la bandera de incidencias

`api/tests/viajes_listado.rs:76–153,158–177,189–248` y `api/src/casos/kpis/kpis_de_hoy.rs:33–44`. El test de R6 modifica visibilidad y revisa listado y conteos. El de R10 verifica retrasos de tramos y viajes, filtro, resumen y orden. Ninguno consulta `kpis/hoy`. El orden por incidencias podría seguir correcto aunque el JSON de cada viaje perdiera `con_incidencias`.

**Corrección propuesta**. Con el reloj fijo y el mismo rango de hoy, comparar resumen y KPI antes y después de ocultar un tramo en curso con la única incidencia de un viaje. Comprobar `con_incidencias`, filtro, tramos en curso y severidades, incluido un caso cancelado y otro en papelera. Nombrar `r6_…` y `r10_…` o enlazar explícitamente las pruebas compartidas con R15 al completar esa tarea.

### 13. menor · C4 y C5 · El historial no demuestra el rojo previo de R6, R7 y R10

`api/src/db/viajes.rs:133–189,230–249` ya está en `1863a29`. Los commits `146f1cf`, `bed13b8` y `d2a057a` incorporan solo pruebas en `api/tests/viajes_listado.rs:76,189,253`. En el corte revisado `specs/migracion-lectura-viajes/traceability.md:16–17,20` aún figuraban pendientes. Las funciones de prueba sí nombran sus R-id. El historial por sí solo no permite conocer el orden local de ejecución.

**Corrección propuesta**. Vincular cada prueba y el cambio que implementó la regla al quedar verde. Para los siguientes cambios dejar evidencia del fallo previo y su corrección según `CHECKPOINTS.md:39–53` y `docs/verification.md:34–48`. No reescribir la historia.

## Integración con 11, 13 y 15

Según `progress/orden-api.md:10,25–30` y `progress/revision-cruzada-api.md:27–38`, la 5 entrega lecturas y contrato. Los siguientes ajustes evitan duplicación sin adelantar escrituras.

| Severidad | Archivo y línea | Riesgo y corrección propuesta |
| --- | --- | --- |
| importante | `api/src/routes/openapi.rs:46–72` y `api/src/routes/respuestas.rs:23–33` | El modificador dice proteger toda operación salvo salud, pero solo marca `item.get`. Al añadir métodos privados en 13 y 15 el cliente generado podría verlos sin el requisito Bearer. Es una omisión del contrato, las guardas reales siguen siendo obligatorias. Centralizar la seguridad de operaciones privadas y probarla al ampliar el documento. La 11 añade `solo_lectura` al contrato común junto con su guarda. Evitar un segundo enum de errores por feature. |
| importante | `api/src/db/sesion.rs:52–65,75–92`, `api/src/db/formato.rs:9–17` y `api/src/casos/viajes/obtener_viaje.rs:26–37` | El formateo depende de la zona de la transacción. Solo la variante de lectura fija la de México. La respuesta de alta de 15 debe coincidir con el detalle (`specs/migracion-portal-cliente/requirements.md:89`). Reutilizar la proyección en la transacción de escritura podría dar otro desfase, y abrir otra conexión antes de confirmar no vería lo escrito. Compartir la preparación local de rol, usuario y zona sin cambiar el aislamiento de lectura. Separar la proyección dentro de una transacción del caso que la abre. Comparar respuesta y GET con servidor en UTC. |
| importante | `api/src/db/viajes.rs:523–528` | La selección de candidatos está incrustada en `tramos_de`. Extraer en la 5 la coincidencia por cliente, unidad, folio, número y fecha local para que 13 y 15 usen la misma definición. Conservar R12 incluso para un despacho en papelera. La 13 debe verificar por separado unicidad en ambos sentidos, marcas y autorización antes de escribir. Nunca usar el `despacho_id` leído como permiso de edición. |
| menor | `api/src/routes/viajes.rs:230–238,335–336,353–355` y `api/src/db/unidades.rs:9–16,25–28` | Detalle y listado comparten `Viaje`, con tramos opcionales incluso en el esquema del detalle. Separar la envoltura de detalle con tramos obligatorios y reutilizar los campos comunes. Dejar la versión del agregado en el detalle para la 13. No derivarla de `updated_at` ni del retraso calculado. La 15 agrega `dia_captura` y amplía unidades con `version` y `operador_id`, conservando `operador` como texto. |
| menor | `api/src/db/viajes.rs:167–189,564–570,634–644` | Resumen, filtros, orden y KPI comparten el criterio de incidencias, mientras la carga de detalle usa otra consulta. Dejar un criterio común para que la 13 aplique su R20 en ambos caminos al incorporar anulaciones. Probar entonces que la anulación de la última incidencia cambia a la vez detalle, listado y KPI. |

**Coordinación de la 11**. `progress/revision-cruzada-api.md:30` menciona `GET /api/v2/refresco` y `specs/migracion-convivencia-lectura/requirements.md:176` usa `GET /api/v2/fase`. `api/src/routes/mod.rs:40–54` no compromete ninguna de esas rutas. Dejar un solo nombre en la 11 con el leader. Mantener en la 5 las lecturas protegidas por sesión y disponibles durante la convivencia.

## Comprobaciones sin desvío observado

- Las rutas revisadas delegan en casos de uso y los filtros de dominio conservan la intersección de clientes (`api/src/domain/viajes.rs:143–165`). No encontré `unwrap()` ni `expect()` en rutas. El fallo de OpenAPI del punto 9 usa `unwrap_or_else`.
- Hay SQL construido con `format!`, `QueryBuilder` y `AssertSqlSafe` (`api/src/db/viajes.rs:272–318,343–353,564–574`, `api/src/db/seguimiento.rs:145–151`). Los fragmentos provienen de expresiones y columnas internas. Los valores externos viajan por parámetros y `q` escapa los comodines (`api/src/db/formato.rs:29–41`, `api/tests/viajes_listado.rs:269–281,307–324`). Mantener cerrada la lista de fragmentos según `design.md:85–86`. No encontré interpolación de entrada externa.
- La lectura aplica `REPEATABLE READ READ ONLY`, `tracker_app` y zona local. El día del despacho y hoy usan `America/Mexico_City` (`api/src/db/viajes.rs:527–528,606–612`). El riesgo señalado corresponde a la reutilización futura en escrituras.
- R24 tiene pruebas con id para índices de claves foráneas, nombres y eliminación del duplicado (`api/tests/esquema_indices.rs:44–87`). `api/tests/auth_rls.rs:580–608` mantiene la comprobación de las 26 tablas. Los índices adicionales por rendimiento y su justificación se evalúan con R25 al final (`tasks.md:28–29`).
