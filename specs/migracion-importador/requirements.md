---
feature: "migracion-importador"
status: approved     # draft | approved
tags: [harness, spec]
---

# Requisitos — [[migracion-importador]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]].
> Contexto: `docs/stack.md` §6.2 y §6.3 (nota 2), `docs/PLAN.md` §4 (Fase 0),
> `docs/PROMPTS.md` (importador), `docs/conventions.md` (Fechas),
> `db/migrations/README.md` y `progress/history.md` (`migracion-preparacion`).

Esta feature no tiene interfaz de usuario: es un subcomando del binario de la
API, más las herramientas de desarrollo para medir la línea base del PHP.

## Términos

- **Origen:** la MariaDB legacy, leída con `LEGACY_DATABASE_URL`. **Destino:** el PostgreSQL de `DATABASE_URL`.
- **Catálogo:** las 29 tablas de `db/migrations/0001_base.sql` que el importador copia (lista y clasificación en [[design]]).
- **Corrida:** una ejecución de `tracker-api importar <modo>`.
- **Snapshot:** la vista consistente del origen que la corrida abre al empezar; todo lo que lee y verifica sale de ella.
- **Huella:** suma de verificación de una tabla sobre todas sus filas y columnas, independiente del orden. Mismo contenido, misma huella (cálculo en [[design]]).
- **Marca:** la hora de MariaDB al abrir el snapshot de la última corrida correcta.
- **Reporte:** el resumen por tabla, las correcciones y los problemas de una corrida.

Códigos de salida:

| Código | Significa |
|---|---|
| 0 | La corrida se confirmó: PostgreSQL quedó igual al snapshot del origen |
| 1 | Configuración, uso, conexión u otro error inesperado; nada se confirmó |
| 2 | El esquema o los datos del origen no se pueden importar sin una decisión (R5, R6, R7, R12, R13); nada se confirmó |
| 3 | Los conteos o las huellas no cuadraron (R18); nada se confirmó |
| 4 | Ya había otra corrida en curso (R24); no se tocó nada |

## Requisitos funcionales

### Invocación y configuración

- **R1**: WHEN se ejecuta `tracker-api importar completo` o `tracker-api importar incremental` THE SYSTEM SHALL hacer una corrida en ese modo sin abrir el servidor HTTP y terminar con código 0 si la corrida se confirmó.
- **R2**: IF falta `DATABASE_URL` o `LEGACY_DATABASE_URL`, alguna está vacía o no empieza con su esquema (`postgres://` o `postgresql://`; `mysql://` o `mariadb://`), o el modo u otra opción no es válida, THEN THE SYSTEM SHALL terminar con código 1 antes de conectarse a ninguna base, con un mensaje que nombre la variable o muestre el uso (`tracker-api importar <completo|incremental> [--reporte <ruta>]`) y sin repetir el valor de la variable. El servidor (`tracker-api` sin subcomando) sigue sin pedir `LEGACY_DATABASE_URL`.
- **R3**: IF MariaDB o PostgreSQL no aceptan la conexión, o una consulta falla a media corrida, THEN THE SYSTEM SHALL revertir lo que llevaba, terminar con código 1 y nombrar la base que falló, sin que la contraseña de ninguna de las dos URL aparezca en la salida estándar, en la de error ni en las trazas.

### Origen de solo lectura

- **R4**: WHILE lee de MariaDB THE SYSTEM SHALL hacerlo dentro de una sola transacción de solo lectura, con la zona horaria de sesión en `-06:00`, de modo que una cuenta con solo el privilegio `SELECT` basta para cualquier corrida y el `CHECKSUM TABLE` de cada tabla del origen es el mismo antes y después.

### Esquema y catálogo

- **R5**: WHEN empieza una corrida THE SYSTEM SHALL comparar las tablas y columnas del origen con las del catálogo antes de leer filas; IF el origen tiene una tabla que no está en el catálogo ni en la lista de tablas excluidas (`migracion_backup_*`), o una columna que no existe en la tabla de PostgreSQL, THEN THE SYSTEM SHALL terminar con código 2 sin escribir nada y nombrar en el reporte cada tabla y columna.
  - _Modificado por `migracion-esquema-produccion` (aprobada el 2026-12-14): la lista de exclusiones ya no es solo `migracion_backup_*` (su R9)._
