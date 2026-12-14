# explore: dump-bitacora-dev

Fecha: 2026-12-14 · Fuente: volcado phpMyAdmin 5.2.2 de la base de Bitácora en Hostinger (MariaDB 12.3.4), generado el 2026-12-14, 51 MB, que el humano tiene en `~/Descargas`.

> **Corrección (2026-12-14):** el humano confirmó que esta base es la de **producción**, aunque su nombre termine en `_dev`: es la que usan hoy las dos apps PHP, con MariaDB 12.3.4. Los documentos decían que producción era otra base con MariaDB 11.8.6; eso era un error, ya corregido en `main` (`350b66e`). Donde este informe decía «desarrollo» para esta base, léase **producción**, y la prueba real de abajo vale como prueba contra producción.

Se comparó contra `db/migrations/0001_base.sql` y `0002_importador.sql`, contra `legacy/bitacora/docker/db/01_schema.sql` más `legacy/bitacora/src/migracion/*.sql`, contra `legacy/planificador/migracion_viajes.sql` y contra el código de `api/src/importador/`.

> Este informe no tiene valores de filas. Solo trae nombres de tablas y columnas, tipos, conteos, longitudes, años y claves primarias numéricas. El volcado no se copió al repo.

## Resumen

- **Contenido del volcado.**
  - Tiene 30 tablas. 26 tienen filas; `contactos`, `contacto_correos`, `contacto_telefonos` y `migration_map` están vacías.
  - Hay **37 FK, no 41**: las otras 4 apariciones de `FOREIGN KEY` están dentro del PROCEDURE.
  - Son unas 481 000 filas. `import_lote_errores` tiene el 95 % de las filas y el 86 % de los bytes de datos.
- **Hoy el importador termina con código 2 en la comparación de esquema, antes de leer filas.**
  - **11 avisos bloquean:**
    - 4 tablas desconocidas: `backup_cierre_caida_20260930_viajes`, `backup_cierre_caida_20260930_tramos`, `contacto_correos` y `contacto_telefonos`.
    - 7 columnas del origen que no existen en PostgreSQL: `usuario_tabs.created_at`, `despachos.created_by`, `despacho_origen_destino.cliente_id` y `.despacho_id`, `informes_guardados.created_at`, `contactos.departamento` y `migration_map.migrated_at`.
  - **14 avisos no bloquean:** las 4 tablas de notificaciones faltan en el origen y 10 columnas de PostgreSQL tampoco están en él.
- **Resuelto eso, los datos dan otro código 2, con 2 casos:**
  - un texto de 326 caracteres en `seguimiento_incidencias.direccion`, que en PostgreSQL es `varchar(255)` (id 4);
  - una incidencia huérfana en `seguimiento_incidencias` (id 15): su seguimiento no existe, aunque MariaDB tiene la FK `CASCADE`.

  Además hay 9 correcciones de R14 (a), por espacios finales.
- **Por esa huérfana, el volcado no se carga tal cual en ninguna MariaDB.** No trae `FOREIGN_KEY_CHECKS = 0`, así que el `ALTER TABLE … ADD CONSTRAINT` de `seguimiento_incidencias` falla, y el cliente se detiene sin crear las FK de las 11 tablas que siguen. La prueba real lo confirmó (error 1452 en 12.3.4) y lo resolvió cargando con las comprobaciones de FK apagadas.
- **La prueba real confirmó todo lo anterior** en `mariadb:11.8.6` y en `mariadb:12.3.4`. Con las exclusiones, las 7 columnas, `direccion` como `text` y la huérfana borrada, `importar completo` termina con **código 0**: 480 911 filas, las 29 huellas cuadran, en unos 6 s y menos de 30 MiB. El `incremental` también da código 0, sin cambios, en unos 5 s. Detalle en «Prueba real (2026-12-14)».
- **Lo demás está limpio:**
  - 0 duplicados en las claves de PostgreSQL;
  - 0 NULL en columnas `NOT NULL`;
  - 0 JSON, ENUM o booleanos inválidos y 0 fechas cero;
  - 0 huérfanas en el resto de las 47 relaciones revisadas;
  - las 27 contraseñas son bcrypt (variante 2y);
  - los roles son solo `admin`, `editor` y `lector`.
- **La base real no se parece a `01_schema.sql`.** Ese archivo se reconstruyó a partir del PHP. Difiere en tipos, longitudes, nulabilidad, `DEFAULT`, únicas o FK en 18 de las 24 tablas que comparten. En `viajes` y `viaje_tramos` rige `legacy/planificador/migracion_viajes.sql`.
  - **Producción no tiene aplicadas** 2 migraciones del repo: `2026-07-03` (`despacho_origen_destino.lugar_carga`) y `2026-12-09` (notificaciones).
  - Tiene cosas hechas a mano que no están en ningún repo: los respaldos, `contacto_*`, 7 columnas, 3 restricciones y el PROCEDURE.
- **Los 4 puntos de «Pendiente del volcado» de `db/migrations/README.md` quedan resueltos**, con la estructura de producción, y los datos admiten todas las restricciones pendientes. No hace falta otro volcado.
- **`import_lote_errores`:**
  - tiene 457 857 filas: 445 081 son de diciembre, y 428 430 de un solo día (2026-12-03);
  - el 99,7 % es de lotes que se quedaron en `preview`;
  - ningún PHP la lee;
  - el modo incremental la recarga completa en cada corrida.
- **MariaDB 12.3.4 no cambia nada** para el importador: la prueba dio los mismos resultados en 11.8.6 y en 12.3.4. Pero `legacy-db` de `compose.dev.yml` sigue en `mariadb:11.8.6`, una versión distinta de la de producción (ver «Versión»).

## Cómo se verificó

- Escribí scripts en el scratchpad de la sesión, fuera del repo. Corren con Python `-I`, leen el volcado en memoria e imprimen solo agregados. La estructura se sacó del volcado sin las sentencias `INSERT`.
- **Conversión:** simulé la de `api/src/importador/conversion.rs` (R9, R12, R14) columna por columna, contra los tipos que `0001_base.sql` da a esas columnas.
- **Huérfanas:** las conté contra las FK de PostgreSQL, que son las que usa `buscar_huerfanas` (`api/src/importador/mod.rs`). También las conté contra las FK del volcado y contra 10 relaciones sin FK.
- **Duplicados:** comparé con una aproximación de `ci_ai`: descomponer en NFKD, quitar los acentos y pasar a minúsculas (`casefold`), después de recortar los espacios finales.
- **Predicción del esquema:** sale de leer `plan.rs::armar` y `mod.rs::ejecutar`, no de correrlos. Para la predicción no toqué Docker ni ninguna base.
- **Límites de la predicción:**
  - en casos raros (ß, ligaduras), la aproximación en Python puede comparar distinto que ICU nivel 1;
  - la huella (R16) no se puede simular sin las dos bases.

  La prueba real (al final) cubrió los dos límites: las correcciones, los problemas, las claves únicas con `ci_ai` y la huella salieron como se predijo.

## Diferencias de esquema

**Repo legacy** dice cómo estaba `01_schema.sql` (o `migracion_viajes.sql`) frente a la base real:

- **atrasado:** la base lo tiene y el repo no.
- **adelantado:** el repo lo tiene y producción no; es una migración no aplicada.
- **supuesto:** el repo lo dedujo del PHP y la base dice otra cosa.

### A. Las que bloquean al importador (R5, código 2)

