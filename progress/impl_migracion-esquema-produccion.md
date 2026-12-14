# Implementación — migracion-esquema-produccion (id 22)

- **Rama:** `feat/migracion-esquema-produccion`, desde `main` (`37bf164`). Sin push.
- **Spec:** `specs/migracion-esquema-produccion/`, aprobada por el humano el 2026-12-14
  (respuestas 1 a 4 al final de `requirements.md`).
- **Orden:** el de `tasks.md`: R15, R1–R3, R4–R8, R14, R9–R12, R13 y la documentación.
- **Estado:** los 15 requisitos tienen prueba y commit en `traceability.md`, y no queda
  ninguna casilla abierta en `tasks.md`. **Falta un entregable:** la corrida real contra el
  volcado, que según `tasks.md` necesita el permiso del humano (ver «Dudas»).

## Datos de producción

- El volcado (`~/Descargas/u558294948_bitacora_dev.sql`, fuera del repo) se usó **una sola
  vez**, como entrada de `bash scripts/estructura-produccion <volcado>`, para generar
  `db/dev/produccion/estructura.sql`. La consola solo dio conteos: «30 tablas: 30 CREATE
  TABLE y 74 ALTER TABLE … Descartadas sin mostrarlas: 1023 sentencias INSERT y 1 bloques
  DELIMITER».
- `estructura.sql` (740 líneas) tiene 0 `INSERT`, 0 `@`, 0 `$2y$`, 0 `DEFINER` y 0
  `AUTO_INCREMENT=<n>`. Las 4 líneas con 7 o más dígitos seguidos son nombres de tabla con
  fecha (`backup_cierre_caida_20260930_*`, `migracion_backup_corp_oj011_20260826`). La prueba
  de R2 lo comprueba en cada corrida, y se revisó con grep antes de cada commit que tocó
  `db/dev/produccion/`.
- Los fixtures son inventados: `api/tests/fixtures/produccion/volcado_sintetico.sql`,
  `estructura_sintetica.sql` e `api/tests/fixtures/importador/produccion_sintetica.sql`, con
  correos de `example.com`. Ninguno sale de filas reales.
- No se leyó ni creó ningún `.env`.

## Qué se hizo, por requisito (con su rojo)

| R | Qué | Rojo |
|---|---|---|
| R15 | `legacy-db`, `legacy-db-fixtures` y el CI en `mariadb:12.3.4` | `cargo test --test entorno_dev`: 3 fallos, versión `11.8.6` |
| R1 | `scripts/estructura-produccion` (bash + `python3 -I`, ruta como argumento): lista blanca de `CREATE TABLE`/`ALTER TABLE`, sin contadores; se revisa con las reglas de R2 antes de escribir de forma atómica | código 127, el script no existía. 3 de 5 pruebas fallaron; las otras 2 pasaron en rojo solo porque falló bash |
| R2 | `db/dev/produccion/estructura.sql` y `maria::PRODUCCION` | compilación: «couldn't read … estructura.sql: No such file» |
| R3 | ningún archivo versionado es un volcado con datos; fixtures solo con `example.com` o `.local` | la prueba nombraba `volcado_sintetico.sql` (le faltaba la excepción) |
| R4 | `0003_esquema_produccion.sql`: 7 columnas, sus FK y su única; `contactos.nombre NOT NULL` | faltaban las 7 columnas, las 3 FK y la única; `contactos.nombre` admitía NULL |
| R5 | 18 ensanches, con `COLLATE ci_ai` donde ya estaba | 20 columnas más estrechas: las 18 de design y `migration_map.id`/`target_id` (ver «Desviaciones») |
| R6 | `DROP DEFAULT` y `DROP NOT NULL` en las 10 columnas | 6 columnas con `NOT NULL` y `DEFAULT`; el conjunto coincidía con las 10 de la lista |
| R7 | `uq_viaje_tramo`, `uq_directorio_monitoreo_legacy_key`, `uk_migration_map_source` (4 columnas), `uk_cliente_nombre … WHERE activo` | faltaban 4 y sobraba la de `migration_map` con 3 columnas |
| R8 | 5 FK nuevas y `fk_unidades_cliente` recreada con `RESTRICT` | 6 FK faltantes y `unidades.cliente_id` en `CASCADE` |
| R14 | prueba con el origen de desarrollo | con la `0003` apartada un momento: `left: [] right: [7 columnas]` |
| R9 | `catalogo::EXCLUSIONES` (patrón y motivo), aviso `tabla_excluida`; una excluida del catálogo cuenta como ausente | compilación (`TablaExcluida` no existía); después, código 2: «el esquema del origen no se puede importar sin una decisión» |
| R10 | omisión por FK `CASCADE` con cierre por dependencias; `depende_de_omitida`; verificación con `NOT IN` | código 2 por 3 huérfanas `CASCADE`; la de `RESTRICT` listaba `unidades {"id":"9"} huerfana` en vez de `viajes {"id":"9"} depende_de_omitida` |
| R11 | únicas parciales con su predicado en las dos ramas; aviso `unica_de_expresion`, que bloquea | código 1, «SQLSTATE 23505, restricción uk_cliente_nombre»; la de expresión, código 0 sin aviso |
| R12 | `conversion::fecha_implausible`, la lista `observaciones` y sus conteos | compilación (la función no existía); con un esqueleto: `None` en vez de `Some("anterior_a_2000")`, y `[]` en vez de las 3 observaciones |
| R13 | fixture `produccion_sintetica.sql` y la prueba de 3 corridas | compilación: falta el fixture (ver abajo) |

