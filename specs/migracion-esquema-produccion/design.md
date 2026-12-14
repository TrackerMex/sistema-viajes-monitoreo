---
feature: "migracion-esquema-produccion"
status: approved  # draft | approved
tags: [harness, spec]
---

# Diseño — [[migracion-esquema-produccion]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Todo lo de esta feature es `infrastructure` (esquema, importador, pruebas y
> herramientas de desarrollo): no toca `domain` ni `application`.

## Decisiones técnicas

### La estructura de producción (R1, R2, R3)

- **`scripts/estructura-produccion`** (bash, como `scripts/volumen-sintetico`):
  - Lee el volcado en flujo y escribe por **lista blanca**: copia el bloque de cada `CREATE TABLE` hasta el `;` que lo cierra, y cada sentencia `ALTER TABLE`.
  - Quita el `AUTO_INCREMENT=<n>` de las opciones de tabla y de los `ALTER TABLE … MODIFY … AUTO_INCREMENT, AUTO_INCREMENT=<n>` que escribe phpMyAdmin. El atributo `AUTO_INCREMENT` de la columna se queda.
  - Descarta todo lo demás sin mostrarlo: comentarios, `SET`, `START TRANSACTION`, `COMMIT`, `/*!… */`, `INSERT` y el bloque `DELIMITER $$ … DELIMITER ;` del PROCEDURE.
  - Antes de escribir, revisa su propia salida con las reglas de texto de R2. Si algo no pasa, termina con error y no escribe.
- **Por qué lista blanca:** una sentencia que nadie previó no entra.
- **Por qué basta trabajar por líneas:** phpMyAdmin y `mariadb-dump` escriben los saltos de línea de los valores como `\n`, así que una fila nunca empieza una línea. Aun así, R2 vuelve a revisar el resultado.
- **Por qué un script y no copiar a mano:** el volcado trae correos, nombres, teléfonos y hashes de contraseña, y con el script nadie tiene que abrirlo. Además se puede regenerar cuando cambie producción.
- **Quién lo corre:** el implementer, con permiso del humano, sobre la ruta que este le dé. El volcado no se copia ni se mueve.
- **Dónde queda:** en `db/dev/produccion/estructura.sql`, junto a las demás herramientas de desarrollo de la base. El encabezado dice cuándo se generó, con qué comando y de qué versión del servidor.
- **Pruebas** (`api/tests/produccion_volcado.rs`):
  - **R1:** corre el script sobre `api/tests/fixtures/produccion/volcado_sintetico.sql`, un volcado inventado con el formato de phpMyAdmin. Trae encabezado, `SET`, `CREATE TABLE`, `INSERT` de varias filas con un texto marcador, `ALTER TABLE … ADD PRIMARY KEY`, `MODIFY … AUTO_INCREMENT=…`, `ADD CONSTRAINT … FOREIGN KEY` y un PROCEDURE con `DEFINER` entre `DELIMITER`. La prueba revisa que el marcador no aparezca en la salida, en stdout ni en stderr, y prueba también los casos de error.
  - **R2:** lee `estructura.sql` con `include_str!`, parte las sentencias y aplica las reglas. Después la carga en una `BaseMaria` (`api/tests/comun/maria.rs`) y cuenta las filas.
  - **R3:** recorre `git ls-files` fuera de `legacy/`.

### Migración `db/migrations/0003_esquema_produccion.sql` (R4–R8)

