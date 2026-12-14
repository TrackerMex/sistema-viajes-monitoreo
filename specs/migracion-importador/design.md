---
feature: "migracion-importador"
status: approved     # draft | approved
tags: [harness, spec]
---

# Diseño — [[migracion-importador]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.

## Decisiones técnicas

### Invocación y configuración (R1, R2, R3)

- **Subcomando del mismo binario**, como pide `docs/PROMPTS.md`:
  - Forma: `tracker-api importar <completo|incremental> [--reporte <ruta>]`.
  - `main.rs` revisa los argumentos antes de arrancar el servidor. Sin subcomando, todo sigue igual que hoy.
  - Los argumentos se leen a mano con `std::env::args`. Dos modos y una opción no justifican `clap`.
  - Una sola imagen Docker sirve para la API y para el job de `migracion-convivencia-lectura`.
- **Variables de entorno:**
  - **`LEGACY_DATABASE_URL` no es nueva:** ya está en `docs/conventions.md` («… y el importador en `migracion-importador`»). Se reutiliza y su descripción se amplía.
  - Solo la pide `importar`: el servidor no la necesita.
  - En producción debe ser una cuenta con solo `SELECT` y TLS (`?ssl-mode=required`); las dos cosas se configuran en `migracion-convivencia-lectura`.
  - La validación sigue el patrón de `api/src/config.rs`: el error nombra la variable y nunca muestra su valor.
  - **Nueva, solo para las pruebas:** `LEGACY_ADMIN_DATABASE_URL`. Es la cuenta `root` de `legacy-db` (en desarrollo, `mysql://root:root@localhost:3307/`, en `.cargo/config.toml` con `force = false`). Con ella las pruebas crean una base MariaDB por prueba. La aplicación nunca la lee.
  - Las dos se documentan en `docs/conventions.md` y `.env.example`.
- **Sin secretos en la salida (R3, R15):** los errores de SQLx se envuelven en un error propio que nombra la base («MariaDB de origen», «PostgreSQL de destino») y nunca formatea la URL. Una prueba usa una contraseña marcada y revisa stdout y stderr.

### Catálogo (R5, R6, R7, R20)

- **Lista fija en `importador/catalogo.rs` de las 29 tablas de `0001_base.sql`**, no lo que haya en `public`. Así, las tablas que solo existen en PostgreSQL quedan fuera solas:
  - las del importador (`importador_corridas`);
  - las del sistema (`spatial_ref_sys`, `_sqlx_migrations`);
  - las que lleguen con otras features (`bitacora_eventos`…).
- **Las columnas se descubren al empezar cada corrida**, en el `information_schema` de las dos bases.
- **Tablas del origen excluidas:** `migracion_backup_*`, con su motivo en el código (`01_schema.sql` las omite y ningún PHP las usa).
- **Tipos distintos en producción:** si una columna del origen tiene otro tipo o es más ancha (por ejemplo, `VARCHAR(300)` contra `varchar(150)`), no falla el esquema. Falla R12 solo si un valor real no cabe.
- **Clasificación de las tablas para el modo incremental:**
  - **Por `updated_at`:** las 12 tablas que tienen `updated_at` en el origen y que el PHP no borra.
  - **Recarga completa:** las otras 17.
  - **La regla se evalúa contra el origen real:** si `operadores` de producción no tiene `updated_at`, pasa sola a recarga completa.

  | Grupo | Tablas | Por qué |
  |---|---|---|
  | Por `updated_at` (12) | `clientes`, `usuarios`, `viajes`, `viaje_tramos`, `seguimiento_despacho`, `despacho_origen_destino`, `tramos_catalogo`, `import_plantillas_excel`, `directorio_monitoreo`, `notificaciones`, `notificaciones_estado`, `operadores` | tienen `ON UPDATE CURRENT_TIMESTAMP` y ningún PHP las borra |
  | Recarga: borrado físico (7, `docs/stack.md` §6.2) | `unidades`, `despachos`, `migration_map` (`legacy/bitacora/src/migracion/limpiar_historico_google_sheets.php:35`, `:48`, `:59`); `usuario_tabs` (`legacy/bitacora/src/admin/admin_common.php:226`, `legacy/bitacora/src/usuarios/crear_usuario_cliente.php:161`, `legacy/planificador/src/api/planificador.php:804`); `viaje_incidencias` (`legacy/bitacora/src/api/viajes.php:951`, `legacy/planificador/src/api/viajes.php:1934`); `seguimiento_incidencias` (`legacy/bitacora/src/seguimiento/guardar_seguimiento.php:447`); `informes_guardados` (`legacy/bitacora/src/informe/eliminar_informe.php:37`) | un borrado no deja `updated_at` que sondear |
  | Recarga: sin `updated_at` (10) | `usuario_clientes`, `viaje_reaperturas`, `despacho_lectores`, `solicitudes_edicion_tramo`, `import_lotes`, `import_lote_errores`, `contactos`, `numeros_emergencia_estado`, `notificacion_viajes`, `notificacion_lecturas` | no hay columna que sondear; varias además se borran en cascada (borrar un despacho borra sus lectores y solicitudes) |

