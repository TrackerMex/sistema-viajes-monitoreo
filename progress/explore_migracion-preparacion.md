# explore: migracion-preparacion (R4)
Fecha: 2026-12-11 15:43 CST · Base comparada: `legacy/bitacora/docker/db/01_schema.sql` (bitacora `e642ebd`, rama `feat/paginacion-notificaciones`) · Planificador `9589aa6` (`main`).

Las rutas de archivo son relativas a `legacy/`. Las líneas son las de esos commits.

## Resumen

- Hay **12 diferencias** entre lo que el PHP lee o escribe y `01_schema.sql`: **1 tabla** (`operadores`) y **11 columnas** (`unidades.operador_id`, 4 `despachos.planificador_*`, 2 de papelera en `despachos`, `directorio_monitoreo.legacy_key`, `clientes.permite_viajes_simultaneos` y 2 de historial en `tramos_catalogo`).
- **Todas salen del Planificador.** El PHP de Bitácora no tiene ninguna diferencia con `01_schema.sql`, lo cual tiene sentido porque ese esquema se reconstruyó a partir de él. Bitácora no lee ninguna de las 12 diferencias.
- Hay 4 columnas que el propio PHP crea al vuelo con `ALTER TABLE` (`despachos.planificador_*`), así que su tipo es exacto. De las demás, 4 se usan sin respaldo: si faltaran, la acción fallaría con 500 (`operador_id`, papelera de `despachos`, `legacy_key`). Las 3 restantes son opcionales en el código (`db_columns_exist`), así que su existencia en producción tiene confianza media.
- Hay además **diferencias de tipo y de restricciones** entre `planificador/migracion_viajes.sql` (el DDL original de `viajes` y `viaje_tramos`) y `01_schema.sql`: `ruta VARCHAR(500)` frente a 100, una UNIQUE en `(viaje_id, tramo_numero)` y la FK `created_by_usuario_id`. No son columnas nuevas, pero afectan a R1 y R2. Ver la sección aparte.

## Cómo se verificó

- Leí completos `planificador/src/api/viajes.php` (4320 líneas) y `planificador/src/api/planificador.php`. `sheets.php` y `test.php` no tocan la base.
- Escribí scripts (en el scratchpad, no en el repo) que parsean `01_schema.sql` y comparan contra todo el PHP de los dos repos. Comparan las columnas de cada `INSERT INTO t (…)`, las de cada `UPDATE t SET …`, cada `alias.columna` resuelto dentro de su sentencia, las columnas de sentencias de una sola tabla y las tablas desconocidas en `FROM/JOIN/INTO/UPDATE`. Resultado: solo aparecieron hallazgos del Planificador.
- El SQL dinámico lo revisé a mano: las columnas en arreglos PHP de `importar_viajes.php` 590-730, `bitacora/src/api/viajes.php` 1005-1050 y 644-700, y `planificador/src/api/viajes.php` 1632-1720, 2132-2195 y 2580-2620. No hay diferencias.
- Revisé todas las comprobaciones de existencia (`db_table_exists`, `db_columns_exist`, `SHOW COLUMNS`, `SHOW TABLES`, `INFORMATION_SCHEMA`) y todos los `.sql` de `bitacora/src/migracion/` y `planificador/migracion_viajes.sql`.
- Busqué en el historial git de los dos submódulos (`git log -S`). No existe ningún DDL de `operadores`, `operador_id`, `permite_viajes_simultaneos` ni `origen_tipo`: se crearon a mano en producción.

## Hallazgos