- **Una migración nueva:** `0001` y `0002` no se tocan (`db/migrations/README.md`). La fuente es la estructura de producción, no `01_schema.sql`, y donde no coinciden manda producción.
- **Contenido, en este orden:**
  1. **Columnas nuevas (R4)** y `contactos.nombre NOT NULL`.
  2. **Ensanches (R5)** con `ALTER COLUMN … TYPE`. Donde la columna tenía `ci_ai`, el `COLLATE ci_ai` va explícito: en PostgreSQL, cambiar el tipo sin `COLLATE` deja la collation por omisión. Si se olvida, lo detecta la prueba `r7_las_columnas_unicas_o_buscadas_por_texto_usan_ci_ai` de `esquema_paridad`. Lista de partida (el análisis, B):

     | Columna | Hoy | Pasa a |
     |---|---|---|
     | `seguimiento_incidencias.direccion` | `varchar(255)` | `text` |
     | `seguimiento_incidencias.tipo` | `varchar(120) NOT NULL` | `varchar(255) NOT NULL` |
     | `directorio_monitoreo.prioridad` | `varchar(30)` | `varchar(190)` |
     | `clientes.slug` (`ci_ai`) | `varchar(150)` | `varchar(160)` |
     | `unidades.economico`, `placas` (`ci_ai`) | `varchar(50)` | `varchar(100)` |
     | `unidades.telefonos`, `equipos` | `varchar(255)` | `text` |
     | `despachos.ruta` | `varchar(100)` | `varchar(150)` |
     | `despachos.origen`, `lugar_carga`, `destino` | `varchar(255)` | `text` |
     | `despacho_origen_destino.unidad` (`ci_ai`) | `varchar(50)` | `varchar(100)` |
     | `despacho_origen_destino.origen`, `destino` | `varchar(255)` | `text` |
     | `numeros_emergencia_estado.estado` | `varchar(100)` | `varchar(255)` |
     | `numeros_emergencia_estado.municipio` | `varchar(150)` | `varchar(255)` |
     | `usuario_tabs.tab_index` | `smallint` | `integer` |

     Si la prueba de R5 encuentra otra columna más estrecha, también se ensancha y se anota en `progress/impl_…`.
  3. **Columnas sin dato en producción (R6):** `DROP NOT NULL` y `DROP DEFAULT`. El trigger de `migration_map.updated_at` se queda: fuera del importador sigue poniendo `now()` al actualizar.
  4. **Únicas (R7):**
     - `uq_viaje_tramo`;
     - `directorio_monitoreo.legacy_key` pasa a `ci_ai` y recibe su única. Toda columna de texto de una única usa `ci_ai`: es la regla del README y R7 de `migracion-preparacion`;
     - la única de `migration_map`, que se reemplaza; `migration_map.target_table` también pasa a `ci_ai`;
     - `despacho_origen_destino (despacho_id)`;
     - `CREATE UNIQUE INDEX … ON operadores (cliente_id, nombre) WHERE activo`, con el nombre de producción. `nombre` ya es `ci_ai`;
     - la segunda única de `tramos_catalogo` no se crea: PostgreSQL ya tiene una.
  5. **FK (R8):** las nuevas llevan el nombre de producción, y `unidades.cliente_id` se recrea con `RESTRICT`.
- **`legacy_key` sigue admitiendo NULL,** aunque en producción es `NOT NULL`. El origen de desarrollo no tiene esa columna, y con `NOT NULL` sin `DEFAULT` el importador terminaría con código 2 (R6 de `migracion-importador`). Una única de PostgreSQL admite varios NULL.
- **`usuario_tabs.created_at` e `informes_guardados.created_at` son `NOT NULL DEFAULT now()`,** aunque el origen los admite NULL: según el análisis, C, hay 0 NULL, y si aparece uno, R12 de `migracion-importador` lo reporta. Con el origen de desarrollo, que no tiene esas columnas, llevan la hora de la importación; es un origen de prueba, no producción.
- **Los datos de producción admiten todo esto:** el análisis contó 0 choques, 0 huérfanas y 0 NULL, y la corrida real (entregable) lo confirma.
- **Las FK y las únicas que ya existen** se comparan por columnas, tabla referida y `ON DELETE`, no por nombre. Algunas se llaman distinto en producción (`fk_seguimiento_incidencias_seg` es `fk_seguimiento_incidencias_seguimiento`), y renombrarlas no cambia nada.

