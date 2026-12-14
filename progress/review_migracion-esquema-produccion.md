veredicto: aprobado

# review: migracion-esquema-produccion

Fecha: 2026-12-14 14:45 (revisión 2). La revisión 1 fue a las 14:40, en `89fe97b`.
Veredicto: APROBADO (revisión 2). La revisión 1 rechazó.

## Revisión 2

Versión revisada: `379cdd7`. Sobre la revisión 1 (`89fe97b`), añade estos commits:

- `9fd7a28` (leader): las excepciones de R5 en `migration_map`, aceptadas en design.md;
- `ac92aa9`: la prueba de R10 con una cadena `CASCADE` de dos niveles;
- `878c1d2`: la trazabilidad de R10;
- `bdff21c`: las observaciones 3, 4 y 5;
- `379cdd7`: el informe, con la sección «Corrección tras la revisión 1».

`git diff 89fe97b..379cdd7` no toca `api/src`, migraciones, scripts, compose, workflows ni
manifiestos. Son 7 archivos: 2 de pruebas, `init.config.sh`, `db/migrations/README.md` y 3 de
spec y progreso.

### Corrección 1 (R10 a cualquier profundidad): resuelta

- **La prueba nueva:**
  `importador_produccion.rs::r10_la_omision_sigue_la_cadena_cascade_a_cualquier_profundidad`.
  - En el PostgreSQL de la prueba pasa a `CASCADE` `fk_viajes_cliente` y `fk_unidades_cliente`.
  - La cadena es: viaje 9 huérfano → tramo 90 (primer nivel) → incidencia 70, que apunta al
    viaje válido 1 y solo se alcanza por el tramo (segundo nivel).
  - En `completo` y en `incremental` comprueba:
    - las 4 omisiones exactas, con tabla, columna, clave y FK;
    - 0 problemas;
    - que todas las huellas cuadran;
    - que ninguna de las 4 filas está en PostgreSQL;
    - que `viajes` tiene 2 filas.

  Es lo que pedía la corrección.
- **Verde sin mutar:** las 3 pruebas de R10 pasan.
- **Con mi mutación de `mod.rs:563`** (`&mut Omitidas::new()` en vez de `&mut pendientes`):
  - la prueba nueva **FALLA** con código 1, «SQLSTATE 23503, restricción
    fk_viaje_incidencias_tramo». El reporte solo omite unidades, viaje_tramos y viajes: la
    incidencia 70 se escapa;
  - las otras 2 de R10 y `importador_datos::r13` siguen en verde, como en la revisión 1. La
    prueba nueva es la que cierra el hueco.
- **Con el filtro anulado** (`mod.rs:584`, `if !omitida || true`): la prueba nueva **FALLA**
  con código 2, «viajes.unidad_id depende_de_omitida» (`fk_viajes_unidad`, `{"id":"9"}`). Así
  queda cubierta también la observación 7.
- **Restauración:** restauré las dos mutaciones con `git checkout`. Los sha256 de los 8
  `api/src/importador/*.rs`, las 2 pruebas y los fixtures de producción coinciden con los de
  antes de mutar.
- **TDD:** `ac92aa9` es un commit `test(...)(R10)` sin código, y el rojo se declara con la
  mutación (informe, «Corrección tras la revisión 1»). Es el mismo criterio que se aceptó para
  R3, R13 y R14.
- **Trazabilidad:** la fila R10 suma la prueba y `ac92aa9` (`878c1d2`), y
  `scripts/validate-feature-gates migracion-esquema-produccion done` sale con 0.

### `bdff21c` no cambia comportamiento sin prueba

- **`api/tests/produccion_volcado.rs`:** solo cambia la prueba de correos de R3, que ahora
  revisa línea a línea y reporta `archivo:línea`. La detección no se debilita: `correos()` es
  la misma y ningún correo ocupa más de una línea. Mutación: un correo de un dominio ajeno al
  final de `produccion_sintetica.sql`.
  - La prueba **FALLA** con «correos fuera de example.com y .local en:
    api/tests/fixtures/importador/produccion_sintetica.sql:184».
  - El mensaje no muestra el correo.
  - Restaurado.
- **`db/migrations/README.md`:** solo texto; nombra `db/dev/produccion/estructura.sql`.
- **`init.config.sh`:** `FORMAT_EXCLUDE` suma `db/dev/produccion/estructura.sql`, un archivo
  generado.
  - Solo cambia lo que mira `scripts/format`; ninguna prueba ni otro script lee esa variable.
  - El SQL no tiene formateador, así que el único efecto es que el aviso de `init.sh` baja de
    «SQL (11)» a «SQL (10)».
  - La comprobación de R2 sobre ese archivo sigue en `produccion_volcado` y pasa.
- **`9fd7a28` (design.md):** añade la sección «Excepciones de R5 aceptadas», con el motivo que
  di en la duda 2. La spec (`requirements.md`) no cambió.

### Verificación independiente

- **`./init.sh` completo sobre `379cdd7`:** código 0, «Todo verde».
  - **189 pruebas de Rust pasan, 0 fallan y 4 quedan ignoradas.** `importador_produccion` pasa
    de 9 a 10; los otros 17 binarios dan los mismos conteos que en la revisión 1.
  - Vitest 5/5.
  - oxlint y clippy limpios, formato al día y `tsc` sin errores.
  - `cargo audit` sin vulnerabilidades.
  - Avisos: no hay variables de entorno requeridas, la feature está en progreso, el grafo de
    mapas está desactualizado (28 archivos) y quedan SQL (10) sin formateador.