- **R7 en la práctica:** el modo completo vacía con un solo `TRUNCATE` de las 29 tablas, **sin `CASCADE`**.
  - Si una tabla de fuera del catálogo tiene una FK hacia una del catálogo, `TRUNCATE` falla. El importador lo traduce en código 2 y nombra la FK.
  - Nunca borra filas ajenas.

### Lectura del origen (R4, R8, R20, R22)

- **Una conexión y una transacción por corrida:**
  - Al abrir: `SET NAMES utf8mb4`, `SET time_zone = '-06:00'` (lo mismo que hace el PHP en `legacy/bitacora/src/db/db.php:58` y `legacy/planificador/src/db.php:30`) y `START TRANSACTION WITH CONSISTENT SNAPSHOT, READ ONLY`.
  - Lo que se lea durante la corrida (filas, conteos, huellas y huérfanas) sale de la misma vista. Si el PHP escribe mientras tanto, la vista no cambia.
  - Un intento de escribir dentro de esa transacción lo rechaza la propia MariaDB.
- **La marca** es el `NOW()` de MariaDB dentro de esa transacción. Se toma del reloj del origen, no del de Dokploy, así que no hay desfase entre relojes.
- **Las filas se leen en flujo**, ordenadas por clave primaria, y se escriben por lotes. Una tabla nunca está completa en memoria. La memoria se mide con el volumen (entregable).
- **Fechas y horas se leen como texto** (`CAST(col AS CHAR)`), igual que `api/tests/esquema_paridad.rs`. Así se detectan las fechas cero sin que el driver falle.
- **Con la sesión en `-06:00`, una sola regla sirve para `DATETIME` y `TIMESTAMP`** (R8):
  - El texto leído más `-06:00` es el instante.
  - Para `TIMESTAMP` es exacto: MariaDB lo guarda en UTC y lo muestra en la zona de la sesión.
  - Para `DATETIME` es la convención de `docs/conventions.md`.
  - La prueba de paridad del esquema usa `+00:00` para `TIMESTAMP`, y es equivalente.
- **Limitación conocida (no es pregunta):**
  - Una hora que alguien escribió en verano de 2022 o antes (por ejemplo, con `migrar_historico.php`) era hora local UTC-5. El importador la toma como `-06:00`, así que se muestra una hora más tarde.
  - Lo mismo pasa con una fila escrita por una sesión que no fijó `-06:00` (phpMyAdmin, cron).
  - Es la convención decidida. Los datos de la app empiezan en 2026, cuando México ya no tiene horario de verano.

### Conversión (R8, R9, R12, R14)

- **Funciones puras en `importador/conversion.rs`**, sin sqlx: texto de MariaDB → valor para PostgreSQL, o un problema (R12), o una corrección (R14). Se prueban con tablas de casos, sin base de datos.
- **Tipos:** los de la tabla de `db/migrations/README.md`.
  - `JSON`: se valida con `serde_json` y se manda como texto a `::jsonb`.
  - `ENUM`: un valor que no está en el tipo de PostgreSQL es un problema, también el `''` que deja MariaDB sin modo estricto.