### Pruebas de alineación (R4–R8)

- **`api/tests/produccion_esquema.rs`:**
  - Carga la estructura en una `BaseMaria` y compara su `information_schema` con el `pg_catalog` de una base `#[sqlx::test]`, solo en las tablas del catálogo.
  - Usa las ayudas de `api/tests/comun/mod.rs`: `columnas_maria`, `indices_maria`, `foraneas_maria` y sus pares de PostgreSQL.
  - Cada diferencia permitida va en una lista con su motivo, como en `esquema_paridad.rs`.
- **`esquema_paridad.rs` sigue comparando contra el origen de desarrollo** (`01_schema.sql`). A sus listas de diferencias esperadas se suman las de la `0003`, cada una con el motivo «producción» y el R-id de esta feature.

### Exclusiones (R9)

- **`catalogo.rs`:** una lista de exclusiones reemplaza a `PREFIJO_EXCLUIDAS`. Cada entrada tiene un patrón (nombre exacto o prefijo) y un motivo, que va al reporte.
- **`plan::armar`:** una tabla excluida produce el aviso `tabla_excluida`, que no bloquea. Si además está en el catálogo (`import_lote_errores`), el plan la trata como ausente del origen:
  - no la lee;
  - el `TRUNCATE` del modo completo la vacía, y la recarga del incremental la deja vacía;
  - la verificación compara 0 con 0.
- **La tabla sigue en el catálogo y en PostgreSQL:** así su FK hacia `import_lotes` no cuenta como ajena (R7 de `migracion-importador`), y `migracion-importar-informes` la tiene lista.

### Omisiones (R10)

- **`buscar_huerfanas` separa las huérfanas según la FK:**
  - `SET NULL`: van a nulos, como hoy;
  - `CASCADE`: se omiten;
  - `RESTRICT` o `NO ACTION`: son un problema, como hoy.
- **Cierre por dependencias.** Mientras aparezcan omitidas nuevas, el importador busca en el snapshot, por cada FK del catálogo que apunta a esa tabla, las filas que referencian claves omitidas:
  - por una FK `CASCADE`, también se omiten;
  - por una `SET NULL`, van a nulos;
  - por una `RESTRICT` o `NO ACTION`, son un problema `depende_de_omitida`.

  El ciclo termina porque cada vuelta solo añade filas nuevas.
- **Las omitidas no llegan a PostgreSQL ni a la verificación:**
  - al llenar la tabla de paso, se saltan;
  - en el conteo y la huella del origen (`verificacion.rs`) se añade `NOT IN (<claves omitidas>)`, como tupla si la clave es compuesta;
  - la condición `EXISTS (<padre>)` de la corrección (d) también tiene en cuenta las omitidas del padre.

  Son listas cortas, con una entrada por fila omitida.
- **En modo incremental,** una fila omitida que ya estaba en PostgreSQL sale de él: en las tablas de recarga, por la recarga; en las de `updated_at`, por la auto-recarga de R21, porque su huella no cuadra.
- **Reporte:** cada omisión es una corrección con `regla: huerfana_omitida`, la FK y la clave primaria, y la salida estándar las cuenta por tabla.
- **Riesgo aceptado:** un borrado masivo en producción con las FK apagadas acabaría en muchas omisiones con código 0. Se ven en el reporte y en `importador_corridas`, y qué alerta el job lo decide `migracion-convivencia-lectura`.

### Únicas parciales y de expresión (R11)

- **`destino::leer_esquema`** lee también las únicas parciales, con su predicado (`pg_get_expr(indpred, indrelid)`), y aparte las de expresión (`indexprs IS NOT NULL`).
- **`destino::duplicados`** agrega el predicado al `WHERE` de las dos ramas: el paso y, en modo incremental, el destino. El predicado sale de `pg_catalog`, donde lo dejó una migración, y no de los datos.
- **Una única de expresión** produce el aviso `unica_de_expresion`, que bloquea. Hoy no hay ninguna. Si una migración futura añade una, se decide entonces si el importador aprende a revisarla. Mientras tanto, un choque da código 2 con nombre, no código 1 al insertar.