| # | tabla | columna | tipo deducido | nulabilidad / default | origen (archivo:línea) | repos | confianza |
|---|---|---|---|---|---|---|---|
| 1 | `operadores` | tabla completa | ver sección `operadores` | — | INSERT `planificador/src/api/viajes.php:4071`; SELECT 843, 2159, 4005, 4057, 4109, 4130, 4172, 4203; UPDATE 4160, 4222; `db_table_exists` 835, 2150, 3999 | solo Planificador | alta |
| 2 | `unidades` | `operador_id` | INT UNSIGNED (bind `i`), FK probable a `operadores.id` | NULL, default NULL («null = sin asignar», comentario borrado en el historial del commit 3c05c58; el INSERT pasa NULL si no hay operador) | INSERT/ON DUP `planificador/src/api/viajes.php:701` y 708; UPDATE 2187; SELECT 2246 | solo Planificador | alta |
| 3 | `despachos` | `planificador_creado_at` | DATETIME | NULL DEFAULT NULL (DDL literal en el código) | `ALTER` `planificador/src/api/viajes.php:138` y `planificador/src/api/planificador.php:247`; INSERT `NOW()` viajes.php:628 y planificador.php:893; SELECT viajes.php:2336, 2520 y planificador.php:690 | solo Planificador | alta |
| 4 | `despachos` | `planificador_editado_at` | DATETIME | NULL DEFAULT NULL (DDL literal) | `ALTER` viajes.php:139 y planificador.php:248; UPDATE `NOW()` viajes.php:2747; SELECT 2520, 2771 y planificador.php:690 | solo Planificador | alta |
| 5 | `despachos` | `planificador_editado_por_usuario_id` | INT(10) UNSIGNED (bind `i`); el ALTER no crea FK | NULL DEFAULT NULL (DDL literal) | `ALTER` viajes.php:140 y planificador.php:249; UPDATE viajes.php:2748 (nadie la lee) | solo Planificador | alta |
| 6 | `despachos` | `planificador_campos_editados` | TEXT con un arreglo JSON de nombres de campo | NULL DEFAULT NULL (DDL literal); quien la lee trata NULL como `"[]"` | `ALTER` viajes.php:141 y planificador.php:250; UPDATE viajes.php:2749; SELECT 2521, 2772 y planificador.php:691 | solo Planificador | alta |
| 7 | `despachos` | `eliminado_por_usuario_id` | INT UNSIGNED (bind `i`, id del usuario), igual que en `viajes` y `viaje_tramos` | NULL (solo se llena al borrar) | UPDATE `planificador/src/api/viajes.php:2840` (eliminar_despacho) y 2980 (eliminar_registro) | solo Planificador | alta (sin respaldo; la UI llama las dos acciones) |
| 8 | `despachos` | `eliminado_motivo` | VARCHAR(255)? (bind `s`); la longitud sale por analogía con `viajes.eliminado_motivo` | NULL (`null_if_empty`) | UPDATE viajes.php:2840 y 2980 | solo Planificador | alta (columna) / media (longitud) |
| 9 | `directorio_monitoreo` | `legacy_key` | VARCHAR(190)? El PHP la corta a 190, el límite de índice utf8mb4: indica que está indexada. Valor: `cliente_id\|lower(correos o telefonos o nombre)` | NULL probable para filas viejas; el Planificador siempre la llena | INSERT `planificador/src/api/planificador.php:1029-1031` (`ON DUPLICATE KEY UPDATE`, armada en 1022-1026) | solo Planificador (es el único que escribe `directorio_monitoreo`; Bitácora solo lee) | alta (columna) / media (UNIQUE, ver nota) |
| 10 | `clientes` | `permite_viajes_simultaneos` | TINYINT(1) / booleano (se lee con `!empty`) | NOT NULL DEFAULT 0 probable: si la columna falta, el código asume `false` | `db_columns_exist` `planificador/src/api/viajes.php:108`; SELECT 114; se usa en 829, 3121, 3394 | solo Planificador (ningún PHP la escribe: se pone a mano) | media (el código tolera que no exista) |
| 11 | `tramos_catalogo` | `origen_tipo` | VARCHAR o ENUM con valores `'historial'` y `'manual'` (el historial git muestra `: "manual"` como valor por omisión) | NOT NULL DEFAULT 'manual' probable: Bitácora (`importar_viajes.php:761`) y el camino de respaldo del Planificador (viajes.php:3546, 3970) insertan sin esta columna | INSERT `'historial'` `planificador/src/api/viajes.php:3468` y 3532; `db_columns_exist` 3437, 3508 | solo Planificador | media (columna) / baja (tipo y default) |
| 12 | `tramos_catalogo` | `ultima_vez_usada` | DATETIME (`NOW()`, `GREATEST(…,'1970-01-01')`) | NULL DEFAULT NULL (viajes.php:985 y 1440 insertan NULL) | INSERT viajes.php:3468, 3532; ON DUP 3472, 3541; SELECT 3724; `db_columns_exist` 3440, 3511, 3691 | solo Planificador | media (el código tolera que no exista) |

