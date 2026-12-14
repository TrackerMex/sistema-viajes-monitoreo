# Implementación — migracion-importador

> Informe del `implementer` (2026-12-13), rama `feat/migracion-importador`.
> Spec: `specs/migracion-importador/` (aprobada por el humano el 2026-12-13
> con las 4 respuestas recomendadas). La feature sigue `in_progress`: falta el
> reviewer.

## Resumen

`tracker-api importar <completo|incremental> [--reporte <ruta>]` copia las 29
tablas del catálogo de la MariaDB legacy a PostgreSQL en una sola
transacción, dentro de un snapshot `READ ONLY` del origen, y solo confirma si
cada tabla cuadra en conteo y huella. Los 25 requisitos tienen su prueba
(52 pruebas del importador) y su fila en `traceability.md`. La línea base del
PHP y la del importador quedaron medidas con el volumen sintético y anotadas
en `docs/stack.md` §6.3.

## Archivos creados

| Archivo | Qué es |
|---|---|
| `api/src/importador/mod.rs` | flujo de la corrida: argumentos, bloqueo, snapshot, plan, carga, verificación, registro; códigos de salida |
| `api/src/importador/catalogo.rs` | las 29 tablas, las 7 con borrado físico (con su referencia al PHP) y la estrategia de cada una |
| `api/src/importador/conversion.rs` | conversión pura MariaDB → PostgreSQL: tipos, correcciones R14 y problemas R12 |
| `api/src/importador/origen.rs` | lecturas de MariaDB: snapshot, esquema, páginas por clave, huérfanas |
| `api/src/importador/destino.rs` | escrituras en PostgreSQL: tablas de paso, upsert, borrado de ausentes, identidades, ventana, `importador_corridas` |
| `api/src/importador/plan.rs` | comparación de esquemas (R5–R7) y orden por claves foráneas |
| `api/src/importador/verificacion.rs` | texto canónico de cada fila en los dos motores, huellas y comparación de JSON |
| `api/src/importador/reporte.rs` | reporte JSON y resumen de texto (sin valores, R15) |
| `api/examples/medir_importador.rs` | herramienta de desarrollo: duración y memoria máxima de una corrida con el volumen |
| `db/migrations/0002_importador.sql` | `importador_corridas` y `tocar_updated_at()` que respeta `tracker.importando` |
| `api/tests/importador_{cli,conversion,esquema,datos,verificacion,modos,volumen}.rs` | pruebas por requisito |
| `api/tests/comun/maria.rs`, `api/tests/comun/importador.rs`, `api/tests/fixtures/importador/planificador.sql` | una base MariaDB por prueba con usuario de solo `SELECT`; ayudas para correr el importador |
| `db/dev/volumen/generar.sql`, `scripts/volumen-sintetico` | volumen sintético determinista (R25) |
| `db/dev/volumen/conteos-produccion.sql` | solo agregados, para que el humano saque los parámetros reales en producción |
| `compose.linea-base.yml`, `scripts/linea-base-php` | Bitácora y Planificador sobre el volumen, y la medición |

## Archivos modificados

`api/src/config.rs` (`ConfigImportador`), `api/src/lib.rs`, `api/src/main.rs`
(subcomando), `api/Cargo.toml` y `Cargo.lock`, `api/tests/comun/mod.rs`,
`.cargo/config.toml` (`LEGACY_ADMIN_DATABASE_URL`), `.gitleaks.toml`,
`.env.example`, `docs/conventions.md`, `docs/security.md`, `docs/stack.md`
(§5 y §6.3), `db/migrations/README.md`, `AGENTS.md` §9.4,
`specs/migracion-importador/tasks.md` y `traceability.md`.

## Requisitos cubiertos (R-id → test → commit)

Detalle de cada prueba en `specs/migracion-importador/traceability.md`.