### Fechas implausibles (R12)

- **`conversion.rs`:** una función pura recibe la fecha ya convertida y el año de la marca, y dice si es implausible y qué límite rebasa. Se prueba con tablas de casos, como R8 y R9 de `migracion-importador`.
- **Límites:**
  - antes de `2000-01-01T00:00:00-06:00`;
  - después del 31 de diciembre, a las `23:59:59-06:00`, del año siguiente al de la marca.

  Con el volcado de hoy salen al menos las 16 fechas del análisis (corrida 3), y no salen las 285 centinelas de 1970 de `tramos_catalogo.ultima_vez_usada`.
- **Reporte:**
  - una lista nueva, `observaciones`, con elementos `{ tabla, columna, clave, tipo: "fecha_implausible", limite }`;
  - su conteo en la salida estándar;
  - en `importador_corridas.resumen`, solo el conteo.

  El valor se copia tal cual, así que la huella no cambia.

### Pruebas contra producción (R13) y contra el origen de desarrollo (R14)

- **`api/tests/fixtures/importador/produccion_sintetica.sql`:** datos inventados con la forma de producción, con correos de `example.com` o `.local` (R3). Cubre lo que pide R13 y nada más. Las huérfanas y las fechas implausibles van en las pruebas de R10 y R12, que parten de la misma estructura.
- **`api/tests/importador_produccion.rs`:** cubre R9 a R14. Para R13 carga `estructura.sql` y el fixture en una `BaseMaria`. Para R14 usa las combinaciones de `comun/maria.rs` (`CON_SEED`, `SEED_SIN_PLANIFICADOR`).
- **R14 es la red de seguridad de la pregunta 4:** las pruebas de `migracion-importador` ya usan el origen de desarrollo, y esta lo hace explícito.

### MariaDB 12.3.4 (R15)

- **Imagen:** `compose.dev.yml` pasa a `image: mariadb:12.3.4`. El CI la toma de ese mismo archivo, así que en el workflow solo cambia el nombre del paso. Si `compose.fixtures.yml` de `migracion-inventario-legacy` ya está en `main`, también cambia.
- **`api/tests/entorno_dev.rs`:**
  - la prueba de versión de `migracion-preparacion` (R8) pasa a esperar 12.3.4;
  - una prueba nueva (R15) revisa la versión y que ningún `compose*.yml` ni `.github/workflows/*.yml` del repo, fuera de `legacy/`, use otra imagen `mariadb:`.
- **Desarrollo:** la carpeta de datos de 11.8 no se reutiliza. Hay que correr `docker compose -f compose.dev.yml down -v`, o borrar solo el volumen de `legacy-db`, y levantar de nuevo (AGENTS.md §9.4).
- **Riesgo:** el análisis («Versión» y «Prueba real») no encontró diferencias para el importador entre 11.8.6 y 12.3.4 en la autenticación `mysql_native_password`, el snapshot, `CAST`, `CONV`, `MD5` ni `TIMESTAMPDIFF`.

### Política de datos del importador, actualizada

| Caso | Decisión | Requisito |
|---|---|---|
| Espacios finales en una columna `ci_ai` | corregir: se quitan | R14 a de `migracion-importador` |
| `TINYINT(1)` distinto de 0 y 1 | corregir: `true` | R14 b |
| Fecha cero o inválida en una columna que admite NULL | corregir: NULL | R14 c |
| Huérfana de una FK `SET NULL`, o fila que apunta así a una omitida | corregir: NULL | R14 d, R10 |
| **Huérfana de una FK `CASCADE`, y sus dependientes por `CASCADE`** | **omitir y reportar** | **R10** (antes, R13: código 2) |
| Huérfana de una FK `RESTRICT` o `NO ACTION`, o fila que apunta así a una omitida | código 2 | R13, R10 |
| Choque en una clave primaria o única, también parcial | código 2 | R13, **R11** |
| Texto que no cabe, NUL, ENUM o JSON inválido, entero fuera de rango, fecha cero en `NOT NULL` | código 2 | R12 de `migracion-importador` |
| **Fecha implausible** | **copiar y observar** | **R12** |
| **Tabla excluida** | **no leerla; si está en el catálogo, queda vacía** | **R9** |