- **gitleaks 8.30.1**, descargado de nuevo; su sha256 coincide con `GITLEAKS_SHA256` de
  `harness.yml` y lo borré al terminar.
  - Corrí `gitleaks git --no-banner --config .gitleaks.toml --redact --exit-code 1 .`.
  - Revisó 136 commits: «no leaks found», código 0.
- **Regresiones en R1–R15:** ninguna. Todas las pruebas de la tabla de la revisión 1 siguen en
  verde, y `api/src` no cambió desde la revisión 1.
- **C10:** `bash scripts/format --check` sobre los 4 archivos tocados da «OK formato al día».
- **Sin repetir:** la corrida real contra el volcado, por indicación del leader. Lo que cambió
  son pruebas y documentos, y el código del importador es el mismo que importó producción con
  código 0.

### Observación 8: no bloquea

La forma `--config 'env.X={value=…,force=true}'` solo aparece en la instrucción que me dio el
leader y en `progress/explore_dump-bitacora-dev.md:438`, que ya advierte que no funciona.

- No está en `AGENTS.md`, en `docs/` ni en ningún script, y `api/` no tiene un
  `.cargo/config.toml` con `[env]` que haga falta forzar.
- No afecta a lo entregado ni a la documentación de la feature.
- Es una nota para las instrucciones del leader. Si se quiere dejar escrita la receta para
  futuras corridas aisladas, basta con añadir `--config 'env.X="…"'` a la sección de la prueba
  real en `explore_dump`, pero no es parte de esta feature.

### Observaciones de la revisión 1 (estado)

| Obs. | Estado |
|---|---|
| 1 (bloqueante) | Resuelta (`ac92aa9`, `878c1d2`) |
| 2 | Resuelta: aceptada en design.md (`9fd7a28`) |
| 3 | Resuelta: `FORMAT_EXCLUDE` (`bdff21c`) |
| 4 | Resuelta y comprobada con una mutación (`bdff21c`) |
| 5 | Resuelta (`bdff21c`) |
| 6 | El implementer declara que corrió `legacy_grabacion -- --ignored` con 12.3.4 (4/4, sin diferencias en las fotografías). No lo reverifiqué; no bloquea |
| 7 | Resuelta: cubierta por la prueba nueva y comprobada con una mutación |
| 8 | No bloquea (ver arriba) |
| 9 | Aceptada sin cambios |

Nueva y menor, no bloquea: `api/tests/importador_produccion.rs:545` tiene 102 caracteres. Es un
literal SQL que rustfmt no parte, viene de `381044f` (R12, revisión 1) y `scripts/format --check`
lo da por bueno.

### Checklists tras la revisión 2

- **C2:** en orden; solo la feature 22 sigue `in_progress`.
- **C4:** en orden. R10 ya prueba «a cualquier profundidad» y la mutación que sobrevivía ahora
  falla.
- **C5:** en orden; la traceability no tiene filas pendientes y los gates de `done` pasan.
- **C3, C6, C7, C8, C9, C10 y C11:** igual que en la revisión 1, todos en orden. Este ciclo no
  toca código de producción, dependencias, entradas externas ni interfaz.

**Veredicto: APROBADO.** El leader puede pasar la feature a `done`.

---

Lo que sigue, desde «Revisión 1: resumen» hasta el final, es la revisión 1 (rechazada, `89fe97b`),
y se conserva tal cual.

Versión revisada en la revisión 1: rama `feat/migracion-esquema-produccion` en `9e1cd58`.
Incluye los commits del implementer `1afdc38`..`b0858a8` y los del leader `bfd93dd` (riesgo
aceptado de R10) y `9e1cd58` (solo `progress/current.md`). Base: `main` = `37bf164`.

## Revisión 1: resumen

- `./init.sh` completo: código 0, «Todo verde». Lo corrí dos veces, antes y después de las
  mutaciones; en las dos pasan 188 pruebas de Rust y 4 quedan ignoradas.
- gitleaks (como en el CI, binario verificado por sha256): 130 commits, «no leaks found», código 0.
- La corrida real contra la copia desechable de producción terminó con **código 0** en
  `completo` y en las dos `incremental`, y dio exactamente lo esperado:
  - se omitió la huérfana 15;
  - se observaron 16 fechas;
  - `import_lote_errores` quedó vacía;
  - las 6 tablas excluidas no se leyeron (0 lecturas en `TABLE_STATISTICS`).
- Ni la estructura versionada ni lo nuevo traen filas ni valores. La prueba de R3 detecta un
  volcado con datos (mutación).
- **Única causa del rechazo:** la cláusula «a cualquier profundidad» de R10 no está probada.
  Una mutación que corta el cierre por dependencias en el primer nivel sobrevive a toda la
  suite. Es una corrección solo de pruebas: el código hace lo correcto.

## Correcciones exigidas (lista exacta)