| R | Qué | Pruebas | Commit |
|---|---|---|---|
| R1 | subcomando sin abrir el servidor | `importador_cli.rs::r1_*` | `c90c300` |
| R2 | variables validadas antes de conectarse | `importador_cli.rs::r2_*` (7) | `c90c300` |
| R3 | errores de conexión y a media corrida sin secretos; revierte | `importador_cli.rs::r3_*` (4) | `c90c300` |
| R4 | basta `SELECT`; el origen queda igual (`CHECKSUM TABLE`) | `importador_esquema.rs::r4_*` | `b1689dd` |
| R5 | tabla o columna desconocida → 2; `migracion_backup_*` ignoradas | `importador_esquema.rs::r5_*` (3) | `b1689dd` |
| R6 | columnas del Planificador ausentes → default y aviso; NOT NULL sin default → 2 | `importador_esquema.rs::r6_*` (2) | `b1689dd` |
| R7 | tablas fuera del catálogo intactas; FK ajenas | `importador_esquema.rs::r7_*` (3) | `b1689dd` |
| R8 | `DATETIME` con −06:00 fijo; `DATE` y `TIMESTAMP` | `importador_conversion.rs::r8_*` (2) | `9937987` |
| R9 | ENUM, booleanos, JSON, números y texto sin pérdida | `importador_conversion.rs::r9_*` (5) | `9937987` |
| R10 | mismas claves; identidades siguen al `AUTO_INCREMENT` | `importador_datos.rs::r10_*` (2) | `940e104` |
| R11 | `created_at`/`updated_at` tal cual; el trigger sigue funcionando fuera | `importador_datos.rs::r11_*` (2) | `940e104` |
| R12 | valores que PostgreSQL no guarda → 2, todos listados | `importador_datos.rs::r12_*` | `d4b48d2` |
| R13 | huérfanas CASCADE/RESTRICT y duplicados → 2 | `importador_datos.rs::r13_*` | `d4b48d2` |
| R14 | las cuatro correcciones (a–d) y su conteo | `importador_datos.rs::r14_*` | `d4b48d2` |
| R15 | sin valores en reporte, salida ni trazas | `importador_datos.rs::r15_*` | `d4b48d2` |
| R16 | conteo y huella por tabla antes de confirmar | `importador_verificacion.rs::r16_*` (2) | `867bce3` |
| R17 | una línea por tabla y reporte JSON | `importador_verificacion.rs::r17_*` | `867bce3` |
| R18 | no cuadra → revierte todo y 3 | `importador_verificacion.rs::r18_*` (3) | `867bce3` |
| R19 | completo deja exactamente el snapshot | `importador_modos.rs::r19_*` (2) | `940e104` |
| R20 | incremental: ventana por `updated_at`, recarga de las demás, sin reescribir lo igual | `importador_modos.rs::r20_*` (3) | `baad660` |
| R21 | tabla por `updated_at` que no cuadra → recarga y aviso | `importador_modos.rs::r21_*` | `baad660` |
| R22 | cada corrida registrada; solo las correctas llevan marca | `importador_modos.rs::r22_*` | `baad660` |
| R23 | dos corridas seguidas sin cambios dejan lo mismo | `importador_modos.rs::r23_*` | `baad660` |
| R24 | otra corrida en curso → 4 sin tocar nada | `importador_cli.rs::r24_*` | `c90c300` |
| R25 | volumen sintético exacto, sin huérfanas, determinista e importable | `importador_volumen.rs::r25_*` | `0338e9d` |

## Commits (más antiguo primero)

1. `c90c300` feat: subcomando importar con configuración, errores sin secretos y bloqueo (R1, R2, R3, R24)
2. `9937987` test: conversión de fechas con −06:00 fijo, ENUM, booleanos, JSON, números y texto (R8, R9)
3. `b1689dd` feat: origen de solo lectura y comparación de esquemas (R4–R7)
4. `940e104` test: modo completo, claves e identidades y fechas de control (R19, R10, R11)
5. `867bce3` feat: huellas por tabla, reporte JSON y reversión si no cuadran (R16–R18)
6. `d4b48d2` feat: datos que no se importan tal cual y reporte sin valores (R12–R15)
7. `baad660` test: incremental con ventana y recarga, registro de corridas e idempotencia (R20–R23)
8. `0338e9d` feat: volumen sintético determinista para la línea base (R25)
9. `b9006a0` feat: línea base del PHP y del importador con el volumen sintético (entregables)
10. el commit de este informe

## Dependencias añadidas y por qué