| # | Diferencia | Volcado | Repo legacy | PostgreSQL | Datos | Decisión que pide | Recomendación |
|---|---|---|---|---|---|---|---|
| 1 | `backup_cierre_caida_20260930_viajes` y `_tramos` | 2 tablas con la forma de `viajes` y `viaje_tramos` (sin PK ni AUTO_INCREMENT) | atrasado: no hay DDL en ningún repo ni en su historial | no existen | 11 viajes y 21 tramos respaldados en estado `en_curso`, `pendiente` o `completado`. Las 32 filas siguen en `viajes` y `viaje_tramos`, hoy `completado`. Es el respaldo de un cierre a mano del 2026-09-30 | ¿Se importan? | **Excluirlas.** Hoy solo se excluye el prefijo `migracion_backup_` (`PREFIJO_EXCLUIDAS` en `api/src/importador/catalogo.rs`, y R5 lo nombra). Hay que ampliar R5 con una lista explícita de exclusiones, cada una con su motivo. Es un cambio de spec |
| 2 | `contacto_correos`, `contacto_telefonos` | hijas de `contactos` (FK `CASCADE`); `telefono varchar(20)`, `correo varchar(255)` | atrasado | no existen | 0 filas. Solo las usaba `src/contactos_emergencia/contatos_emergecia.php`, que se borró en `legacy/bitacora` 449ab73 (2026-11-05, «sin uso») | ¿Se importan? | **Excluirlas** con la misma lista. Si alguna vez se crean en PostgreSQL, tienen que entrar al catálogo; si no, su FK hacia `contactos` hace fallar el `TRUNCATE` (R7) |
| 3 | `usuario_tabs.created_at` | `timestamp NULL DEFAULT current_timestamp()` | atrasado | no existe | 180 filas, 0 NULL | Añadirla o ignorarla | Añadir `timestamptz NOT NULL DEFAULT now()` en una migración `0003` |
| 4 | `despachos.created_by` | `int unsigned NULL`, FK `fk_despachos_created_by` → `usuarios` `SET NULL` | atrasado | no existe | 3 875 filas, ninguna con valor. Ningún PHP la usa | Añadirla, o crear una lista de «columnas ignoradas» (cambio de spec) | **Añadir** `bigint NULL` con la FK `SET NULL`. Es barato y conserva todo |
| 5 | `despacho_origen_destino.cliente_id`, `.despacho_id` | `int unsigned NULL`; FK a `clientes` (`RESTRICT`) y a `despachos` (`SET NULL`); `UNIQUE (despacho_id)` | atrasado | no existen | 13 filas, las dos columnas siempre NULL. Ningún PHP las usa | Igual que la 4 | Añadirlas nullable, con sus FK y la única |
| 6 | `informes_guardados.created_at` | `timestamp NULL DEFAULT current_timestamp()` | atrasado | no existe | 1 fila | Añadirla | Añadir `timestamptz NOT NULL DEFAULT now()` |
| 7 | `contactos.departamento` | `varchar(150) NULL`. La tabla real tiene solo `id` (`int` con signo), `cliente_id`, `nombre NOT NULL`, `cargo` y `departamento` | supuesto: `01_schema.sql` inventó `telefono`, `correo`, `notas`, `activo` y `created_at`, y él mismo lo advierte | igual que el repo | 0 filas | ¿Se alinea `contactos` con la tabla real? | **Alinearla:** añadir `departamento`, volver `nombre` `NOT NULL` y quitar las 5 columnas supuestas, que nadie lee. El mínimo para importar es añadir `departamento` |
| 8 | `migration_map.migrated_at` | `timestamp NULL DEFAULT current_timestamp()`; no tiene `created_at` ni `updated_at` | supuesto: el repo supuso `created_at` y `updated_at` | igual que el repo | 0 filas | Alinearla | Añadir `migrated_at` y quitar las 2 supuestas. Además, la única real tiene 4 columnas `(source_system, source_entity, source_key, target_table)`, y PostgreSQL la tiene sin `target_table`. Así es **más estricta que el origen** y podría rechazar filas de producción: hay que alinearla a 4 |

### B. Hoy no bloquean, pero PostgreSQL es más estrecho que el origen (riesgo de R12)

| Columna | Volcado | PostgreSQL | Máximo en los datos | Repo legacy |
|---|---|---|---|---|
| `seguimiento_incidencias.direccion` | `text` | `varchar(255)` | **326: ya falla (id 4)** | supuesto |
| `seguimiento_incidencias.tipo` | `varchar(255) NULL` | `varchar(120) NOT NULL` | 25 | supuesto |
| `directorio_monitoreo.prioridad` | `varchar(190) DEFAULT NULL` | `varchar(30) DEFAULT 'Normal'` | **29 (al borde)** | supuesto |
| `clientes.slug` | `varchar(160)` | `varchar(150)` | 28 | supuesto |
| `unidades.economico` / `placas` | `varchar(100)` | `varchar(50)` | 19 / 14 | supuesto |
| `unidades.telefonos` / `equipos` | `text` | `varchar(255)` | 42 / 49 | supuesto |
| `despachos.ruta` | `varchar(150) NOT NULL DEFAULT ''` | `varchar(100) NULL` | 70 | supuesto |
| `despachos.origen` / `lugar_carga` / `destino` | `text` | `varchar(255)` | 114 / 111 / 115 | supuesto |
| `despacho_origen_destino.unidad` | `varchar(100)` | `varchar(50)` | 19 | supuesto |
| `despacho_origen_destino.origen` / `destino` | `text NOT NULL DEFAULT ''` | `varchar(255) NULL` | 38 / 38 | supuesto |
| `numeros_emergencia_estado.estado` / `municipio` | `varchar(255)` | `varchar(100)` / `varchar(150)` | 5 / 49 | supuesto |
| `numeros_emergencia_estado.numero` | `bigint` | `varchar(50)` | 10 dígitos | supuesto. Cabe, pero el origen ya perdió cualquier cero a la izquierda |

**Recomendación:** en la misma `0003`, ensanchar cada columna a la medida del origen (`text` donde el origen es `TEXT`). Entra en la respuesta 3 del humano: «solo lo que impediría importar». Es barato, y evita que producción dé código 2 por una sola fila larga.

Las demás columnas de texto tienen en PostgreSQL el mismo ancho o más. Algunas de los datos están justo en el límite, que es el mismo en el origen: `viaje_incidencias.tipo` (120), `viaje_incidencias.direccion` (255) y `tramos_catalogo.etiqueta` (100).

### C. NULL en el origen y `NOT NULL` en PostgreSQL (riesgo de R12, `nulo_en_columna_obligatoria`): hoy hay 0 NULL

- `created_at` y `updated_at` son `timestamp NULL` en `clientes`, `usuarios`, `unidades`, `despachos` y `operadores`; también `usuario_clientes.created_at`, `despacho_lectores.created_at`, `seguimiento_despacho.created_at`/`updated_at` y `despacho_origen_destino.updated_at`.
- `seguimiento_despacho.folio`, `unidad` y `fecha_programada`, que forman su única. Además, en el origen `folio` es `varchar(50)`.
- `seguimiento_incidencias.seguimiento_id` (en el origen, `int` con signo) y `tipo`.
- `informes_guardados.fecha_creacion`, `fecha_despacho` y los 6 totales. En el origen los totales son `int NULL` sin `DEFAULT`; en PostgreSQL, `NOT NULL DEFAULT 0`.

**Recomendación:** dejar estas columnas `NOT NULL`. Si más adelante aparece algún NULL, el reporte lo nombra con su id y se decide entonces.

### D. Únicas y FK (los puntos de «Pendiente del volcado»)

| Restricción | Volcado | Repo legacy | PostgreSQL | Datos | Recomendación |
|---|---|---|---|---|---|
| `uq_viaje_tramo (viaje_id, tramo_numero)` | existe | no está en `01_schema.sql`; sí en `migracion_viajes.sql` | no está | 0 choques | Añadirla |
| Única de `directorio_monitoreo.legacy_key` | `legacy_key varchar(190) NOT NULL` con `UNIQUE (legacy_key)` **global**, no por cliente | atrasado: la columna no estaba | `varchar(190) NULL`, sin única | 16 filas, 0 choques con `ci_ai` | Añadir la única, con `ci_ai`. Es global porque la clave ya empieza con el `cliente_id` (`legacy/planificador/src/api/planificador.php:1022`). `NOT NULL` si producción no tiene NULL |
| `fk_viajes_created_by` → `usuarios` `SET NULL` | existe | no está en `01_schema.sql`; sí en `migracion_viajes.sql` | no está | 4 684 con valor, 0 huérfanas | Añadirla |
| Nombre de operador único | `uk_cliente_nombre (cliente_id, nombre)`, **completa, no parcial** | no hay DDL | no hay | 83 filas, 0 choques (ni entre todas ni entre activas) | Decidir. La completa iguala al origen; la parcial `WHERE activo` iguala la regla del PHP. Las dos aceptan estos datos. Recomiendo la parcial con `ci_ai`: nunca rechaza algo que el origen acepta. Pero R13 hoy no revisa las únicas parciales (ver la conclusión 2 de la prueba real) |
| `unidades.operador_id` → `operadores` | sin FK | no estaba | `SET NULL` | 102 con valor, 0 huérfanas | Mantener; R14 (d) cubre una huérfana |
| `directorio_monitoreo.cliente_id` → `clientes` | sin FK (y `int` con signo) | `CASCADE` (supuesto) | `CASCADE` | 0 huérfanas | Mantener. Si más adelante aparece una huérfana, da código 2 |
| `unidades.cliente_id` → `clientes` | `ON DELETE` sin cláusula (`RESTRICT`), `ON UPDATE CASCADE` | `CASCADE` (supuesto) | `CASCADE` | — | Pasar a `RESTRICT`, como el origen: borrar un cliente no debería borrar sus unidades. No afecta al importador |
| FK que el origen tiene y PostgreSQL no | `fk_seguimiento_cliente` (523 con valor), `fk_informes_cliente` (`RESTRICT`), `fk_informes_created_by_usuario` (`SET NULL`), `fk_contactos_cliente` (`RESTRICT`) | atrasado | no están | 0 huérfanas | Añadirlas; prioridad baja |
| Únicas de `tramos_catalogo` | dos idénticas sobre `(cliente_id, firma_ruta)`: `uniq_firma_cliente` y `unique_tramos_catalogo_firma` | una | una | 0 choques | Basta una |