- **Política de datos** (pregunta 2 de [[requirements]]):

  | Caso | Decisión | Por qué |
  |---|---|---|
  | Espacios finales en columna `ci_ai` | corregir: se quitan (R14 a) | `utf8mb4_unicode_ci` es `PAD SPACE`: en MariaDB `'F1 '` = `'F1'`. Sin recortar, un folio con espacio dejaría de unirse a su despacho en PostgreSQL (`db/migrations/README.md`, R7). Recortar no crea duplicados: en MariaDB ya eran iguales |
  | `TINYINT(1)` distinto de 0 y 1 | corregir: `true` (R14 b) | el PHP lo trata como verdadero |
  | Fecha cero o inválida, columna con NULL | corregir: NULL (R14 c) | el PHP la trata como «sin fecha» |
  | FK huérfana con `ON DELETE SET NULL` | corregir: NULL (R14 d) | es lo que la FK habría hecho al borrar el padre. En producción `unidades.operador_id` probablemente no tiene FK (`db/migrations/README.md`) |
  | FK huérfana con `CASCADE` o `RESTRICT` | rechazar (R13) | no hay corrección fiel; omitir la fila pierde datos y descuadra los conteos |
  | Texto que no cabe, NUL, ENUM inválido, JSON inválido, entero fuera de rango, fecha cero en `NOT NULL` | rechazar (R12) | truncar o inventar pierde información sin que nadie lo decida |
  | Duplicados en una clave de PostgreSQL | rechazar (R13) | hay que elegir a mano qué fila queda |

- **Diagnóstico completo antes de escribir:**
  - Los problemas de valor salen al convertir.
  - Las huérfanas salen de una consulta `NOT EXISTS` por cada FK, dentro del snapshot de MariaDB. Las FK y su `ON DELETE` se leen de `pg_constraint`.
  - Los duplicados salen de un `GROUP BY` sobre las tablas de paso, con la collation de la columna.
  - La corrida junta todos los casos y solo entonces decide si sigue.

### Escritura en PostgreSQL (R7, R10, R11, R19, R20, R24)

- **Una transacción por corrida.** Al empezar:
  - `pg_try_advisory_xact_lock(<clave fija>)`: si otra corrida la tiene, código 4 (R24). La clave vive como constante en `importador/mod.rs`.
  - `SET LOCAL tracker.importando = 'si'` (R11, ver la migración).
- **Tablas de paso temporales**:
  - `CREATE TEMP TABLE paso_<tabla> (LIKE <tabla> INCLUDING DEFAULTS) ON COMMIT DROP`. Copian tipos y collations, pero no claves.
  - Se llenan por lotes con las filas convertidas. Sobre ellas corre la búsqueda de duplicados.
  - Desaparecen solas y no piden permisos de DDL en el esquema.
- **Modo completo:** `TRUNCATE` de las 29 tablas e `INSERT … SELECT` desde las de paso, padres primero (orden por FK leído de `pg_constraint`, como `orden_por_foraneas` de la prueba de esquema).
  - `TRUNCATE` bloquea la lectura de esas tablas hasta el `COMMIT`. Por eso el modo completo es para desarrollo, pruebas y el corte, no para refrescar producción mientras se usa.
- **Modo incremental:**
  - Upsert: `INSERT … ON CONFLICT (<pk>) DO UPDATE SET <columnas del origen> WHERE (<columnas>) IS DISTINCT FROM (EXCLUDED.<columnas>)`. Una fila igual no se reescribe (R20, R23).
  - En las tablas de recarga, después se borran (hijos primero) las filas cuya clave ya no está en la de paso.
  - Solo hay bloqueos de fila: los lectores siguen viendo lo anterior hasta el `COMMIT`.
  - Solo se escriben las columnas que existen en el origen. Una columna que solo existe en PostgreSQL (como la futura `password_hash_v2`) sobrevive al incremental.
