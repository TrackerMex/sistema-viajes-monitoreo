veredicto: aprobado

# review: migracion-inventario-legacy

Pendiente único antes de cerrar: correr `--verificar` (prueba `#[ignore]` de R23) otro día que el de la grabación, el 2026-12-15 o después. **Hecho el 2026-12-15: sin diferencias** (ver «Verificación en otro día (2026-12-15)»).

## Verificación en otro día (2026-12-15)

- **Cuándo:** 2026-12-15, de 08:14 a 08:16 (America/Mexico_City). Las fotografías se grabaron el 2026-12-14 (`034da57`).
- **Dónde:** el worktree de `main` en `/tmp/claude-1000/wt-r23`, en `19f47ee`. La carpeta principal y las bases de `compose.dev.yml` quedaron sin tocar.

### Comando

Lo corrí fuera del sandbox:

```
cargo test --manifest-path /tmp/claude-1000/wt-r23/api/Cargo.toml --test legacy_grabacion r23_verificar -- --ignored --nocapture
```

La prueba `r23_verificar_regraba_aparte_y_sale_con_0_solo_si_todo_es_igual` hace dos cosas:

1. Corre `scripts/grabar-fixtures --verificar` completo. Este comando regraba todos los casos de `casos.json` en una carpeta temporal y los compara con las 190 fotografías de `api/tests/fixtures/paridad`.
2. Repite la verificación con una fotografía alterada.

### Resultado

`1 passed; 0 failed`, en 116.4 s.

- `--verificar` salió con código 0, **sin diferencias**.
- Las fotografías versionadas no cambiaron. La prueba compara su sha256 antes y después.
- La fotografía alterada salió con código 1 y nombró el archivo y la ruta JSON. Eso muestra que el comparador sigue detectando diferencias.

### MariaDB 12.3.4

- La grabación del 2026-12-14 usó `mariadb:11.8.6`. La regrabación de hoy usó `mariadb:12.3.4`, que `compose.fixtures.yml` trae desde `0246794` (feature 22).
- El cambio de versión no altera ninguna fotografía.
- Como hoy cambiaron a la vez el día y la versión, el cero diferencias cubre las dos cosas. Si hubiera salido alguna diferencia, habría que separar las dos causas antes de atribuírsela al día.

### Preparación del worktree

- En el worktree, los submódulos `legacy/bitacora` y `legacy/planificador` estaban sin inicializar: sus carpetas estaban vacías. Sus URL son SSH y el sandbox oculta las llaves.
- Los llené con `git archive` de los commits fijados, `e642ebd` y `9589aa6`. Los tomé de los submódulos de la carpeta principal, que están en esos mismos commits y limpios. `diff -r` salió idéntico.
- No toqué metadatos de git.
- Al terminar volví a vaciar las dos carpetas. `git status` del worktree quedó limpio.

### Al terminar

- No quedan contenedores ni volúmenes del proyecto `tracker-fixtures`: `docker compose … ps -a` y `docker compose … volumes` salen vacíos.
- `tracker-db-1` y `tracker-legacy-db-1` siguen arriba y sanos.

### Conclusión

R23 también se cumple en otro día. El pendiente único queda cerrado, el veredicto `aprobado` se mantiene y no hace falta abrir una corrección.

## Revisión 2

Fecha: 2026-12-14 (America/Mexico_City)
Versión revisada: `a0ec47b`. Commits `2c22a2a..a0ec47b`: `31e439f` (leader), `97a9b6e` y `b684716` (correcciones) y `a0ec47b` (informe).
Veredicto: **APROBADO**, con un único pendiente: R23 en otro día.

### Las 3 correcciones

1. **gitleaks.** Corrí el paso del CI sobre todo el historial: `gitleaks git --no-banner --config .gitleaks.toml --redact --exit-code 1 .`, con el binario 8.30.1 verificado por su sha256. Revisó 84 commits, sin hallazgos y con **código 0**. El hallazgo que ya estaba en `main` (`ca279db`) también queda resuelto.
2. **`docs/security.md`.** «Fuera de este repo» ya no dice «Dos son Altas». Las 4 Altas están en la tabla «Fallas encontradas…» (`31e439f`), con citas que coinciden con lo que verifiqué en la revisión 1.
3. **Inventario de `POST bitacora:src/admin/usuarios.php`.**
   - La Respuesta (`docs/api-legacy.md:388`) dice ahora que un `clienteIds` que no existe da `200` y omite el vínculo, y el `500` queda solo para errores SQL.
   - Las Notas (`:402`) lo explican. Sus citas son correctas: `usuarios.php:57` (`$id > 0`), `admin_common.php:243` (`INSERT IGNORE`) y `:248` (`execute()`).
   - No queda en el inventario otra mención a la llave foránea.

### `.gitleaks.toml`: las 3 entradas permitidas son exactas

- Cada `[[allowlists]]` lleva `targetRules` con una sola regla, `condition = "AND"`, `paths` anclado (`^…$`) y `regexTarget = "match"` con el patrón anclado.
- Lo probé en un repo desechable con el mismo `.gitleaks.toml` y `gitleaks git`. Ya lo borré.

