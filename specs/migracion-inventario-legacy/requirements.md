---
feature: "migracion-inventario-legacy"
status: approved     # draft | approved
tags: [harness, spec]
---

# Requisitos — [[migracion-inventario-legacy]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]].
> Contexto: `docs/stack.md` §6.2–§6.4, `docs/PLAN.md` §4 (Fase 0), `docs/PROMPTS.md`
> (`migracion-inventario-legacy`), `docs/verification.md` («Paridad con PHP»),
> `docs/security.md`, AGENTS.md §9.1 (regla de oro) y lo que dejaron
> `migracion-preparacion` y `migracion-importador` (`compose.linea-base.yml`,
> `api/tests/comun/maria.rs`, `api/tests/fixtures/importador/planificador.sql`).

Esta feature no tiene interfaz de usuario ni rutas nuevas en la API. Entrega:

- el contrato de cada endpoint PHP de los dos repos en `docs/api-legacy.md`;
- las fotografías de las respuestas de lectura del PHP sobre el seed, para las pruebas de paridad de las features siguientes;
- las pruebas y el script que mantienen las dos cosas completas y al día.

No porta ningún endpoint ni corrige el PHP.

## Términos

- **Legacy:** `legacy/bitacora` (rama `feat/paginacion-notificaciones`, `e642ebd`) y `legacy/planificador` (rama `main`, `9589aa6`). Son de solo lectura.
- **Archivo PHP:** cada `*.php` de los dos repos, fuera de `vendor/` y `.git/`. Tiene una **clase**:
  - `endpoint`: HTTP lo ejecuta y responde algo propio;
  - `biblioteca`: solo la incluyen otros archivos;
  - `sin-uso`: no tiene respuesta propia y ningún archivo la incluye;
  - `consola`: HTTP no la ejecuta (responde 404 fuera de la consola, o un `.htaccess` la bloquea).
- **Selector:** el valor que elige qué hace un archivo: `action` o `tipo` en la URL, o `accion`, `action` o `tipo` en el cuerpo JSON.
- **Endpoint:** lo que HTTP ejecuta con una combinación de método, archivo y selector, con su propia respuesta. Su **ID** es `<MÉTODO> <app>:<ruta>[?<selector de la URL>][#<selector del cuerpo>]`. Ejemplos:
  - `POST bitacora:src/api/viajes.php?action=agregar_incidencia`;
  - `GET bitacora:src/admin/clientes.php`.

  El formato completo está en [[design]].
- **Inventario:** `docs/api-legacy.md`. Tiene la tabla «Archivos», el índice de endpoints, una sección de detalle por endpoint y la sección «Integraciones», con el formato de [[design]].
- **Roles legacy:** `admin`, `editor` y `lector` de `usuarios.role`.
  - `editor` es monitoreo en la Bitácora, que le niega el login, y cliente en el Planificador.
  - **Rol de cliente legacy:** `editor` o `lector`. En legacy, lo real lo registra `admin`: la Bitácora no deja entrar a `editor` y `lector` no escribe.
- **Columnas de monitoreo:** lo que la regla de oro reserva a monitoreo (AGENTS.md §9.1):
  - en `viaje_tramos` y `seguimiento_despacho`, las columnas que terminan en `_real` o empiezan con `real_` (incluye `vacio_real` y `regreso_origen_real`), las `gps_*` y `operador_monitoreo`;
  - cualquier fila de `viaje_incidencias` o `seguimiento_incidencias`.
- **Marcas:** el vocabulario cerrado de [[design]], escrito `⚠️ <marca>`: `duplicada`, `sin-filtro-cliente`, `regla-de-oro`, `sin-sesion`, `cors-abierto`, `diagnostico` y `escala-privilegios`.
- **Fotografía:** la respuesta del PHP a un caso, grabada en `api/tests/fixtures/paridad/`. Un caso es un endpoint, un usuario y sus parámetros.
- **Casos:** `api/tests/fixtures/paridad/casos.json`, la lista de los casos que se graban.
- **Escenario:** la base MariaDB desde la que se graba. Se carga en este orden:
  1. `legacy/bitacora/docker/db/01_schema.sql`;
  2. `legacy/bitacora/docker/db/02_seed.sql`;
  3. `api/tests/fixtures/importador/planificador.sql`;
  4. `api/tests/fixtures/paridad/escenario.sql`.