**Hallazgo del PHP, no del importador:** con la única completa de `operadores`, crear un operador con el nombre de otro que ya se borró (`activo = 0`) falla en MariaDB por clave duplicada. El PHP solo valida contra los activos (`legacy/planificador/src/api/viajes.php:4057`).

### E. Tipos y `DEFAULT` que no afectan la importación (sí la paridad y las escrituras de la app nueva)

- **`usuarios.role`:** en el origen es `varchar(40) NOT NULL DEFAULT 'lector'`, no un ENUM. Los datos (1 admin, 14 editor, 12 lector) caben en el enum de PostgreSQL. Si más adelante aparece otro valor, da `enum_invalido` y código 2. Se redefine en `migracion-auth-roles`.
- **`tramos_catalogo.origen_tipo`:** en el origen es `ENUM('manual','historial') NOT NULL DEFAULT 'manual'`; en PostgreSQL, `varchar(20)`. Los datos son 884 `historial` y 805 `manual`. Podría pasar a enum o a un `CHECK`; no urge.
- **Tipos enteros:** `viaje_tramos.tramo_numero` es `tinyint unsigned` (máximo 9 en los datos), `despachos.tramo_numero` es `int` con signo y `usuario_tabs.tab_index` es `int` (de 0 a 7 en los datos). En PostgreSQL, `bigint` y `smallint` alcanzan.
- **`DEFAULT` que difieren:**
  - `viajes.folio` y `despachos.folio` tienen `DEFAULT ''`;
  - `despachos.source_system` es `NOT NULL DEFAULT 'planificador'` (vale eso en el 100 % de las filas);
  - `despachos.ruta`, `unidades.placas`, `unidades.operador` y `migration_map.source_cliente` son `NOT NULL DEFAULT ''`, y `despacho_origen_destino.origen`/`destino` son `TEXT NOT NULL DEFAULT ''`;
  - `directorio_monitoreo.prioridad` es `DEFAULT NULL` (en PostgreSQL, `'Normal'`);
  - `clientes.slug` no tiene `DEFAULT` (en PostgreSQL, `''`).

  Esto importa para la paridad: donde PostgreSQL pondría NULL, el PHP guarda `''`. Además, `operador_monitoreo` vale `''` en 432 filas de `viaje_tramos` y 432 de `seguimiento_despacho`.
- **`TIMESTAMP` y `DATETIME`:**
  - El origen usa `TIMESTAMP` (guardado en UTC) en `clientes`, `usuarios`, `unidades`, `despachos`, `seguimiento_despacho`, `despacho_origen_destino`, `directorio_monitoreo`, `tramos_catalogo`, `import_*`, `operadores`, `usuario_clientes`, `usuario_tabs`, `despacho_lectores`, `migration_map` e `informes_guardados.created_at`.
  - Usa `DATETIME` (hora local) en `viajes`, `viaje_tramos`, `viaje_incidencias`, `viaje_reaperturas`, `solicitudes_edicion_tramo` e `informes_guardados.fecha_creacion`.
  - `01_schema.sql` puso `DATETIME` en casi todas. Al importador le da igual: con la sesión en `-06:00`, R8 aplica la misma regla a los dos tipos.
- **Columnas de PostgreSQL que el origen no tiene** (R6, aviso):
  - `seguimiento_incidencias.created_at`;
  - `despacho_origen_destino.created_at` y `lugar_carga`;
  - `contactos.telefono`, `correo`, `notas`, `activo` y `created_at`;
  - `migration_map.created_at` y `updated_at`.

  Cada `created_at` se llenaría con la hora de la importación, que es un dato inventado. Recomiendo quitarlas o volverlas NULL sin `DEFAULT` en la `0003`. La excepción es `lugar_carga`: la crea la migración `2026-07-03`, y el PHP tolera que falte (`legacy/bitacora/src/origen_destino/actualizar_origen_destino.php:101`).
- **`ON UPDATE current_timestamp()`:** las mismas 12 tablas lo tienen en el origen y con trigger en PostgreSQL: `clientes`, `usuarios`, `unidades`, `viajes`, `viaje_tramos`, `despachos`, `seguimiento_despacho`, `despacho_origen_destino`, `tramos_catalogo`, `import_plantillas_excel`, `directorio_monitoreo` y `operadores`. PostgreSQL además tiene el trigger en `migration_map` y en las 2 tablas de notificaciones con `updated_at`. No hay diferencia que importe.
- **Índices no únicos:** el origen usa otros nombres y combinaciones, por ejemplo `idx_orden_listado` en `tramos_catalogo` y los de `migracion_viajes.sql` en `viajes`. Además tiene 2 índices repetidos sobre `informes_guardados.cliente_id`, que dejó el PROCEDURE. No afectan al importador.

### F. ¿El repo legacy estaba atrasado o adelantado?

- **Adelantado: 2 migraciones del repo que producción no tiene.**
  - `2026-12-09_paginacion_notificaciones.sql`: 4 tablas y 2 índices. La rama `feat/paginacion-notificaciones` no está desplegada en producción.
  - `2026-07-03_lugar_carga_origen_destino.sql`.
  - La `firma_ruta VARCHAR(700)` de `2026-07-09` tampoco se aplicó: la columna ya existía con 255 y el `ADD COLUMN IF NOT EXISTS` la dejó así.
- **Atrasado: se hizo a mano en la base y no hay DDL en ningún repo.** Son los respaldos, `contacto_*`, las 7 columnas de A, el PROCEDURE, la única de `operadores`, la única global de `legacy_key` y las FK de `informes_guardados`, `seguimiento_despacho.cliente_id`, `contactos` y `despachos.created_by`.
- **Supuestos que no coinciden:** todo lo de B, C y E. `01_schema.sql` adivinó longitudes, `NOT NULL`, `DATETIME` y `DEFAULT`.
- **Lo que sí confirma `progress/explore_migracion-preparacion.md`:** existen `operadores` y las 11 columnas del Planificador, con estas diferencias:
  - `operadores.nombre` es `varchar(120)` y `operadores.telefonos`, `varchar(100)`: en PostgreSQL son más anchos, así que no hay problema;
  - `operadores.cliente_id` tiene FK `CASCADE`, como decidió el leader;
  - `origen_tipo` es un ENUM;
  - `legacy_key` es `NOT NULL` y única;
  - `despachos.eliminado_por_usuario_id` es `int` con signo.
- **`legacy/planificador/migracion_viajes.sql` es fiel** para `viajes` y `viaje_tramos`: mismas columnas, tipos, índices, `uq_viaje_tramo` y `fk_viajes_created_by`. Además, la base tiene las columnas de papelera, reales y GPS de las migraciones de Bitácora.

## Predicción del importador

### Corrida 1: `importar completo` contra el volcado tal cual (PostgreSQL con `0001` y `0002`)

El importador toma el bloqueo, abre el snapshot y lee los dos esquemas. `plan::armar` junta los avisos de **todas** las tablas. Como hay avisos que bloquean, `ejecutar` termina con **código 2**, «el esquema del origen no se puede importar sin una decisión». No lee filas ni escribe nada, y registra la corrida fallida en `importador_corridas`.