| Caso de la sonda | Resultado |
| --- | --- |
| La huella hex de `informe_auth.php` en `api/tests/fixtures/paridad/…json` | permitido (es el falso positivo) |
| La misma línea en `docs/b_otra_ruta.json` | **marcado** (`generic-api-key`) |
| Una clave `api_token` con el mismo valor hex, en la carpeta de fotografías | **marcado** |
| La clave `informe_auth.php` con un valor de 40 caracteres que no es hex | **marcado** |
| Un token con forma de PAT de GitHub en la carpeta de fotografías | **marcado** (`github-pat`: las otras reglas siguen activas) |
| La URL exacta de la prueba R16 en `api/tests/legacy_grabacion.rs` | permitido |
| La misma URL con otra clave, o con el host `…example.com.otro.net`, en el mismo archivo | **marcado** (2) |
| La URL exacta en `api/tests/f_otra_ruta.rs` y en `api/tests/legacy_grabacion2.rs` | **marcado** (2) |
| El ejemplo exacto en `progress/impl_herramientas-seguridad.md` | permitido |
| El ejemplo con otra clave en el mismo archivo, o el exacto en `progress/g_otra.md` | **marcado** (2) |

- La huella permitida acepta cualquier valor de 64 hex en esa clave. R18 ya exige que sea el sha256 real de `informe_auth.php`.
- **Filas de «Riesgos aceptados»:** las tres están completas: área, módulo, motivo, mitigación, quién aprueba y `revisar: 2027-03-14`. `init.sh` dice «Sin riesgos aceptados vencidos».
- La columna «Aprobado por» cita la aprobación general del humano del 2026-12-14, no una aprobación de cada fila. **Que el humano las vea al cerrar** (no bloquea).
- La prueba de R16 ya no lleva clave en sus URL. Sigue exigiendo que ninguna llamada a docker nombre el host, el usuario ni la base ajenos, y pasa.

### Verificación independiente

- **`./init.sh` completo sobre `a0ec47b`: código 0.**
  - Build y lint en verde (clippy `--all-targets -D warnings` y oxlint).
  - `legacy_inventario` 26 passed, `legacy_fotografias` 9 passed, `legacy_grabacion` 5 passed con 4 ignored. Las demás suites siguen en verde: calidad 26, config 6, entorno_dev 4, esquema_paridad 23, importador_* 58, salud 5 y vitest 5.
  - «OK formato al día», typecheck sin errores y `cargo audit`/`pnpm audit` sin vulnerabilidades.
  - Avisos: los de siempre (feature en progreso y grafo de mapas desactualizado, del cierre).
- **Pruebas `#[ignore]`, con `--verificar` completo (R15, R20, R23, R25):** `cargo test --manifest-path api/Cargo.toml --test legacy_grabacion -- --ignored --test-threads=1` da 4 passed en 150,5 s.
  - `--verificar` regrabó todo sin diferencias y no tocó las fotografías versionadas.
  - Después, el árbol es igual a `a0ec47b` en `api/`, `scripts/`, `docs/`, `compose.fixtures.yml` y `.gitleaks.toml`.
  - `docker compose -f compose.fixtures.yml ps -a` sale vacío. `tracker-db-1` y `tracker-legacy-db-1` siguen arriba (healthy).
- **Sin regresiones en R1–R25.**
  - Las 44 pruebas de la feature pasan.
  - Los cambios desde la revisión 1 son documentación, `.gitleaks.toml` y dos literales de la prueba de R16. No tocan `legacy/`, el escenario, `casos.json`, las fotografías ni `scripts/grabar-fixtures*`, así que las huellas de R2 y R18 siguen igual.
  - `traceability.md` no cambia y sigue sin filas «pendiente».

### Checkpoints que cambian respecto a la revisión 1

- [x] C8: gitleaks limpio en todo el historial. Las 3 excepciones son exactas y tienen su fila en «Riesgos aceptados»
- [x] C8: `docs/security.md` recoge las 4 fallas Altas
- El resto (C2–C7, C9–C11) sigue como en la revisión 1, todos marcados

### Pendiente único

- El design pide que el reviewer corra la grabación de punta a punta **otro día que el implementer**, para que R23 pruebe que nada depende del día.
- La grabación es del 2026-12-14 y las dos corridas de esta revisión también. Hay que correr `cargo test --manifest-path api/Cargo.toml --test legacy_grabacion -- --ignored` el 2026-12-15 o después, antes de marcar la feature `done`.
- Si sale alguna diferencia, el veredicto pasa a rechazado.

---

## Revisión 1 (histórico)

Fecha: 2026-12-14 11:30 (America/Mexico_City)
Versión revisada: `812d39c` (rama `feat/migracion-inventario-legacy`, commits `50b06f6..812d39c`)
Veredicto de la revisión 1: **RECHAZADO** (corregido en la revisión 2, arriba)

## Resumen

- `./init.sh` completo sale con 0. Las 44 pruebas de la feature pasan. Las 4 pruebas `#[ignore]` (R15, R20, R23 y R25), con el `--verificar` completo, pasan contra Docker. No dejan diferencias ni contenedores.
- Los 25 requisitos tienen pruebas que los nombran y filas reales en `traceability.md`. Con mutaciones, las pruebas de R17, R19, R20, R23 y R25, y la del Ejemplo de R6, fallan cuando falta el comportamiento.
- R14 se cumple. No hay claves, JWT, hashes ni correos o teléfonos reales en el inventario, en `casos.json` ni en las fotografías.
- Las 3 fallas conocidas tienen sus marcas, y las 4 fallas Altas nuevas son correctas. En la muestra de 19 endpoints contra el PHP, Roles, filtros, tablas y marcas son correctos.
- **Se rechaza por gitleaks:** el paso del CI falla con 59 hallazgos nuevos de esta feature (falsos positivos, pero bloquean el PR).
- Hay que corregir además dos textos:
  - `docs/security.md` dice que hay dos fallas Altas nuevas, y el inventario tiene cuatro;
  - la Respuesta de `POST bitacora:src/admin/usuarios.php` promete un 500 que no ocurre.

## Lo que hay que corregir