1. **R10: probar la omisión a más de un nivel de profundidad.**
   - **Hoy:** `r10_una_huerfana_cascade_se_omite_con_sus_dependientes_y_se_reporta`
     (`api/tests/importador_produccion.rs`, fixture `HUERFANAS_CASCADE`) solo cubre una huérfana
     y sus dependientes directos (tramo 500 → incidencia 7). Ninguna prueba tiene un dependiente
     de un dependiente.
   - **Mutación que sobrevive:** en `api/src/importador/mod.rs:563`, la llamada a `omitir`
     dentro del cierre recibe `&mut Omitidas::new()` en vez de `&mut pendientes`. Así, las
     dependientes encontradas no vuelven a la cola. Con ese cambio, todas las pruebas de R10 y
     `importador_datos::r13_huerfanas_cascade_o_restrict_y_duplicados_terminan_con_2` siguen en
     verde.
   - **Qué hay que añadir:** una prueba con una cadena de al menos dos niveles de dependientes
     `CASCADE` debajo de la huérfana. Tiene que comprobar, en `completo` y en `incremental`:
     - que cada fila de la cadena sale como `huerfana_omitida`, con su tabla, su FK y su clave;
     - que ninguna está en PostgreSQL;
     - que las huellas cuadran.
   - **Cómo armar la cadena:** con las FK de producción no se puede, porque la más larga que
     llega al importador es `viaje_tramos` → `viaje_incidencias`. La prueba tiene que cambiar el
     `ON DELETE` de una FK en el PostgreSQL de la prueba, ya que el importador lee `al_borrar`
     del destino. Un ejemplo:
     - recrear `fk_viajes_cliente` como `CASCADE`;
     - un viaje con `cliente_id` 999 (huérfano);
     - un tramo de ese viaje;
     - una incidencia con `viaje_id` de un viaje válido y `tramo_id` de ese tramo, para que
       solo se alcance por el segundo nivel.
   - **Rojo:** con la mutación de arriba la prueba nueva tiene que fallar. Anótalo en el
     informe del implementer.
   - **Trazabilidad:** añade la prueba y su commit a la fila R10 de
     `specs/migracion-esquema-produccion/traceability.md`.

Nada más bloquea. Las observaciones de abajo no exigen cambios para aprobar.

## Salida resumida de `./init.sh` (segunda corrida, árbol restaurado)

- **Entorno y harness:**
  - herramientas completas;
  - sin secretos versionados;
  - `feature_list.json` válido;
  - gates en orden: las 3 features `done` pasan los de `done` y esta, los de `in_progress`;
  - STATUS sincronizado;
  - sin riesgos aceptados vencidos;
  - skills verificadas contra `skills.lock`.
- **Build:** web en 1 s; API compilada.
- **Pruebas de Rust: 188 pasan, 0 fallan y 4 quedan ignoradas** (las de grabación de
  fixtures), por binario:

  | Binario | Pasan | Binario | Pasan |
  |---|---|---|---|
  | calidad | 26 | importador_verificacion | 9 |
  | config | 6 | importador_volumen | 1 |
  | entorno_dev | 6 | legacy_fotografias | 9 |
  | esquema_paridad | 23 | legacy_grabacion | 5 (+4 ignoradas) |
  | importador_cli | 13 | legacy_inventario | 26 |
  | importador_conversion | 7 | produccion_esquema | 6 |
  | importador_datos | 11 | produccion_volcado | 9 |
  | importador_esquema | 9 | salud | 5 |
  | importador_modos | 8 | | |
  | importador_produccion | 9 | | |

- **Vitest:** 5/5.
- **Lint:** oxlint y clippy sin errores.
- **Formato:** oxfmt, rustfmt y shfmt al día; SQL y Dockerfile sin formateador automático (solo
  aviso).
- **Typecheck:** sin errores.
- **Auditoría:** cargo audit sin vulnerabilidades en 180 crates.
- **Avisos que no hacen fallar** (son esperables):
  - «Sin variables de entorno requeridas»;
  - «Feature en progreso: migracion-esquema-produccion»;
  - «Mapas: grafo: 27 archivo(s) de código cambiaron después del grafo».

## gitleaks

- **Binario:** gitleaks 8.30.1 descargado al temporal. Su sha256 (`551f6fc8…70eb`) coincide con
  el que fija el CI, y lo borré al terminar.
- **`gitleaks git --no-banner --config .gitleaks.toml --redact --exit-code 1 .`:** 130 commits,
  «no leaks found», código 0.
- **`gitleaks dir`** sobre `db/dev/produccion`, `api/tests/fixtures/produccion`,
  `produccion_sintetica.sql` y `scripts/estructura-produccion`: sin hallazgos.

## R-id → prueba → ¿suficiente?

Todas las filas de `traceability.md` apuntan a pruebas que existen, con el R-id en su nombre, y
a commits de la rama cuyo mensaje nombra el R-id. Ninguna fila queda «pendiente» (la única
coincidencia de la palabra es «de*pendiente*s», dentro de un nombre de prueba).
`scripts/validate-feature-gates migracion-esquema-produccion done` sale con 0.