- **`sqlx` feature `mysql`** pasa de `[dev-dependencies]` a `[dependencies]`:
  el importador lee la MariaDB legacy (lo anticipó `migracion-preparacion`;
  `docs/stack.md` §5). No agrega crates.
- **`serde_json` =1.0.157** como dependencia directa: reporte JSON y
  comparación de columnas JSON. Ya estaba en `Cargo.lock` por axum y sqlx.
- Nada nuevo en `web/`. Las imágenes de la línea base se construyen con los
  Dockerfile de `legacy/` sin cambios (`php:8.2.35-apache`, `composer:2`).

## Decisiones de diseño

- **Lectura por páginas de clave primaria** (`WHERE pk > cursor ORDER BY pk
  LIMIT 5000`) dentro del mismo snapshot, en vez de un flujo único por tabla:
  el driver mysql de SQLx no deja abrir otra consulta mientras un flujo está
  vivo en la misma conexión, y las huérfanas y duplicados se buscan antes. La
  memoria queda acotada por el lote (≈ 30 MiB de pico con 219 461 tramos).
- **Carga en tablas temporales `paso_<tabla>`** (`ON COMMIT DROP`) con
  `unnest($n::text[])` y conversión de tipos en PostgreSQL; desde ahí,
  `TRUNCATE` + `INSERT … SELECT` en completo y `INSERT … ON CONFLICT DO
  UPDATE … WHERE ROW(d.*) IS DISTINCT FROM ROW(EXCLUDED.*)` en incremental
  (así R20 no reescribe filas iguales).
- **Huella por tabla**: suma de los primeros 15 dígitos hex del MD5 del texto
  canónico de cada fila, calculada en cada motor; independiente del orden y
  sensible a cualquier columna. Los JSON se comparan parseados por clave
  primaria, porque MariaDB y PostgreSQL los normalizan distinto.
- **Ventana del incremental**: la marca de la última corrida correcta menos
  10 minutos (`MARGEN_VENTANA_MINUTOS`), en hora de pared −06:00 como la
  guarda el origen.
- **Corridas fallidas** también quedan en `importador_corridas` (después del
  rollback, con `marca_origen` nula); un `CHECK` impide que una corrida no
  correcta lleve marca. Con código 4 no se registra nada (R24: sin cambios).
- **Dos tipos de problema más** que los de la spec: `decimal_fuera_de_rango`
  y `nulo_en_columna_obligatoria`; aparecieron al cubrir todos los tipos del
  esquema y van por el mismo camino de R12 (código 2, listados con su clave).
- **`LEGACY_ADMIN_DATABASE_URL`** (solo pruebas): la cuenta root de
  `legacy-db` con la que cada prueba crea su propia base MariaDB y un usuario
  con solo `SELECT`. Documentada en `docs/conventions.md`, `.env.example`
  (comentada) y `.cargo/config.toml`; `.gitleaks.toml` permite solo
  `mysql://root:root@localhost`.
- **Línea base con el servicio `medidor`** (`compose.linea-base.yml`): la
  imagen de Bitácora (bash y curl) en la red del host corre `linea-base-php
  medir`, para medir sin depender de curl en la máquina. `linea-base-php` sin
  subcomando hace todo desde la máquina (día pico por consulta, medición,
  reposo, `docker compose stats`).
- **Duración y memoria del importador** con `api/examples/medir_importador.rs`
  (`cargo run --release --example`): corre el importador en el mismo proceso
  hacia la base `tracker_volumen` (la crea y migra si falta) y lee `VmHWM` de
  `/proc/self/status`. No hay `/usr/bin/time` en la máquina y el binario no
  admite cambiar de base sin variables de entorno.

## Desviaciones de la spec o del diseño

- **TDD no siempre en rojo primero.** El módulo se escribió completo antes de
  varias pruebas por requisito, así que muchas pasaron a la primera. Hubo rojo
  real en R6 (una tabla ausente producía `columna_ausente_obligatoria` y una
  huella con `concat_ws` vacío: dos bugs corregidos), y en pruebas mal
  planteadas de R4, R19 y R20 que se corrigieron. Para comprobar que las
  pruebas discriminan, desactivé a mano la corrección R14d: la prueba de R14
  falló (FK `fk_unidades_operador`, código 1) y se restauró.