**R10, detalle.** `buscar_huerfanas` separa por FK: `SET NULL` a nulos, `CASCADE` se omite, y
`RESTRICT`, `NO ACTION` o `SET DEFAULT` son problema. El cierre busca en el snapshot, por cada
FK que apunta a una tabla con omitidas nuevas, las filas que la referencian, en tandas de
1 000 claves. Las de `RESTRICT` se juntan aparte y solo se reportan si al final no quedaron
omitidas también. Las omitidas no entran al paso. La huella, el conteo y el JSON del origen
las dejan fuera, y la condición `EXISTS` de la corrección (d) no cuenta a un padre omitido.
La prueba cubre:

- tres niveles de omisión (tramo e incidencia, por `CASCADE`);
- un `SET NULL` hacia un operador omitido;
- una clave compuesta (`usuario_clientes`, con tupla en el `NOT IN`);
- una fila que ya estaba en PostgreSQL y se omite en incremental (sale por R21).

**R13, cómo se corrió.**

- **Comando:** `cargo test --manifest-path api/Cargo.toml --test importador_produccion r13
  -- --nocapture`, contra las bases de desarrollo en `127.0.0.1`.
- **Sin credenciales de producción.** `BaseMaria` crea una base `imp_*` en `legacy-db` con
  `estructura.sql` y el fixture, y un usuario con solo `SELECT`.
- **Cobertura del fixture:**
  - 30 tablas con al menos una fila;
  - las 7 columnas de R4 con valor;
  - las 17 columnas de texto ensanchadas con la longitud de producción, o más de 255 en las
    que pasan a `text`;
  - `tab_index = 2147483647`.
- **Resultados de las 3 corridas:**

  | Corrida | Código | Tiempo (build de depuración) |
  |---|---|---|
  | `completo` | 0 | 246 ms |
  | `incremental` | 0 | 202 ms |
  | `incremental` | 0 | 200 ms |

- **En las tres corridas:**
  - las 29 huellas cuadran: 24 tablas con 1 fila y 5 vacías (las 4 `notificaciones*`, que
    producción no tiene, e `import_lote_errores`, excluida);
  - 6 avisos `tabla_excluida` y ninguno que bloquee;
  - 0 problemas y 0 correcciones;
  - `import_lote_errores` vacía en PostgreSQL;
  - las 10 columnas de R6 en NULL.
- **La segunda incremental:** 0 insertadas, 0 actualizadas y 0 borradas en las 29 tablas.

**R13, rojos después del rojo de compilación.** Los dos fueron errores míos, no del importador:

1. El fixture dejaba en NULL los totales de `informes_guardados`: código 2,
   `nulo_en_columna_obligatoria`. Producción no tiene ningún NULL ahí, y el análisis (C)
   decidió mantenerlos `NOT NULL`, así que corregí el fixture.
2. Una aserción no contaba las 4 tablas `notificaciones*`, que producción no tiene.

R13 no necesitó código nuevo: prueba juntos R4–R12.