| R | Pruebas | ¿Suficiente? |
|---|---|---|
| R1 | `produccion_volcado::r1_*` (5) | Sí: solo sale la lista blanca de `CREATE TABLE`/`ALTER TABLE`, sin valores en ninguna salida. Cubre los rechazos: volcado inexistente, opción desconocida, volcado sin `CREATE TABLE` y una salida que violaría R2, que no toca la salida. |
| R2 | `r2_la_estructura_solo_tiene_create_table_y_alter_table_…`, `r2_la_estructura_carga_en_mariadb_12_3_4_…` | Sí. Mutación: un `INSERT` en `estructura.sql` hace fallar las dos. |
| R3 | `r3_ningun_archivo_versionado_trae_los_datos_de_un_volcado`, `r3_los_fixtures_…_correos_de_example_com_o_local` | Sí. Mutaciones: una marca de volcado con `INSERT INTO` en un fixture y en `docs/PROMPTS.md` (en inglés, «Dumping data for table») hace fallar la primera, que nombra los 2 archivos; un correo inventado hace fallar la segunda. |
| R4 | `produccion_esquema::r4_*` | Sí: las 7 columnas con tipo y nulidad, y `contactos.nombre NOT NULL`. |
| R5 | `produccion_esquema::r5_*` | Sí, con `EXCEPCIONES_DE_ANCHO` explícita y motivada. La duda 2 está dictaminada abajo. |
| R6 | `produccion_esquema::r6_*` | Sí: las 10 columnas en NULL sin `DEFAULT`, y el conjunto exacto. |
| R7 | `produccion_esquema::r7_*` | Sí: las 4 únicas, con el predicado `WHERE activo`. |
| R8 | `produccion_esquema::r8_*` | Sí: las FK con su `ON DELETE`, y `fk_unidades_cliente` en `RESTRICT`. |
| R9 | `importador_produccion::r9_…` | Sí. Mutaciones: quitar el filtro de exclusión o cambiar un prefijo hace fallar R9 y R13. La comprobación del motivo (`detalle.len() > 20`) es débil, pero está acotada por la lista exacta de R14. |
| R10 | `r10_una_huerfana_cascade_…`, `r10_una_fila_que_apunta_por_restrict_…` | **No del todo.** Prueban la omisión directa, `SET NULL`, `RESTRICT`, la verificación y el salto en la carga, pero no «a cualquier profundidad» (corrección 1). |
| R11 | `r11_un_choque_en_una_unica_parcial_…`, `r11_una_unica_de_expresion_bloquea_…` | Sí. Las tres mutaciones fallan. |
| R12 | `r12_los_limites_de_una_fecha_plausible`, `r12_una_fecha_implausible_se_copia_tal_cual_…` | Sí. Las dos mutaciones fallan. |
| R13 | `r13_la_estructura_de_produccion_con_datos_sinteticos_importa_con_0` | Sí: la estructura real más el fixture sintético da código 0 en los dos modos. |
| R14 | `importador_produccion::r14_el_origen_de_desarrollo_importa_con_0_…` | Sí: lista exacta de columnas ausentes. |
| R15 | `entorno_dev::r8_…12_3_4` y compañía | Sí: dev, fixtures y CI en `mariadb:12.3.4`. |

## TDD y mutaciones

- **Orden de los commits:** cada requisito tiene un commit `feat`/`test(…)(Rn)` con la prueba y
  el código juntos, seguido de `docs(…): trazabilidad de Rn`. El orden es R15, R1, R2, R3,
  R4–R8, R14, un refactor de clippy, R9–R12 y R13. R3, R13 y R14 son `test(...)` sin código
  nuevo.
- **Rojos:** el informe declara el rojo de cada R (tabla «con su rojo») y son coherentes con el
  diff. Es el mismo criterio que ya aceptó la revisión de `migracion-inventario-legacy`: un
  commit por requisito, con su rojo declarado, más mutaciones.
- **Mutaciones** (todas temporales). Al final restauré con `git checkout`, los sha256 de los 8
  `api/src/importador/*.rs` coinciden con los de antes y el árbol queda limpio.

  | R | Mutación | Resultado |
  |---|---|---|
  | R2 | `INSERT` añadido a `estructura.sql` | FALLAN las 2 de R2 |
  | R3 | marca de volcado + `INSERT INTO` en un fixture y en `docs/PROMPTS.md` | FALLA (nombra los 2 archivos) |
  | R3 | correo inventado en un fixture | FALLA |
  | R9 | `se_lee` sin el filtro de exclusión | FALLA (código 2, NUL de `import_lote_errores`) |
  | R9 | prefijo `backup_cierre_caida_` cambiado | FALLAN R9 y R13 |
  | R10 | **cierre sin volver a encolar las dependientes (`mod.rs:563`)** | **SOBREVIVE** |
  | R10 | sin el salto de las omitidas en `cargar_paso` | FALLA (código 1, 23503) |
  | R10 | verificación sin el `NOT IN` de las omitidas | FALLA (código 3 en 5 tablas) |
  | R10 | huérfana `CASCADE` tratada como problema | FALLAN `importador_datos::r13` y las 2 de R10 |
  | R10 | dependiente `SET NULL` del cierre tratada como problema | FALLA |
  | R10 | dependientes `RESTRICT` ignoradas | FALLA (código 1, 23503) |
  | R11 | predicado ignorado en las dos ramas | FALLA |
  | R11 | predicado quitado solo en la rama del destino | FALLA en incremental |
  | R11 | aviso de expresión que no bloquea | FALLA (código 0) |
  | R12 | sin la exclusión del centinela | FALLA (aparece el id 1) |
  | R12 | límite superior en el año de la marca en vez de marca + 1 | FALLAN las 2 |