- **Fecha ancla:** `2026-12-11 12:00:00` hora de México (`-06:00`). Es el «ahora» de MariaDB al cargar el escenario y mientras se graba.

## Requisitos funcionales

### Completitud del inventario

- **R1**: WHEN se ejecuta la prueba del inventario THE SYSTEM SHALL comparar los archivos PHP de legacy con la tabla «Archivos» del inventario, y fallar nombrando cada archivo que no está en la tabla y cada fila cuyo archivo ya no existe.
- **R2**: IF el sha256 del contenido de un archivo PHP no es el que anota la tabla «Archivos» THEN la prueba del inventario SHALL fallar nombrando el archivo. Así, cualquier cambio en legacy obliga a revisar su parte del inventario, también uno que agrega una `action` a un archivo que ya existía.
- **R3**: WHEN se ejecuta la prueba del inventario THE SYSTEM SHALL comprobar la clase de cada archivo y fallar nombrándolo si:
  - es `endpoint` y no tiene ninguna fila en el índice;
  - es `biblioteca`, `sin-uso` o `consola` y tiene alguna;
  - es `biblioteca` y no nombra al menos un archivo que lo incluye (con `require` o `include` de su nombre);
  - es `sin-uso` y algún archivo lo incluye;
  - es `consola` y no nombra su motivo (la comprobación de `PHP_SAPI` o el `.htaccess` que lo bloquea).
- **R4**: WHEN la prueba del inventario encuentra en un archivo `endpoint` un literal de texto comparado con `$action`, `$accion` o `$tipo` (con `===`, `!==`, `==`, `!=`, `in_array` o `case`) THE SYSTEM SHALL exigir una de dos cosas:
  - una fila del índice de ese archivo cuyo selector lleve ese literal;
  - una fila de la tabla «Literales que no son selectores» con su motivo.

  Si no hay ninguna, falla nombrando el archivo, la línea y el literal.

### Contenido de cada endpoint

- **R5**: WHEN se ejecuta la prueba del inventario THE SYSTEM SHALL fallar, nombrando el ID y el campo, si una fila del índice:
  - tiene un ID repetido o fuera del formato;
  - deja un campo vacío;
  - usa en «Tipo», «Sesión», «Roles», «Filtro por cliente», «Marcas» o «Fotografías» un valor fuera de su vocabulario de [[design]];
  - no tiene sección de detalle.

  También falla si una sección de detalle no tiene fila en el índice.
- **R6**: WHEN se ejecuta la prueba del inventario THE SYSTEM SHALL fallar, nombrando el ID y el campo, si la sección de detalle de un endpoint:
  - deja vacío alguno de Entrada, Lee, Escribe, Respuesta, Ejemplo, Efectos laterales o Lo llama;
  - nombra en Lee o Escribe una tabla o columna que no existe en el esquema legacy (`01_schema.sql` más `planificador.sql`), o no sigue la notación de [[design]];
  - cita un `archivo:línea` que no existe;
  - es de un endpoint con fotografías y su Ejemplo no nombra una que exista.
- **R7**: WHEN la prueba del inventario encuentra en un archivo `endpoint` o `biblioteca` una sentencia `INSERT`, `REPLACE`, `UPDATE` o `DELETE` sobre una tabla del esquema legacy THE SYSTEM SHALL exigir que esa tabla aparezca en el campo Escribe de al menos un endpoint. Con `ALTER TABLE` o `CREATE TABLE`, la tabla debe aparecer en sus Efectos laterales. Si falta, falla nombrando el archivo, la línea y la tabla.
- **R8**: WHEN se ejecuta la prueba del inventario THE SYSTEM SHALL exigir que la Feature de cada endpoint sea exactamente un `name` de `feature_list.json` o `retiro-propuesto`. Un `retiro-propuesto` explica en sus Notas por qué nada lo reemplaza; la decisión de retirarlo se toma en `migracion-corte`.
- **R9**: WHEN se ejecuta la prueba del inventario THE SYSTEM SHALL exigir en la sección «Integraciones» una fila por cada servicio externo con el que habla legacy:
  - cada host de una URL literal en un archivo `endpoint` o `biblioteca`;
  - cada variable de entorno que configura un servicio externo, leída con `getenv` o `getEnvVar` en esos archivos (su nombre contiene `URL`, `DSN`, `SHEET`, `SPREADSHEET`, `SCRIPT`, `WEBHOOK` o `MAKE`);
  - cada URL de `make.com` o `script.google.com` en los `index.html` de legacy.

  Cada fila dice desde qué archivo y línea se llama, para qué, qué datos salen y qué endpoints la disparan. Si falta alguno, la prueba falla y lo nombra.