- **Ventana de `updated_at`:** `updated_at >= marca − 10 min`, en hora `-06:00` del origen.
  - El margen cubre las transacciones del PHP que empezaron antes del snapshot y se confirmaron después: su `updated_at` es anterior a la marca, pero el snapshot no las vio.
  - Releer filas no cuesta escrituras gracias al `IS DISTINCT FROM`.
  - El margen es una constante; si hiciera falta cambiarlo, se decide en `migracion-convivencia-lectura`.
- **Auto-recarga (R21):** la ventana no ve tres casos, y R21 recarga la tabla para cubrirlos:
  - filas borradas a mano;
  - filas insertadas con un `updated_at` viejo;
  - cambios sin `updated_at` nuevo. Por ejemplo, el `ON DELETE SET NULL` de `seguimiento_despacho.despacho_id` cuando `limpiar_historico_google_sheets.php` borra despachos: InnoDB no aplica `ON UPDATE CURRENT_TIMESTAMP` en una cascada. También dos cambios en el mismo segundo.

  Si la huella aún no cuadra, código 3.
- **Identidades (R10):** `ALTER SEQUENCE <secuencia de la identidad> RESTART WITH greatest(max(id) + 1, <AUTO_INCREMENT del origen>)`, al final de la corrida y ya verificada. A diferencia de `setval`, que no se deshace con el rollback (lo encontró el reviewer, revisión 1), `ALTER SEQUENCE … RESTART` es transaccional, así que R18 deja las identidades como estaban. Cambio del leader del 2026-12-14 sobre el diseño aprobado; el requisito R10 no cambia.
  - El `AUTO_INCREMENT` se lee de `information_schema.TABLES`; basta con `SELECT`.
  - Respetarlo evita reutilizar el id de una fila que MariaDB ya borró (por ejemplo, `notificaciones_estado.planificacion_baseline_viaje_id` apunta a ids de viaje).
- **Limitación conocida:** si dos filas intercambian el valor de una clave única entre corridas, el upsert fila por fila choca. La corrida termina con código 1 y un modo completo lo resuelve. No se espera en estos datos.
- **Limitación conocida (reviewer, revisión 2):** en modo incremental, R13 calcula los choques contra lo que ya está en PostgreSQL. Si esa fila cambió en el origen sin tocar su `updated_at` (p. ej. un cliente cambia de `slug` con `updated_at = updated_at` y otro nuevo toma el slug viejo), el incremental da código 2 con un choque que el origen ya no tiene. Un `importar completo` lo resuelve (código 0). Lo tendrá en cuenta el job periódico de `migracion-convivencia-lectura`: ante un código 2 en incremental, reintentar en modo completo antes de alertar.

### Migración `db/migrations/0002_importador.sql` (R11, R22)

- **Tabla `importador_corridas`:**

  | Columna | Tipo |
  |---|---|
  | `id` | `bigint` identity |
  | `modo` | `text`, con `CHECK` en `completo` o `incremental` |
  | `iniciada_at`, `terminada_at` | `timestamptz` |
  | `codigo_salida` | `smallint` |
  | `marca_origen` | `timestamptz NULL` (NULL si falló) |
  | `resumen` | `jsonb` (R17, sin valores de columnas) |

  - Índice parcial para leer rápido la última corrida correcta.
  - `migracion-convivencia-lectura` mostrará de aquí la hora del último refresco.
  - La limpieza de corridas viejas también es de esa feature.
- **`CREATE OR REPLACE FUNCTION tocar_updated_at()`:** devuelve `NEW` sin tocar `updated_at` cuando `current_setting('tracker.importando', true) = 'si'`.
  - **Por qué:** el trigger de `0001_base.sql` pone `now()` si la fila cambió y su `updated_at` quedó igual, que es justo el caso de R11 y R21.
  - `SET LOCAL` limita el efecto a la transacción del importador.
  - **Riesgo aceptado:** cualquier sesión podría fijar esa variable, pero solo evita que se toque `updated_at`; no salta permisos.
  - El README de migraciones lo documenta.

### Huella y verificación (R16, R18)

- **Se calcula dentro de cada base**, con SQL generado desde el catálogo. Así la verificación no transfiere filas, lo que importa en cada corrida incremental contra Hostinger.
- **Por fila:** `MD5` del texto canónico de sus columnas.
  - Las columnas se unen con el separador U+001F.
  - NULL lleva una marca propia.