## Commits (`main..HEAD`, del más viejo al más nuevo)

| Commit | Qué |
|---|---|
| `1afdc38` | chore: abre la feature (in_progress; del leader) |
| `0246794` | R15 |
| `2f5b724` | trazabilidad de R15 |
| `e780eca` | R1 |
| `c884dca` | trazabilidad de R1 |
| `4e03423` | R2 |
| `9aa9cb4` | trazabilidad de R2 |
| `5ed4c18` | R3 |
| `df1df00` | trazabilidad de R3 |
| `54b0a46` | R4 |
| `1a03229` | trazabilidad de R4 |
| `761a487` | R5 |
| `631cbfa` | trazabilidad de R5 |
| `936277e` | R6 |
| `4202f6f` | trazabilidad de R6 |
| `a76fec2` | R7 |
| `a09c2ad` | trazabilidad de R7 |
| `4692a8b` | R8 |
| `c11ba9f` | trazabilidad de R8 |
| `d2fbb07` | R14 |
| `ff03f2c` | trazabilidad de R14 |
| `2790ae6` | refactor: tipo `FilaUnica` (clippy `type_complexity` en la prueba de R7) |
| `0bb2c68` | R9 |
| `c80be2a` | trazabilidad de R9 |
| `0a63da0` | R10 |
| `6ba5962` | trazabilidad de R10 |
| `5f85a21` | R11 |
| `8d3f95e` | trazabilidad de R11 |
| `381044f` | R12 |
| `15b0493` | trazabilidad de R12 |
| `86cbc61` | R13 |
| `b59a05b` | trazabilidad de R13 |
| `8cb404c` | documentación: `db/migrations/README.md`, `docs/stack.md` §5, `docs/security.md` y `AGENTS.md` §9.4 |

## Pruebas aprobadas que cambiaron

**De la lista de design:**

- **`esquema_paridad.rs`.** En vez de tocar `COLUMNAS_EXTRA` (sigue con 12), le añadí una
  sección «Diferencias por producción» con estas listas:
  - `COLUMNAS_DE_PRODUCCION`;
  - `FORANEAS_DE_PRODUCCION`;
  - `ON_DELETE_DE_PRODUCCION`;
  - `UNICAS_DE_PRODUCCION`;
  - `UNICAS_REEMPLAZADAS`;
  - `NULIDAD_DE_PRODUCCION`;
  - las 18 entradas nuevas de `TIPOS_DISTINTOS`.
- **`entorno_dev.rs::r8_mariadb_es_11_8_6_…`.** Pasa a `r8_mariadb_es_12_3_4_…`.
- **`importador_esquema.rs::r5_las_tablas_migracion_backup_se_ignoran`.**
  - Cambió dos veces. En R4 pasó a admitir los avisos `columna_ausente` de las 7 columnas
    nuevas, que no bloquean: el origen de desarrollo no las tiene.
  - En R9 pasó a esperar los avisos `tabla_excluida` del respaldo y de
    `import_lote_errores`.
- **`importador_esquema.rs::r6_sin_las_columnas_del_planificador_…`.** La lista de columnas
  ausentes pasa a 18.
- **`importador_datos.rs::r12_valores_que_postgres_no_guarda_…`.** El texto largo pasa de
  `unidades.economico` a `unidades.operador` (160 caracteres contra un máximo de 150) y
  `tab_index` a 3 000 000 000.
- **`importador_datos.rs::r13_huerfanas_cascade_o_restrict_…`.** El tramo 500 se omite
  (`huerfana_omitida`) en vez de dar problema, y quedan 3 problemas en vez de 4.
- **Las pruebas que esperaban filas en `import_lote_errores`.** No había ninguna (lo revisé
  con grep).

**Fuera de la lista, con su motivo:**

- **`legacy_grabacion.rs::r15_compose_fixtures_…`.** Espera `mariadb:12.3.4` porque R15
  cambia `compose.fixtures.yml`.
- **`importador_datos.rs::r15_ni_el_reporte_ni_la_salida_…`.** Comparte la constante
  `VALORES_PROBLEMATICOS` con r12. Su expectativa no cambió.
- **`importador_produccion.rs::r14_…`.** Lo escribí en esta misma feature. En R9 pasó a
  admitir el aviso `tabla_excluida` de `import_lote_errores`.