**Nota #9:** `ON DUPLICATE KEY UPDATE` sin pasar `id` solo actualiza si existe una clave única que incluya `legacy_key`, sea `UNIQUE(legacy_key)` o `UNIQUE(cliente_id, legacy_key)`. Sin esa clave, cada escritura duplicaría contactos. Por eso deduzco que la UNIQUE existe en producción, con confianza media.

**Nota #10-#12:** el commit `29dffa8` del Planificador («si falta operadores devuelve []; si tramos_catalogo no tiene columnas nuevas de historial usa una consulta compatible») muestra que hubo entornos sin estas columnas. Producción probablemente sí las tiene: el commit `2f71d70` de 2026-09-15 activó la política de viajes simultáneos y el `593a4fc` materializa el historial. Solo el volcado lo confirma.

## Tabla `operadores`

Solo la usa el Planificador (`planificador/src/api/viajes.php`, acciones `listar_operadores`, `crear_operador`, `actualizar_operador`, `eliminar_operador`, más la validación en `crear` y `actualizar_unidad`). Bitácora no la lee.

| columna | tipo deducido | nulabilidad / default | evidencia |
|---|---|---|---|
| `id` | INT(10) UNSIGNED AUTO_INCREMENT, PK | NOT NULL | `insert_id` en 4079; bind `i` en 4111 y 4205; mismo patrón que el resto de tablas |
| `cliente_id` | INT(10) UNSIGNED, FK → `clientes.id` | NOT NULL | bind `i` en 4073, se exige `> 0` en 4047, filtro de tenant en 844 y 4006 |
| `nombre` | VARCHAR(150)? Se copia a `unidades.operador` (VARCHAR(150)) en 863 y 2186, así que no debería ser más larga | NOT NULL; se recorta y no puede quedar vacío (4044-4052, 4125-4128) | INSERT 4071, UPDATE 4142 |
| `telefonos` | VARCHAR(255) o TEXT (texto libre, como `unidades.telefonos` VARCHAR(255)) | NULL (`null_if_empty` 4045, 4150) | INSERT 4071, UPDATE 4147-4151 |
| `activo` | TINYINT(1) / booleano | NOT NULL **DEFAULT 1**: el INSERT de 4071 no la pone y el listado (4006) filtra `activo = 1` | soft delete en 4222 |
| `created_at` | DATETIME o TIMESTAMP | NOT NULL DEFAULT CURRENT_TIMESTAMP (el INSERT no la pone; se lee en 4004) | |
| `updated_at` | DATETIME o TIMESTAMP | DEFAULT CURRENT_TIMESTAMP **ON UPDATE CURRENT_TIMESTAMP** (deducido: ningún UPDATE la toca y se lee en 4004) | aplica R3 |

Restricciones implícitas, impuestas por la aplicación y no vistas en DDL:

- **Nombre único por cliente entre activos.** Se valida en 4057 (alta) y 4130 (edición, `id <> ?`). Como el borrado es lógico, un operador borrado no bloquea su nombre, así que no puede ser `UNIQUE(cliente_id, nombre)` a secas. En PostgreSQL el equivalente es un índice único parcial `… WHERE activo`. Además, MariaDB compara `nombre = ?` con `utf8mb4_unicode_ci`, que ignora mayúsculas y acentos («José» = «JOSE»), así que aplica R7. No sabemos si producción tiene alguna UNIQUE: probablemente no.
- **Borrado solo lógico** (`activo = 0`, 4222). No hay `DELETE FROM operadores` en ningún PHP.
- **Pertenencia al cliente.** Un operador solo se asigna a unidades del mismo cliente (validado en 841-845 y 2157-2161). Se podría expresar como FK compuesta `(unidades.cliente_id, unidades.operador_id) → operadores(cliente_id, id)`, que exige `UNIQUE(cliente_id, id)` en `operadores`. Es una opción, no algo que haga producción.

FK que apunta a la tabla:

- **`unidades.operador_id` → `operadores.id`.** Deducida, sin DDL, con confianza media. Es nullable. Como `operadores` nunca se borra físicamente, el `ON DELETE` no se ejercita; `SET NULL` es lo coherente con «null = sin asignar». Al desactivar un operador, sus unidades conservan `operador_id` (4222 no las limpia).
- **Desnormalización a tener en cuenta:** `unidades.operador` (texto) guarda una copia del nombre al asignar (2184-2189, 863). Renombrar un operador (4142) no actualiza `unidades.operador`. `planificador.php:331` y `importar_viajes.php:631` escriben `unidades.operador` sin `operador_id`.

## Otras diferencias (no son columnas faltantes, pero tocan R1 y R2)

| qué | `01_schema.sql` | `planificador/migracion_viajes.sql` (DDL original que creó las tablas en prod, 2026-05-25) | confianza de que prod siga así |
|---|---|---|---|
| `viaje_tramos.ruta` | VARCHAR(100) | **VARCHAR(500)** | media. Si prod tiene datos de más de 100 caracteres, una columna PG de 100 los rechaza al importar |
| `viaje_tramos.tramo_numero` | INT UNSIGNED | TINYINT UNSIGNED | media (sin impacto en datos) |
| UNIQUE `viaje_tramos(viaje_id, tramo_numero)` | no (solo un KEY) | **`uq_viaje_tramo`** | media. El código es coherente con ella: `importar_viajes.php:689` comprueba antes de insertar, y el Planificador numera con MAX+1 |
| FK `viajes.created_by_usuario_id → usuarios` | no | **`fk_viajes_created_by`** ON DELETE SET NULL | media |
| `viajes.folio` | sin default | DEFAULT '' | baja (sin impacto) |
| Tabla `migracion_backup_corp_oj011_20260826` | omitida a propósito | creada por `bitacora/src/migracion/2026-08-26_consolidar_corp_oj011.sql:8`; ningún PHP la usa | alta de que existe en prod; recomiendo no migrarla |
| FKs de `import_plantillas_excel`, `import_lotes` e `import_lote_errores` | con FK a `clientes` / `import_lotes` | `bitacora/src/importaciones/importar_viajes.php:143-197` las crea al vuelo **sin FK** | baja. Si el importador corrió antes de la migración, prod no tiene esas FK |
| Forma real de `contactos` | el propio esquema dice «suposición razonable» | solo se usan `co.id` y `co.cliente_id` (`bitacora/src/migracion/limpiar_clientes_orfanos.php:29,36`) | baja. Las demás columnas son inventadas |

## Columnas del esquema que ningún PHP usa (dato, breve)