- **Sin cubrir:** el filtro `if !omitida` de `mod.rs`, el caso de una dependiente `RESTRICT` que
  también se omite por otro camino. Es un caso borde que design describe y no bloquea; puede
  entrar en la misma prueba de la corrección 1, si es fácil.

## Pruebas aprobadas que cambiaron

Todas tienen su motivo en design («Pruebas aprobadas cuya expectativa cambia») o en el informe.
Ninguna se debilitó sin motivo.

- **`esquema_paridad.rs`:** añade las listas «Diferencias por producción»:
  - `COLUMNAS_DE_PRODUCCION`, `FORANEAS_DE_PRODUCCION`, `ON_DELETE_DE_PRODUCCION`,
    `UNICAS_DE_PRODUCCION`, `UNICAS_REEMPLAZADAS` y `NULIDAD_DE_PRODUCCION`;
  - 18 entradas más en `TIPOS_DISTINTOS`.

  Cada una es un cambio de la `0003` pedido por R4–R8.
- **`entorno_dev::r8_…`:** pasa de `11_8_6` a `12_3_4` (R15).
- **`importador_esquema::r5_…backup`:**
  - antes esperaba el esquema vacío;
  - ahora espera `TablaExcluida` (respaldo e `import_lote_errores`) y que todo aviso sea
    `ColumnaAusente` o `TablaExcluida` sin bloquear.

  Se relaja un poco, pero la lista exacta la fijan R14 y `importador_esquema::r6`.
- **`importador_esquema::r6`:** 7 columnas más en la lista (R4).
- **`importador_datos::r12`:**
  - el texto largo pasa de `unidades.economico` a `unidades.operador` (VARCHAR(200), 160
    caracteres contra un máximo de 150);
  - `tab_index` pasa de 40000 a 3000000000.

  Los ensanches de R5 obligaban a cambiar de columna. La cobertura es la misma.
- **`importador_datos::r13`:** el tramo 500 `CASCADE` ahora se omite, así que quedan 3 problemas
  en vez de 4 (R10).
- **`legacy_grabacion::r15_compose_fixtures`:** espera `mariadb:12.3.4`. Falta en la lista de
  design, pero el informe da el motivo (R15).

## Seguridad de los datos de producción

- **`db/dev/produccion/estructura.sql` (740 líneas):**
  - 0 coincidencias de `INSERT`, `VALUES`, `@`, hashes `$2[aby]$`, `DEFINER`, `PROCEDURE`,
    `FUNCTION`, `TRIGGER`, `DELIMITER`, `AUTO_INCREMENT=<n>`, `http`, `+52`, `VIEW`, `EVENT`,
    `START TRANSACTION` ni `COMMIT`;
  - las 4 líneas con 7 o más dígitos (8, 40, 211 y 497) son nombres de tabla con fecha;
  - los 12 `SET` son `ON DELETE SET NULL` o `CHARACTER SET`;
  - los 20 `COMMENT` (líneas 238–321) son comentarios de DDL, sin datos personales.
- **Fixtures nuevos** (`volcado_sintetico.sql`, `estructura_sintetica.sql`,
  `produccion_sintetica.sql`): datos inventados, con correos de `example.com` o `local`.
- **`scripts/estructura-produccion`:**
  - bash + `python3 -I`, con lista blanca;
  - revisa con las reglas de R2 antes de escribir, y escribe de forma atómica;
  - en consola solo da conteos;
  - el error de volcado inexistente imprime la ruta, no valores.
- **La prueba de R3 detecta un volcado con datos:** ver las mutaciones.
- **El original** (`~/Descargas/u558294948_bitacora_dev.sql`) no se copió al repo ni se
  modificó: el prefijo de su sha256 es el mismo antes y después (`9020c0a4c5c1b3bb`).

## Corrida real contra producción (aislada)

### Montaje

- **Proyecto Docker propio** `revisor-volcado`, con un compose en el scratchpad:
  - MariaDB `12.3.4` en `127.0.0.1:3308`;
  - PostgreSQL `tracker-db-dev:18-3.7` en `127.0.0.1:5434`, con las migraciones del repo (`0001`,
    `0002` y `0003` aplicadas);
  - los dos con datos en `tmpfs`.
- **Carga:**
  - desde una copia filtrada sin el bloque `DELIMITER`/PROCEDURE (0 `DEFINER`, 30
    `CREATE TABLE`);
  - con `foreign_key_checks = 0`;
  - resultado: 30 tablas, 0 rutinas y 37 FK.
- **Lectura:** con un usuario `lector` que solo tiene `SELECT`.
- **Lo que no se tocó:** las bases de `compose.dev.yml` (5433 y 3307).

### Cómo se pasaron las URL

La forma que se pidió, `--config 'env.X={value="…",force=true}'`, falla en `cargo run` con el
código 101: «sets a value to an inline table, which is not accepted». Funcionó con el valor como
texto plano, `--config 'env.DATABASE_URL="postgres://…"'`, porque el entorno no tiene esas
variables (lo comprobé antes).

### Resultados