| Tipo de aviso | Bloquea | Tabla / columna |
|---|---|---|
| `tabla_desconocida` | sí | `backup_cierre_caida_20260930_tramos`, `backup_cierre_caida_20260930_viajes`, `contacto_correos`, `contacto_telefonos` |
| `columna_desconocida` | sí | `usuario_tabs.created_at`, `despachos.created_by`, `despacho_origen_destino.cliente_id`, `despacho_origen_destino.despacho_id`, `informes_guardados.created_at`, `contactos.departamento`, `migration_map.migrated_at` |
| `tabla_ausente` | no | `notificaciones`, `notificacion_viajes`, `notificacion_lecturas`, `notificaciones_estado`: se tratan como vacías |
| `columna_ausente` | no | `seguimiento_incidencias.created_at`; `despacho_origen_destino.lugar_carga` y `created_at`; `contactos.telefono`, `correo`, `notas`, `activo` y `created_at`; `migration_map.created_at` y `updated_at`. Todas tienen `DEFAULT` o admiten NULL, así que ninguna es `columna_ausente_obligatoria` |

- **Sin aviso:**
  - `migracion_backup_corp_oj011_20260826` queda excluida por su prefijo;
  - no hay `foranea_ajena` (R7), porque en PostgreSQL solo quedan fuera del catálogo `importador_corridas` y `spatial_ref_sys`, y ninguna tiene FK hacia él;
  - no hay `tipo_no_soportado`.
- **Las tablas vacías en el origen** (`contactos` y `migration_map`) pasan sin problema.
- **Notificaciones:**
  - Tras un `completo`, las tablas de notificaciones quedan vacías. No llega la fila de línea base `planificacion_baseline_viaje_id`, pero eso no rompe nada: el PHP la crea si falta (`legacy/bitacora/src/notificaciones/notificaciones_lib.php:67`).
  - La feature `migracion-notificaciones` (id 12) tiene que portar ese `INSERT`.

### Corrida 2: con lo de A resuelto (exclusiones y columnas)

- **Código 2** con 2 problemas:
  - `seguimiento_incidencias.direccion`, `texto_largo`, id 4: longitud 326 contra un máximo de 255 (R12).
  - `seguimiento_incidencias.seguimiento_id`, huérfana de `fk_seguimiento_incidencias_seg` (`CASCADE`), id 15 (R13). Su seguimiento no está entre los 523 de `seguimiento_despacho`, aunque la FK existe en MariaDB. Lo más probable es que se borrara el seguimiento con `FOREIGN_KEY_CHECKS = 0` o con la FK todavía sin crear: ningún PHP borra `seguimiento_despacho`.
- **9 correcciones de R14 (a)**, por espacios finales: `tramos_catalogo.etiqueta` (5), `tramos_catalogo.firma_ruta` (1) y `viaje_tramos.instrucciones` (3). Recortarlas no crea choques.
- 0 correcciones (b), (c) y (d).

### Corrida 3: con los 2 casos resueltos

Espero **código 0**. Hay dos cosas que vigilar:

- **Fechas implausibles** (las dos bases las aceptan):
  - 16 fechas: 12 con año menor que 1000 (11 en `viaje_tramos`, en las columnas `*_real`, `descarga_programada` y `regreso_origen_real`, y 1 en `despachos.descarga_programada`) y 4 posteriores a 2027 en `viaje_tramos` (la mayor, de 2029);
  - están por debajo del rango documentado de `DATETIME` en MariaDB (desde el año 1000). R8 y la huella deberían tratarlas igual en las dos bases, pero si `viaje_tramos` o `despachos` no cuadran (código 3), son las primeras sospechosas;
  - son errores de captura que conviene mostrar al humano.
- **Fecha centinela:** 285 filas de `tramos_catalogo.ultima_vez_usada` valen 1970-01-01, que es el «nunca» del PHP (`GREATEST(…,'1970-01-01')`). Se importan como ese instante; la app nueva debe tratarlo como «nunca».
- **Modo incremental:** con el origen real se refrescan por `updated_at` 10 tablas: las 12 del origen que tienen `updated_at`, menos `unidades` y `despachos`, que tienen borrado físico. Las de notificaciones no existen en el origen, así que pasan a recarga y quedan vacías. `import_lote_errores` no tiene `updated_at` y va a recarga, así que **cada corrida incremental la relee completa** desde Hostinger: 458 000 filas, unos 31 MB.
- **R10:** en 4 de las 20 tablas con `AUTO_INCREMENT` (`import_plantillas_excel`, `seguimiento_despacho`, `tramos_catalogo` y `unidades`), su valor es mayor que `max(id) + 1`, porque se borraron las filas más recientes. El importador ya toma el mayor de los dos.

## Calidad de datos (conteos)

| Tabla | Filas | | Tabla | Filas |
|---|---:|---|---|---:|
| `import_lote_errores` | 457 857 | | `operadores` | 83 |
| `viaje_tramos` | 6 847 | | `usuarios` | 27 |
| `viajes` | 5 317 | | `viaje_reaperturas` | 27 |
| `despachos` | 3 875 | | `usuario_clientes` | 25 |
| `numeros_emergencia_estado` | 2 029 | | `backup_cierre_caida_20260930_tramos` | 21 |
| `tramos_catalogo` | 1 689 | | `directorio_monitoreo` | 16 |
| `despacho_lectores` | 1 053 | | `clientes`, `despacho_origen_destino` | 13 c/u |
| `viaje_incidencias` | 787 | | `backup_cierre_caida_20260930_viajes`, `solicitudes_edicion_tramo` | 11 c/u |
| `seguimiento_despacho` | 523 | | `migracion_backup_corp_oj011_20260826` | 9 |
| `import_lotes` | 360 | | `seguimiento_incidencias` | 5 |
| `usuario_tabs` | 180 | | `import_plantillas_excel` 2, `informes_guardados` 1 | |
| `unidades` | 172 | | `contactos`, `contacto_*`, `migration_map` | 0 |

| Revisión | Resultado |
|---|---|
| Fechas cero (`0000-00-00`) o inválidas | 0 en todas las columnas de fecha |
| Años implausibles | 16 (ver la corrida 3); 285 centinelas de 1970 en `tramos_catalogo.ultima_vez_usada` |
| Texto más largo que el `varchar` de PostgreSQL | 1: `seguimiento_incidencias.direccion`, id 4, 326 contra 255 |
| Carácter NUL | 0 |
| ENUM fuera de la lista de PostgreSQL | 0. `usuarios.role` (varchar en el origen) cabe en el enum |
| JSON inválido (`serde_json` estricto, NaN, sustitutos sueltos, `\u0000`) | 0 en `import_lotes.resumen_json` (360) e `import_plantillas_excel.mapeo_json` y `encabezados_json` (2) |
| `TINYINT(1)` distinto de 0 y 1 | 0 en todas |
| Entero fuera de rango (`usuario_tabs.tab_index` a `smallint`) | 0 |
| NULL en una columna `NOT NULL` de PostgreSQL | 0 |
| Choques en la PK o en las únicas de PostgreSQL (con `ci_ai` y tras recortar) | 0 en las 33 claves |
| Choques en las restricciones pendientes | 0 en `uq_viaje_tramo`, en la única de `legacy_key`, en el nombre de operador (completo y entre activos) y en `UNIQUE (despacho_id)` de `despacho_origen_destino` |
| Huérfanas según las FK de PostgreSQL (29 FK) | 1: `seguimiento_incidencias` id 15 (`CASCADE`, R13) |
| Huérfanas según las 37 FK del volcado y 10 relaciones sin FK | Solo la misma. 0 en `unidades.operador_id`, `directorio_monitoreo.cliente_id`, los `eliminado_por_usuario_id`, `planificador_editado_por_usuario_id`, `import_lotes.usuario_id` y `plantilla_id`, e `import_plantillas_excel.created_by_usuario_id` |
| `password_hash` por familia | 27 de 27 son bcrypt variante 2y: 24 con coste 10 y 3 con coste 12. 0 de otra familia: todas se pueden verificar con `bcrypt` |
| Usuarios | 27, todos activos; 25 con al menos un cliente asignado |
| Espacios finales en columnas `ci_ai` (R14 a) | 9 |

## Tablas nuevas o dudosas