### Marcas

- **R10**: WHEN el mismo valor de `action` existe en endpoints de los dos repos THE SYSTEM SHALL exigir la marca `duplicada` en los dos, cada uno con el ID del otro. Toda marca `duplicada` SHALL nombrar un ID que existe y que la lleva de vuelta, también las que se ponen a mano para una misma operación con distinto nombre. Si no, la prueba falla nombrando el ID.
- **R11**: IF los Roles de un endpoint incluyen `editor` o `lector` y su Filtro por cliente es `ninguno` o `parcial` THEN el endpoint SHALL llevar la marca `sin-filtro-cliente`, y ningún otro endpoint la lleva.
- **R12**: IF el campo Escribe de un endpoint nombra una columna de monitoreo que un `editor` o un `lector` puede escribir THEN el endpoint SHALL llevar la marca `regla-de-oro`, y ningún otro endpoint la lleva. Quién puede escribir una columna son los Roles del endpoint, salvo que Escribe la restrinja a ciertos roles con la notación de [[design]] (por ejemplo, el PHP solo deja a `admin` escribir los reales). Es una posible brecha del PHP: un cliente puede escribir lo real, el GPS o incidencias. Se marca y no se corrige.
- **R13**: WHEN se ejecuta la prueba del inventario THE SYSTEM SHALL exigir las marcas de seguridad con estas reglas, y fallar nombrando el ID si falta una o sobra:
  - `sin-sesion` si y solo si su Sesión es `ninguna` u `opcional`;
  - `cors-abierto` si y solo si su archivo, o una biblioteca que incluye directamente, envía `Access-Control-Allow-Origin: *`;
  - `diagnostico` en todo endpoint de `planificador:src/api/test.php`, y en otro solo si sus Notas explican qué configuración del servidor expone;
  - `escala-privilegios` si y solo si un `editor` o un `lector` puede escribir, con la regla de R12, `usuarios.role`, filas de `usuarios`, `usuario_clientes` o `usuario_tabs`.
- **R14**: IF el inventario, `casos.json` o una fotografía contiene alguno de estos valores THEN la prueba SHALL fallar nombrando el archivo y la línea, sin repetir el valor:
  - un hash de contraseña (`$2y$`, `$2a$`, `$2b$` o `$argon2`);
  - un JWT;
  - el `JWT_SECRET` de desarrollo de los compose;
  - una URL de webhook de Make con su ruta;
  - una clave de API de Google (`AIza…`).

### Fotografías

- **R15**: WHEN se ejecuta `scripts/grabar-fixtures` THE SYSTEM SHALL:
  - levantar un MariaDB 11.8.6 propio de las fotografías;
  - levantar la Bitácora y el Planificador con sus Dockerfile de legacy sin cambios, `ENVIRONMENT=production` y la configuración de PHP de [[design]];
  - crear desde cero la base del escenario con la fecha ancla;
  - hacer que `NOW()` y `CURDATE()` de las conexiones del PHP devuelvan la fecha ancla mientras graba.
- **R16**: THE SYSTEM SHALL grabar solo contra la base que el propio script crea con los archivos versionados:
  - `scripts/grabar-fixtures` no acepta servidor, puerto, base ni credenciales por opción;
  - tampoco lee variables de entorno de conexión (`DB_*`, `LEGACY_DATABASE_URL`, `LEGACY_ADMIN_DATABASE_URL`).

  IF recibe una opción desconocida THEN termina con código 1 y muestra el uso, sin llamar a `docker`.
