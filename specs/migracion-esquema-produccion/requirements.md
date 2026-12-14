---
feature: "migracion-esquema-produccion"
status: approved  # draft | approved
tags: [harness, spec]
---

# Requisitos — [[migracion-esquema-produccion]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]].
> Contexto: [[../../progress/explore_dump-bitacora-dev|el análisis del volcado]]
> (sus secciones se citan como «el análisis, A», «B»…, y su «Prueba real»),
> `docs/stack.md` §6 (fila 3b), `db/migrations/README.md` («Pendiente del
> volcado») y [[../migracion-importador/requirements|migracion-importador]], cuyos
> R5, R6, R13, R14, R16, R17, R19 y R20 cambia esta feature (ver [[design]],
> «Cambios a specs aprobadas»).

Esta feature no tiene interfaz de usuario. Cambia el esquema de PostgreSQL, el
importador y el entorno de desarrollo.

## Términos

- **Producción:** la base MariaDB 12.3.4 `u558294948_bitacora_dev` de Hostinger, la que usan hoy las dos apps PHP (confirmado por el humano el 2026-12-14).
- **Volcado:** el volcado de phpMyAdmin de producción del 2026-12-14, con estructura y datos reales. El humano lo guarda fuera del repo y nunca entra en él.
- **Estructura de producción:** `db/dev/produccion/estructura.sql`. Es lo único del volcado que se versiona: tablas, columnas, claves, índices y FK, sin filas (R1, R2).
- **Origen de desarrollo:** una MariaDB armada con `legacy/bitacora/docker/db/01_schema.sql`, la reconstrucción hecha a partir del PHP, con o sin `02_seed.sql` y `api/tests/fixtures/importador/planificador.sql`. Así son `legacy-db`, las bases de las pruebas de `migracion-importador` y el volumen sintético.
- **Catálogo, corrida, huella, marca y reporte:** como en [[../migracion-importador/requirements|migracion-importador]].
- **Exclusión:** una tabla del origen que el importador no lee, por una decisión que tiene su motivo (R9).
- **Omisión:** una fila del origen que el importador no copia, porque MariaDB la habría borrado (R10).
- **Observación:** un valor que se importa tal cual, pero que conviene que alguien revise (R12). No cambia el código de salida.

Los códigos de salida siguen siendo los de `migracion-importador` (0 a 4).
Cambian dos casos del código 2: una huérfana de una FK `CASCADE` ya no lo da
(R10), y un choque en una única parcial sí (R11).

## Requisitos funcionales

### La estructura de producción en el repo

- **R1**: WHEN se ejecuta `bash scripts/estructura-produccion <volcado> [--salida <ruta>]` (por omisión, la salida es `db/dev/produccion/estructura.sql`) THE SYSTEM SHALL escribir en la salida solo las sentencias `CREATE TABLE` y `ALTER TABLE` del volcado (columnas, claves primarias y únicas, índices, `AUTO_INCREMENT` de columna y FK), precedidas por un comentario con la fecha de generación y la versión del servidor de origen. La salida no lleva:
  - sentencias `INSERT` ni ninguna otra con filas;
  - rutinas, disparadores, eventos, vistas ni `DEFINER`;
  - el contador `AUTO_INCREMENT=<n>` de cada tabla;
  - los comentarios ni las sentencias `SET` del volcado (servidor, base y fecha).

  La salida estándar y la de error solo llevan conteos de tablas y de sentencias, ningún valor de fila. IF el volcado no existe, no tiene ningún `CREATE TABLE` o la salida no pasaría las comprobaciones de texto de R2 THEN THE SYSTEM SHALL terminar con un código distinto de 0, sin crear ni modificar la salida.
- **R2**: THE SYSTEM SHALL versionar en `db/dev/produccion/estructura.sql` la estructura del volcado, generada con R1, de modo que una prueba compruebe que:
  - fuera de los comentarios, cada sentencia empieza con `CREATE TABLE` o `ALTER TABLE`;
  - ninguna lleva `DEFINER` ni `AUTO_INCREMENT=` seguido de un número;
  - el archivo se carga sin errores en una base vacía de `mariadb:12.3.4` y deja al menos una tabla, todas sin filas.
- **R3**: THE SYSTEM SHALL no tener, fuera de `legacy/`, ningún archivo versionado que tenga a la vez una marca de datos de un volcado de phpMyAdmin (`Volcado de datos para la tabla` o `Dumping data for table`) y una línea que empiece con `INSERT INTO`. Lo comprueba una prueba, que nombra cada archivo que incumple. La única excepción es el volcado sintético de la prueba de R1, con valores inventados. Además:
  - los fixtures de esta feature solo usan correos de `example.com` o `.local`;
  - gitleaks sigue sin hallazgos en el CI (`docs/security.md`, «Controles en el CI»).