| Tabla | PHP que la usa | ¿En el catálogo? | ¿En `0001_base.sql`? | Filas |
|---|---|---|---|---|
| `numeros_emergencia_estado` | `legacy/bitacora/src/contactos/obtener_numeros_emergencia.php:49` (`SHOW TABLES`) y `:57` (SELECT `estado`, `municipio`, `numero`). Solo lectura: es un catálogo | sí | sí (con longitudes más cortas, ver B) | 2 029 |
| `solicitudes_edicion_tramo` | Bitácora: `legacy/bitacora/src/api/viajes.php:321`, `:475`, `:494`, `:563`, `:741`, `:787` y `:832` (listar, revisar, aplicar). Planificador: `legacy/planificador/src/api/viajes.php:2297`, `:2400`, `:2420` y `:2471` (crear, listar) | sí | sí, idéntica al volcado | 11 |
| `import_lote_errores` | Solo escribe: `legacy/bitacora/src/importaciones/importar_viajes.php:183` (`CREATE TABLE IF NOT EXISTS`) y `:549` (INSERT). Ningún PHP ni el `index.html` la leen, y nadie la borra ni la actualiza | sí (grupo de recarga) | sí, idéntica | 457 857 |
| `contactos` | `legacy/bitacora/src/migracion/limpiar_clientes_orfanos.php:29` (LEFT JOIN por `cliente_id`), y el PHP borrado en 449ab73 | sí | sí, con columnas supuestas (ver A.7) | 0 |
| `contacto_correos`, `contacto_telefonos` | Solo el PHP borrado en 449ab73 (`src/contactos_emergencia/contatos_emergecia.php`, que unía las dos con `contactos` por `contacto_id`) | no | no | 0 |
| `backup_cierre_caida_20260930_*` | ninguno (tampoco en el historial de git) | no | no | 11 y 21 |

### `import_lote_errores`: tamaño y crecimiento

- **Tamaño:** 457 857 filas, unos 31 MB de datos, el 86 % de todos los bytes de datos del volcado. `valor_original` ocupa solo unos 70 KB en total. Hay 5 valores distintos de `campo` y 5 de `mensaje`.
- **Por mes** (hora `-06:00`): 2026-10: 7 547 · 2026-11: 5 229 · 2026-12 (hasta el 14): 445 081.
- **Por día:**
  - hay filas en 23 días;
  - 2026-12-03 tiene 428 430 filas, el 94 % del total;
  - siguen 2026-12-04 (8 179), 2026-12-02 (7 548) y 2026-10-12 (7 468).
- **Por lote:**
  - 243 de los 360 lotes tienen errores, con una mediana de 3 406 y un máximo de 3 704 por lote;
  - cada vista previa de un Excel grande inserta unos 3 400 errores;
  - según el estado del lote, 456 490 errores son de lotes `preview` y 1 367 de lotes `importado`;
  - `import_lotes` por mes: 41, 108 y 211.
- **Severidad:** 449 792 `error` y 8 065 `warning`.

**¿Conviene importarla completa?** Para la convivencia de lectura, no. Opciones:

- **(a) Completa** (lo actual). Cuesta 458 000 filas en cada `completo` y en **cada** `incremental`, y crece unas 3 400 filas por vista previa.
- **(b) Excluirla del catálogo.** Nadie la lee, y la feature `migracion-importar-informes` (id 16) la regenerará en la app nueva. Es un cambio de spec (catálogo de 28).
- **(c) Estrategia «solo inserciones»** (`id` mayor que el último importado), porque la tabla solo crece. Es código nuevo.
- **(d) Solo los errores de lotes `importado`** (1 367 filas).

**Recomiendo (b)** y decidirlo en `migracion-convivencia-lectura` (id 11), donde se mide la duración del incremental. Si el humano quiere conservar el historial, (c).

## Procedure

`migrar_informes_usuario()`, con `DEFINER` del usuario de la base en Hostinger.

- **Qué hace:**
  - Es una migración de esquema idempotente, sin datos.
  - Consulta `INFORMATION_SCHEMA` (`COLUMNS`, `STATISTICS` y `TABLE_CONSTRAINTS`) y, si falta, añade a `informes_guardados`:
    - `cliente_id INT NULL` después de `id`, el índice `idx_informes_cliente_id` y la FK `fk_informes_cliente` → `clientes(id)` `ON DELETE SET NULL`;
    - `created_by_usuario_id INT NULL`, el índice `idx_informes_created_by_usuario_id` y la FK `fk_informes_created_by_usuario` → `usuarios(id)` `ON DELETE SET NULL`.
  - No tiene parámetros ni toca filas.
- **Rastro en el volcado:**
  - Las columnas son `int unsigned` y `fk_informes_cliente` no tiene `ON DELETE`. O sea, la columna y esa FK ya existían, y el PROCEDURE solo añadió lo que faltaba: los dos índices, por eso hay índices repetidos, y `fk_informes_created_by_usuario`, que sí coincide con su DDL.
  - Ningún PHP ni ningún `.sql` de los dos repos lo llama ni lo define; tampoco aparece en su historial. `legacy/bitacora/src/informe/informe_auth.php:9` revisa las mismas columnas en tiempo de ejecución.
- **Para el importador:** no importa. `leer_esquema` solo lee `information_schema.tables` con `table_type = 'BASE TABLE'`, así que las rutinas quedan fuera.
- **Recomendación:** no cargarlo en la prueba (ver abajo) y no portarlo; la app nueva no lo necesita.

## Versión

- **Qué dice el volcado:** viene de MariaDB **12.3.4**, la versión de producción en Hostinger. `legacy-db` de `compose.dev.yml` corre **11.8.6**, así que desarrollo y producción no tienen la misma versión.
- **Novedades de 12.3 frente a 11.8**, según las notas de MariaDB 12.3 (abajo). Ninguna afecta:
  - palabras reservadas nuevas `CONVERSION` y `TO_DATE`, que no aparecen en el volcado;
  - variables eliminadas (`big_tables`, `large_page_size`, `storage_engine`);
  - el plugin nuevo `caching_sha2_password`, que no pasa a ser el predeterminado;
  - nombres de FK únicos por tabla, no por base: las 37 del volcado ya son únicas en toda la base;
  - JSON sin el límite de profundidad de 32;
  - y un `DROP USER` que avisa si el usuario tiene sesiones abiertas.
- **Para el importador (driver `mysql` de SQLx 0.9.1):**
  - **Autenticación:** SQLx solo habla `mysql_native_password`, `caching_sha2_password`, `sha256_password` y `mysql_clear_password` (`sqlx-mysql-0.9.1/src/protocol/auth.rs`). No soporta `ed25519` ni `parsec`. Si la cuenta de Hostinger usara uno de esos, la conexión fallaría con código 1. Pasa igual en 11.8 y en 12.3.
  - **TLS:** desde 11.4, MariaDB activa TLS con un certificado autofirmado. `ssl-mode=required` funciona en las dos versiones; `verify-ca` solo funciona si Hostinger da su CA. Queda para `migracion-convivencia-lectura`.
  - **Collation de conexión:** SQLx manda `NAMES 'utf8mb4'` sin `COLLATE`, así que la sesión usa la collation por omisión del servidor, que es la misma en 11.8 y en 12.3. Las tablas fijan `utf8mb4_unicode_ci` explícitamente (las 30). El importador compara columnas, enteros y fechas, no literales de texto, así que no le afecta.
  - **Funciones:** `START TRANSACTION WITH CONSISTENT SNAPSHOT, READ ONLY`, `CAST(… AS CHAR)`, `CONV`, `MD5`, `TIMESTAMPDIFF` e `information_schema` funcionan igual en las dos versiones.
  - **Comprobado en la prueba real:** la carga, la cuenta `lector` (`mysql_native_password` en las dos versiones), las correcciones, los problemas, las huellas, los tiempos y la memoria salieron iguales en 11.8.6 y en 12.3.4.
- **Cargar el volcado en MariaDB (cualquiera de las dos versiones):**
  - el volcado no usa sintaxis de 12.x, todas las tablas son `InnoDB` con `utf8mb4_unicode_ci` y no trae la línea de «sandbox» de `mariadb-dump`;
  - la sentencia `INSERT` más grande pesa unos 52 KB, muy por debajo de `max_allowed_packet`;
  - hay que cuidar dos cosas, que no dependen de la versión: el `DEFINER` del PROCEDURE y la FK que falla por la huérfana (ver la prueba).
- **Recomendación:** subir `legacy-db` de `compose.dev.yml` a `mariadb:12.3.4`, para que las pruebas del importador corran contra la versión de producción. La prueba no encontró diferencias, así que no es urgente. Cambiar la versión obliga a `down -v` de `legacy-db`.

## Propuesta de prueba real