- **Por tabla:** `COUNT(*)` y la suma de los primeros 60 bits (15 dígitos hexadecimales) de cada `MD5` como entero, que no depende del orden.
  - MariaDB: `SUM(CAST(CONV(LEFT(md5, 15), 16, 10) AS UNSIGNED))`. Sin el `CAST`, `SUM` de texto pasa a `DOUBLE` y pierde precisión.
  - PostgreSQL: `sum(('x' || left(md5, 15))::bit(60)::bigint)`.
  - Las dos dan un decimal exacto que se compara como texto.
- **Texto canónico por tipo.** El lado de MariaDB aplica las correcciones de R14, así que una corrección documentada no descuadra la huella y una no documentada sí:

  | Tipo | MariaDB (sesión `-06:00`) | PostgreSQL |
  |---|---|---|
  | NULL | marca de NULL | marca de NULL |
  | enteros, `DECIMAL` | `CAST(c AS CHAR)` | `c::text` |
  | `TINYINT(1)` → `boolean` | `IF(c <> 0, '1', '0')` (R14 b) | `c::int::text` |
  | `ENUM` | `c` | `c::text` |
  | `VARCHAR`, `TEXT` | `c`; en columnas `ci_ai`, `TRIM(TRAILING ' ' FROM c)` (R14 a) | `c` |
  | `DATE` | `DATE_FORMAT(c, '%Y-%m-%d')`; fecha cero → NULL (R14 c) | `to_char(c, 'YYYY-MM-DD')` |
  | `DATETIME`, `TIMESTAMP` | `TIMESTAMPDIFF(SECOND, '1970-01-01 00:00:00', c) + 21600` (segundos UTC); fecha cero → NULL (R14 c) | `extract(epoch FROM c)::bigint::text` |
  | FK `SET NULL` corregida | `IF(c IS NULL OR EXISTS (<padre>), <canónico>, NULL)` (R14 d) | su tipo |
  | `JSON` → `jsonb` | fuera del SQL | fuera del SQL |

- **JSON** (`import_plantillas_excel.mapeo_json` y `encabezados_json`, `import_lotes.resumen_json`):
  - MariaDB (`JSON_NORMALIZE`) y PostgreSQL (`jsonb::text`) escriben el mismo valor con distinto texto.
  - Esas columnas se leen con su clave primaria de las dos bases y se comparan como valores JSON ya interpretados. Son dos tablas chicas.
- **Una prueba compara, fila por fila del seed, el texto canónico de las dos bases.** Cuando una huella no cuadra, esa misma consulta señala la fila y la columna.
- **R18 se prueba con un trigger solo de prueba** en PostgreSQL que altera un valor al insertar.

### Reporte y códigos de salida (R12–R15, R17, R22)

- **Salida estándar:** una línea por tabla (R17) y, al final, conteos de correcciones y problemas por tabla, columna y tipo.
- **Con `--reporte <ruta>`, un JSON:** `{ modo, inicio, fin, codigo_salida, marca_origen, tablas: [...], esquema: [...], correcciones: [...], problemas: [...] }`.
  - Cada caso lleva la tabla, la columna, la clave primaria y la regla o el tipo.
  - Sin valores de columnas (R15). Para un texto largo, `longitud` y `maximo`; para un duplicado, las claves primarias de las filas y el nombre de la restricción.
- **En `importador_corridas.resumen`:** el mismo resumen, sin la lista por fila.
- **Códigos 0 a 4**, según la tabla de [[requirements]]. Cualquier error no previsto es 1, con su traza en `tracing`, sin secretos.

### Pruebas

- **Una base MariaDB por prueba:**
  - Una ayuda en `api/tests/comun/` crea `imp_<sufijo>` con `LEGACY_ADMIN_DATABASE_URL`.
  - Carga `legacy/bitacora/docker/db/01_schema.sql` y, según la prueba, `02_seed.sql`, `api/tests/fixtures/importador/planificador.sql` (la tabla `operadores` y las 11 columnas del Planificador, como en `db/migrations/README.md`) y filas armadas a mano.
  - Para los casos de R12 a R14, la sesión de la prueba usa `sql_mode = ''` y `FOREIGN_KEY_CHECKS = 0`.
  - Crea un usuario con solo `SELECT` sobre esa base, y el importador se conecta con él (R4).
  - Al terminar, borra la base.