## Desviaciones y decisiones que no estaban en la spec

1. **Dos excepciones más en R5:** `migration_map.id` y `target_id` son `BIGINT UNSIGNED` en
   producción y `bigint` aquí. Ensancharlos a `numeric` cambiaría la identidad por nada: los
   valores están muy lejos de 2⁶³. Están en `EXCEPCIONES_DE_ANCHO`, con su motivo.
2. **Las FK de `import_*` sí existen en producción,** aunque la spec las daba como solo de
   PostgreSQL. No hizo falta cambiar nada.
3. **No copié los índices no únicos de producción** (`idx_despachos_created_by`,
   `idx_origen_destino_cliente` e `idx_seguimiento_cliente`), porque la spec no los pide.
   Además, `idx_viaje_tramos_viaje_numero` queda redundante con `uq_viaje_tramo`.
4. **`Correccion` tiene un campo opcional `foranea`,** que solo lleva `huerfana_omitida`. Con
   `skip_serializing_if`, el JSON de las demás correcciones no cambia. En la salida estándar
   la línea dice «omisión R10», no «corrección R14 e».
5. **Las claves omitidas van al SQL como literales,** no como parámetros: los enteros tal
   cual, y lo demás como `CONVERT(X'…' USING utf8mb4)`. Así no hay inyección posible y la
   comparación es exacta.
6. **La recarga de R21** conserva las correcciones `huerfana_omitida`, que salen de todo el
   snapshot, y vuelve a observar las fechas de la tabla recargada.
7. **`verificacion::huellas` y `filas_canonicas`,** los diagnósticos que usan las pruebas, no
   buscan omisiones: con un origen con huérfanas `CASCADE`, cuentan todas las filas. Lo dice
   su documentación.
8. **R12, límites.** Una fecha sin hora se compara por día (`2027-12-31` es plausible). En
   una hora, una fracción después de `23:59:59` del 31 de diciembre ya es posterior. El
   centinela que se excluye es exactamente `1970-01-01 00:00:00` en
   `tramos_catalogo.ultima_vez_usada`. El resumen de `importador_corridas` lleva los conteos
   por tabla, columna y límite, sin claves.
9. **Tipo de commit.** R3, R13 y R14 van como `test(…)` porque solo traen pruebas o fixtures.
   La convención de `traceability.md` dice `feat(…)`.
10. **El rojo de R14** lo obtuve apartando la `0003` al scratchpad un momento. Después la
    devolví, y `git status` quedó limpio.
11. **Un fallo pasajero.** `entorno_dev::r8_compose_reporta_sanas_db_y_legacy_db` falló una
    vez justo después de `aplicar-migraciones` y pasó al repetirla (6/6).
12. **Menciones históricas a `mariadb:11.8.6` que no toqué:**
    - `feature_list.json`, línea 10: un criterio de `migracion-preparacion`, que ya está
      `done`;
    - `docs/PROMPTS.md`, línea 23;
    - las specs de `migracion-preparacion` y `migracion-inventario-legacy`.

    Las specs aprobadas las anota el leader (design, «Cambios a specs aprobadas»). En
    `docs/stack.md` dejé la línea base como «(entonces MariaDB 11.8.6)», porque se midió así.

## Verificación final

- `SQLX_OFFLINE=true cargo clippy --all-targets -- -D warnings`: sin avisos.
- `cargo fmt --check`: limpio.
- `bash scripts/format --check`: «OK formato al día».
- `cargo sqlx prepare` no hizo falta: las consultas del importador son dinámicas
  (`AssertSqlSafe`), no macros.