> **Se ejecutó el 2026-12-14**, con los ajustes que pedían los permisos de la sesión: un proyecto de `docker compose` en el scratchpad, en lugar de `docker run`, y `cargo run --config` para las URL. El resultado está en «Prueba real (2026-12-14)». Esta sección queda como guía para repetirla a mano.

**Objetivo:** correr `tracker-api importar completo` (e `incremental`) contra estos datos sin tocar `legacy-db`, `db` ni sus volúmenes, que usan las pruebas y el implementer.

**Cómo:** contenedores aparte, con otros nombres y puertos y los datos en `tmpfs`. Al pararlos, los datos personales desaparecen. Todo fuera del repo, salvo leer `db/migrations`. Lo corre el humano o el agente con su permiso. No hace falta `compose.dev.yml`.

```bash
# 0. Carpeta privada fuera del repo y copia sin el PROCEDURE (el DEFINER es un
#    usuario de Hostinger que no existe aquí). Se borra el bloque DELIMITER $$ … DELIMITER ;
install -d -m 700 ~/tracker-volcado
VOLCADO="$HOME/Descargas/<nombre del volcado>.sql"
COPIA="$HOME/tracker-volcado/bitacora_dev.sql"
sed '/^DELIMITER \$\$/,/^DELIMITER ;/d' "$VOLCADO" > "$COPIA"
grep -c 'PROCEDURE' "$COPIA"        # debe dar 0
grep -c '^CREATE TABLE' "$COPIA"    # debe dar 30
CLAVE=$(openssl rand -hex 12)       # clave local de usar y tirar

# 1. MariaDB aparte: la versión de legacy-db, puerto 3308, datos en RAM.
#    (Variante: repetir con mariadb:12.3.4, la versión de producción en Hostinger.)
docker run -d --rm --name tracker-volcado-maria \
  -e MARIADB_ROOT_PASSWORD="$CLAVE" -e MARIADB_DATABASE=bitacora_dev -e TZ=America/Mexico_City \
  --tmpfs /var/lib/mysql:rw,size=1g -p 127.0.0.1:3308:3306 mariadb:11.8.6
until docker exec tracker-volcado-maria healthcheck.sh --connect --innodb_initialized; do sleep 2; done
# El volcado trae su propio SET time_zone = "+00:00": los TIMESTAMP (en UTC) entran bien. No quitarlo.
# Sin foreign_key_checks = 0, el ADD CONSTRAINT de seguimiento_incidencias falla por la huérfana
# (id 15) y el cliente se detiene. Con las comprobaciones apagadas quedan las 37 FK y la huérfana,
# igual que en Hostinger.
docker exec -i -e MYSQL_PWD="$CLAVE" tracker-volcado-maria mariadb -uroot \
  --init-command="SET SESSION foreign_key_checks = 0" bitacora_dev < "$COPIA"
docker exec -e MYSQL_PWD="$CLAVE" tracker-volcado-maria mariadb -uroot -N -e \
  "SELECT COUNT(*) FROM information_schema.REFERENTIAL_CONSTRAINTS WHERE CONSTRAINT_SCHEMA = 'bitacora_dev'"   # debe dar 37
# Cuenta con solo SELECT, como pide R4 (sin host explícito equivale a cualquier host).
docker exec -e MYSQL_PWD="$CLAVE" tracker-volcado-maria mariadb -uroot -e \
  "CREATE USER lector IDENTIFIED BY '$CLAVE'; GRANT SELECT ON bitacora_dev.* TO lector;"

# 2. PostgreSQL aparte, con la misma imagen de desarrollo (PostGIS + sqlx-cli), puerto 5434.
#    Desde la raíz del repo. Si la imagen no existe: docker build -t tracker-db-dev:18-3.7 db/dev
docker run -d --rm --name tracker-volcado-pg \
  -e POSTGRES_USER=tracker -e POSTGRES_PASSWORD="$CLAVE" -e POSTGRES_DB=volcado \
  --tmpfs /var/lib/postgresql:rw,size=2g \
  -v "$PWD/db/migrations:/migraciones:ro" -p 127.0.0.1:5434:5432 tracker-db-dev:18-3.7
docker exec tracker-volcado-pg aplicar-migraciones   # espera a PostgreSQL y aplica 0001 y 0002 en la base volcado

# 3. Importador. Las URL siguen el formato de .env.example (líneas 9 y 13) con puerto 5434 y base
#    volcado (usuario tracker) y puerto 3308 y base bitacora_dev (usuario lector), con $CLAVE.
#    El entorno manda sobre .cargo/config.toml (force = false), así que no se toca ningún archivo.
cd api && cargo build --release
export DATABASE_URL=…  LEGACY_DATABASE_URL=…
/usr/bin/time -v target/release/tracker-api importar completo --reporte ~/tracker-volcado/corrida-1.json
```

**Corridas esperadas y cómo avanzar.** Todo se hace **solo en las copias de usar y tirar**; nunca en Hostinger ni en las bases de desarrollo.

1. **Corrida 1:** código 2, con los 11 avisos de esquema de la predicción.
2. **Simular la decisión de A.**
   - En la copia de MariaDB:
     - `RENAME TABLE backup_cierre_caida_20260930_viajes TO migracion_backup_cierre_caida_20260930_viajes, backup_cierre_caida_20260930_tramos TO migracion_backup_cierre_caida_20260930_tramos;`. Así las excluye la regla actual.
     - `DROP TABLE contacto_correos, contacto_telefonos;`, que están vacías.
   - En la copia de PostgreSQL, simular la `0003` con `ALTER TABLE … ADD COLUMN …` nullable para las 7 columnas de A:
     - `usuario_tabs.created_at timestamptz`;
     - `despachos.created_by bigint`;
     - `despacho_origen_destino.cliente_id bigint` y `despacho_id bigint`;
     - `informes_guardados.created_at timestamptz`;
     - `contactos.departamento varchar(150)`;
     - `migration_map.migrated_at timestamptz`.
3. **Corrida 2:** código 2, con los 2 problemas (`texto_largo` del id 4 y `huerfana` del id 15) y las 9 correcciones (a).
4. **Simular la decisión de los 2 casos.**
   - En la copia de PostgreSQL: `ALTER TABLE seguimiento_incidencias ALTER COLUMN direccion TYPE text;`.
   - En la copia de MariaDB: `DELETE FROM seguimiento_incidencias WHERE id = 15;`. Es lo que habría hecho la FK `CASCADE`.
5. **Corrida 3:** se espera código 0. Anotar la duración y la memoria máxima (`/usr/bin/time -v`).
6. **Corridas 4 y 5:** `importar incremental` dos veces. Las dos deben dar código 0 y dejar las mismas filas y huellas (R23). Anotar cuánto tarda la recarga de `import_lote_errores`.
7. **Variante opcional:** repetir con `mariadb:12.3.4` para descartar diferencias de versión.

**Cierre:**

```bash
docker stop tracker-volcado-maria tracker-volcado-pg   # --rm + tmpfs: no quedan datos
shred -u "$COPIA"                                      # y decidir qué hacer con el original de Descargas
```

- Los JSON de `--reporte` no traen valores de filas (R15). Revisados con `grep`, pueden ir a `progress/`.
- Si la corrida 3 da código 3, el reporte dice qué tabla no cuadró. Revisar primero las 16 fechas implausibles de `viaje_tramos` y `despachos`.

## Prueba real (2026-12-14)

Se ejecutó con permiso del humano. Como el volcado es de producción, **vale como prueba contra producción**. No se imprimió ni se anotó ningún valor de fila: solo códigos, conteos, tiempos, memoria, nombres e ids.

### Entorno

- **Aislamiento:**
  - un proyecto de Compose aparte, `tracker-volcado`, con el compose en el scratchpad de la sesión (fuera del repo);
  - servicio `maria` en `127.0.0.1:3308`: primero `mariadb:11.8.6`, después `mariadb:12.3.4`;
  - servicio `pg` en `127.0.0.1:5434`, con `tracker-db-dev:18-3.7`;
  - los datos de los dos, en `tmpfs`.

  Las bases de `compose.dev.yml` (5433 y 3307) no se tocaron: siguieron arriba, sanas y con el mismo tiempo de actividad.