- **R6**: WHERE una tabla del catálogo no existe en el origen, o una columna de PostgreSQL no existe en su tabla de origen, THE SYSTEM SHALL tratar la tabla como vacía y llenar la columna con su `DEFAULT` (o NULL), y listarlas en el reporte. Con el esquema de `01_schema.sql` eso es la tabla `operadores` y las 11 columnas del Planificador de `db/migrations/README.md`. IF esa columna es `NOT NULL` y no tiene `DEFAULT` THEN THE SYSTEM SHALL terminar con código 2.
  - _Modificado por `migracion-esquema-produccion` (aprobada el 2026-12-14): con el origen de desarrollo, las columnas ausentes incluyen también las 7 de su R4._
- **R7**: THE SYSTEM SHALL leer, vaciar y escribir en PostgreSQL solo las tablas del catálogo y su propia tabla de corridas (R22). IF vaciar una tabla del catálogo arrastraría filas de una tabla que no está en él (porque tiene una FK que la apunta) THEN THE SYSTEM SHALL terminar con código 2 sin cambios.

### Conversión

- **R8**: WHEN copia una columna `DATETIME` o `TIMESTAMP` THE SYSTEM SHALL guardar el instante que resulta de leerla con el desfase fijo `-06:00`, sin importar la zona horaria del servidor MariaDB ni el horario de verano:
  - `DATETIME '2026-12-11 09:30:00'` → `2026-12-11T15:30:00Z`;
  - `DATETIME '2022-07-01 10:00:00'` → `2022-07-01T16:00:00Z` (no `15:00:00Z`);
  - un `TIMESTAMP` cuyo instante es `2026-12-11T15:30:00Z` llega como `2026-12-11T15:30:00Z`;
  - `DATE '2026-12-11'` llega como `date '2026-12-11'`.
- **R9**: WHEN copia las demás columnas THE SYSTEM SHALL convertirlas según la tabla de traducción de `db/migrations/README.md`: `ENUM` al mismo valor de su tipo enum; `TINYINT(1)` 0 → `false` y 1 → `true`; `JSON` a `jsonb` con el mismo valor (mismas claves y valores, aunque cambien los espacios o el orden de las claves); enteros y decimales con el mismo valor; texto igual byte a byte, con acentos, `ñ`, emojis y saltos de línea (salvo la corrección (a) de R14).
- **R10**: WHEN termina una corrida THE SYSTEM SHALL dejar cada fila con la misma clave primaria que tiene en el origen, y cada identidad de modo que el siguiente `INSERT` sin `id` reciba el mayor entre `max(id) + 1` y el `AUTO_INCREMENT` de esa tabla en el origen (1 si la tabla está vacía y el origen no dice otro).
- **R11**: WHEN copia o actualiza una fila THE SYSTEM SHALL conservar el `created_at` y el `updated_at` del origen tal cual, también si la fila cambió en el origen sin que cambiara su `updated_at`. Fuera de una corrida, `tocar_updated_at()` sigue funcionando como en R3 de `migracion-preparacion`.

### Datos que no se pueden importar tal cual

- **R12**: IF una fila del origen tiene un valor que PostgreSQL no puede guardar sin perder información THEN THE SYSTEM SHALL terminar con código 2 sin cambios en PostgreSQL, y el reporte lista todos los casos de la corrida (no solo el primero), cada uno con tabla, columna, clave primaria y tipo de problema. Esos valores son:
  - texto más largo que la columna destino;
  - texto con el carácter NUL (0x00);
  - `ENUM` vacío (`''`) o fuera de la lista del tipo;
  - JSON inválido;
  - entero fuera del rango de la columna destino;
  - fecha cero o inválida (`0000-00-00`, `2026-00-15`) en una columna `NOT NULL`.
- **R13**: IF el origen tiene una fila huérfana (su padre no existe) en una FK que en PostgreSQL es `ON DELETE CASCADE` o `RESTRICT`, o dos o más filas que chocan en una clave primaria o única de PostgreSQL (porque el origen no tiene esa restricción o porque su collation compara distinto que `ci_ai`) THEN THE SYSTEM SHALL terminar con código 2 sin cambios, y el reporte lista cada caso: la FK y la clave primaria de la fila huérfana, o la restricción y las claves primarias de las filas que chocan.
  - _Modificado por `migracion-esquema-produccion` (aprobada el 2026-12-14): una huérfana de una FK `CASCADE` ya no da código 2 (su R10), y las únicas parciales sí se revisan (su R11)._