1. **gitleaks (C8, `docs/security.md` «Controles en el CI»).** Este paso del CI falla: `gitleaks git --config .gitleaks.toml --redact --exit-code 1 .`. Lo corrí con el binario 8.30.1 verificado por su sha256. En `50b06f6..812d39c` hay 59 hallazgos, todos de esta feature:
   - **57 `generic-api-key`**, uno por fotografía de los endpoints que incluyen `bitacora/src/informe/informe_auth.php`. La línea es la huella sha256 de ese archivo en `huellas.php`: la clave contiene `auth` y el valor tiene 64 caracteres hex. No es un secreto. Ejemplos: `api/tests/fixtures/paridad/bitacora/src/despachos/obtener_viajes/GET/admin.json:372`, `…/obtener_informes/GET/admin.json:120` y `…/obtener_seguimiento/GET/admin.json:145`. Son las 57 fotografías de `obtener_viajes`, `obtener_despachos`, `obtener_seguimiento`, `obtener_informes`, `obtener_informe_detalle`, `obtener_origen_destino`, `obtener_directorio_monitoreo`, `obtener_numeros_emergencia` y `planificaciones`.
   - **2 `credencial-en-url-de-base`** en `api/tests/legacy_grabacion.rs:144` y `:148`. Son las URL de MariaDB con usuario y clave inventados de la prueba de R16. Tampoco son secretos.

   La política de `docs/security.md` dice que «solo un falso positivo comprobado se permite en un `.gitleaks.toml` con la ruta y el patrón exactos, con su fila en "Riesgos aceptados"». Esa fila la aprueba el humano. También se puede evitar que gitleaks los vea. Al entregar, `gitleaks git` debe salir limpio para `50b06f6..HEAD`, y el informe debe mostrarlo. El design ya preveía tocar `.gitleaks.toml` «solo si gitleaks marca» algo. Nadie lo corrió.
2. **`docs/security.md`, «Fuera de este repo»** dice «Dos son Altas» y solo nombra `logistica`/`directorio_monitoreo` y la raíz web del Planificador. El inventario («Otras fallas vistas al inventariar») y el informe del implementer tienen **cuatro** filas Altas. Faltan dos:
   - el XSS almacenado de `POST bitacora:src/informe/guardar_informe.php`, Alta sin condiciones;
   - `POST bitacora:src/seguimiento/guardar_seguimiento.php`, Alta si las dos apps comparten `JWT_SECRET`.

   Hay que corregir el texto para que no subestime lo encontrado. Pasarlas a la tabla «Fallas encontradas…» lo decide el leader.
3. **Respuesta de `POST bitacora:src/admin/usuarios.php`** (`docs/api-legacy.md:388`). El inventario dice «`500` error SQL, p. ej. un `clienteIds` que no existe (falla la llave foránea y se revierte la transacción)», y eso es falso.
   - El vínculo se escribe con `INSERT IGNORE INTO usuario_clientes` (`bitacora/src/admin/admin_common.php:242`, desde `usuarios.php:58`).
   - Lo comprobé en una base desechable del `legacy-db` de dev (MariaDB 11.8): con `INSERT IGNORE`, la llave foránea rota da el aviso 1452, el `execute()` tiene éxito y no se inserta la fila.
   - Así que un `clienteIds` inexistente responde `200` y omite el vínculo sin avisar.
   - Es el contrato que usará `migracion-administracion`: hay que corregir esa línea de Respuesta (y su Notas, si lo menciona).

Al volver a revisar, corre otra vez las pruebas `#[ignore]`, con el `--verificar`. Si es otro día, cumple lo que pide el design: R23 sobre otro día de grabación.

## Salida resumida de `./init.sh` (mía, sobre `812d39c`)

```
✅ git, cargo, pnpm y docker disponibles
✅ Archivos del harness presentes · ✅ Sin secretos versionados · ✅ feature_list.json válido
⚠️  Feature en progreso: migracion-inventario-legacy (supera los gates para in_progress)
✅ STATUS.md sincronizado · ✅ Sin riesgos aceptados vencidos · ✅ Stack: higiene del stack sin avisos
⚠️  Mapas: grafo: 205 archivo(s) de código cambiaron después del grafo (es del cierre)
✅ Build exitoso (cargo build --locked + vite build)
legacy_inventario: 26 passed · legacy_fotografias: 9 passed
legacy_grabacion: 5 passed, 4 ignored (las de compose.fixtures.yml)
calidad 26, config 6, entorno_dev 4, esquema_paridad 23, importador_* 58, salud 5; vitest 5 passed
✅ Tests pasados (26 s)
✅ Lint sin errores (clippy --all-targets -D warnings + oxlint)
→ oxfmt 218 archivos, rustfmt 42, shfmt 2; AVISO sin formateador: Dockerfile (1), SQL (6) → OK formato al día
✅ Typecheck sin errores
cargo audit: No known vulnerabilities found (180 crates) · pnpm audit: sin vulnerabilidades
✅ Todo verde. Listo para trabajar.   Features: 2/21 completadas   (código de salida 0)
```

Además:

- `cargo test --manifest-path api/Cargo.toml --test legacy_grabacion -- --ignored --test-threads=1`: 4 passed en 149,9 s, R23 incluido. La prueba de R23 corre `scripts/grabar-fixtures --verificar` sobre todo y exige código 0 y las fotografías versionadas byte a byte iguales.
- Después, `git status` no muestra cambios en `api/`, `scripts/` ni `docs/`, y `docker compose -f compose.fixtures.yml ps -a` sale vacío. `tracker-db-1` y `tracker-legacy-db-1` siguen arriba (healthy).
- `bash scripts/stack-check`: sin avisos. `bash scripts/audit-deps`: 0 hallazgos, y composer no está instalado para `legacy/` (solo avisa, por decisión del humano).
- Limitación: corrí `--verificar` el 2026-12-14, el mismo día de la grabación (`034da57`, 10:43). El design pide otro día. Leí los handlers de lectura fotografiados: solo usan el reloj de PHP para el JWT, que se normaliza (`time()` en `planificador/src/api/viajes.php:214`). Los `date()` y `DateTime("today")` están en escrituras. No espero diferencias, pero queda por correr.

## Requisito → prueba → ¿suficiente?

| R | Pruebas | ¿La prueba es suficiente? |
| --- | --- | --- |
| R1 | `legacy_inventario.rs::r1_los_archivos_php_de_legacy_son_los_de_la_tabla_archivos`, `::r1_un_archivo_que_falta_y_una_fila_sin_archivo_se_nombran` | Sí. Prueba los dos sentidos (falta en la tabla, fila sin archivo) y las filas repetidas |
| R2 | `::r2_la_huella_de_cada_archivo_es_la_de_la_tabla`, `::r2_un_archivo_que_cambio_se_nombra` | Sí. Simula una `action` nueva en un archivo que ya existía y lo nombra |
| R3 | `::r3_la_clase_de_cada_archivo_es_coherente`, `::r3_una_clase_incoherente_se_nombra` | Sí. Detalle menor: la mutación provoca «endpoint sin filas» pero no lo comprueba. Las otras 4 ramas sí se comprueban |
| R4 | `::r4_cada_literal_de_un_selector_esta_en_el_indice_o_justificado`, `::r4_los_literales_se_detectan_en_comparaciones_arreglos_y_case` | Sí. Prueba `===`, `!=`, `in_array` de varias líneas y `case`, con su línea |
| R5 | `::r5_cada_fila_del_indice_esta_completa_y_tiene_detalle`, `::r5_un_id_malo_…_y_un_detalle_huerfano_se_nombran` | Sí. Exige los 10 problemas esperados, ni uno más |
| R6 | `::r6_cada_detalle_tiene_sus_campos_su_esquema_y_citas_que_existen`, `::r6_un_campo_vacio_una_columna_inexistente_y_una_cita_mala_se_nombran`, `::r6_el_ejemplo_de_un_endpoint_con_fotografias_nombra_una_que_existe` | Sí. La del Ejemplo solo tenía el caso positivo. La mutación que hice (`Ejemplo` de `health.php` apuntando a `no-existe.json`) **falla** y nombra el ID |
| R7 | `::r7_cada_escritura_sql_de_legacy_esta_en_el_inventario`, `::r7_una_escritura_o_un_ddl_sin_inventario_se_nombran` | Sí. Pide la lista exacta y no cuenta las tablas fuera del esquema |
| R8 | `::r8_la_feature_de_cada_endpoint_existe`, `::r8_una_feature_inexistente_y_un_retiro_sin_motivo_se_nombran` | Sí. El motivo de `retiro-propuesto` se comprueba solo con la palabra «retiro» en Notas. Es débil, pero los 5 retiros sí lo explican |
| R9 | `::r9_cada_servicio_externo_de_legacy_tiene_su_fila`, `::r9_un_servicio_sin_fila_y_una_fila_incompleta_se_nombran` | Sí |
| R10 | `::r10_cada_duplicada_nombra_un_id_que_la_lleva_de_vuelta`, `::r10_a_r13_las_marcas_que_faltan_o_sobran_se_nombran` | Sí: falta en los dos sentidos y el ID inexistente. La rama «no la lleva de vuelta» no tiene caso negativo |
| R11 | `::r11_sin_filtro_cliente_si_y_solo_si_…`, `::r10_a_r13_…` | Sí («falta»). «Sobra» usa el mismo `revisar_marca`, probado en R12 |
| R12 | `::r12_regla_de_oro_si_y_solo_si_…`, `::r10_a_r13_…` | Sí: falta, sobra y la restricción `[admin]` |
| R13 | `::r13_marcas_de_sesion_cors_diagnostico_y_privilegios`, `::r10_a_r13_…` | Sí: cors, sin-sesion, diagnostico sin Notas y escala-privilegios |
| R14 | `::r14_ni_el_inventario_ni_casos_ni_fotografias_tienen_secretos`, `::r14_cada_tipo_de_secreto_se_detecta_sin_repetir_el_valor` | Sí. Los 5 tipos, sin repetir el valor en el mensaje |
| R15 | `legacy_grabacion.rs::r15_compose_fixtures_tiene_su_mariadb_y_las_apps_de_legacy_sin_cambios`, `::r15_el_php_ve_la_fecha_ancla_sobre_el_escenario_recien_creado` (ignore) | Sí. `NOW()`, `CURDATE()` y `CURRENT_TIMESTAMP` con la cuenta `bitacora`, más 7 usuarios y 11 viajes del escenario. Pasó en mi corrida |
| R16 | `::r16_una_opcion_desconocida_sale_con_1_…`, `::r16_no_usa_variables_de_conexion_…` | Sí. 10 opciones malas sin llamar a docker. Con `DB_*`, `LEGACY_*` y `COMPOSE_*` definidas, solo nombra `compose.fixtures.yml` |
| R17 | `legacy_fotografias.rs::r17_cada_lectura_tiene_sus_casos_minimos_y_una_fotografia_por_caso` | Sí. No traía caso negativo. Quité `lector-sin-clientes` de `obtener_viajes` en `casos.json` y **falla** con 3 problemas que nombran el ID y el caso |
| R18 | `::r18_cada_fotografia_esta_completa_y_al_dia`, `::r18_una_fotografia_vieja_o_incompleta_se_nombra` | Sí: campo faltante y huellas viejas del escenario y del PHP |
| R19 | `legacy_grabacion.rs::r19_quita_el_bom_…`, `::r19_una_respuesta_que_no_es_json_…`, `legacy_fotografias.rs::r19_las_fotografias_anotan_cada_reemplazo_…` | Sí. Puse `<token>` sin anotar en una fotografía y **falla** con `$.data[0].nombre tiene <token> sin anotar` |
| R20 | `legacy_grabacion.rs::r20_una_lectura_que_cambia_la_base_falla_…` (ignore) | Sí. Con mutaciones **falla**: sin el `throw` de R20 (línea 521, `Some(0)` contra `Some(1)`) y con `efectos = []` (línea 550) |
| R21 | `legacy_fotografias.rs::r21_sesion_roles_y_cors_coinciden_…`, `::r21_un_inventario_que_no_coincide_se_nombra` | Sí: los 4 tipos de discrepancia |
| R22 | `::r22_el_escenario_tiene_datos_para_cada_lectura_y_correos_reservados`, `::r22_las_listas_vacias_se_distinguen_de_las_llenas` | Sí, con una excepción declarada: salta las lecturas con Lee `ninguna`. Solo cambia algo para `GET planificador:src/api/sheets.php`, que responde 410 en sus 4 fotografías. Eso es más débil que el texto de R22 («al menos una con estado 2xx»). Es razonable, porque no lee nada del escenario, pero lo decide el humano (no bloquea) |
| R23 | `legacy_grabacion.rs::r23_verificar_regraba_aparte_y_sale_con_0_solo_si_todo_es_igual` (ignore) | Sí. Con `comparar` mudo **falla** en la línea 614, porque una fotografía alterada ya no da código 1. El orden libre como multiconjunto no tiene caso negativo |
| R24 | `legacy_fotografias.rs::r24_el_escenario_con_la_fecha_ancla_se_importa_completo` | Sí: la carga en la fecha ancla y los conteos del escenario en Postgres |
| R25 | `legacy_grabacion.rs::r25_los_archivos_que_no_son_endpoint_responden_lo_que_dice_su_clase` (ignore) | Sí para `consola`: sin esa comprobación **falla** en la línea 667. La rama `biblioteca`/`sin-uso` con JSON o HTML no tiene caso negativo |