- Nunca aparecen en ningún PHP: `solicitudes_edicion_tramo.cancelled_at` y `tramos_catalogo.duracion_estimada_horas`.
- `contactos`: solo se usan `id` y `cliente_id`. `nombre`, `cargo`, `telefono`, `correo`, `notas`, `activo` y `created_at` no se usan.
- `numeros_emergencia_estado.id` no se lee (solo `estado`, `municipio` y `numero`).
- Timestamps que solo llena el DEFAULT y nadie lee: `created_at` y `updated_at` de `seguimiento_despacho`, `despacho_origen_destino`, `directorio_monitoreo` y `migration_map`; `created_at` de `despacho_lectores`, `seguimiento_incidencias` y `viaje_reaperturas`; `updated_at` de `notificaciones` y `notificaciones_estado`.
- Opcionales en el código pero ya presentes en el esquema, así que no requieren acción: `viaje_tramos.requiere_regreso_origen` y `regreso_origen_*`, `seguimiento_despacho.requiere_regreso_origen`, `despacho_origen_destino.lugar_carga`, `informes_guardados.created_by_usuario_id`, y las tablas `viaje_incidencias`, `solicitudes_edicion_tramo`, `tramos_catalogo` y `numeros_emergencia_estado`.

## Riesgos / dudas abiertas

1. **Volcado de estructura de producción.** Por R4, si existe, manda. Resolvería con certeza: el DDL real de `operadores` (longitudes, UNIQUE, FK y `ON DELETE`), si existe la FK `unidades.operador_id`, el tipo y default de `origen_tipo`, la UNIQUE de `directorio_monitoreo.legacy_key`, si existe `permite_viajes_simultaneos`, y cuál versión de `viaje_tramos` y `viajes` (tabla anterior) rige.
2. **Prueba de paridad (`design.md`).** Compara PG contra `legacy-db`, que se carga con `01_schema.sql`. Las 12 diferencias deben ir en la lista explícita del test. Si además se adopta `ruta VARCHAR(500)`, `uq_viaje_tramo` o `fk_viajes_created_by`, también deben ir ahí, porque `legacy-db` no los tiene.
3. **`ruta` de 100 frente a 500.** Para R2 («acepta los valores») conviene el tipo más ancho, o `text`. Lo decide el spec_author.
4. **FK de `operadores.cliente_id`.** ¿`ON DELETE CASCADE`, como `unidades` y `directorio_monitoreo`, o `RESTRICT`? No hay evidencia en el código.
5. **Nombre único de operador.** ¿Se lleva a la base como índice parcial, sin distinguir mayúsculas ni acentos (R7), o se queda como regla de aplicación? Producción probablemente no tiene la restricción y podría tener duplicados que rompan la importación.
6. **FKs de `despachos.planificador_editado_por_usuario_id` y `despachos.eliminado_por_usuario_id`.** Ninguna tiene FK conocida. Sus equivalentes en `viajes` y `viaje_tramos` tampoco la tienen en `01_schema.sql`; por coherencia, sugiero no añadirla.
7. **`permite_viajes_simultaneos`.** No hay UI que la escriba: se pone a mano en la base. Habrá que darle una pantalla de admin en una feature posterior.
8. **`migracion_backup_corp_oj011_20260826`.** Confirmar que queda fuera, igual que en `01_schema.sql`.

## Recomendación (sin implementarla)

- En `0001_base.sql`, añadir sobre el esquema traducido: la tabla `operadores` según la sección de arriba (R5), `unidades.operador_id` nullable con FK `ON DELETE SET NULL`, las 4 columnas `planificador_*` y las 2 de papelera en `despachos`, `directorio_monitoreo.legacy_key` (+ UNIQUE), `clientes.permite_viajes_simultaneos boolean NOT NULL DEFAULT false`, `tramos_catalogo.origen_tipo` (`DEFAULT 'manual'`) y `tramos_catalogo.ultima_vez_usada timestamptz NULL`.
- Copiar la tabla de hallazgos a `db/migrations/README.md` con su archivo:línea, como pide R4.
- Si llega el volcado de producción, compararlo con esta lista antes de cerrar R4. Las filas de confianza media o baja son las que pueden cambiar.