- **R17**: WHEN se ejecuta la prueba de las fotografías THE SYSTEM SHALL exigir en `casos.json`, para cada endpoint de Tipo `lectura` o `lectura-con-escritura`, al menos estos casos:
  - `sin-sesion`, `admin`, `lector-un-cliente` y `editor-un-cliente` (este con un token emitido por el login del Planificador);
  - `lector-sin-clientes`, si su Filtro por cliente es `usuario_clientes` o `parcial`;
  - uno de segunda página, si el endpoint pagina.

  Un endpoint con Sesión `credenciales` (un login) lleva en cambio `admin`, `lector-un-cliente`, `editor-un-cliente`, `clave-incorrecta` y `usuario-inactivo`, cada uno con las credenciales de ese usuario. También exige una fotografía por caso y ningún archivo sin caso. Un endpoint de lectura sin fotografías solo es válido con el motivo `servicio-externo` o `pagina-html` en su columna Fotografías. Si algo falta, la prueba falla nombrando el ID y el caso.
- **R18**: WHEN graba un caso THE SYSTEM SHALL escribir un JSON con:
  - el ID del endpoint y el caso;
  - la solicitud: método, ruta, parámetros, cuerpo y usuario, sin el token;
  - la respuesta: estado, tipo de contenido, valor de `Access-Control-Allow-Origin` y cuerpo (el JSON interpretado, o el texto si no es JSON);
  - las normalizaciones aplicadas y las listas cuyo orden no es significativo;
  - el sha256 de cada archivo del escenario, del archivo PHP del endpoint y de las bibliotecas que ese archivo incluye directamente.

  La prueba de las fotografías SHALL fallar, nombrando el archivo, si falta un campo o si alguno de esos sha256 ya no coincide con el archivo actual (la fotografía quedó vieja).
- **R19**: WHEN graba THE SYSTEM SHALL normalizar la respuesta antes de guardarla, solo con estas reglas:
  - cada JWT se reemplaza por `"<token>"`;
  - cada instante calculado con el reloj de PHP (`time()`, `date()`), como `expires_at`, se reemplaza por `"<hora-php>"`;
  - un BOM UTF-8 al inicio del cuerpo se quita;
  - lo que `casos.json` declare para ese caso, con su ruta JSON y su motivo.

  Cada reemplazo queda anotado en la fotografía, con su ruta y su regla. Las fechas que salen de MariaDB no se normalizan: su reloj está fijo (R15).
- **R20**: WHILE graba un caso de un endpoint de Tipo `lectura` THE SYSTEM SHALL comparar el `CHECKSUM TABLE` de todas las tablas del escenario antes y después del caso.
  - IF alguna tabla cambió THEN termina con código 1 y nombra el endpoint y las tablas: ese endpoint debe ser `lectura-con-escritura`.
  - Cada caso de un endpoint `lectura-con-escritura` se graba sobre una base recién restaurada, y su fotografía lista en `efectos` las tablas que cambió.
- **R21**: WHEN se ejecuta la prueba de las fotografías THE SYSTEM SHALL comparar cada endpoint de lectura con sus fotografías y fallar nombrando el ID si (un rechazo es un estado 401 o 403):
  - tiene la marca `sin-sesion` y su caso `sin-sesion` fue rechazado, o no la tiene y su caso `sin-sesion` no fue rechazado;
  - en los casos `admin`, `lector-un-cliente` y `editor-un-cliente`, el rol del usuario está en sus Roles y el caso fue rechazado, o no está y el caso no fue rechazado;
  - tiene la marca `cors-abierto` y sus fotografías no traen `Access-Control-Allow-Origin: *`, o no la tiene y lo traen.
- **R22**: WHEN se ejecuta la prueba de las fotografías THE SYSTEM SHALL exigir que el escenario tenga datos para todo lo que se lee, y fallar nombrando el ID o la línea si no se cumple:
  - cada endpoint de lectura con fotografías tiene al menos una con estado 2xx;
  - si sus respuestas traen listas, al menos una lista no está vacía;
  - `escenario.sql` solo usa correos de dominios reservados (`.local` o `example.com`).