- **R14**: WHEN el origen tiene alguno de estos casos THE SYSTEM SHALL corregirlo, terminar la corrida normalmente y listar cada corrección en el reporte con tabla, columna, clave primaria y regla:
  - (a) espacios finales en una columna con collation `ci_ai` → se quitan;
  - (b) un `TINYINT(1)` distinto de 0 y 1 → `true`;
  - (c) una fecha cero o inválida en una columna que admite NULL → NULL;
  - (d) una fila huérfana en una FK que en PostgreSQL es `ON DELETE SET NULL`, como `unidades.operador_id` sin su operador → NULL.
  - _Modificado por `migracion-esquema-produccion` (aprobada el 2026-12-14): se suma la regla `huerfana_omitida` (su R10)._
- **R15**: THE SYSTEM SHALL no escribir en el reporte, en la salida ni en las trazas ningún valor de columna del origen salvo claves primarias (ni nombres, teléfonos, correos ni hashes de contraseña); un texto que no cabe se reporta con su longitud y el máximo, no con su contenido.

### Verificación y atomicidad

- **R16**: WHEN termina de escribir, antes de confirmar, THE SYSTEM SHALL comparar en cada tabla del catálogo el número de filas y la huella del snapshot del origen (con las correcciones de R14 aplicadas) con los de PostgreSQL.
  - _Modificado por `migracion-esquema-produccion` (aprobada el 2026-12-14): una tabla del catálogo excluida cuenta como vacía (su R9)._
- **R17**: WHEN termina una corrida THE SYSTEM SHALL imprimir una línea por tabla con filas en el origen, filas en PostgreSQL, filas insertadas, actualizadas y borradas, si se recargó completa y si la huella cuadra; y con `--reporte <ruta>` THE SYSTEM SHALL escribir en un archivo JSON ese resumen más las correcciones y los problemas.
  - _Modificado por `migracion-esquema-produccion` (aprobada el 2026-12-14): el reporte suma `observaciones` y los avisos `tabla_excluida` y `unica_de_expresion`._
- **R18**: IF el número de filas o la huella de alguna tabla no cuadra (en modo incremental, después de R21) THEN THE SYSTEM SHALL revertir la transacción, de modo que PostgreSQL queda exactamente como antes de la corrida, y terminar con código 3 nombrando cada tabla que no cuadró.

### Modos

- **R19**: WHEN corre en modo completo THE SYSTEM SHALL dejar cada tabla del catálogo con exactamente las filas del snapshot del origen (las que estaban en PostgreSQL y ya no están en el origen desaparecen) y confirmarlo todo en una sola transacción.
  - _Modificado por `migracion-esquema-produccion` (aprobada el 2026-12-14): una tabla del catálogo excluida cuenta como vacía (su R9)._
- **R20**: WHEN corre en modo incremental THE SYSTEM SHALL:
  - en las tablas que tienen `updated_at` en el origen y que el PHP no borra físicamente, insertar o actualizar solo las filas con `updated_at` igual o posterior a la marca menos 10 minutos (todas, si no hay una corrida correcta previa);
  - recargar completas las demás tablas del catálogo (las 7 con borrado físico de `docs/stack.md` §6.2 y las que no tienen `updated_at`; lista en [[design]]), de modo que una fila borrada en MariaDB desaparece de PostgreSQL en esa corrida;
  - no reescribir las filas que no cambiaron.
  - _Modificado por `migracion-esquema-produccion` (aprobada el 2026-12-14): una tabla del catálogo excluida cuenta como vacía (su R9)._
- **R21**: WHILE corre en modo incremental, IF una tabla que se actualiza por `updated_at` no cuadra en R16 (por ejemplo, una fila que cambió sin que cambiara su `updated_at`, o una fila borrada) THEN THE SYSTEM SHALL recargarla completa en la misma transacción, volver a verificarla y anotar en el reporte que se recargó y por qué.
- **R22**: WHEN termina una corrida THE SYSTEM SHALL registrar en la tabla `importador_corridas` el modo, el inicio, el fin, el código de salida, la marca de la corrida (la hora de MariaDB al abrir su snapshot) y el resumen por tabla. El registro de una corrida correcta se confirma junto con los datos; el de una corrida fallida se guarda después de revertir, si PostgreSQL responde, y su marca no cuenta para R20.

### Idempotencia y concurrencia