- **`./init.sh` completo: código 0, «Todo verde».**
  - **Pruebas de Rust:** 188 pasan, 0 fallan y 4 ignoradas (las de grabación de
    `legacy_grabacion`). Por binario:

    | Binario | Pasan |
    |---|---|
    | `calidad` | 26 |
    | `config` | 6 |
    | `entorno_dev` | 6 |
    | `esquema_paridad` | 23 |
    | `importador_cli` | 13 |
    | `importador_conversion` | 7 |
    | `importador_datos` | 11 |
    | `importador_esquema` | 9 |
    | `importador_modos` | 8 |
    | `importador_produccion` | 9 |
    | `importador_verificacion` | 9 |
    | `importador_volumen` | 1 |
    | `legacy_fotografias` | 9 |
    | `legacy_grabacion` | 5 |
    | `legacy_inventario` | 26 |
    | `produccion_esquema` | 6 |
    | `produccion_volcado` | 9 |
    | `salud` | 5 |

  - **Vitest:** 5/5.
  - **Lint** (clippy y oxlint), **formato**, **typecheck** y **auditoría** (`cargo audit`, 180
    crates: sin vulnerabilidades): limpios.
  - **Gates:** `migracion-esquema-produccion` supera los gates de `in_progress`.
  - **Avisos que no fallan:**
    - «Feature en progreso»;
    - «Mapas: grafo: 27 archivo(s) de código cambiaron después del grafo». Se resuelve con
      `bash scripts/project-maps graph` en el cierre de la feature.
- **gitleaks, como en el CI**
  (`gitleaks git --no-banner --config .gitleaks.toml --redact --exit-code 1 .`, binario 8.30.1
  con el sha256 del CI): 127 commits revisados, «no leaks found», código 0. Con
  `gitleaks dir` sobre `produccion_sintetica.sql`: «no leaks found».
- **Bases de desarrollo:** `db` y `legacy-db` siguen arriba, solo en `127.0.0.1`. La `0003`
  quedó aplicada en `db` y no cambió después de aplicarse.

## Dudas para el humano

1. **La corrida real contra el volcado** (entregable de `tasks.md`, «con permiso del
   humano»). No la hice: el encargo limitaba el volcado a ser la entrada de
   `scripts/estructura-produccion`.
   - **Qué espero, según el análisis:** código 0; la huérfana 15 de
     `seguimiento_incidencias` omitida; unas 16 fechas observadas; ningún centinela de 1970;
     `direccion` ya cabe.
   - **Cómo se haría:** cargar el volcado en un MariaDB 12.3.4 desechable en `127.0.0.1`,
     correr `cargo run -- importar completo --reporte <ruta>` y dos incrementales, y
     anotar solo conteos.
   - ¿Se hace, y quién la corre?
2. **¿Aceptan las excepciones de `migration_map.id` y `target_id`** (`BIGINT UNSIGNED` →
   `bigint`)?
3. **¿Se copian a la `0003` los índices no únicos de producción** de las FK nuevas, y se
   quita el índice redundante de `viaje_tramos`?
4. **Los totales de `informes_guardados`** admiten NULL en producción y son `NOT NULL
   DEFAULT 0` aquí, como decidió el análisis (C). Si un día aparece un NULL, la corrida da
   código 2. ¿Se mantiene así?
5. **El riesgo aceptado de R10** (un borrado masivo con las FK apagadas acabaría en muchas
   omisiones con código 0) está en design.md, pero no en «Riesgos aceptados» de
   `docs/security.md`. ¿Se añade allí, con su fecha de revisión?

## Corrección tras la revisión 1

El reviewer rechazó la entrega por un solo hueco (`progress/review_migracion-esquema-produccion.md`,
`89fe97b`): ninguna prueba recorría la cláusula «a cualquier profundidad» de R10. Su mutación
(`api/src/importador/mod.rs:563`: `&mut Omitidas::new()` en vez de `&mut pendientes`) dejaba
la suite en verde. Ningún archivo de `api/src/` cambió en esta corrección.

### R10: la cadena de dos niveles (corrección 1 y observación 7)

- **Prueba nueva:**
  `importador_produccion.rs::r10_la_omision_sigue_la_cadena_cascade_a_cualquier_profundidad`
  (commit `ac92aa9`).
  - En el PostgreSQL de la prueba, `fk_viajes_cliente` y `fk_unidades_cliente` pasan a
    `CASCADE`.
  - La cadena es: el viaje 9 (cliente 999) es huérfano; su tramo 90 cuelga de él (primer
    nivel); la incidencia 70 apunta al viaje 1, que es válido, y al tramo 90, así que solo se
    alcanza por el segundo nivel.
  - En `completo` y en `incremental`, la prueba comprueba:
    - que las 4 filas salen como `huerfana_omitida` con su tabla, su columna, su FK y su
      clave;
    - que ninguna está en PostgreSQL;
    - que las 29 huellas cuadran;
    - que no hay problemas.
  - **Observación 7.** El viaje 9 usa la unidad 9, también huérfana, y depende de ella por
    `fk_viajes_unidad` (`RESTRICT`). Como el viaje también se omite, el filtro `if !omitida`
    no lo reporta.