- Las 44 pruebas empiezan por su R-id. Cada R tiene al menos una.
- Los 15 hashes de `traceability.md` existen en la rama y corresponden a sus commits. No hay filas «pendiente».

## TDD: las dos desviaciones declaradas

**1. `grabar-fixtures.mjs` completo antes que las pruebas de R18, R20, R23 y R25.**

- El historial cuadra con lo declarado. En `b7e1d5b`, `2147ba3` y `749e42e`, el `.mjs` no tiene `CHECKSUM TABLE`, huellas, `noEndpoints` ni `comparar`, y `--verificar` lanza «todavía no está disponible». Eso llega en `8695e5a`, junto con sus pruebas.
- Los rojos que reporta (`Some(0)` contra `Some(1)` en R20, «todavía no disponible» en R23, `No such file` en R25) son los que esas pruebas dan contra esa versión.
- Comprobé con mutaciones que las pruebas detectan la falta del comportamiento. Quité del `.mjs` el `throw` de R20, la anotación de `efectos`, la comparación de `--verificar` y la comprobación de `consola`. R20, R23 y R25 **fallaron** en la aserción esperada. Restauré el archivo con `git checkout`: su sha256 es igual al de `812d39c`.
- **Acepto la desviación.** No hubo código de producción sin prueba que lo exija. Las pruebas discriminan y el rojo fue real, aunque la implementación ya estaba escrita. Lo que se pierde es lo que el test-primero obliga a diseñar. Por eso revisé a mano los huecos (abajo): ninguno bloquea.

**2. La grabación versionada se lanzó desde una prueba temporal de cargo sin versionar (`zz_grabar_ahora.rs`).**

- Es una forma de saltar el sandbox, no de saltarse una prueba. Las fotografías versionadas se pueden reproducir: mi `--verificar` completo, que corre el mismo `scripts/grabar-fixtures` desde una prueba versionada (R23), dio 0 diferencias.
- La prueba temporal no quedó en el repo: no aparece en `git ls-files` ni en el árbol. **Acepto la desviación.**

**Huecos que quedan (no bloquean):**

- Sin caso negativo: la rama `biblioteca`/`sin-uso` de R25, el multiconjunto de `orden_libre` en R23, «no la lleva de vuelta» de R10 y «endpoint sin filas» de R3.
- C4, historial: como en las features anteriores, es un commit por requisito, con la prueba y lo que la pone en verde juntos. Los rojos están en el informe (`a04e6c7` a `947c674`, de 10:00 a 10:43).

## gitleaks y R14

- **gitleaks 8.30.1**, como en el CI: `gitleaks git --no-banner --config .gitleaks.toml --redact --exit-code 1 .`, con el binario de la release verificado contra `GITLEAKS_SHA256`. **Sale con 1: 60 hallazgos.**
  - **59 son de esta feature** (`--log-opts=50b06f6..812d39c`). Están en «Lo que hay que corregir», punto 1: son falsos positivos, pero bloquean el CI.
  - **1 ya estaba en `main`**: `progress/impl_herramientas-seguridad.md:94` (commit `ca279db`), regla `credencial-en-url-de-base`. Es un ejemplo en prosa. No es de esta feature, pero el paso de gitleaks del CI ya falla en `main` por esa línea. **Lo decide el leader.**