- **R23**: WHEN se ejecuta `scripts/grabar-fixtures --verificar` THE SYSTEM SHALL regrabar todos los casos en una carpeta temporal, sobre un escenario nuevo, sin tocar las fotografías versionadas.
  - Termina con código 0 solo si cada fotografía es igual a la versionada: mismos valores JSON, y el orden solo cuenta en las listas que no declaran orden libre.
  - Si no, termina con código 1 y nombra cada archivo distinto y su primera ruta JSON distinta.
- **R24**: WHEN `tracker-api importar completo` importa una MariaDB cargada con el escenario y la fecha ancla THE SYSTEM SHALL terminar con código 0. Así, las features siguientes comparan Rust contra las fotografías sobre los mismos datos.
- **R25**: WHEN graba THE SYSTEM SHALL pedir por HTTP y sin sesión cada archivo `biblioteca`, `sin-uso` y `consola`, y guardar en `api/tests/fixtures/paridad/no-endpoints.json` su estado y si trajo cuerpo. IF un `consola` no responde 403 ni 404, o un `biblioteca` o `sin-uso` responde un cuerpo con JSON o HTML, THEN termina con código 1 y nombra el archivo: su clase está mal.

## Entregables sin requisito EARS (los revisa el reviewer)

- **`docs/api-legacy.md` completo**: todos los archivos y endpoints de los dos repos, con los campos de [[design]]. El reviewer compara una muestra de endpoints contra su PHP: al menos uno por carpeta de `src/` y todos los marcados `regla-de-oro` y `escala-privilegios`. Revisa roles, filtro por cliente, tablas y columnas.
- **`docs/security.md`**:
  - «Fuera de este repo» enlaza al inventario y resume los endpoints con `sin-sesion`, `escala-privilegios`, `diagnostico`, `regla-de-oro` y `cors-abierto`;
  - «Entradas externas» suma una fila para `scripts/grabar-fixtures` y `compose.fixtures.yml` (herramienta de desarrollo, solo en `127.0.0.1`).
- **`docs/verification.md`** («Paridad con PHP») explica cómo usan las fotografías las features siguientes y cómo se regraban.
- **`AGENTS.md`**:
  - en §2, filas para `docs/api-legacy.md` y `api/tests/fixtures/paridad/`;
  - en §9.4, los comandos `scripts/grabar-fixtures [--verificar]` y `cargo test --test legacy_grabacion -- --ignored`.
- **`docs/stack.md`** §5: `sha2` y `regex-automata` como dependencias de desarrollo de `api/`. Ya están en `Cargo.lock`, así que no agregan crates.
- **`docs/PLAN.md`** §4: la Fase 0 queda marcada como terminada al cerrar esta feature, que es la última de esa fase.

## Fuera de alcance

- Portar cualquier endpoint, y comparar Rust contra las fotografías: eso empieza en `migracion-lectura-viajes`.
- Corregir el PHP: ni CORS, ni sesión, ni las brechas de la regla de oro o de privilegios. `legacy/` es de solo lectura; avisar a los repos originales lo decide el humano (pregunta 4).
- Fotografías de escrituras, es decir, la respuesta más el cambio en la base (pregunta 3).
- Fotografías sobre el volumen sintético (pregunta 2).
- Decidir retiros: aquí solo se proponen; se aprueban en `migracion-corte`.
- El mapeo de campos legacy → v2 (`docs/api-v2.md`, de `migracion-lectura-viajes`).
- Elegir cuál de dos versiones duplicadas se conserva (`migracion-escritura-monitoreo`).
- Traducir los roles legacy a los nuevos (`migracion-auth-roles`).
- Correr la grabación en el CI: las pruebas que la necesitan llevan `#[ignore]` ([[design]], «Pruebas»).
- Consultar o grabar nada de producción.

## Preguntas para el humano