### Migración `0003`: PostgreSQL con la forma de producción

- **R4**: WHEN se aplican las migraciones THE SYSTEM SHALL tener las 7 columnas que producción tiene y PostgreSQL no (el análisis, A.3–A.8), con sus restricciones. Las restricciones nuevas llevan el nombre que tienen en la estructura de producción:

  | Columna | Tipo en PostgreSQL | Restricción |
  |---|---|---|
  | `usuario_tabs.created_at` | `timestamptz NOT NULL DEFAULT now()` | — |
  | `despachos.created_by` | `bigint NULL` | FK → `usuarios`, `ON DELETE SET NULL` |
  | `despacho_origen_destino.cliente_id` | `bigint NULL` | FK → `clientes`, `ON DELETE RESTRICT` |
  | `despacho_origen_destino.despacho_id` | `bigint NULL` | FK → `despachos`, `ON DELETE SET NULL`; única |
  | `informes_guardados.created_at` | `timestamptz NOT NULL DEFAULT now()` | — |
  | `contactos.departamento` | `varchar(150) NULL` | — |
  | `migration_map.migrated_at` | `timestamptz NULL DEFAULT now()` | — |

  Además, `contactos.nombre` pasa a `NOT NULL`, como en producción.
- **R5**: WHEN se aplican las migraciones THE SYSTEM SHALL que ninguna columna de una tabla del catálogo sea más estrecha en PostgreSQL que en la estructura de producción:
  - **texto** (`VARCHAR`, `CHAR`, `TEXT` y variantes): una longitud máxima igual o mayor; `TEXT`, `MEDIUMTEXT` y `LONGTEXT` del origen pasan a `text`;
  - **enteros:** un rango que cubra el del origen;
  - una columna que cambia de ancho conserva su collation (`ci_ai` donde la tenía).

  Las excepciones están en una lista explícita de la prueba, cada una con su motivo. Hoy son estas:
  - los `TINYINT(1)` que en PostgreSQL son `boolean` (R14 b de `migracion-importador`);
  - las columnas JSON, que son `jsonb` (R9);
  - `numeros_emergencia_estado.numero`, que es `bigint` en el origen y `varchar(50)` en PostgreSQL, donde cabe cualquier `bigint`;
  - `usuarios.role`, que en PostgreSQL es un enum y se redefine en `migracion-auth-roles`.

  Con los datos de hoy, eso ensancha las columnas del análisis, B (entre ellas `seguimiento_incidencias.direccion`, que pasa a `text`, el caso que hoy da código 2) y `usuario_tabs.tab_index`, de `smallint` a `integer`.
- **R6**: WHERE una tabla del catálogo existe en la estructura de producción THE SYSTEM SHALL que cada columna que esa tabla tiene en PostgreSQL y no en producción admita NULL y no tenga `DEFAULT`. Así, al importar producción queda en NULL, y no con la hora de la importación ni con otro valor inventado. Hoy son 10 columnas (pregunta 4):
  - `seguimiento_incidencias.created_at`;
  - `despacho_origen_destino.created_at` y `lugar_carga`;
  - `contactos.telefono`, `correo`, `notas`, `activo` y `created_at`;
  - `migration_map.created_at` y `updated_at`.
- **R7**: WHEN se aplican las migraciones THE SYSTEM SHALL tener en cada tabla del catálogo las mismas claves únicas que en la estructura de producción, sobre las mismas columnas y con las columnas de texto en `ci_ai`. Con los datos de hoy eso añade (el análisis, D):
  - `uq_viaje_tramo (viaje_id, tramo_numero)`;
  - la única de `directorio_monitoreo (legacy_key)`, global como en producción, aunque la columna sigue admitiendo NULL;
  - la de `despacho_origen_destino (despacho_id)` (R4);
  - la de `migration_map` sobre `(source_system, source_entity, source_key, target_table)`, en lugar de la actual de 3 columnas, que es más estricta que la del origen.

  Las diferencias permitidas están en una lista explícita de la prueba, cada una con su motivo:
  - el nombre de operador `(cliente_id, nombre)` es único solo entre los activos (índice único parcial `WHERE activo`), y no entre todos como en producción (pregunta 3);
  - de las dos únicas idénticas de `tramos_catalogo (cliente_id, firma_ruta)` queda una.

  Fuera de esa lista, PostgreSQL no tiene en esas tablas otra única que producción no tenga.