- **R14, revisión a mano.** No imprimo ningún valor.
  - Sin `AIza…`, JWT, `$2y$`/`$argon2` ni URL de webhook de Make con ruta en `docs/api-legacy.md`, `casos.json` ni las 190 fotografías.
  - La clave con forma de Google que aparece 9 veces en la documentación de `legacy/bitacora` **no se copió**. Tampoco los ejemplos de `X-API-Key`.
  - Comparé los 14 valores con forma de clave de `legacy/` (docs, `.example` y PHP) contra el inventario y las fotografías. Solo coinciden dos identificadores de código: el nombre de variable de `bitacora/src/migracion/migrar_historico.php:163` y el texto `Authorization` de la lista de encabezados de `planificador/src/RequestValidator.php:77`. Ninguno es un secreto.
  - Correos: solo `@bitacora.local` (80) y `@example.com` (17).
  - Teléfonos: salen del seed de `legacy/bitacora` (datos de desarrollo ya versionados) o de los números de emergencia municipales de `01_schema.sql` (`numeros_emergencia_estado`, públicos). `escenario.sql` no agrega ninguno real.
  - `casos.json` no lleva contraseñas: los logins van por referencia y las fotografías guardan `"password": "<clave>"`.
  - Las contraseñas de desarrollo están en `scripts/grabar-fixtures.mjs` (`CLAVES`) y en la cabecera de `escenario.sql`, y son las mismas que la cabecera de `02_seed.sql`. gitleaks no las marca.

## Las 3 fallas conocidas de `docs/security.md`, en el inventario

| Falla | Marcas en el índice | ¿Correcto? |
| --- | --- | --- |
| (a) `POST planificador:src/api/planificador.php?action=write#tipo=usuarios` | `⚠️ sin-filtro-cliente ⚠️ escala-privilegios`, Roles `admin, editor, lector`, Feature `retiro-propuesto` | Sí |
| (b) `GET bitacora:src/informe/obtener_informes.php` y `…/obtener_informe_detalle.php` | Sesión `opcional`, Filtro `parcial`, `⚠️ sin-filtro-cliente ⚠️ sin-sesion ⚠️ cors-abierto`. Sus `sin-sesion.json` responden 200 con lo mismo que `admin` | Sí |
| (c) `GET planificador:src/api/test.php?action=read` y `?action=write` | Sesión `ninguna`, `⚠️ sin-sesion ⚠️ diagnostico`, `retiro-propuesto` | Sí |

## Las 4 fallas Altas nuevas («Otras fallas vistas al inventariar»)

Las verifiqué leyendo `legacy/`, sin tocarlo.

1. **`write` de `logistica` y `directorio_monitoreo` sin revisar el rol: correcta.**
   - `handle_write` (`planificador/src/api/planificador.php:1071-1102`) solo pide una sesión (`get_request_context`) y despacha por `tipo` sin mirar `role`. Un `lector` escribe.
   - En `handle_write_logistica` (`:822`), el cliente se fuerza solo si el usuario tiene exactamente 1 cliente (`:850-853`). Con 0, o con 2 o más, sale de la fila: `get_or_create_cliente` (`:273`) lo crea si no existe (`INSERT INTO clientes`, `:310`), y nada coteja que esté en `allowed_cliente_ids`.
   - El `INSERT … ON DUPLICATE KEY UPDATE` de `despachos` pisa ruta, horarios e instrucciones de la fila de otro cliente, y `get_or_upsert_unidad` hace lo mismo con su unidad.
   - En `handle_write_directorio_monitoreo` (`:978`), el 403 (`:1008-1013`) solo se aplica si `allowedIds` no está vacío. Un no `admin` sin clientes escribe en cualquiera.
   - «Alta» es justo.
2. **Raíz web del Planificador: correcta, con la gravedad condicionada bien anotada.**
   - El `dockerfile` copia todo el repo a `/var/www/html` (`:22`, `DocumentRoot` en `:33`, `Require all granted`) y crea `logs/` dentro (`:27`).
   - `src/config.php:41` escribe ahí el log de errores en producción, y `.htaccess` (12 líneas) solo quita el listado y pone encabezados. No hay otro `.htaccess`.
   - En la imagen Docker, `.dockerignore` deja fuera los archivos de entorno y `credentials/`, pero `logs/error.log` queda servible.
   - En Hostinger, `DEPLOYMENT_HOSTINGER.md:24` clona el repo en el directorio público, donde luego se ponen el archivo de entorno y `credentials/google.json`. Depende de si el servidor los niega.
   - «Alta, por confirmar» es la clasificación correcta.
3. **`guardar_seguimiento.php` pisa el seguimiento de otro cliente: correcta.**
   - Con `despachoId` > 0, `resolve_despacho` (`bitacora/src/seguimiento/guardar_seguimiento.php:74`) busca solo por id y devuelve el cliente de ese despacho. El permiso (`:291-296`) se revisa contra ese cliente, no contra `folio`/`unidad`/`fecha`.
   - `seguimiento_despacho` tiene `UNIQUE (folio, unidad, fecha_programada)` y `UNIQUE (despacho_id)` (`01_schema.sql`). Un `editor` que manda un despacho suyo con el folio, la unidad y la fecha de otro cliente hace que el upsert actualice la fila ajena: reasigna `cliente_id` y `despacho_id` y escribe los reales.
   - Después, el `SELECT id … WHERE despacho_id = ?` encuentra esa fila y el `DELETE FROM seguimiento_incidencias` (`:447`) borra sus incidencias.
   - Solo un token del Planificador lo alcanza (la Bitácora niega el login a `editor`). «Alta, si comparten `JWT_SECRET`» es justo.