- **Un PostgreSQL por prueba** con `#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]`.
- **La mayoría de las pruebas llaman a la función de biblioteca** `tracker_api::importador::correr(...)`. Las de códigos de salida y mensajes (R1–R3, R24) ejecutan el binario.
- **Archivos:** `api/tests/importador_<aspecto>.rs` (`docs/conventions.md`), y cada nombre de prueba empieza con su R-id.

### Volumen y línea base (R25 y entregables)

- **Fuente del volumen, por defecto sintética** (pregunta 1): no saca datos personales de producción. Los parámetros salen de `db/dev/volumen/conteos-produccion.sql`, que el humano corre en producción y que solo devuelve números.
- **Generador `db/dev/volumen/generar.sql`**, con `scripts/volumen-sintetico` como envoltura que pasa los parámetros:
  - Escribe en `legacy-db` de desarrollo con `docker compose exec`, con `root`. Es una herramienta de desarrollo, no el importador.
  - Construye las filas con `WITH RECURSIVE` (o las tablas `seq_1_to_N` del motor SEQUENCE).
  - **Determinista:** sin `RAND()` ni `NOW()`. Fechas y `created_at` y `updated_at` salen de la fecha ancla y de los índices, para poder regenerar los mismos datos cuando se mida la app nueva («Al terminar»).
  - Usa ids posteriores a los del seed y un usuario admin con la contraseña de desarrollo del seed (`admin@bitacora.local`). La línea base inicia sesión con él.
  - Los despachos usan la misma clave de unión que `obtener_viajes.php`: `cliente_id`, `unidad_id`, `folio`, `tramo_numero` y `fecha_programada = DATE(COALESCE(salida_patio, fecha_inicio))`.
- **`compose.linea-base.yml`**, que se usa junto con `compose.dev.yml`:
  - Construye las imágenes de `legacy/bitacora/Dockerfile` y `legacy/planificador/dockerfile` sin modificarlas.
  - Las publica en `127.0.0.1:8081` y `127.0.0.1:8082`.
  - Les pasa valores de desarrollo en `environment` (`DB_HOST=legacy-db`, `DB_USER=bitacora`, un `JWT_SECRET` de desarrollo compartido, `FORCE_HTTPS=false`…), sin `.env`. Las dos apps leen con `getenv` cuando no hay archivo (`legacy/bitacora/config/environment.php:34`, `legacy/planificador/src/config.php:3`).
- **`scripts/linea-base-php`:**
  - Inicia sesión en `src/usuarios/login.php`.
  - Elige el día con más viajes y hasta 200 viajes distintos de ese día.
  - Hace 200 peticiones secuenciales a cada endpoint y calcula p50 y p95.
  - Espera 5 minutos sin tráfico y toma `docker stats --no-stream`.
  - Imprime un bloque listo para `docs/stack.md` §6.3.
  - Falla si alguna respuesta no es 200.

### Dependencias

- La feature `mysql` de `sqlx` pasa de `[dev-dependencies]` a `[dependencies]`, como anticipó `migracion-preparacion`.
- `serde_json` entra como dependencia directa: ya está en `Cargo.lock` por `axum`, así que no agrega crates.
- El `MD5` lo calculan las bases. No se agrega ningún crate nuevo.

### Para las features siguientes

- **`migracion-auth-roles`:**
  - `password_hash_v2` sobrevive al incremental, pero no al modo completo (`TRUNCATE`).
  - Con RLS, el rol del importador necesita `BYPASSRLS` o ser dueño de las tablas.
- **`migracion-convivencia-lectura`:**
  - Programa solo `incremental`.
  - Elige cada cuánto correrlo con la duración medida aquí.
  - Configura la cuenta `SELECT` y `ssl-mode=required`.
  - Lee la última corrida con código 0 de `importador_corridas`.