- **R8**: WHEN se aplican las migraciones THE SYSTEM SHALL tener cada FK que la estructura de producción tiene entre dos tablas del catálogo, con las mismas columnas, la misma tabla referida y el mismo `ON DELETE`. En MariaDB, una FK sin cláusula es `RESTRICT`.
  - Las FK de PostgreSQL que producción no tiene están en una lista explícita de la prueba, cada una con su motivo. Hoy son `fk_unidades_operador`, la de `directorio_monitoreo.cliente_id` y las de `import_plantillas_excel`, `import_lotes` e `import_lote_errores`. Según el análisis, D, ninguna tiene huérfanas.
  - Con los datos de hoy, eso añade `fk_viajes_created_by` (`SET NULL`), `fk_seguimiento_cliente`, `fk_informes_cliente`, `fk_informes_created_by_usuario`, `fk_contactos_cliente` y las de R4.
  - Además, `unidades.cliente_id` pasa de `CASCADE` a `RESTRICT`.

### Importador

- **R9**: WHEN el origen tiene una tabla de la lista de exclusiones THE SYSTEM SHALL no leer sus filas ni avisarla como desconocida. En el reporte la lista como aviso `tabla_excluida`, con su motivo, y ese aviso no bloquea. La lista vive en el código y cada entrada lleva su motivo:

  | Tabla del origen | Motivo |
  |---|---|
  | `migracion_backup_*` | Respaldos de una consolidación puntual; ningún PHP los usa (como hoy) |
  | `backup_cierre_caida_*` | Respaldo del cierre a mano del 2026-09-30. Sus 32 filas siguen en `viajes` y `viaje_tramos`, y ningún PHP lo usa |
  | `contacto_correos`, `contacto_telefonos` | Vacías. Solo las usaba un PHP borrado en `legacy/bitacora` 449ab73 |
  | `import_lote_errores` | Pregunta 1. Ningún PHP la lee, tiene el 95 % de las filas y la corrida incremental la relee entera |

  WHERE la tabla excluida está en el catálogo (`import_lote_errores`) THE SYSTEM SHALL dejarla vacía en PostgreSQL en los dos modos, y la verificación (R16) la cuenta como vacía en el origen. IF el origen tiene una tabla que no está ni en el catálogo ni en la lista THEN THE SYSTEM SHALL terminar con código 2, como dice hoy R5 de `migracion-importador`.
- **R10**: IF una fila del origen es huérfana en una FK que en PostgreSQL es `ON DELETE CASCADE` THEN THE SYSTEM SHALL tratarla como la habría tratado MariaDB al borrar el padre con la FK activa (pregunta 2), y terminar la corrida normalmente:
  - esa fila no se copia, ni las que dependen de ella por una FK `CASCADE`, a cualquier profundidad (regla `huerfana_omitida`);
  - una fila que apunta a una fila omitida por una FK `SET NULL` llega con esa columna en NULL (regla `huerfana_a_nulo`);
  - el conteo y la huella del origen (R16) no cuentan las filas omitidas, y al terminar la corrida, completa o incremental, ninguna de ellas está en PostgreSQL;
  - el reporte lista cada caso con la tabla, la FK, la clave primaria y la regla, sin valores (R15).

  IF otra fila apunta a una fila omitida por una FK `RESTRICT` o `NO ACTION` THEN THE SYSTEM SHALL terminar con código 2 y listarla como problema `depende_de_omitida`, porque MariaDB no habría dejado borrar al padre. Una huérfana de una FK `RESTRICT` o `NO ACTION` sigue dando código 2 (R13).
- **R11**: IF dos o más filas que cumplen el predicado de una clave única parcial de PostgreSQL chocan en ella, con la collation de sus columnas, THEN THE SYSTEM SHALL terminar con código 2 sin cambios y listar la restricción y las claves primarias de esas filas, como en R13. En modo incremental también cuentan los choques con las filas que ya están en PostgreSQL. Las filas que no cumplen el predicado no chocan entre sí. IF una tabla del catálogo tiene en PostgreSQL una clave única sobre expresiones THEN THE SYSTEM SHALL dar un aviso de esquema `unica_de_expresion`, con el nombre del índice, que bloquea antes de leer filas (código 2).
- **R12**: WHEN copia un valor de fecha u hora anterior al `2000-01-01` o posterior al 31 de diciembre del año siguiente al de la marca (hora `-06:00`) THE SYSTEM SHALL:
  - copiarlo sin cambios;
  - no cambiar por él el código de salida ni la huella;
  - listarlo en el reporte como observación `fecha_implausible`, con la tabla, la columna, la clave primaria y el límite que rebasa (`anterior_a_2000` o `posterior_a_<año>`), sin el valor (R15).

  No se lista el `1970-01-01` de `tramos_catalogo.ultima_vez_usada`, que el PHP usa como «nunca». En modo incremental, solo se observan las filas que copia la corrida.