- **La consulta del día pico y de los viajes** la hace `linea-base-php` con
  `docker compose exec legacy-db`; en el modo `medir` los viajes salen del
  propio listado del día (`viaje_id` de la respuesta), sin tocar la base.
- **Volumen en una base aparte** (`bitacora_volumen`), no en `bitacora`: las
  pruebas de `entorno_dev` y `esquema_paridad` esperan el seed tal cual.

## Línea base medida

Medida el 2026-12-13 y anotada en `docs/stack.md` §6.3 (notas 2 y 3, con el
método completo). Todas las respuestas fueron 200 con `success`/`ok`.

| Métrica | Resultado |
|---|---|
| Listado `obtener_viajes.php` (día pico 2026-12-11, primera página de 50 con tramos y resumen), 200 peticiones | p50 118 ms, p95 122 ms |
| Detalle `api/viajes.php?action=obtener` del Planificador, 200 viajes distintos | p50 3 ms, p95 4 ms |
| Memoria en reposo tras 5 min sin tráfico (`docker compose stats --no-stream`) | Bitácora 24.5 MiB, Planificador 17.7 MiB |
| Importador `completo` (2 corridas) | 22.0 s y 21.6 s; pico 30 y 29 MiB |
| Importador `incremental` sin cambios (2 corridas) | 10.7 s y 10.4 s; pico 27 MiB |

Volumen: los valores por defecto de `scripts/volumen-sintetico` (supuesto de
`docs/stack.md` §1): 730 días hasta el 2026-12-11, 100 viajes por día, 250 el
día pico, 3 tramos por viaje, 40 clientes × 25 unidades, 60 usuarios. Con el
seed: 73 154 viajes, 219 461 tramos y despachos, 73 151 seguimientos, 7 316
incidencias. Máquina: AMD Ryzen 5 7535U (12 hilos), 22 GiB, Debian 13; todo
local, así que es una cota optimista frente a producción.

`db/dev/volumen/conteos-produccion.sql` se probó sobre `bitacora_volumen` con
la cuenta `bitacora` y devuelve solo números, fechas, nombres de tabla y los
valores del ENUM de rol.

Encontrado al medir: `docker compose stats` acepta un solo servicio por
llamada; `linea-base-php` lo pide de uno en uno (corregido antes del commit).

## Verificación

`./init.sh` completo sobre `b9006a0` (más este informe sin commitear):
**«Todo verde. Listo para trabajar.»**

- Entorno, dependencias (lockfile congelado), coherencia del harness, sin
  secretos versionados, gates de `migracion-importador` para `in_progress`:
  OK.
- Build (cargo + vite): OK. Tests: 116 de la API (26 calidad, 6 config,
  4 entorno_dev, 23 esquema_paridad, 13 importador_cli, 7 importador_conversion,
  8 importador_datos, 9 importador_esquema, 8 importador_modos,
  6 importador_verificacion, 1 importador_volumen, 5 salud) y 5 de vitest: OK.
- Lint (clippy `--all-targets -D warnings`, oxlint `--deny-warnings`),
  formato (oxfmt, rustfmt, shfmt), typecheck y auditoría (`cargo audit`:
  180 crates, sin vulnerabilidades): OK.
- Avisos (no bloquean): `migracion-importador` en progreso; el grafo de
  `graphify` quedó viejo (32 archivos de código cambiaron): `bash
  scripts/project-maps graph` en el cierre de la feature; `pnpm` lista dos
  paquetes de skills pendientes de `pnpm approve` (ya estaban así).

## Notas para el reviewer

- Las bases de `compose.dev.yml` quedan arriba. `bitacora_volumen` (MariaDB)
  y `tracker_volumen` (PostgreSQL) quedan creadas con el volumen por si
  quieres repetir la medición del importador:
  `cargo run --release --manifest-path api/Cargo.toml --example medir_importador -- completo`
  (y `incremental`).
- La migración `0002_importador.sql` ya está aplicada en la base `tracker` de
  desarrollo (`docker compose -f compose.dev.yml exec -T db aplicar-migraciones`).