- **R23**: WHEN se corre el importador dos veces seguidas sin cambios en el origen, con cualquier combinación de modos, THE SYSTEM SHALL dejar PostgreSQL con las mismas filas, valores y huellas tras la segunda corrida que tras la primera; una segunda corrida incremental reporta 0 filas insertadas, actualizadas y borradas en todas las tablas.
- **R24**: IF ya hay otra corrida en curso contra la misma base PostgreSQL THEN THE SYSTEM SHALL terminar de inmediato con código 4, sin cambios y con un mensaje que lo diga.

### Volumen para la línea base

- **R25**: WHEN se ejecuta `scripts/volumen-sintetico` sobre la MariaDB de desarrollo con sus parámetros (días, viajes por día, viajes del día pico, tramos por viaje, clientes, unidades por cliente, usuarios, fecha ancla) THE SYSTEM SHALL:
  - dejar exactamente las filas que piden los parámetros en `clientes`, `unidades`, `usuarios`, `usuario_clientes`, `viajes`, `viaje_tramos`, `despachos`, `seguimiento_despacho` y `viaje_incidencias`;
  - no dejar FK huérfanas, y unir cada tramo con su despacho por las columnas que usa `obtener_viajes.php`;
  - dejar el mismo `CHECKSUM TABLE` en esas tablas si se ejecuta dos veces con los mismos parámetros sobre la misma base inicial;
  - y `tracker-api importar completo` sobre ese volumen termina con código 0.

## Entregables sin requisito EARS (los revisa el reviewer)

- **Línea base del PHP** (`docs/stack.md` §6.3, nota 2), medida con `scripts/linea-base-php` contra Bitácora y Planificador levantados con `compose.linea-base.yml` sobre `legacy-db` con el volumen de R25. Se reporta:
  - latencia p50 y p95 de 200 peticiones autenticadas y secuenciales a `src/despachos/obtener_viajes.php` (el día con más viajes) y a `src/api/viajes.php?action=obtener` del Planificador (el detalle de viaje; el `api/viajes.php` de Bitácora no tiene detalle), con `curl -w %{time_total}`;
  - memoria de cada contenedor PHP con `docker stats --no-stream` tras 5 minutos sin tráfico.
  - Queda en §6.3 con la fecha, los parámetros del volumen y el método. Si alguna respuesta no es 200, no se publican números.
- **Duración y memoria máxima del importador** con ese volumen (`completo`, e `incremental` sin cambios), anotadas en la misma nota, para que `migracion-convivencia-lectura` decida cada cuánto correrlo.
- **`db/dev/volumen/conteos-produccion.sql`**: solo `SELECT` de agregados (filas por tabla, viajes del día con más viajes, tramos por viaje promedio y máximo, primera y última fecha de viaje). No devuelve ningún valor de texto de las filas. Lo corre el humano en producción con una cuenta de solo lectura, y sus números son los parámetros de R25.
- Variables nuevas en `docs/conventions.md` y `.env.example`; la fila del importador en `docs/security.md`; `db/migrations/README.md` con `0002_importador.sql`; comandos en `AGENTS.md` §9.4; `docs/stack.md` §5 (el driver mysql de SQLx pasa a dependencia normal).

## Fuera de alcance

- El job periódico, el despliegue en Dokploy, la cuenta de solo lectura en Hostinger, TLS hacia Hostinger, el proxy y la hora del último refresco en la interfaz (`migracion-convivencia-lectura`).
- Leer `importador_corridas` desde la API.
- Corregir datos en MariaDB: el importador solo los reporta y nunca escribe en el origen.
- Restricciones nuevas que dependen del volcado de producción (lista «Pendiente del volcado» de `db/migrations/README.md`), salvo lo que decidas en la pregunta 3.
- Roles nuevos, `password_hash_v2` y RLS (`migracion-auth-roles`).
- La importación final y el script de reversa del corte (`migracion-corte`).
- Medir la app nueva (columna «Al terminar» de `docs/stack.md` §6.3).
- Importar las tablas `migracion_backup_*`.

## Preguntas para el humano

1. **¿De dónde sale el volumen de la línea base?**
   - (a) Sintético (R25) con los números de `conteos-produccion.sql`.
   - (b) Un volcado de datos de producción, cargado solo en tu máquina y nunca en el repo.
   - **Recomiendo (a):** no salen datos personales de producción. Mientras no pases los números, uso el supuesto de `docs/stack.md` §1 **(supuesto)**: 730 días, 100 viajes por día, 250 el día pico, 3 tramos por viaje, 40 clientes, 25 unidades por cliente y 60 usuarios.