| Corrida | Código | Tablas | Filas origen = PostgreSQL | Insertadas/actualizadas/borradas | Huellas | Problemas |
|---|---|---|---|---|---|---|
| `importar completo` | 0 | 29 | 23 054 = 23 054 | 23 054 / 0 / 0 | 29 de 29 | 0 |
| `importar incremental` | 0 | 29 | 23 054 = 23 054 | 0 / 0 / 0 | 29 de 29 | 0 |
| `importar incremental` | 0 | 29 | 23 054 = 23 054 | 0 / 0 / 0 | 29 de 29 | 0 |

**Conteos por tabla (origen = PostgreSQL), iguales en las tres corridas:**

| Tabla | Filas | Tabla | Filas |
|---|---|---|---|
| `clientes` | 13 | `seguimiento_incidencias` | 4 |
| `usuarios` | 27 | `despacho_origen_destino` | 13 |
| `unidades` | 172 | `solicitudes_edicion_tramo` | 11 |
| `usuario_clientes` | 25 | `tramos_catalogo` | 1689 |
| `usuario_tabs` | 180 | `import_plantillas_excel` | 2 |
| `viajes` | 5317 | `import_lotes` | 360 |
| `viaje_tramos` | 6847 | `import_lote_errores` | **0** |
| `viaje_incidencias` | 787 | `informes_guardados` | 1 |
| `viaje_reaperturas` | 27 | `directorio_monitoreo` | 16 |
| `despachos` | 3875 | `numeros_emergencia_estado` | 2029 |
| `despacho_lectores` | 1053 | `operadores` | 83 |
| `seguimiento_despacho` | 523 | | |

Además están vacías `contactos`, `migration_map` y las 4 de notificaciones. El total coincide con
el de la prueba de `explore_dump` (480 911) menos las 457 857 filas de `import_lote_errores`.

- **Avisos de esquema** (20, ninguno bloquea):
  - 6 `tabla_excluida`: los 2 `backup_cierre_caida_*`, `contacto_correos`,
    `contacto_telefonos`, `import_lote_errores` y `migracion_backup_*`, cada uno con su motivo;
  - 10 `columna_ausente`: las 10 de R6;
  - 4 `tabla_ausente`: las de notificaciones.
- **Omisiones (R10):** solo `seguimiento_incidencias` id **15**, por
  `fk_seguimiento_incidencias_seg`, en las tres corridas.
- **Correcciones R14 a** (espacios finales), solo en `completo`:
  - `tramos_catalogo.etiqueta`: ids 1065, 1075, 1132, 1139 y 3329;
  - `tramos_catalogo.firma_ruta`: id 985;
  - `viaje_tramos.instrucciones`: ids 937, 946 y 1003.
- **Observaciones (R12), 16 en `completo`:**
  - `despachos.descarga_programada`: id 3767 (anterior a 2000);
  - `viaje_tramos`, anteriores a 2000:
    - `cita_carga_real`: 5335, 5390, 5879 y 7452;
    - `descarga_programada`: 6886;
    - `descarga_real`: 7452 y 7610;
    - `regreso_origen_real`: 4752;
    - `salida_carga_real`: 6024;
    - `vacio_real`: 4316 y 7828;
  - `viaje_tramos`, posteriores a 2027:
    - `salida_carga_real`: 2760 y 6595;
    - `vacio_real`: 2266 y 6597.

  Las claves son todas numéricas. Ninguna observación cae en `tramos_catalogo`: los 285
  centinelas de 1970 están en PostgreSQL y no se observan. En `incremental` sale solo la de
  `despachos` 3767, porque solo `despachos` se recarga entera y `viaje_tramos` va por
  `updated_at` sin cambios.
- **Los reportes JSON no llevan valores:** 0 `@` y 0 hashes `$2y$` en los tres.
- **Las tablas excluidas no se leyeron:**
  - tras `FLUSH TABLE_STATISTICS` y con `userstat=ON`, después de las tres corridas
    `information_schema.TABLE_STATISTICS` tiene lecturas en 23 tablas;
  - ninguna de las 6 excluidas aparece, es decir, 0 filas leídas;
  - `migration_map`, vacía, tampoco aparece.
- **Comprobaciones en PostgreSQL:**
  - migraciones 1, 2 y 3 aplicadas;
  - `import_lote_errores` = 0;
  - el id 15 no está en `seguimiento_incidencias` (quedan 4 filas);
  - las 10 columnas de R6 están todas en NULL;
  - las restricciones de la `0003` presentes, con `uk_cliente_nombre`;
  - las 10 filas de `viaje_tramos` con fechas anteriores a 2000 se copiaron tal cual;
  - `importador_corridas` registra `completo:0, incremental:0, incremental:0`.
- **Tiempo y memoria** (ejemplo `medir_importador`, release):
  - `completo`: código 0 en 1,0 s, memoria máxima 28 MiB;
  - `incremental`: código 0 en 0,5 s, 21 MiB.

  `explore_dump` medía unos 5 s para la incremental, porque releía `import_lote_errores`.
- **Limpieza:**
  - `docker compose -p revisor-volcado … down -v` hecho;
  - `docker compose ls -a` ya no lista el proyecto, y `ps -a` y `volumes` del proyecto salen
    vacíos;
  - la copia filtrada, los 3 reportes y la clave se borraron con `shred -u`, y después el
    compose y la carpeta;
  - `tracker-db-1` (5433) y `tracker-legacy-db-1` (3307) siguen arriba y sanos;
  - el original de `Descargas` quedó intacto (sha256 sin cambios).