1. **¿La Bitácora y el Planificador comparten `JWT_SECRET` en producción?** Basta un sí o un no: no compartas el valor.
   - Si lo comparten, un `editor` del Planificador (un cliente) puede llamar con su token a los endpoints de la Bitácora que admiten `editor`. Por ejemplo, `guardar_seguimiento.php` y `api/viajes.php` escriben reales, GPS e incidencias.
   - **Recomiendo** marcarlos `regla-de-oro` en cualquier caso, porque el código lo permite. Con tu respuesta, las Notas dicen si la brecha es alcanzable hoy en producción.
2. **¿Las fotografías se graban solo sobre el seed más el escenario (`escenario.sql`)?**
   - **Recomiendo sí.** Son datos inventados, chicos y legibles, y se regeneran idénticos.
   - El volumen sintético sirve para medir, no para comparar respuestas: grabarlo dejaría archivos enormes sin cubrir más casos.
3. **¿Dejamos fuera de esta feature las fotografías de escrituras?**
   - **Recomiendo sí.** Grabar una escritura pide armar un cuerpo válido por cada una de unas 45 acciones, y comparar el estado final de la base.
   - Eso lo hace mejor cada feature que porta esas escrituras (`migracion-escritura-monitoreo`, `migracion-administracion`, `migracion-portal-cliente`, `migracion-importar-informes`), con el mismo script y el mismo escenario.
   - Aquí, el ejemplo de respuesta de una escritura se arma desde el código y cita su línea.
4. **¿Avisas ya a los dueños de cada repo de tres hallazgos de seguridad en producción?** Los vi al preparar esta spec; el inventario los marcará. Corregirlos queda fuera de este repo.
   - (a) En `planificador:src/api/planificador.php?action=write` con `tipo=usuarios`, cualquier sesión, aun `lector`, puede crear usuarios y cambiar el `role` de uno existente, también el suyo, a `admin`. El `INSERT … ON DUPLICATE KEY UPDATE role` no revisa el rol de quien llama.
   - (b) `bitacora:src/informe/obtener_informes.php` y `obtener_informe_detalle.php` responden informes de todos los clientes sin sesión: la sesión es opcional y sin ella no filtran.
   - (c) `planificador:src/api/test.php` responde sin sesión datos de la configuración, como los orígenes permitidos y si hay API key y credenciales.
   - **Recomiendo avisar hoy** y anotarlos en `docs/security.md` («Fuera de este repo»), como ya está el CORS `*`.
5. **¿Grabamos el Planificador con la configuración de producción de PHP (`php.ini-production`, `output_buffering=4096`)?**
   - `legacy/planificador/src/api/viajes.php` empieza con un BOM UTF-8. En la imagen Docker sin `php.ini`, ese BOM sale antes de los encabezados, así que todas sus respuestas son 200 `text/html`, aunque el código pida 401, 403 o 404.
   - Con `output_buffering` encendido, su `ob_end_clean()` descarta el BOM y responde lo que el código pide.
   - **Recomiendo:** el Planificador con `php.ini-production`, porque hoy corre en Hostinger, que suele tenerlo encendido; dime si sabes otra cosa. La Bitácora, como su imagen de Dokploy, sin `php.ini`.

**Respuestas del humano (2026-12-14):**

1. `JWT_SECRET` compartido en producción: **no sabe**. Se marcan `regla-de-oro` los endpoints de la Bitácora que admiten `editor`, con la nota de que la brecha es posible y queda por confirmar.
2. Fotografías solo sobre el seed más `escenario.sql`, sin el volumen sintético: **sí**.
3. Las fotografías de escrituras se graban en las features que portan esas escrituras, con el mismo script y escenario: **sí**.
4. Las tres fallas de producción: **el humano avisa hoy** a los dueños de los repos; quedan en `docs/security.md` y `STATUS.md`.
5. Planificador con `php.ini-production` (por el BOM de `api/viajes.php`) y la Bitácora con su imagen tal cual: **sí**.

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-14) ← aprobado por el humano en el chat de Claude Code; la casilla la marcó el leader a su pedido

Al aprobar: marca la casilla con la fecha y cambia `status: draft` por `status: approved` en el frontmatter.