4. **XSS almacenado en `titulo` de un informe: correcta.**
   - `guardar_informe.php:31` toma `titulo` sin escapar ni filtrar, y lo guarda en el `INSERT`/`UPDATE` (`:108-200`).
   - Lo usa `informes_get_auth_user($conn, true)` (`:22`), así que cualquier sesión, `lector` incluido, guarda informes.
   - La lista de informes de `bitacora/src/index.html` arma `${titulo}` dentro de un template que asigna `container.innerHTML = html` (`:17845`), sin usar el `escapeHtml` que el mismo archivo define (`:10690`). Un `<img onerror>` en el título se ejecuta en la sesión del admin que abre la lista, y el admin ve los informes de todos los clientes.
   - «Alta» es justo.

Ninguna es exagerada ni falsa.

## Muestra de endpoints contra el PHP

Comparé estos 19 endpoints contra el PHP y las bibliotecas que incluye: un endpoint por carpeta de `src/`, los 8 `regla-de-oro`, el `escala-privilegios` y el `actualizar_tramo` del Planificador. Para cada uno revisé Roles, Sesión, Filtro por cliente, Lee/Escribe, Marcas y 2–3 citas.

| Endpoint | Resultado |
| --- | --- |
| `POST bitacora:src/api/viajes.php?action=actualizar_tramo`, `guardar_gps`, `agregar_incidencia`, `eliminar_incidencia` | Correctos. `get_current_user_or_fail` solo rechaza `lector` (`bitacora/src/api/viajes.php:240`): Roles `admin, editor`, filtro por `usuario_clientes`, `regla-de-oro`, `duplicada` y `cors-abierto` |
| `POST bitacora:src/seguimiento/guardar_seguimiento.php` | Correcto. `informes_get_write_user` (`informe_auth.php:73`) da `admin, editor`, con filtro `parcial` (ver falla Alta 3) y `regla-de-oro` |
| `planificador:src/api/viajes.php` `guardar_gps`, `agregar_incidencia` y `eliminar_incidencia` | Correctos. `assert_can_write` da `admin, editor` y `assert_cliente_access` filtra por cliente. `agregar_incidencia` no guarda `creado_por` (`:1859`), como anota el inventario |
| `PUT planificador:src/api/viajes.php?action=actualizar_tramo` | Correcto **sin** `regla-de-oro`: los 6 reales llevan `[admin]`, porque un no `admin` que manda uno recibe 403 antes del `UPDATE` (`planificador/src/api/viajes.php:1661`). No escribe GPS ni `operador_monitoreo` |
| `POST planificador:src/api/planificador.php?action=write#tipo=usuarios` | Correcto: sin control de rol, Filtro `ninguno` y `escala-privilegios` |
| `GET planificador:src/api/viajes.php?action=listar` | Correcto (sin clientes, 403: `:334`) |
| `POST bitacora:src/admin/usuarios.php` | Roles, filtro y marcas correctos (`require_admin_user`, `admin_common.php:99`). **Respuesta incorrecta**: corrección 3 |
| `GET bitacora:src/contactos/obtener_directorio_monitoreo.php`, `GET bitacora:src/despachos/obtener_viajes.php` | Correctos (`informes_sql_clientes`; sin clientes, `1 = 0`) |
| `POST bitacora:src/importaciones/importar_viajes.php?action=preview` | Correcto: solo `admin` (`:776`), `+import_lotes` y `+import_lote_errores`, con el DDL de `import_ensure_tables` |
| `GET bitacora:src/informe/obtener_informes.php` | Correcto: Sesión `opcional` (`:62`) y filtro `parcial`. Matiz: si no existiera `created_by_usuario_id`, la rama de `:73-84` leería `usuario_clientes`, y Lee no la nombra. Con el esquema actual esa rama no se alcanza |
| `GET bitacora:src/notificaciones/planificaciones.php` | Correcto: solo `admin` (`:33`), `lectura-con-escritura` sobre `notificaciones`, `notificaciones_estado` y `notificacion_viajes` |
| `POST bitacora:src/origen_destino/actualizar_origen_destino.php` | Correcto, con un matiz de criterio. Lleva `usuario_clientes`, aunque su fila se comparte entre clientes por (folio, unidad, fecha), como en `guardar_seguimiento.php`, que lleva `parcial`. Es defendible, porque el permiso se revisa contra el despacho. Si se cambia a `parcial`, R11 exige además `sin-filtro-cliente` |
| `POST bitacora:src/usuarios/login.php` | Correcto: `admin, lector`, porque a `editor` lo rechaza con 403 (`:248`). Sesión `credenciales` |

- También busqué marcas que falten. Revisé todas las escrituras de los dos repos sobre `viaje_tramos`, `seguimiento_despacho`, `viaje_incidencias`, `seguimiento_incidencias`, `usuarios`, `usuario_clientes` y `usuario_tabs`, más `bitacora:src/admin/*` (solo `admin`) y todo `planificador.php`.
- No falta ninguna `regla-de-oro` ni `escala-privilegios`. `crear_usuario_cliente.php` escribe usuarios, pero es `consola`.
- La única discrepancia real de la muestra es la Respuesta de `admin/usuarios.php` (corrección 3).
- Otro matiz, que no bloquea: con un `JWT_SECRET` mal configurado, `bitacora/src/api/viajes.php` responde 401 y no 500 (`:215-219`). Es un dato de paridad.

## Checkpoints

### C2 — Estado coherente