- **Rojo**, con la mutación del reviewer aplicada a mano y quitada después con
  `git checkout`; el sha256 de `mod.rs` coincide con el de antes:
  - comando:
    `cargo test --manifest-path api/Cargo.toml --test importador_produccion r10`;
  - la prueba nueva falla con «la corrida Completo debía terminar con 0: error en el
    PostgreSQL de destino … (SQLSTATE 23503, restricción fk_viaje_incidencias_tramo)», código
    1;
  - las otras dos de R10 siguen en verde, como dijo el reviewer.
- **Rojo de la observación 7**, con el filtro anulado (`if !omitida || true`) y restaurado
  después: código 2, «problema: viajes.unidad_id depende_de_omitida: 1 casos»
  (`fk_viajes_unidad`, `{"id":"9"}`).
- **Verde** con el código sin tocar: las 3 pruebas de R10 pasan.
- **Trazabilidad:** la fila R10 suma la prueba y `ac92aa9` (commit `878c1d2`).

### Observaciones menores

| Obs. | Qué hice |
|---|---|
| 2 | Nada: el leader la resolvió en design.md (`9fd7a28`). |
| 3 | `init.config.sh`: `FORMAT_EXCLUDE` suma `db/dev/produccion/estructura.sql`, que es generado, como ya pasaba con `routeTree.gen.ts`. Los SQL sin formateador pasan de 11 a 10 en el aviso (`bdff21c`). |
| 4 | `produccion_volcado.rs`: el fallo de la prueba de correos nombra `archivo:línea`, sin el correo. Lo comprobé con un correo ajeno añadido un momento a `estructura_sintetica.sql`: el fallo dijo solo `api/tests/fixtures/produccion/estructura_sintetica.sql:39`. Después restauré el fixture (`bdff21c`). |
| 5 | `db/migrations/README.md`: la frase nombra `db/dev/produccion/estructura.sql` (`bdff21c`). |
| 6 | Comprobada sin cambios de código. Corrí `cargo test --test legacy_grabacion -- --ignored` con `compose.fixtures.yml` (`mariadb:12.3.4`): código 0 y 4/4 (r15, r20, r23 y r25) en 142 s. La r23 regraba aparte y compara con las fotografías: no hay diferencias. Al terminar, los servicios de fixtures quedaron apagados. |
| 7 | Cubierta por la prueba nueva de R10 (arriba). |
| 8 | Para el leader: anotado. Uso `--config 'env.X="…"'`. |
| 9 | Sin cambios: el reviewer la da por aceptable. |

### Commits de la corrección

| Commit | Qué |
|---|---|
| `ac92aa9` | test: la omisión sigue la cadena `CASCADE` a cualquier profundidad (R10) |
| `878c1d2` | trazabilidad de R10 tras la revisión 1 |
| `bdff21c` | observaciones menores 3, 4 y 5 |

### Verificación

- **`./init.sh` completo**, después de `bdff21c`: «Todo verde».
  - Hay 189 pruebas de Rust en verde: `importador_produccion` pasa de 9 a 10. Las 4 de
    `legacy_grabacion` siguen ignoradas, como siempre.
  - Vitest da 5/5.
  - clippy (`-D warnings`), oxlint, formato y `tsc` salen limpios.
  - `cargo audit` no encuentra vulnerabilidades.
  - Los únicos avisos son el grafo de mapas desactualizado, la feature en progreso y los 10 SQL sin
    formateador.
- **gitleaks 8.30.1** (sha del CI), sobre todo el historial hasta `bdff21c` con
  `.gitleaks.toml`: código 0, 135 commits, «no leaks found».
- **`cargo fmt --check`** sale ok.
- **`bash scripts/format --check`** sale OK.
- **Bases de dev:** `tracker-db-1` y `tracker-legacy-db-1` (`mariadb:12.3.4`) están sanas y
  publicadas solo en 127.0.0.1 (puertos 5433 y 3307). No quedan contenedores de
  `compose.fixtures.yml`.
- **`src/` sin cambios:** las dos mutaciones se revirtieron con `git checkout` y `sha256sum -c`
  coincide.