## Duda 2 del implementer: excepciones de R5 en `migration_map.id` y `target_id`

**Dictamen: correctas.**

- Una columna identity de PostgreSQL solo admite `smallint`, `integer` o `bigint`. `numeric` no
  es posible, así que «ensanchar» `id` no tiene forma sin perder la identidad.
- `target_id` guarda ids de tablas `int unsigned`, que caben de sobra en `bigint`.
- Un valor mayor que 2⁶³ − 1 no se perdería en silencio: da `entero_fuera_de_rango` con código
  2 (`conversion.rs`).
- `migration_map` está vacía en producción (confirmado en la corrida).

Están en `EXCEPCIONES_DE_ANCHO` con su motivo, como pide R5. Aun así, R5 dice «Hoy son estas» y
no las nombra. Recomiendo que el leader las anote en design («Cambios» o «Desviaciones») con la
aceptación humana, como hizo con la duda 5. No bloquea.

## Checklist C2 — Estado coherente
- [x] Solo 1 feature in_progress (id 22)
- [x] progress/current.md actualizado (sesión activa con implementer entregado y reviewer en curso)

## Checklist C3 — Arquitectura
- [x] domain sin imports de infrastructure: el diff de `api/src` solo toca `api/src/importador/` (8 archivos)
- [x] repositories/contratos en domain son interfaces puras: no cambian
- [x] application depende de interfaces, no implementaciones: no cambia
- [x] infrastructure sin lógica de negocio: el importador es infraestructura de migración que se retira en `migracion-limpieza`; sus reglas (exclusiones, omisiones, observaciones) son las de la spec

## Checklist C4 — TDD
- [x] Cada R<n> tiene al menos un test que lo nombra
- [x] Historial de commits muestra test-primero, no todo junto: un commit por requisito con su rojo declarado y mutaciones (ver arriba)
- [ ] Las pruebas prueban lo que pide el requisito: **R10 «a cualquier profundidad» sin probar** (corrección 1)

## Checklist C5 — Trazabilidad
- [x] traceability.md sin filas "pendiente"
- [x] Commits siguen el formato feat(<scope>): <desc> (R-ids)

## Checklist C6 — Spec aprobada
- [x] requirements.md con status: approved y casilla humana marcada (2026-12-14); la spec no cambió en la rama

## Checklist C7 — Sin código huérfano
- [x] Componentes/módulos reemplazados por esta feature fueron eliminados:
  - `uq_migration_map_source` se borra en la `0003` y solo queda en `UNICAS_REEMPLAZADAS` de `esquema_paridad`, como lista intencional;
  - el prefijo suelto de R5 pasó a `catalogo::EXCLUSIONES`, sin restos.
- [x] Sus tests también fueron eliminados o adaptados (ver «Pruebas aprobadas que cambiaron»)

## Checklist C8 — Seguridad
- [x] audit-deps limpio: `bash scripts/audit-deps`, 0 hallazgos. composer no está instalado, así que legacy no se audita (solo es un aviso)
- [x] Sin secretos en el diff (gitleaks git y dir limpios)
- [x] Entradas externas nuevas validadas, con test de rechazo, y anotadas en docs/security.md:
  - `scripts/estructura-produccion` lee un archivo de fuera;
  - tiene lista blanca, revisa con R2 antes de escribir, escribe de forma atómica y no muestra valores;
  - tiene 4 pruebas de rechazo de R1;
  - está en la fila «Volcado de producción y `scripts/estructura-produccion`» (docs/security.md:42).
- [x] Operaciones nuevas con autorización: N/A, la feature no añade rutas ni endpoints
- [x] Ningún control de seguridad desactivado:
  - la omisión de huérfanas `CASCADE` es un riesgo aceptado (docs/security.md:172, revisar el 2027-03-14);
  - la copia de producción se cargó con `foreign_key_checks = 0` solo en el contenedor desechable.

## Checklist C9 — Stack y dependencias
- [x] Stack conforme a docs/stack.md: `mariadb:12.3.4` en dev, fixtures y CI, anotado en §5 (línea 107); la fase 3b está en §6
- [x] Dependencias nuevas añadidas con el gestor del proyecto: N/A, no cambian manifiestos ni lockfiles
- [x] Dependencias nuevas estables: N/A
- [x] Sin librerías duplicadas
- [x] stack-check sin avisos nuevos (`bash scripts/stack-check` sin avisos)
- [x] Fase de migración:
  - en verde;
  - las pruebas de paridad pasan (`esquema_paridad`, `legacy_*`);
  - rollback posible: revertir el commit, porque nada está en producción;
  - sin trabajo de otras fases (la duda 3 se dejó para `migracion-lectura-viajes`)

## Checklist C10 — Formato del código
- [x] `bash scripts/format --check <archivos de la feature>`: OK formato al día
- [x] Lenguajes sin formateador:
  - la `0003` y los 3 fixtures SQL están formateados a mano, sin líneas de más de 100;
  - el script sin extensión pasa `shfmt -i 2 -ci -sr -d`.
- [x] Sin formateo masivo ajeno a la feature mezclado con su lógica