- [x] Solo 1 feature `in_progress` (`migracion-inventario-legacy`); `init.sh` lo confirma
- [x] `progress/current.md` describe la sesión activa. El leader tiene un cambio sin commitear que no es de esta entrega

### C3 — Arquitectura

- [x] La feature no toca `api/src/`: solo `api/tests/`, `docs/`, `scripts/` y `compose.fixtures.yml`, como dice el design
- [x] Las capas domain, application e infrastructure no cambian

### C4 — TDD

- [x] Cada R1–R25 tiene al menos una prueba que lo nombra (44 pruebas `r<n>_…`)
- [x] Historial: un commit por requisito con su rojo declarado. Las 2 desviaciones son aceptables, y las mutaciones muestran que las pruebas discriminan (ver «TDD»)

### C5 — Trazabilidad

- [x] `traceability.md` sin filas «pendiente», con hashes reales
- [x] Los commits llevan R-ids. Usan `feat`, `test` y `docs`, como en las features anteriores

### C6 — Spec aprobada

- [x] `requirements.md` y `design.md` en `status: approved`. Casilla marcada el 2026-12-14, con las 5 respuestas del humano. La marcó el leader a pedido del humano
- [x] `requirements.md` y `design.md` no cambian en `50b06f6..812d39c`. Solo `tasks.md` y `traceability.md`

### C7 — Sin código huérfano

- [x] N/A: la feature no reemplaza nada. No quedó la prueba temporal `zz_grabar_ahora.rs` ni su archivo de argumentos

### C8 — Seguridad

- [x] `audit-deps` limpio (cargo audit y pnpm audit). Composer de `legacy/` no auditado, por decisión del humano
- [ ] **Sin secretos en el diff, pero gitleaks no sale limpio:** 59 falsos positivos nuevos que bloquean el CI (corrección 1)
- [x] Entradas externas nuevas (`scripts/grabar-fixtures`, `compose.fixtures.yml`) en «Entradas externas» de `docs/security.md`. Las opciones se validan antes de llamar a docker, con prueba de rechazo (R16). Los puertos solo están en `127.0.0.1` y la base no publica el suyo
- [x] Ninguna operación nueva sobre datos de usuarios: herramienta de desarrollo con datos inventados
- [x] Ningún control de seguridad desactivado. El compose usa `ENVIRONMENT=production`
- [ ] `docs/security.md` subestima las fallas Altas nuevas (corrección 2)

### C9 — Stack y dependencias

- [x] `sha2` 0.11.3 (sin features por defecto) y `regex-automata` 0.4.19 como `[dev-dependencies]`, ya en `Cargo.lock`. Entraron en el mismo commit (`a04e6c7`) y están en `docs/stack.md` §5
- [x] Estables, mantenidas, MIT/Apache-2.0 y sin compilación nativa. No duplican nada: el design descarta el crate `regex`
- [x] `scripts/stack-check` sin avisos. El script usa Node sin paquetes y `pnpm-lock.yaml` no cambia
- [x] Fase de migración: queda en verde. Las fotografías son la base de las pruebas de paridad de §6.3, no se cambia nada de producción y no se adelanta trabajo de otra fase

### C10 — Formato

- [x] `FORMAT_CMD` de `init.sh` dice «OK formato al día» (oxfmt, rustfmt, shfmt)
- [x] `escenario.sql` (sin formateador) está formateado a mano. Ninguna línea pasa de 100 en los `.rs`, `.mjs`, `.sql`, `compose.fixtures.yml` ni `scripts/grabar-fixtures`
- [x] Sin formateo masivo ajeno a la feature

### C11 — Producto y diseño propios

- [x] `docs/product.md` approved. Usa el vocabulario del dominio y los textos en español de México
- [x] N/A (interfaz): la feature no tiene interfaz

### Variables de entorno (AGENTS.md §4)

- [x] Ninguna variable nueva para la API, el importador ni el script. El compose solo define las variables propias de las apps legacy, con valores de desarrollo. No hay nada que agregar a `docs/conventions.md` ni a `.env.example`

## Observaciones que no bloquean (para el leader o el humano)

- **`--remove-orphans` y el `.env` de la raíz.** `docker compose` lee el `.env` del directorio del proyecto aunque el script limpie su entorno. Si alguien pone ahí `COMPOSE_PROJECT_NAME=tracker`, el `down --remove-orphans` de `apagar()` (`scripts/grabar-fixtures.mjs:292`) borraría los contenedores de `compose.dev.yml`. Los volúmenes no. Hoy `.env.example` no la define. Es poco probable, pero conviene saberlo.
- **`--verificar --solo <ID>` contra la carpeta versionada** siempre da código 1: todo lo que no se regraba sale como «no se regrabó». Solo sirve con una `--salida` aparte, como hace la prueba de R23. Ni la spec ni `docs/verification.md` lo prometen.
- **R20 revisa por endpoint, no por caso.** Si una lectura escribe, el error sale después de escribir sus fotografías en la salida. En la carpeta versionada quedarían reescritas hasta revertirlas. El design lo describe así.
- **`pull_policy: build`** en `compose.fixtures.yml` reconstruye las imágenes PHP en cada `up` (con caché). El design decía «si faltan».
- **`docs/PLAN.md` ya marca la Fase 0 como terminada** antes de cerrar la feature. Si el cierre pasa otro día, hay que ajustar la fecha.
- La excepción de R22 para `sheets.php` y la gravedad de las fallas nuevas las decide el humano.

## Nota del leader (2026-12-14)

El humano decidió cerrar la feature sin esperar al otro día. R23 sobre otro día se corre el 2026-12-15 como verificación posterior; si sale con diferencias, se abre una corrección.