- **Origen:**
  - la copia del volcado sin el bloque del PROCEDURE: 30 `CREATE TABLE`, 1 023 `INSERT` y 0 rutinas;
  - se cargó con `mariadb --init-command='SET SESSION foreign_key_checks=0' -e 'source …'`. Quedaron 30 tablas, las 37 FK, 457 857 filas en `import_lote_errores` y 1 huérfana;
  - en 12.3.4 se probó también la carga sin apagar las FK: **error 1452** en `fk_seguimiento_incidencias_seguimiento`, como se predijo;
  - la cuenta `lector` solo tiene `SELECT` sobre la base. Su plugin es `mysql_native_password`, en las dos versiones.
- **Destino:** base `volcado`, migrada con `aplicar-migraciones` (sqlx-cli: `0001` y `0002`).
- **Comandos.** Las URL llevan la clave local de usar y tirar, que aquí se omite:

  ```text
  # <url-pg>: postgres, usuario tracker, 127.0.0.1:5434, base volcado
  # <url-maria>: mysql, usuario lector, 127.0.0.1:3308, base bitacora_dev
  cargo run --release --manifest-path api/Cargo.toml \
    --config 'env.DATABASE_URL="<url-pg>"' \
    --config 'env.LEGACY_DATABASE_URL="<url-maria>"' \
    -- importar <completo|incremental> --reporte <scratchpad>/corrida-N.json
  # duración y memoria máxima (VmHWM), con las mismas --config:
  cargo run --release … --example medir_importador -- <modo> --base bitacora_dev --destino volcado
  ```

  `--config 'env.X={value=…,force=true}'` no funciona: Cargo no acepta una tabla en línea, ni la mezcla con el valor de texto de `.cargo/config.toml`. Con el valor como texto sí funciona, porque no hay ninguna variable real en el entorno.
- **Medición:** cada corrida se hizo con el binario, que da el código, el JSON y la duración por `inicio`/`fin`, y se repitió con `medir_importador`, que da la duración y la memoria. Los dos resultados coinciden.

### SQL temporal aplicado (solo en las copias desechables)

- **Antes de la corrida 2.**
  - En MariaDB, para simular la lista de exclusiones, las 4 tablas pasan a tener el prefijo que ya se excluye:

    ```sql
    RENAME TABLE backup_cierre_caida_20260930_tramos TO migracion_backup_cierre_caida_20260930_tramos,
                 backup_cierre_caida_20260930_viajes TO migracion_backup_cierre_caida_20260930_viajes,
                 contacto_correos TO migracion_backup_contacto_correos,
                 contacto_telefonos TO migracion_backup_contacto_telefonos;
    ```

    La propuesta decía `DROP TABLE` para `contacto_*`. Renombrarlas equivale a excluirlas y no borra nada.
  - En PostgreSQL, para simular una `0003` mínima, en una transacción:

    ```sql
    ALTER TABLE usuario_tabs ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();
    ALTER TABLE despachos ADD COLUMN created_by bigint NULL
      CONSTRAINT fk_despachos_created_by REFERENCES usuarios (id) ON DELETE SET NULL;
    ALTER TABLE despacho_origen_destino
      ADD COLUMN cliente_id bigint NULL
        CONSTRAINT fk_origen_destino_cliente REFERENCES clientes (id) ON DELETE RESTRICT,
      ADD COLUMN despacho_id bigint NULL
        CONSTRAINT fk_origen_destino_despacho REFERENCES despachos (id) ON DELETE SET NULL,
      ADD CONSTRAINT uq_origen_destino_despacho_id UNIQUE (despacho_id);
    ALTER TABLE informes_guardados ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();
    ALTER TABLE contactos ADD COLUMN departamento varchar(150) NULL;
    ALTER TABLE migration_map ADD COLUMN migrated_at timestamptz NULL DEFAULT now();
    ```

- **Antes de la corrida 3.**
  - En PostgreSQL: `ALTER TABLE seguimiento_incidencias ALTER COLUMN direccion TYPE text;`
  - En MariaDB: `DELETE FROM seguimiento_incidencias WHERE id = 15;`, que es lo que habría hecho la FK `CASCADE`. Borró 1 fila.
- **En 12.3.4:** el mismo `RENAME` antes de la corrida 6 y el mismo `DELETE` antes de la 7. PostgreSQL conservó los dos `ALTER`.

### Corridas

| # | Origen | Qué se aplicó antes | Modo | Código | Filas en PostgreSQL | Duración (binario / medidor) | Memoria máx. | Qué la detuvo |
|---|---|---|---|---|---|---|---|---|
| 1 | 11.8.6 | nada | `completo` | **2** | 0 (no escribe) | 0,0 s / 0,0 s | 6 MiB | Esquema: los **11 avisos que bloquean predichos**, sin uno de más ni de menos (4 tablas desconocidas y 7 columnas desconocidas). Además, los 14 avisos que no bloquean. No llegó a leer filas |
| 2 | 11.8.6 | `RENAME` + `0003` mínima | `completo` | **2** | 0 (revierte) | 2,0 s / 2,3 s | 28 MiB | Datos: `texto_largo` en `seguimiento_incidencias.direccion`, id 4 (326 contra 255), y `huerfana` en `seguimiento_incidencias.seguimiento_id`, id 15 (`fk_seguimiento_incidencias_seg`). Además, 9 correcciones R14 (a): `tramos_catalogo.etiqueta` 5, `firma_ruta` 1 y `viaje_tramos.instrucciones` 3 |
| 3 | 11.8.6 | `direccion` como `text` + borrar el id 15 | `completo` | **0** | 480 911 | 6,0 s / 6,1 s | 29 MiB | nada: las **29 huellas cuadran** |
| 4 | 11.8.6 | nada | `incremental` | **0** | 480 911 | 5,0 s | — | nada: 0 insertadas, actualizadas y borradas en las 29 tablas, y huellas cuadran |
| 5 | 11.8.6 | nada | `incremental` | **0** | 480 911 | 4,9 s | 23 MiB | nada: igual que la 4 (R23) |
| 6 | 12.3.4 | carga nueva + `RENAME` (sin borrar el id 15) | `completo` | **2** | 0 (revierte) | 2,4 s | 28 MiB | Datos: solo la huérfana id 15, porque `direccion` ya era `text`. Las mismas 9 correcciones |
| 7 | 12.3.4 | borrar el id 15 | `completo` | **0** | 480 911 | 7,0 s / 6,4 s | 27 MiB | nada: las 29 huellas cuadran |
| 8 | 12.3.4 | nada | `incremental` | **0** | 480 911 | 4,8 s | 22 MiB | nada: 0 cambios, huellas cuadran |

Comparación: con el volumen sintético (`docs/stack.md` §6.3) el `completo` tardó 18,8 s y llegó a 31 MiB.

**Filas por tabla** en las corridas 3 y 7. Los conteos de origen y de PostgreSQL son iguales en todas las tablas:

| Tabla | Filas | Incremental | | Tabla | Filas | Incremental |
|---|---:|---|---|---|---:|---|
| `import_lote_errores` | 457 857 | recarga | | `usuario_tabs` | 180 | recarga |
| `viaje_tramos` | 6 847 | `updated_at` | | `unidades` | 172 | recarga |
| `viajes` | 5 317 | `updated_at` | | `operadores` | 83 | `updated_at` |
| `despachos` | 3 875 | recarga | | `usuarios` | 27 | `updated_at` |
| `numeros_emergencia_estado` | 2 029 | recarga | | `viaje_reaperturas` | 27 | recarga |
| `tramos_catalogo` | 1 689 | `updated_at` | | `usuario_clientes` | 25 | recarga |
| `despacho_lectores` | 1 053 | recarga | | `directorio_monitoreo` | 16 | `updated_at` |
| `viaje_incidencias` | 787 | recarga | | `clientes` | 13 | `updated_at` |
| `seguimiento_despacho` | 523 | `updated_at` | | `despacho_origen_destino` | 13 | `updated_at` |
| `import_lotes` | 360 | recarga | | `solicitudes_edicion_tramo` | 11 | recarga |
| `seguimiento_incidencias` | 4 | recarga | | `import_plantillas_excel` | 2 | `updated_at` |
| `informes_guardados` | 1 | recarga | | `contactos`, `migration_map`, 4 de notificaciones | 0 | recarga |

Son 480 911 filas en total: las 480 953 del volcado, menos las 41 de las 3 tablas de respaldo y la huérfana borrada.

### Comprobaciones posteriores en PostgreSQL (conteos)