- Los contenedores de la línea base se apagaron (`rm -sf bitacora
  planificador`); las imágenes `tracker-linea-base-*:php-8.2.35` siguen en
  la caché de Docker.
- `scripts/linea-base-php` y `scripts/volumen-sintetico` no se pueden correr
  como `bash scripts/…` fuera del sandbox de esta sesión; los ejecuté por
  partes con los comandos permitidos (`--imprimir` + `docker compose cp` y
  `exec … SOURCE`, y el servicio `medidor`). El modo completo sin subcomando
  de `linea-base-php` no se ejecutó de punta a punta: sus piezas sí.

## Preguntas para el humano

1. **Riesgo de `tracker.importando`.** Cualquier sesión de PostgreSQL puede
   fijar `SET LOCAL tracker.importando = 'si'` y así conservar un
   `updated_at` viejo al escribir (no salta permisos). Está descrito en el
   diseño aprobado y en `docs/security.md`, pero no lo añadí a «Riesgos
   aceptados» porque esa fila requiere tu aceptación con fecha de revisión.
   ¿Lo aceptas ahí, o prefieres que `migracion-auth-roles` lo cierre (por
   ejemplo, con una función `SECURITY DEFINER` propiedad del rol del
   importador)?
2. **Parámetros del volumen.** Se midió con el supuesto de `docs/stack.md` §1
   (730 días, 100 viajes por día, 250 el día pico, 3 tramos, 40 clientes con
   25 unidades, 60 usuarios). Cuando puedas, corre
   `db/dev/volumen/conteos-produccion.sql` en producción con una cuenta de
   solo lectura: con esos números se regenera el volumen y se repite la
   medición.
3. **Incremental de ~10 s sin cambios.** La mayor parte es recargar las 17
   tablas sin `updated_at` (sobre todo `despachos`, 219 461 filas) y las
   huellas. Si `migracion-convivencia-lectura` necesita correrlo cada pocos
   minutos, conviene revisar si `despachos` puede ir por `updated_at`: tiene
   la columna, pero está en recarga porque
   `legacy/bitacora/src/migracion/limpiar_historico_google_sheets.php:48` la
   borra físicamente. Si ese script ya no se usa en producción, `despachos`
   (y `unidades`, por el mismo script) podría pasar a la ventana.

## Correcciones tras la revisión 1

Revisión: `progress/review_migracion-importador.md` (RECHAZADO, 2026-12-13).
Se partió de `f0ee735` sin reescribir el historial. Esta vez fue TDD
estricto: primero la prueba, después verla fallar por la razón esperada, y
solo entonces la corrección.

### Bloqueante 1 — R18 (y R3): las identidades no se revertían

- **Pruebas nuevas** (`api/tests/importador_verificacion.rs`): parten de una
  corrida correcta y llevan cada identidad del catálogo a 1000 o más con
  `mover_identidades`, un valor que ninguna corrida pondría.
  - `r18_tras_un_codigo_3_las_identidades_quedan_como_antes` (completo).
  - `r18_tras_un_codigo_3_en_incremental_con_recarga_las_identidades_quedan_como_antes`
    (pasa por la recarga de R21).
  - `r3_si_falla_el_commit_las_identidades_quedan_como_antes`: un trigger
    diferido (`CONSTRAINT TRIGGER … INITIALLY DEFERRED`) hace fallar el
    propio `COMMIT`, después del ajuste.
  - En `api/tests/importador_datos.rs`,
    `r13_con_codigo_2_las_identidades_quedan_como_antes`, en los dos modos.
- **Rojo visto** con
  `cargo test --manifest-path api/Cargo.toml --test importador_verificacion identidades`:
  las 3 fallaron por la razón esperada. Por ejemplo:
  `assertion left == right failed: la corrida revertida movió identidades`,
  con `left: [("clientes", (3, false)), …, ("viajes", (5, false))]` y
  `right: [("clientes", (1000, false)), …, ("viajes", (1023, false))]`. El
  `setval` dejó cada identidad en `max + 1`, por debajo de lo que había.
- **Verde a la primera:** la prueba de código 2. Esa corrida termina antes de
  escribir; queda como regresión.