2. **¿Aceptas la política de datos de R12–R14?** Corrige solo los cuatro casos (a)–(d) de R14, con reporte, y rechaza la corrida en todo lo demás.
   - La alternativa es omitir (y reportar) las filas huérfanas de FK `CASCADE` en vez de rechazar la corrida.
   - **Recomiendo la política tal cual:** una huérfana así indica datos corruptos que conviene ver antes del corte, y omitirla hace que los conteos dejen de cuadrar.
3. **Si el volcado de estructura de producción llega antes de implementar, ¿incluyo aquí la migración que alinea PostgreSQL con producción?**
   - **Recomiendo sí, pero solo con lo que impediría importar** (tablas, columnas y longitudes que harían fallar R5 o R12).
   - Las restricciones nuevas (`UNIQUE` y FK de la lista «Pendiente del volcado») las decidiríamos contigo después, con el reporte del primer import real.
4. **¿Quieres correr tú `tracker-api importar completo` contra producción antes de `migracion-convivencia-lectura`?** Sería con una cuenta de solo lectura y hacia un PostgreSQL local, para ver el reporte con los problemas reales.
   - **Recomiendo sí.** El reporte no trae datos personales (R15) y puede ir a `progress/`. Las credenciales nunca pasan por el agente.

**Respuestas del humano (2026-12-13), con la recomendación de cada una:**

1. Volumen sintético (R25) con los números de `conteos-produccion.sql`; mientras no lleguen, el supuesto de `docs/stack.md` §1.
2. Política de R12–R14 tal cual: se corrigen solo (a)–(d) y todo lo demás rechaza la corrida.
3. Si el volcado de estructura llega antes de implementar, se incluye solo lo que impediría importar (R5, R12); las restricciones nuevas se deciden después.
4. Sí: el humano correrá `importar completo` contra producción con cuenta de solo lectura hacia un PostgreSQL local, antes de `migracion-convivencia-lectura`.

_Nota del leader (2026-12-14): la respuesta 2 del humano del 2026-12-13 la reemplaza la respuesta a la pregunta 2 de `migracion-esquema-produccion`._

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-13) ← aprobado por el humano en el chat de Claude Code («Aprobada con las 4»); la casilla la marcó el leader a su pedido

Al aprobar: marca la casilla con la fecha y cambia `status: draft` por `status: approved` en el frontmatter.

## Enmienda del 2026-12-16 (la implementa migracion-convivencia-lectura)

Esta feature está `done` y no se reescribe: lo que sigue cambia su comportamiento cuando se implemente [[../migracion-convivencia-lectura/requirements|migracion-convivencia-lectura]], que lo prueba con sus propios requisitos. Los R de aquí conservan su texto y sus pruebas, salvo donde se dice.

- **R20 (tablas que se recargan completas):** `despachos` y `unidades` pasan a la ventana por `updated_at`; las tablas con borrado físico quedan en 5 (`migration_map`, `usuario_tabs`, `viaje_incidencias`, `seguimiento_incidencias` e `informes_guardados`). Un borrado en esas dos tablas lo resuelve R21 en la misma corrida. Decisión del humano del 2026-12-16 (N60 de `progress/preguntas-negocio.md`). Lo cubre R19 de la 11; las pruebas que cuentan `CON_BORRADO_FISICO` se ajustan a 5.
- **Bloqueo de fase y códigos de salida (R1, R24 y la tabla de códigos):** `tracker-api importar` (los dos modos), antes de conectarse a MariaDB o de escribir en PostgreSQL, toma el lado compartido del bloqueo de fase de la 11 en una conexión propia y lo sostiene hasta terminar, y lee la capacidad de escritura nativa. Sale con **5** si está encendida (código nuevo), con **4** también si hay un cambio de fase en curso, y con **1** también si la fase es desconocida; en los tres casos sin tocar nada ni registrar corrida. Lo cubre R13 de la 11.
- **TLS hacia el origen (R2):** si `LEGACY_DATABASE_URL` apunta a un host que no es `127.0.0.1`, `[::1]` ni `localhost`, debe traer `ssl-mode` `required`, `verify_ca` o `verify_identity`; si no, código 1 antes de conectarse. En producción se usa `verify_identity` (decisión N61). Lo cubre R14 de la 11.
- **Uso periódico:** el refresco de la 11 (`tracker-api refrescar`) corre el modo incremental cada 5 minutos y, ante un código 2, un completo en el mismo ciclo (el falso positivo conocido de R13). Lo cubre R16 de la 11; no cambia ningún R de aquí.