### Excepciones de R5 aceptadas

- **`migration_map.id` y `migration_map.target_id`:** en producción son `BIGINT UNSIGNED` y aquí `bigint`. Una columna identity no admite `numeric`, y un valor que no quepa en `bigint` lo rechaza el importador con código 2. Producción tiene `migration_map` vacía. Aceptadas por el leader el 2026-12-14, con la aprobación general del humano y el visto bueno del reviewer (`progress/review_migracion-esquema-produccion.md`).

### Cambios a specs aprobadas

Los R-ids no cambian. El leader anota en cada spec, junto al requisito, que esta feature lo modifica.

- **`migracion-importador`:**
  - **R5:** la lista de exclusiones ya no es solo `migracion_backup_*` (R9).
  - **R6:** con el origen de desarrollo, las columnas ausentes incluyen también las 7 de R4.
  - **R13:** una huérfana de una FK `CASCADE` ya no da código 2 (R10), y las únicas parciales sí se revisan (R11).
  - **R14:** se suma la regla `huerfana_omitida` (R10).
  - **R16, R19 y R20:** una tabla del catálogo excluida cuenta como vacía (R9).
  - **R17:** el reporte suma `observaciones` y los avisos `tabla_excluida` y `unica_de_expresion`.
  - **Respuesta 2 del humano (2026-12-13):** la reemplaza la respuesta a la pregunta 2.
- **`migracion-preparacion`, R8:** `legacy-db` pasa de 11.8.6 a 12.3.4 (R15).

### Pruebas aprobadas cuya expectativa cambia (lista de partida)

- **`esquema_paridad.rs`:** las listas de diferencias con `01_schema.sql` (columnas, tipos, nulabilidad y `DEFAULT`, únicas, FK y `ci_ai`).
- **`entorno_dev.rs::r8_mariadb_es_11_8_6_con_el_esquema_y_el_seed_de_bitacora`:** la versión esperada y el nombre.
- **`importador_esquema.rs`:**
  - `::r5_las_tablas_migracion_backup_se_ignoran`, por el aviso `tabla_excluida`;
  - `::r6_sin_las_columnas_del_planificador_usa_sus_default_y_las_lista`, por la lista de columnas ausentes.
- **`importador_datos.rs`:**
  - `::r12_valores_que_postgres_no_guarda_terminan_con_2_y_se_listan_todos` hoy usa `unidades.economico`, que la `0003` ensancha a 100, y tiene que pasar a otra columna;
  - `::r13_huerfanas_cascade_o_restrict_y_duplicados_terminan_con_2`, en la parte `CASCADE`.
- **Las pruebas que esperan filas en `import_lote_errores`** (pregunta 1).

Cualquier otra se anota con su motivo en `progress/impl_migracion-esquema-produccion.md`, y el reviewer revisa que cada cambio tenga su motivo aquí o allí.

### Para las features siguientes

- **`migracion-auth-roles`:** `usuarios.role`, que es `varchar(40)` en producción.
- **`migracion-convivencia-lectura`:**
  - el incremental ya no relee `import_lote_errores`;
  - decide qué alerta el job ante omisiones u observaciones nuevas;
  - sigue en pie el falso positivo conocido de R13.
- **`migracion-escritura-monitoreo` y `migracion-portal-cliente`:**
  - las columnas de R6 no tienen `DEFAULT`, así que la app las llena al escribir; después del corte se puede volver a poner `DEFAULT now()`;
  - `contactos` tiene su forma real: con `departamento`, y en producción los correos y teléfonos están en tablas hijas, que aquí se excluyen;
  - el nombre de operador es único entre los activos.