- **`migracion-corte`:** cuando existan tablas propias de PostgreSQL con FK hacia las importadas (`bitacora_eventos` → `usuarios`), el modo completo falla por R7. La importación final del corte usará el incremental o una variante que se decida allí.
- **`migracion-limpieza`:** borra `api/src/importador/`, `importador_corridas` y la variable `tracker.importando` de `tocar_updated_at()`.

## Archivos afectados

- `api/src/main.rs`: despacha `importar` antes del servidor (infrastructure).
- `api/src/config.rs`: configuración del importador (`LEGACY_DATABASE_URL` validada) (infrastructure).
- `api/src/lib.rs`: `pub mod importador`.
- `api/src/importador/` (infrastructure):
  - `mod.rs`: `correr()`, códigos de salida y bloqueo.
  - `catalogo.rs`: tablas, clasificación y excluidas.
  - `origen.rs`: sesión, snapshot y lectura en flujo de MariaDB.
  - `conversion.rs`: funciones puras.
  - `destino.rs`: tablas de paso, `TRUNCATE`, upsert, borrado e identidades.
  - `verificacion.rs`: SQL de huellas en los dos dialectos y comparación de JSON.
  - `reporte.rs`.
- `api/Cargo.toml`, `api/Cargo.lock`: sqlx `mysql` a `[dependencies]`; `serde_json` directo.
- `db/migrations/0002_importador.sql`, `db/migrations/README.md`.
- Pruebas:
  - `api/tests/importador_cli.rs`, `importador_conversion.rs`, `importador_esquema.rs`, `importador_datos.rs`, `importador_verificacion.rs`, `importador_modos.rs`, `importador_volumen.rs`;
  - `api/tests/comun/` (bases MariaDB por prueba);
  - `api/tests/fixtures/importador/planificador.sql`.
- Línea base: `db/dev/volumen/generar.sql`, `db/dev/volumen/conteos-produccion.sql`, `scripts/volumen-sintetico`, `scripts/linea-base-php` y `compose.linea-base.yml`.
- Configuración: `.cargo/config.toml` (`LEGACY_ADMIN_DATABASE_URL`) y `.env.example`.
- Documentación:
  - `docs/conventions.md`: variables.
  - `docs/security.md`: la fila del importador, con la cuenta `SELECT`, el reporte sin datos personales y `tracker.importando`.
  - `docs/stack.md`: §5 y §6.3.
  - `AGENTS.md` §9.4: `cargo run -- importar completo`.

## Alternativas descartadas

- **pgloader, o `mysqldump` con `psql`:** no dan la política de datos con reporte, la marca incremental, la auto-recarga ni la huella. Además serían una herramienta más en la imagen.
- **Replicación por binlog (Debezium, Maxwell):** Hostinger compartido no da acceso al binlog (`docs/stack.md` §6.2).
- **Un binario aparte para el importador:** una sola imagen y un solo binario simplifican el despliegue. El código se elimina igual en `migracion-limpieza`.
- **Calcular la huella en Rust leyendo todas las filas:** transferiría toda la base desde Hostinger en cada corrida incremental. La huella en SQL solo devuelve dos números por tabla.
- **Huella en SQL también para JSON:** MariaDB y PostgreSQL escriben el mismo JSON con distinto texto.
- **Desactivar el trigger con `session_replication_role = replica` o `ALTER TABLE … DISABLE TRIGGER`:** piden superusuario o ser dueño de la tabla, toman bloqueos de tabla, y el primero desactiva también las FK.
- **Tablas de paso en un esquema permanente:** las temporales no piden permisos de DDL y no dejan restos si la corrida se cae.
- **Comparar en cada corrida incremental todos los ids del origen para detectar borrados:** la auto-recarga por huella (R21) cubre borrados, inserciones con `updated_at` viejo y cascadas con una sola regla.
- **Truncar textos largos o inventar fechas:** pierde información sin una decisión humana.
- **`clap` para la línea de comandos:** dos modos y una opción no lo justifican.
- **Usar por defecto un volcado de datos de producción para la línea base:** sacaría datos personales de producción. Queda como opción si el humano lo prefiere (pregunta 1).