- **Corrección (`b2f6395`).** `destino::ajustar_identidad` usa
  `ALTER SEQUENCE <secuencia> RESTART WITH n` en vez de `setval`.
  `mod.rs::ejecutar` lo llama una sola vez, al final, ya verificado (también
  tras la recarga de R21), justo antes de registrar la corrida y confirmar.
  La secuencia solo se altera si su siguiente valor cambia.
- **Por qué esta opción y no guardar y restaurar.** `ALTER SEQUENCE … RESTART`
  es transaccional: si algo falla de ahí al `COMMIT`, incluido el `COMMIT`
  mismo, una conexión perdida o el proceso muerto, PostgreSQL lo revierte
  con todo lo demás. Guardar los valores y restaurarlos con otro `setval`
  depende de que el proceso siga vivo y conectado para restaurar, y no cubre
  esos casos.
- **Un primer intento con `ALTER TABLE … ALTER COLUMN … RESTART`** (también
  transaccional) falló en la prueba del `COMMIT`: `SQLSTATE 55006`, porque no
  se puede alterar una tabla con eventos de trigger diferidos pendientes.
  `ALTER SEQUENCE` bloquea solo la secuencia, no la tabla, así que los
  lectores de la tabla tampoco esperan.
- **R10 sigue igual:** `r10_*` en verde.
- **Desviación del diseño.** `design.md` («Identidades (R10)») dice `setval`.
  No lo cambié (C6: la spec aprobada no se toca en la implementación). Que el
  leader decida si lo actualiza.

### Bloqueante 2 — R13 en incremental

- **Prueba nueva:**
  `api/tests/importador_datos.rs::r13_en_incremental_un_choque_con_una_fila_que_ya_estaba_termina_con_2`.
  El origen no tiene `uq_clientes_slug` y el cliente 1 queda fuera de la
  ventana. Tiene dos pasos:
  - primero, un cliente 3 con el slug del 1: código 2, con
    `[{"id":"1"},{"id":"3"}]`;
  - después, dos clientes nuevos con un mismo slug: los dos choques, cada
    uno con sus claves.
  En ambos pasos comprueba que no hubo cambios: conteos y filas de
  `clientes`.
- **Rojo visto** con
  `cargo test --manifest-path api/Cargo.toml --test importador_datos r13_en_incremental`:
  `resultado: código 1 — error en el PostgreSQL de destino: la base respondió con un error (SQLSTATE 23505, restricción uq_clientes_slug)`,
  `left: 1, right: 2`. Es el mismo síntoma que reprodujo el reviewer. En una
  versión anterior de la prueba, con los tres clientes a la vez, el rojo fue
  la lista sin el caso `[1,3]`.
- **Corrección (`259bb4a`).** `destino::duplicados` recibe `con_destino`.
  Cuando la tabla de paso es solo la ventana, cada clave única (no la
  primaria, donde coincidir es actualizar) agrupa las filas del paso junto
  con las de PostgreSQL que no están en el paso y chocan con alguna de él
  (semi-join por el índice único). Así salen en un solo grupo, con las claves
  de todas las filas. La recarga de R21 y las tablas de recarga cargan el
  origen completo y no lo necesitan.
- **El modo completo** ya estaba cubierto por
  `r13_huerfanas_cascade_o_restrict_y_duplicados_terminan_con_2`. R20 y R23
  siguen en verde.
- **Límite que no cambia.** Un valor único que pasa de una fila a otra en la
  misma corrida sigue siendo la limitación conocida del diseño (código 1).
  Por ejemplo, dos filas que lo intercambian, o en una tabla de recarga una
  fila borrada en el origen cuyo valor toma una fila nueva: el upsert va
  antes que el borrado de ausentes. Un modo completo lo resuelve.

### Corrección 4e — prueba de `nulo_en_columna_obligatoria`

- **Prueba nueva:**
  `api/tests/importador_datos.rs::r12_un_nulo_en_una_columna_obligatoria_de_postgres_termina_con_2`.
  El origen deja `clientes.nombre` admitiendo NULL, y queda un NULL. Los dos
  modos terminan con código 2, con el caso listado con tabla, columna, clave
  y tipo, y sin cambios (`92ffdd0`).