### Pruebas contra producción y contra el origen de desarrollo

- **R13**: WHEN se carga la estructura de producción en una base de `mariadb:12.3.4` con el fixture de datos sintéticos, y se corre `importar completo` y después `importar incremental` dos veces, THE SYSTEM SHALL terminar las tres corridas con código 0, con:
  - el conteo y la huella de cada tabla cuadrando, y ningún aviso de esquema que bloquee;
  - las tablas excluidas sin leer, e `import_lote_errores` vacía en PostgreSQL;
  - las columnas de R6 en NULL en todas las filas;
  - 0 filas insertadas, actualizadas y borradas en la segunda incremental.

  El fixture tiene al menos una fila en cada tabla de la estructura, también en las excluidas, y un valor en cada una de las 7 columnas de R4. En cada columna que ensancha R5 lleva un valor con la longitud máxima que admite producción: en las que pasan a `text`, más de 255 caracteres.
- **R14**: WHEN se corre `importar completo` con la `0003` aplicada contra un origen de desarrollo (`01_schema.sql` con `02_seed.sql`, con y sin `planificador.sql`) THE SYSTEM SHALL terminar con código 0, sin avisos de esquema que bloqueen, y listar como avisos que no bloquean las columnas de PostgreSQL que ese origen no tiene: las de R6 de `migracion-importador` y las 7 de R4.

### Versión de MariaDB

- **R15**: WHEN se levantan las bases con `docker compose -f compose.dev.yml up -d --wait db legacy-db`, en local o en el CI, THE SYSTEM SHALL correr `legacy-db` con `mariadb:12.3.4`, la versión de producción: `SELECT VERSION()` empieza con `12.3.4`. Ningún archivo de Compose ni workflow del repo, fuera de `legacy/`, usa otra imagen de MariaDB.

## Entregables sin requisito EARS (los revisa el reviewer)

- **`db/migrations/README.md`:**
  - una sección `0003`;
  - «Pendiente del volcado» resuelto con la estructura de producción;
  - la nota «Si llega un volcado de estructura de producción, manda sobre esta tabla» apunta a `db/dev/produccion/estructura.sql`;
  - «Otras decisiones sobre 01_schema.sql» al día (`contactos` y las restricciones).
- **`docs/stack.md` §5:** la fila «Base origen» con `mariadb:12.3.4`.
- **`docs/security.md`:** la fila de `scripts/estructura-produccion` y de la estructura versionada. El volcado nunca entra al repo, solo su estructura (R1–R3).
- **`AGENTS.md` §9.4:** el comando `bash scripts/estructura-produccion <volcado>`, y el aviso de que cambiar la imagen de `legacy-db` pide `docker compose -f compose.dev.yml down -v`.
- **CI y compose:** el comentario de cabecera de `compose.dev.yml` y el nombre del paso del CI dicen 12.3.4.
- **Pruebas aprobadas cuya expectativa cambia:** cada una con su motivo en `progress/impl_migracion-esquema-produccion.md`. La lista de partida está en [[design]].
- **Corrida real contra el volcado, con permiso del humano**, como la «Prueba real» del análisis: con copias desechables y sin imprimir filas.
  - Se corre `importar completo` y dos `importar incremental` con la `0003` final.
  - Se espera código 0, la omisión del id 15 de `seguimiento_incidencias` en el reporte y las restricciones nuevas aceptadas.
  - A `progress/` van solo códigos, conteos, ids y tiempos.

## Fuera de alcance

- **Lo que no impide importar, de las secciones C y E del análisis.** Son `usuarios.role` como `varchar`, `tramos_catalogo.origen_tipo` como enum, los `DEFAULT ''` del PHP y los `NOT NULL` más estrictos que el origen. Se deciden en las features que escriben: `migracion-auth-roles`, `migracion-escritura-monitoreo` y `migracion-portal-cliente`.
- **Pasar `legacy-db` o el origen de las pruebas a la estructura de producción.** Los dos siguen con `01_schema.sql`, y `esquema_paridad` sigue comparando contra él.
- **Escribir en producción.** Ni la huérfana id 15 ni las 16 fechas implausibles se corrigen a mano, y el importador nunca escribe en el origen.
- **Las tablas de notificaciones**, que producción no tiene, y la fila `planificacion_baseline_viaje_id` (`migracion-notificaciones`).
- **Portar el PROCEDURE `migrar_informes_usuario()`.**
- **Importar `import_lote_errores` solo por inserciones** (por `id` creciente).
- **Medir otra vez la línea base del PHP o del importador** con MariaDB 12.3.4.
- **El job periódico**, y qué alerta ante omisiones u observaciones (`migracion-convivencia-lectura`).
- **El volcado original de `~/Descargas`.** Qué hacer con él lo decide el humano fuera de esta feature (pregunta 7 del análisis).
- **El fallo del PHP al crear un operador con el nombre de uno borrado**, porque `legacy/` no se edita.