- **Identidades (R10):** en las 10 tablas revisadas, el siguiente `id` es igual al `AUTO_INCREMENT` del origen: `clientes` 23, `despachos` 3969, `import_lote_errores` 457858, `import_plantillas_excel` 93, `operadores` 84, `seguimiento_despacho` 1831, `tramos_catalogo` 3734, `unidades` 1582, `viajes` 5760 y `viaje_tramos` 7940. En 4 de ellas ese valor es mayor que `max(id) + 1`.
- **`created_at` inventados (aviso R6):** todas las filas de las dos tablas a las que les falta `created_at` en el origen recibieron la hora de la importación: las 4 de `seguimiento_incidencias` y las 13 de `despacho_origen_destino`. En `usuario_tabs`, con la columna añadida, las 180 filas conservaron la fecha del origen.
- **Fechas raras, conservadas tal cual:**
  - 285 centinelas de 1970 en `tramos_catalogo.ultima_vez_usada`;
  - en `viaje_tramos`, 10 filas con un año menor que 1000 (son 11 valores, porque una fila tiene dos) y 4 filas posteriores a 2027.

  Las huellas cuadran, así que el riesgo de la corrida 3 de la predicción no se materializó.
- **`importador_corridas` (R22):** registró también las corridas fallidas. En la fase con 11.8.6 quedaron 4 `completo` con código 2, 2 `completo` con código 0 y 2 `incremental` con código 0.
- **Incremental:**
  - 10 tablas van por `updated_at` y 19 por recarga, como se predijo;
  - la recarga de `import_lote_errores` relee las 457 857 filas, pero no reescribe ninguna si no cambiaron;
  - toda la corrida tarda unos 5 s.

### Limpieza

- Se corrió `docker compose -p tracker-volcado … down -v`. No queda ningún contenedor, red ni volumen del proyecto: `docker compose ls -a` ya no lo lista y `volumes` sale vacío.
- Se borraron del scratchpad la copia del volcado (con `shred`), los 5 reportes JSON, la clave, el compose, el SQL temporal y todos los scripts y salidas del análisis del volcado.
- El original de `Descargas` no se tocó.
- Queda en Docker la imagen `mariadb:12.3.4` (sin datos), que se descargó para la variante.

### Conclusiones para la feature de alineación del esquema

1. **Contra producción, el camino a código 0 está comprobado y es corto.** Basta con cuatro cosas:
   - la lista de exclusiones en R5 (`backup_cierre_caida_*` y `contacto_*`);
   - una `0003` con las 7 columnas, tal como se aplicaron arriba;
   - `seguimiento_incidencias.direccion` como `text`;
   - una decisión sobre la huérfana id 15.

   Con eso, `completo` e `incremental` terminan con código 0 y todas las huellas cuadran, en 11.8.6 y en 12.3.4.
2. **El importador no necesita cambios de código para la `0003`.** Aceptó sin más las FK nuevas (`SET NULL` y `RESTRICT`) y la única nueva sobre `despacho_id`. `destino::leer_esquema` lee de `pg_constraint` y `pg_index` las FK y las únicas, y las usa en sus comprobaciones de huérfanas y duplicados.
   - **Una salvedad:** esa consulta descarta las únicas parciales y las de expresión (`indpred IS NULL AND indexprs IS NULL`, en `api/src/importador/destino.rs`). Si la `0003` pone el nombre de operador como única parcial (`WHERE activo`), R13 no la revisa. Un choque no aparecería como problema con su id y código 2: PostgreSQL lo rechazaría al insertar, y la corrida terminaría con código 1 (SQLSTATE 23505). Hoy no hay choques, pero la feature debe decidir si amplía R13 a esas únicas o si usa una única completa.
3. **Hay que decidir qué hacer con los `created_at` que el origen no tiene.** Hoy se llenan con la hora de la importación, un dato falso: 4 filas en `seguimiento_incidencias` y 13 en `despacho_origen_destino`, y lo mismo pasaría en `contactos` y `migration_map` si tuvieran filas. Recomiendo quitarlos, o dejarlos `NULL` sin `DEFAULT`, en la misma `0003`.
4. **Los ensanches de B no se probaron, porque los datos actuales no los necesitan.** Conviene incluirlos de todos modos, para que una fila larga no pare la convivencia de lectura.
5. **Las restricciones pendientes tampoco se probaron** (`uq_viaje_tramo`, la única de `legacy_key`, `fk_viajes_created_by` y el nombre de operador). Según el análisis de datos, los admiten. Si entran en la `0003`, basta una corrida más de esta prueba para confirmarlo.
6. **La huérfana id 15 parará cada corrida hasta que se decida qué hacer con ella.** Si se borra en producción, conviene revisar antes, en el mismo momento, que no haya otras nuevas.
7. **Para repetir esta prueba, o para cargar una copia de producción en desarrollo,** hay que cargar con `foreign_key_checks = 0` y sin el PROCEDURE.
8. **`legacy-db` de desarrollo corre 11.8.6 y producción 12.3.4.** No se vio ninguna diferencia, pero conviene igualarlas (pregunta 9).
9. **Una fuente de paridad de esquema.** Las pruebas `esquema_paridad` comparan contra `01_schema.sql`, que no se parece a producción. La feature podría guardar en el repo la estructura de producción, sin datos y sin el `DEFINER`, como referencia de paridad. Eso es una decisión del humano.

## Preguntas para el humano

1. ~~¿Producción tiene esta misma estructura?~~ **Resuelta:** este volcado es de producción. No hace falta otro.
2. **¿Se pueden excluir del importador los respaldos (`backup_cierre_caida_*`) y `contacto_correos`/`contacto_telefonos`?**
   - **Recomiendo** sí, con una lista explícita de exclusiones y su motivo. Es un cambio a R5, que hoy solo nombra `migracion_backup_*`.
3. **¿Se escribe una migración `0003` que alinee PostgreSQL con la base real?**
   - Contenido: las 7 columnas de A, las longitudes de B, `contactos` y `migration_map` con su forma real, y quitar los `created_at` inventados de E.
   - **Recomiendo** sí, en el alcance de la respuesta 3 (lo que impide importar más lo que lo impediría con una fila larga).
   - Falta decidir en qué feature va: ¿una nueva, o dentro de `migracion-convivencia-lectura`?
4. **¿Qué se hace con los 2 casos de datos?**
   - (a) **La dirección de 326 caracteres:** recomiendo ensanchar `seguimiento_incidencias.direccion` a `text`, como el origen.
   - (b) **La incidencia huérfana id 15:** recomiendo que el humano la borre en producción, que es lo que habría hecho la FK `CASCADE`. El importador nunca escribe en el origen, y mientras la fila siga ahí, cada corrida termina con código 2. La alternativa, sin tocar producción, es una regla de importación que la omita, y eso es un cambio de spec.
5. **¿Se añaden ya las restricciones que los datos admiten?**
   - Son `uq_viaje_tramo`, la única de `legacy_key`, `fk_viajes_created_by` y el nombre único de operador. Para el operador, ¿completo, como en el origen, o solo entre activos, como valida el PHP?
   - **Recomiendo** las tres primeras tal cual y el operador solo entre activos.
6. **¿`import_lote_errores` se importa completa, se excluye o solo crece por `id`?**
   - **Recomiendo** excluirla, porque nadie la lee y es el 95 % de las filas. Se decide en `migracion-convivencia-lectura`.
7. ~~¿Corremos la prueba real?~~ **Hecha** (ver abajo); ya se borraron la copia y los reportes. Queda una pregunta: **¿qué se hace con el archivo original de `Descargas`?** Es una copia completa de producción, con correos, nombres, teléfonos y hashes de contraseña. Recomiendo borrarlo o guardarlo cifrado.
9. **¿Se sube `legacy-db` de `compose.dev.yml` a `mariadb:12.3.4`,** la versión de producción? Recomiendo sí, sin urgencia (ver «Versión»).
8. **¿Se corrigen en origen las 16 fechas implausibles** de `viaje_tramos` y `despachos`, o se dejan, ya que se importan igual?
   - **Recomiendo** dejarlas y listarlas por id para el equipo de monitoreo.

## Fuentes externas

- [MariaDB 12.3 Changes and Improvements](https://mariadb.com/docs/release-notes/community-server/12.3/mariadb-12.3-changes-and-improvements/)
- [Fedora: Changes/MariaDB 12.3](https://fedoraproject.org/wiki/Changes/MariaDB_12.3)
- [MariaDB Server 12.3 LTS Released](https://mariadb.org/mariadb-server-12-3-lts-released/)