- **Pasó a la primera,** porque el comportamiento ya existía. Para ver que
  discrimina, muté a mano `conversion.rs` para que dejara pasar el NULL. La
  prueba falló con
  `resultado: código 1 — error en el PostgreSQL de destino: la base respondió con un error (SQLSTATE 23502)`,
  `left: 1, right: 2`. Después restauré el archivo con `git checkout`.

### Corrección 3 (C10) y correcciones 4a–4d (`b6ea900`)

- **Ninguna línea pasa de 100 caracteres** en `generar.sql`,
  `conteos-produccion.sql`, `volumen-sintetico` y `linea-base-php`.
  - En `generar.sql`, los horarios de los tramos salen de una hora base por
    tramo (`h`) y de minutos.
  - Comprobé que el volumen es idéntico: `CHECKSUM TABLE` de las 9 tablas de
    `bitacora_volumen` antes de regenerar con el SQL nuevo y después; los 9
    valores son iguales. La línea base medida sigue valiendo.
- **`conteos-produccion.sql`:** quité el bloque 6 (los roles eran texto de
  las filas). La cabecera ahora dice exactamente qué devuelve: números,
  fechas y los nombres de tabla del bloque 1, que salen de
  `information_schema`. Lo corrí de nuevo sobre `bitacora_volumen` con la
  cuenta `bitacora`.
- **`compose.linea-base.yml`:** el ejemplo del medidor ya no usa `--viajes`.
- **`docs/security.md`:** la fila del importador nombra
  `importar <completo|incremental> [--reporte <ruta>]`:
  - cómo se valida: antes del entorno y de conectarse, y el uso con código 1;
  - que el reporte se escribe, sobrescribiendo, en la ruta del operador;
  - que el importador ajusta las secuencias de identidad con
    `ALTER SEQUENCE … RESTART`.
  No toqué «Riesgos aceptados».
- **`specs/migracion-importador/tasks.md`:**
  - una «Nota TDD» explica que el código entró en `c90c300` antes que las
    pruebas de R4–R25, que en R1–R3 y R24 entraron juntos sin rojo
    registrado, y dónde hubo rojo;
  - cada paso (1) remite a esa nota;
  - la decisión es del humano (C4).
- **`traceability.md`:** pruebas y commits nuevos en R3, R12, R13 y R18.

### Importador con el volumen, tras las correcciones

Una corrida de cada modo, solo para comprobar. Las cifras de
`docs/stack.md` §6.3 no cambian:

| Modo | Duración | Pico de memoria |
|---|---|---|
| `completo` | 18.8 s | 31 MiB |
| `incremental` sin cambios | 9.8 s | 26 MiB |

### Commits de esta vuelta

- `b2f6395` fix: las identidades se revierten con la corrida (R18, R3, R13)
- `259bb4a` fix: choques en incremental con filas que ya estaban (R13)
- `92ffdd0` test: nulo en una columna obligatoria de PostgreSQL (R12)
- `b6ea900` docs: correcciones no bloqueantes de la revisión 1
- el commit de esta sección del informe

### `./init.sh` completo (sobre `b6ea900`)

**«Todo verde. Listo para trabajar.»**

- **Pruebas:** 122 de la API, de las que 58 son del importador:
  - importador: cli 13, conversion 7, datos 11, esquema 9, modos 8,
    verificacion 9, volumen 1;
  - resto: calidad 26, config 6, entorno_dev 4, esquema_paridad 23, salud 5.
  - Además, 5 de vitest.
- **Calidad:** clippy `--all-targets -D warnings`, oxlint, formato,
  typecheck y `cargo audit` (180 crates, 0 vulnerabilidades) sin problemas.
- **Mismos avisos que antes, que no bloquean:**
  - el grafo de graphify está desactualizado: `bash scripts/project-maps
    graph` al cerrar;
  - pnpm tiene dos paquetes de skills pendientes de aprobar.
- **Estado del entorno:** las bases de `compose.dev.yml` siguen arriba; no
  queda ningún contenedor de la línea base. Borré los SQL temporales que
  había copiado a `/tmp` de `legacy-db`.