## Preguntas para el humano

1. **¿Se excluye `import_lote_errores` del importador?** (R9)
   - Hoy se importa completa: 457 857 filas, el 95 % del total, y la corrida incremental la relee entera cada vez.
   - Ningún PHP la lee, y el 99,7 % de sus filas es de vistas previas.
   - **Recomiendo excluirla.** La tabla sigue en PostgreSQL, vacía, para `migracion-importar-informes`.
   - Las alternativas son importarla completa, como hoy, o solo las filas nuevas por `id`, que es código nuevo.
2. **¿Qué hace el importador con una huérfana de una FK `CASCADE`?** Hoy hay una: el id 15 de `seguimiento_incidencias`. (R10)
   - **Recomiendo (a): omitirla y reportarla.** También se omiten las filas que dependen de ella, como lo habría hecho la FK al borrar el padre, y la corrida termina con código 0. No toca producción, y el job periódico no se detiene por una fila que MariaDB ya debió borrar.
   - (b) Código 2, salvo para las huérfanas de una lista versionada de casos aceptados (tabla y clave primaria). Así, cada huérfana nueva detiene la sincronización hasta que alguien la añade a la lista con un commit.
   - Con cualquiera de las dos, una huérfana de una FK `RESTRICT` sigue dando código 2. Hoy no hay ninguna.
   - Esta decisión cambia tu respuesta 2 del 2026-12-13 a `migracion-importador`.
3. **¿El nombre de operador es único solo entre los activos, o entre todos?** (R7)
   - **Recomiendo solo entre los activos** (`WHERE activo`, con `ci_ai`). Es lo que valida el PHP, nunca rechaza algo que producción acepta y deja reutilizar el nombre de un operador borrado. R11 hace que el importador revise esa única.
   - Entre todos iguala a producción, donde hoy falla por clave duplicada crear un operador con el nombre de uno borrado.
4. **¿Las 9 columnas que solo tiene `01_schema.sql` se quitan de PostgreSQL, o quedan NULL sin `DEFAULT`?** Son `contactos.telefono`, `correo`, `notas`, `activo` y `created_at`; `migration_map.created_at` y `updated_at`; `seguimiento_incidencias.created_at` y `despacho_origen_destino.created_at`. (R6, R14)
   - **Recomiendo dejarlas NULL sin `DEFAULT`** hasta `migracion-limpieza`. Al importar producción quedan en NULL, sin valores inventados. Y todo origen armado con `01_schema.sql` sigue importando con código 0: `legacy-db`, las pruebas del importador, el volumen y el esquema que lee `migracion-inventario-legacy`.
   - Quitarlas deja la forma exacta de producción, pero esos orígenes sí las tienen, así que el importador terminaría con código 2 (R5). Habría que añadir encima de `01_schema.sql`, en `legacy-db`, en las pruebas y en el volumen, una capa que imite producción en esas 4 tablas. R6 y R14 cambiarían en ese sentido.
   - `despacho_origen_destino.lugar_carga` se queda en los dos casos: viene de una migración del repo que producción todavía no aplicó, y ya es NULL sin `DEFAULT`.

**Respuestas del humano (2026-12-14):**

1. `import_lote_errores`: **se excluye** (queda vacía en PostgreSQL).
2. Huérfanas de una FK `CASCADE`: **se omiten con sus dependientes y se reportan**, como lo habría hecho MariaDB; la corrida termina con código 0. Las de una FK `RESTRICT` siguen dando código 2.
3. Nombre de operador: **único solo entre los activos** (`WHERE activo`).
4. Las 9 columnas que solo tiene `01_schema.sql` **quedan en PostgreSQL, NULL y sin `DEFAULT`**, hasta `migracion-limpieza` (aprobado junto con la spec).

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-14) ← aprobado por el humano en el chat de Claude Code; la casilla la marcó el leader a su pedido

Al aprobar: marca la casilla con la fecha y cambia `status: draft` por `status: approved` en el frontmatter.