## Checklist C11 — Producto y diseño propios
- [x] docs/product.md approved; vocabulario del dominio (viaje, tramo, huérfana, omisión) y textos del reporte en español
- [ ] N/A (interfaz) — la feature no toca la interfaz

## Observaciones

Bloqueante:

1. R10 «a cualquier profundidad» sin prueba (corrección 1).

No bloqueantes:

2. **Duda 2 (R5):** las excepciones de `migration_map` son correctas. Conviene anotarlas en
   design con la aceptación humana.
3. **`db/dev/produccion/estructura.sql` tiene 53 líneas de más de 100 caracteres.** Es generado
   («No se edita a mano»), así que no lo cuento contra C10. Sugerencia: excluirlo del formato
   (p. ej. `FORMAT_EXCLUDE`) para que no confunda en revisiones futuras.
4. **`produccion_volcado.rs:482`:** el mensaje de fallo de la prueba de correos de R3 imprime el
   correo encontrado. Hoy solo puede venir de un archivo del repo, pero si alguien versionara un
   volcado, el fallo de CI mostraría el valor. Mejor nombrar solo archivo y línea.
5. **`db/migrations/README.md:111`:** «La estructura de producción manda sobre esta tabla» no
   nombra el archivo en esa frase (sí en otras secciones del README).
6. **`compose.fixtures.yml` pasó a 12.3.4, pero las fotografías de paridad se grabaron con
   11.8.6** y no se corrió `grabar-fixtures --verificar`. No falla nada: las pruebas de
   fotografías pasan.
7. **El filtro `if !omitida`** (dependiente `RESTRICT` que también se omite) no tiene prueba;
   puede entrar con la corrección 1.
8. **Para el leader: la forma de `--config` que se pidió no funciona en `cargo run`.**
   `env.X={value=…,force=true}` da el código 101. Funciona `--config 'env.X="…"'` cuando la
   variable no está en el entorno.
9. **Las observaciones de R12 en incremental** incluyen todas las filas de las tablas que se
   recargan enteras. Es una lectura aceptable de «las filas que copia la corrida».

## Output de ./init.sh

```
══════════════════════════════════════════
  INIT — tracker (Harness SDD)
══════════════════════════════════════════
→ Verificando entorno...
✅ git disponible (/usr/bin/git)
✅ cargo disponible (/usr/bin/cargo)
✅ pnpm disponible (/home/pakotako/.local/share/pnpm/bin/pnpm)
✅ docker disponible (/usr/bin/docker)
→ Verificando variables de entorno...
⚠️  Sin variables de entorno requeridas configuradas en init.config.sh
→ Instalando dependencias...
✅ Dependencias instaladas (0 s)
→ Verificando coherencia del harness...
✅ Archivos del harness presentes
✅ Sin secretos versionados
✅ feature_list.json válido
⚠️  Feature en progreso: migracion-esquema-produccion
✅ Feature 'migracion-preparacion' supera los gates para done
✅ Feature 'migracion-importador' supera los gates para done
✅ Feature 'migracion-inventario-legacy' supera los gates para done
✅ Feature 'migracion-esquema-produccion' supera los gates para in_progress
✅ STATUS.md sincronizado con feature_list.json
✅ Sin riesgos aceptados vencidos
Skills verificadas contra .claude/skills/skills.lock
✅ Sandbox de Claude Code: bubblewrap y socat disponibles
✅ Herramientas: no falta ninguna
✅ Producto definido (docs/product.md)
✅ Perfil de skills en modo migración (se revisa al cerrar migracion-limpieza)
✅ Migración de stack en curso (docs/stack.md §6). Al cerrar migracion-limpieza, harness-stack-advisor la da por terminada
✅ Dirección visual definida (docs/visual-direction.md: centro-de-control-claro)
✅ Stack: pnpm fijado (pnpm@12.26.0)
✅ Stack: versión de Node fijada
✅ Stack: imágenes base de Docker con versión fija
✅ Stack: higiene del stack sin avisos
⚠️  Mapas: grafo: 27 archivo(s) de código cambiaron después del grafo. Ejecuta: bash scripts/project-maps graph
→ Build...
✓ built in 175ms
✅ Build exitoso (1 s)
→ Ejecutando tests...
  (18 binarios de Rust: 188 passed, 0 failed, 4 ignored; ver la tabla de arriba)
 Test Files  1 passed (1)
      Tests  5 passed (5)
✅ Tests pasados (38 s)
→ Lint...
✅ Lint sin errores
→ Formato...
→ oxfmt (JS/TS y web): 218 archivo(s)
→ rustfmt (Rust): 45 archivo(s)
→ shfmt (Shell): 2 archivo(s)
AVISO sin formateador automático: Dockerfile (1), SQL (11). Los formatea el agente con la skill harness-code-format
OK formato al día
✅ Código con formato
→ Typecheck...
✅ Typecheck sin errores
→ Auditoría de dependencias...
    Scanning api/Cargo.lock for vulnerabilities (180 crate dependencies)
No known vulnerabilities found
✅ Sin vulnerabilidades sobre el umbral (o solo riesgos aceptados y vigentes)
══════════════════════════════════════════
✅ Todo verde. Listo para trabajar.
  Features: 3/22 completadas | 18 pendientes
[exited with code 0]
```