- **`migracion-importar-informes`:** encuentra `import_lote_errores` vacía.
- **`migracion-corte`:** revisa las omisiones y las observaciones del reporte antes del corte.
- **`migracion-limpieza`:** retira `db/dev/produccion/` y `scripts/estructura-produccion`, y decide si quita las columnas de R6.

## Archivos afectados

- **Migración:** `db/migrations/0003_esquema_produccion.sql` y `db/migrations/README.md` (infrastructure).
- **Estructura:** `db/dev/produccion/estructura.sql`, generado, y `scripts/estructura-produccion`.
- **`api/src/importador/`** (infrastructure):
  - `catalogo.rs`: la lista de exclusiones con su motivo;
  - `plan.rs`: los avisos `tabla_excluida` y `unica_de_expresion`, y la tabla del catálogo excluida tratada como vacía;
  - `destino.rs`: las únicas parciales con su predicado y las de expresión;
  - `origen.rs`: las dependientes de las filas omitidas, y la lectura que las salta;
  - `mod.rs`: las omisiones y su cierre;
  - `verificacion.rs`: el conteo y la huella sin las omitidas;
  - `conversion.rs`: las fechas implausibles y la regla `huerfana_omitida`;
  - `reporte.rs`: `observaciones`, los avisos nuevos y los conteos.
- **Pruebas:**
  - nuevas: `api/tests/produccion_volcado.rs`, `produccion_esquema.rs` e `importador_produccion.rs`;
  - `api/tests/entorno_dev.rs`, `esquema_paridad.rs` y las de `importador_*.rs` de la lista de arriba;
  - `api/tests/comun/maria.rs`: la constante con la estructura de producción;
  - fixtures: `api/tests/fixtures/produccion/volcado_sintetico.sql` y `api/tests/fixtures/importador/produccion_sintetica.sql`.
- **Entorno:** `compose.dev.yml`, `.github/workflows/harness.yml` (nombre del paso) y `compose.fixtures.yml` si ya existe.
- **Documentación:**
  - `docs/stack.md` §5;
  - `docs/security.md`: la fila de la estructura y del script;
  - `AGENTS.md` §9.4.

## Alternativas descartadas

- **Borrar la huérfana id 15 en producción:** el importador nunca escribe en el origen, y esta feature no toca producción a mano.
- **Versionar el volcado completo, o una versión anonimizada:** lleva datos personales, o datos derivados de ellos. La estructura basta para las pruebas.
- **Sacar la estructura con `mariadb-dump --no-data` contra Hostinger:** habría que poner credenciales de producción en la sesión, y el volcado ya existe.
- **Una lista de «columnas del origen que se ignoran», para poder quitar columnas de PostgreSQL:** si producción añadiera de verdad una columna con ese nombre, se perdería sin código 2.
- **Pasar `legacy-db` de desarrollo a la estructura de producción:** `02_seed.sql` no carga en ella (por ejemplo, `directorio_monitoreo.legacy_key` es `NOT NULL` y el seed no le da valor), y cambiaría las fotografías de `migracion-inventario-legacy`.
- **Una única de operador completa:** ver la pregunta 3.
- **`legacy_key NOT NULL`:** haría que el origen de desarrollo terminara con código 2 (R6 de `migracion-importador`).
- **Sacar `import_lote_errores` del catálogo y de PostgreSQL (`DROP TABLE`):** `migracion-importar-informes` tendría que volver a crearla. Y sacarla del catálogo sin borrarla dejaría su FK como ajena (R7 de `migracion-importador`).
- **Revisar los choques de las únicas de expresión:** hoy no hay ninguna.
- **Un umbral de omisiones que dé código 2:** hoy no hay un número que se pueda defender, y decidir qué se alerta va con el job.
