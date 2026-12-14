# review: migracion-importador

Fecha: 2026-12-13 20:05 (America/Mexico_City)
Veredicto: **RECHAZADO**

Alcance revisado: rama `feat/migracion-importador`, commits `8dc370b..f0ee735`
(10 commits, 42 archivos, +7155/−135). El árbol de trabajo no tiene cambios
sin commitear en código, specs ni docs: lo único nuevo es este informe.
Los demás archivos sin seguimiento que muestra `git status` (`.bashrc`,
`.mcp.json`, `.vscode`…) son los marcadores del sandbox y no están en el
diff. `legacy/` no aparece en el diff y los submódulos siguen en
`e642ebd` y `9589aa6`.

Resumen: el importador está bien construido y mi `./init.sh` completo sale en
verde (116 pruebas de la API y 5 de Vitest). Leí cada prueba contra su
requisito: 23 de los 25 se cumplen tal como están escritos. Rechazo por:

1. **R18.** Tras una corrida que no cuadra (código 3), las identidades de
   PostgreSQL **no** vuelven a su estado previo. `setval` no es
   transaccional. Lo reproduje de punta a punta.
2. **R13 en modo incremental.** Un duplicado entre una fila nueva de la
   ventana y una fila vieja termina con código 1 (SQLSTATE 23505). R13 pide
   código 2 y el caso listado en el reporte. Lo reproduje de punta a punta.
3. **C10.** Hay líneas de más de 100 caracteres en archivos que se
   formatean a mano. Además, cuatro correcciones menores de documentación y
   una prueba que falta (corrección 4).

**C4 (TDD) no se cumple y no se puede corregir rehaciendo el historial.**
Necesita una decisión explícita del humano (observación C4, abajo).

---

## Verificación de cada requisito (EARS contra el código y los tests)

| R | ¿Se cumple tal como está escrito? | Evidencia (leí el test y el código) |
|---|---|---|
| R1 | Sí | `importador_cli.rs:216` lanza el binario en los dos modos. `binario()` (`comun/importador.rs:56`) mata el proceso y falla si no termina solo, y un servidor HTTP nunca termina. Exige código 0, «resultado: código 0» y las líneas por tabla. `main.rs` despacha `importar` antes de `servidor()`. |
| R2 | Sí | 7 pruebas. Un «puerto espía» comprueba con `accept()` que el binario no se conectó. Cubren: variable ausente, vacía o con espacios, y con el esquema de la otra base; `postgresql://` y `mariadb://` aceptados; modo inválido, modo repetido, `--reporte` sin ruta o con carpeta inexistente, opción desconocida y subcomando desconocido, todos con `USO`. En ningún caso sale la contraseña marcada. El servidor arranca sin `LEGACY_DATABASE_URL`. |
| R3 | Sí, con la salvedad de la bloqueante 1 | MariaDB o PostgreSQL con contraseña equivocada (`RUST_LOG=trace`), base que no escucha y trigger que falla a media escritura: código 1, nombra la base, sin la contraseña y sin cambios. `describir()` (`mod.rs:229`) da solo SQLSTATE y restricción, salvo en las clases 08/28/3D/42, y además tacha las contraseñas. `disable_statement_logging()` está en las dos conexiones (`config.rs`). Un fallo **después** de `ajustar_identidades` (por ejemplo, en la verificación) deja las identidades movidas, igual que en R18. |
| R4 | Sí | `origen.rs:45-47` ejecuta `SET NAMES utf8mb4; SET time_zone='-06:00'; START TRANSACTION WITH CONSISTENT SNAPSHOT, READ ONLY` y todo se lee por esa conexión. La prueba (`importador_esquema.rs:51`) verifica con `SHOW GRANTS` que el usuario solo tiene `SELECT`. Corre `completo` e `incremental` con ese usuario y compara `CHECKSUM TABLE` de las 29 tablas antes y después. |
| R5 | Sí | Tabla nueva en el origen y columnas nuevas en `viajes` y `operadores`: código 2, cada una nombrada, sin escribir, en los dos modos. `migracion_backup_*` se ignora sin avisos. |
| R6 | Sí | Sin el fixture del Planificador se listan `operadores` y exactamente las 11 columnas del README, y quedan sus DEFAULT (`false`, `'manual'`, NULL). Una columna `NOT NULL` sin DEFAULT que no está en el origen da código 2. |
| R7 | Sí | `TRUNCATE` sin `CASCADE` (`destino.rs:332`). Una tabla ajena sin FK y `spatial_ref_sys` quedan intactas tras 3 corridas. Una FK ajena con `CASCADE` da 2 en los dos modos. Con `RESTRICT`, solo el completo da 2. |
| R8 | Sí | Los cuatro casos de la spec, en la función pura y de punta a punta (`importador_conversion.rs:40` y `:62`): `2026-12-11 09:30` → `15:30Z`; `2022-07-01 10:00` → `16:00Z` (no `15:00Z`); el `TIMESTAMP` insertado como `15:30Z` llega `15:30Z`; `DATE` llega igual. Ver la observación no bloqueante 4 sobre el caso `TIMESTAMP`. |
| R9 | Sí | ENUM, `TINYINT(1)`, `INT UNSIGNED` 4294967295, `DECIMAL(5,2)`, texto con ñ, emoji, `\n`, `\t` y espacios finales, y JSON con otro orden y otros espacios: llegan con el mismo valor (función pura y punta a punta). |
| R10 | Sí | Mismas claves. El siguiente id de `viajes` es 51 (`AUTO_INCREMENT` del origen), el de `viaje_tramos` es 12 (max+1), el de `contactos` es 1 (vacía) y el de `operadores` sin tabla en el origen también es 1. |
| R11 | Sí | `created_at` y `updated_at` iguales en 5 tablas. Una fila cambiada con `updated_at = updated_at` llega por el incremental (vía R21) con el `updated_at` del origen. Fuera de una corrida, el trigger pone `now()`. |
| R12 | Sí | Los seis tipos de la spec más `decimal_fuera_de_rango` (ver «Desviaciones»; `nulo_en_columna_obligatoria` no tiene prueba). En los dos modos: código 2, todos los casos con tabla, columna, clave y tipo, el texto largo con `longitud` 60 y `maximo` 50, y los conteos sin cambios. |
| R13 | **No (incremental)** | En modo completo sí: la prueba cubre huérfanas `CASCADE` y `RESTRICT`, un duplicado por restricción ausente y otro por collation `utf8mb4_bin`. En incremental, un choque entre una fila de la ventana y una fila que ya estaba termina con código 1 y sin la lista: ver la bloqueante 2. |
| R14 | Sí | Las cuatro correcciones, cada una con su clave y su regla. Todas las huellas cuadran con las correcciones aplicadas al origen, y una segunda corrida incremental también. |
| R15 | Sí | El binario corre con `RUST_LOG=trace` una vez con correcciones y otra con problemas de cada tipo. Se revisan stdout, stderr, los dos JSON y `importador_corridas.resumen`: no aparecen `SECRETO`, nombres, el correo del seed, `$2y$` ni placas. Los tipos del reporte solo tienen campos para claves primarias, longitud y máximo. |
| R16 | Sí | Las dos huellas (MariaDB y PostgreSQL) cuadran en las 29 tablas. Un reordenamiento físico no mueve la huella. Cada uno de 8 cambios de una sola columna sí la mueve (texto, NULL↔'', fecha, enum, instante, booleano, otro texto, PK). |
| R17 | Sí | Una línea por tabla con los 6 campos y «recarga completa/por updated_at». El JSON tiene `modo`, `codigo_salida`, `marca_origen -06:00`, `tablas`, `correcciones` y `problemas`, en la corrida correcta y en la de código 2. |
| R18 | **No** | Las tablas sí se revierten: las pruebas comparan la huella de todo PostgreSQL. Pero las identidades no se revierten: ver la bloqueante 1. |
| R19 | Sí | Borrado en el origen (con cascada), cambio, fila nueva y una fila solo en PostgreSQL: el completo deja exactamente el origen, por texto canónico fila a fila. Sobre un origen vacío deja el catálogo vacío. |
| R20 | Sí | Sin corrida previa trae todo. Con la base «antigua», la ventana trae la fila nueva, la cambiada y la de `updated_at` = marca − 5 min, sin recargar `viajes`. `viaje_incidencias` y `usuario_clientes` se recargan y borran lo que ya no está. Hay 12 tablas por `updated_at`. Con `ctid`, solo se reescribe la fila que cambió. |
| R21 | Sí | Una fila cambiada sin `updated_at` (`clientes`) y una fila borrada (`directorio_monitoreo`): las dos tablas se recargan, el reporte lo anota con «R21», cuadran y quedan iguales al origen. |
| R22 | Sí | La corrida correcta queda con su marca. La fallida queda con código 2, marca NULL y solo conteos. El `CHECK` rechaza una marca en una corrida no correcta. |
| R23 | Sí | Las 4 combinaciones de modos, con correcciones R14 presentes: misma foto canónica tras la segunda corrida, y 0/0/0 en cada tabla cuando la segunda es incremental. |
| R24 | Sí | Otra sesión tiene `pg_advisory_lock(CLAVE_BLOQUEO)`, que choca con el `pg_try_advisory_xact_lock` de la corrida. El importador da 4 con «otra corrida», sin filas ni registro. Al soltarse el bloqueo, la siguiente corrida da 0. |
| R25 | Sí | Las filas exactas por tabla con parámetros chicos. El día pico tiene 13 viajes y otro día 7. Cada tramo encuentra su despacho con la unión de `obtener_viajes.php`. Ninguna FK queda huérfana. `CHECKSUM TABLE` es igual tras regenerar (el generador borra y vuelve a insertar). El completo importa el volumen. |

---

## Checklist C2 — Estado coherente

- [x] Solo 1 feature `in_progress` (`migracion-importador`). `migracion-preparacion` está `done`
- [x] `progress/current.md` describe la sesión activa. Dice «implementer: en curso», aunque ya entregó: lo actualiza el leader
- [x] `progress/history.md`: lo valida `init.sh` (sin errores)

## Checklist C3 — Arquitectura

- [x] `domain/` no cambia y nada de `domain`, `casos` ni `routes` importa `importador`. Solo lo usan `lib.rs`, `main.rs` y `config.rs`
- [x] Contratos en domain: N/A (la feature no añade ninguno)
- [x] `api/src/importador/` es infraestructura temporal, como fijan el diseño y `AGENTS.md` §9.3. `conversion.rs` es puro, sin sqlx
- [x] Sin `unwrap()` ni `expect()` en el código nuevo (`unwrap_used` y `expect_used` en deny). Errores con un tipo propio que nombra la base

## Checklist C4 — TDD

- [x] Cada R1–R25 tiene pruebas que lo nombran (`r<n>_…`, 52 en total). Las 52 referencias de `traceability.md` existen, y no hay pruebas sin referencia
- [ ] **El historial no muestra test primero.** `c90c300` trae los 8 archivos de `api/src/importador/` completos (2 838 líneas: conversión, plan, destino, verificación, reporte), junto con las pruebas de R1–R3 y R24 solamente. Los commits siguientes (`9937987`, `940e104`, `baad660`) son `test(...)` sin código, y `b1689dd`, `867bce3` y `d4b48d2` solo tocan entre 15 y 42 líneas del módulo cada uno. Todo se commiteó en 32 minutos (19:13–19:45). El implementer lo declara: casi todas las pruebas de R4–R25 pasaron a la primera, y solo vio rojo en R6 y en pruebas mal planteadas de R4, R19 y R20. Eso incumple la regla 1 de `docs/verification.md` («regla central… no una sugerencia»). Además, `tasks.md` marca «(1) Escribir test que falla» en los 25 requisitos, y eso no es lo que pasó. Ver la observación C4

## Checklist C5 — Trazabilidad

- [x] `traceability.md` sin filas «pendiente» (la única aparición es la línea de la regla). Los 8 hashes existen y corresponden a sus commits
- [x] Commits con R-ids. Tres usan `test(migracion-importador)` en lugar de `feat(…)`: son los commits sin implementación, y por eso se nota el problema de C4. Se acepta el tipo `test`

## Checklist C6 — Spec aprobada

- [x] `requirements.md`, `design.md` y `traceability.md` con `status: approved`. La casilla está marcada el 2026-12-13 con las 4 respuestas del humano. La marcó el leader a pedido del humano: conviene que el humano lo confirme
- [x] `requirements.md` y `design.md` no cambian en `8dc370b..HEAD`

## Checklist C7 — Sin código huérfano

- [x] N/A: la feature no reemplaza nada. El driver mysql pasó de `[dev-dependencies]` a `[dependencies]` sin dejar la entrada vieja

## Checklist C8 — Seguridad

- [x] `bash scripts/audit-deps`: cargo-audit con 0 vulnerabilidades (180 crates) y pnpm audit sin vulnerabilidades. composer no está instalado, así que `legacy/` no se auditó en local (igual que antes; en CI corre cada semana y solo avisa)
- [x] Sin secretos en el diff:
  - no hay ningún `.env` real;
  - las credenciales son las de desarrollo: `root/root` de `legacy-db` en `.cargo/config.toml`, permitida en `.gitleaks.toml` solo contra localhost; `bitacora/bitacora` y un `JWT_SECRET` de desarrollo en `compose.linea-base.yml`, documentados;
  - las pruebas arman las URL por partes;
  - `init.sh`: «Sin secretos versionados». `gitleaks` no está instalado en la máquina.
- [x] Entradas nuevas validadas, con prueba de rechazo:
  - variables `DATABASE_URL` y `LEGACY_DATABASE_URL`, argumentos `importar <modo> [--reporte <ruta>]` (R2);
  - datos del origen, convertidos o rechazados (R5–R7, R12–R14);
  - parámetros de los scripts, validados con regex antes de armar SQL. `volumen-sintetico` se niega a tocar la base `bitacora`.
- [x] Autorización: herramienta de operador sin usuarios finales. El origen basta con `SELECT` (R4). En el destino, el importador solo escribe el catálogo y `importador_corridas`, con bloqueo (R7, R24)
- [x] Ningún control de seguridad desactivado. El trigger se salta solo con `tracker.importando`, no con `session_replication_role` ni con `DISABLE TRIGGER`
- [ ] Tabla «Entradas externas» de `docs/security.md:39`: la fila del importador no menciona los argumentos de CLI (`--reporte <ruta>` escribe un archivo en la ruta que se le da). Ver la corrección 4c. Lo demás está: variables, origen, línea base

## Checklist C9 — Stack y dependencias

- [x] Stack conforme a `docs/stack.md` (`migrating`, aprobado). Ninguna pieza nueva de stack
- [x] `Cargo.toml` y `Cargo.lock` en el mismo commit (`c90c300`). `serde_json` 1.0.157 ya estaba en el lock (el diff del lock es 1 línea). La feature `mysql` de sqlx no agrega crates
- [x] Versiones exactas y estables, MIT/Apache, sin compilación nativa nueva
- [x] Sin librerías duplicadas
- [x] `bash scripts/stack-check`: «higiene del stack sin avisos». `docs/stack.md` §5 está al día (driver mysql como dependencia normal y `serde_json`)
- [x] Fase de migración:
  - verde en local y los 23 tests de paridad del esquema pasan;
  - rollback: revertir los commits (fase 2, nada en producción). La migración `0002` solo agrega una tabla y redefine una función;
  - no se adelantó trabajo de otras fases (no hay job, ni despliegue, ni cuenta de Hostinger, ni proxy).

## Checklist C10 — Formato del código

- [x] `bash scripts/format --check` sobre los archivos de la feature: «OK formato al día» (rustfmt 22, oxfmt 5)
- [ ] Sin formateador (SQL y los dos scripts sin extensión, que `scripts/format` no reconoce como shell): hay líneas de más de 100 caracteres. Ver la corrección 3. Los brazos de `case` en una línea (`--base) base=…; shift 2 ;;`) siguen el estilo de `scripts/format` y `scripts/setup-tools`: se aceptan por la regla 1 de §4.1
- [x] Sin formateo masivo ajeno a la feature

## Checklist C11 — Producto y diseño propios

- [x] `docs/product.md` `approved`. Usa el vocabulario del dominio (viajes, tramos, despachos, operadores, unidades) y los mensajes en español de México («la corrida se confirmó…», «ya hay otra corrida del importador en curso…»). Nada fuera de alcance
- [x] N/A (interfaz): la feature no tiene interfaz (lo dice la spec). No toca `web/`
- [x] Textos reales, sin relleno. Los números de la línea base son medidos y los reproduje (abajo)
- [x] N/A accesibilidad y patrones prohibidos (sin interfaz)

---

## Línea base (`docs/stack.md` §6.3)

- **Documentación:** tiene fecha (2026-12-13), los parámetros del volumen (el supuesto de §1, pregunta 1: 730 días, 100 viajes por día, 250 el día pico, 3 tramos, 40×25 unidades y 60 usuarios), los conteos resultantes, la máquina y el método de cada métrica, con la salvedad de que es una cota optimista. Cumple lo que pide el entregable.
- **Reproducibilidad:** levanté `bitacora` y `planificador` con
  `compose.linea-base.yml` y corrí el método documentado:
  `docker compose … run --rm medidor medir --dia 2026-12-11`.

  | Métrica | Medido por el implementer | Medido por mí |
  |---|---|---|
  | Listado, p50 / p95 | 118 / 122 ms | 105 / 108 ms |
  | Detalle, p50 / p95 | 3 / 4 ms | 3 / 3 ms |
  | Memoria en reposo, `compose stats --no-stream` tras ≥6 min sin tráfico | Bitácora 24.5 MiB, Planificador 17.7 MiB | Bitácora 24.4 MiB, Planificador 19.7 MiB |

  Las diferencias están dentro de lo esperable entre corridas. Las 400
  peticiones respondieron 200: el script falla con cualquier otra respuesta
  (`scripts/linea-base-php:124`). El método es reproducible con
  `scripts/linea-base-php`, aunque se haya ejecutado por partes. No corrí el
  modo sin subcomando de punta a punta: sus piezas son las mismas. Después
  quité los contenedores que había levantado (`rm -sf bitacora planificador`).
- La duración y la memoria del importador (`medir_importador`) no las repetí. Sí corrí ese ejemplo con el seed: funciona y mide.
- `db/dev/volumen/conteos-produccion.sql` tiene solo `SELECT` de agregados, salvo el bloque 6: ver la corrección 4b.

## Desviaciones declaradas por el implementer

- **Dos tipos de problema más** (`decimal_fuera_de_rango` y `nulo_en_columna_obligatoria`):
  - **Los acepto.** Caen dentro de la condición de R12 («un valor que PostgreSQL no puede guardar sin perder información»). Sin ellos, el cast de PostgreSQL fallaría con código 1 y sin la lista.
  - `decimal_cabe` no rechaza ceros finales que el cast quitaría sin perder nada (`conversion.rs:294-308`).
  - `decimal_fuera_de_rango` tiene prueba (`importador_datos.rs:248`). `nulo_en_columna_obligatoria` (`conversion.rs:190-196`) no la tiene: el nombre no aparece en `api/tests/` y ninguna prueba llama a `convertir(None, …, false)`. Ver la corrección 4e.
  - Conviene que el humano lo sepa y que se agregue a la tabla de política del diseño la próxima vez que se toque.
- **`api/examples/medir_importador.rs`:**
  - **Lo acepto** como herramienta de desarrollo para un entregable que el diseño no decía cómo medir. Valida `--base` y `--destino` (letras, dígitos y `_`), solo crea la base destino si falta y no tiene `unwrap`.
  - No está en la lista de `migracion-limpieza` del diseño. Al borrar `api/src/importador/` dejará de compilar, así que hay que borrarlo junto con él.
- **`tracker.importando`:**
  - Mecanismo: `set_config('tracker.importando','si', true)` dentro de la transacción de la corrida (`destino.rs:98`), y `tocar_updated_at()` devuelve `NEW` sin tocar la fila (`0002_importador.sql:41-55`). Es local a la transacción, la prueba de R11 demuestra que fuera de una corrida el trigger sigue igual, y `CREATE OR REPLACE` conserva los triggers que ya la usan.
  - Riesgo: cualquier sesión con permiso de `UPDATE` puede fijarla y cambiar una fila sin que cambie su `updated_at`. No salta permisos. Ya hoy esa sesión puede escribir el `updated_at` que quiera, salvo el mismo valor de antes. La bitácora de eventos, no `updated_at`, es la que lleva la trazabilidad.
  - Lo acepto tal como lo aprobó el diseño. Falta la decisión del humano que pide el implementer (observación 1).

---

## Observaciones

### Bloqueantes (el implementer las corrige; después, nueva revisión)

**1. R18 (y R3 a partir de `ajustar_identidades`): tras revertir, las identidades no quedan como antes.**

- Código:
  - `api/src/importador/mod.rs:335` llama a `ajustar_identidades` antes de `verificar` (`:336`), y `:351` lo repite antes de la segunda verificación de R21;
  - `api/src/importador/destino.rs:415-435` usa `setval(...)`.
- En PostgreSQL, `setval` **no se revierte** con la transacción. Lo comprobé en el PostgreSQL 18.7 de desarrollo, sobre una tabla temporal con identidad:

  | Dentro de una transacción revertida | Siguiente id |
  |---|---|
  | `setval(..., 900, false)` | 900 (no se revirtió) |
  | `ALTER TABLE … ALTER COLUMN id RESTART WITH 700` | 1 (sí se revirtió) |

- Reproducción de punta a punta, en una base de prueba que luego borré:
  1. `cargo run --manifest-path api/Cargo.toml --example medir_importador -- completo --base bitacora --destino revisor_r18` → código 0.
  2. En el destino: `ALTER TABLE viajes ALTER COLUMN id RESTART WITH 1000` y el trigger de R18 que altera `notas`. Estado de `viajes_id_seq`: `last_value 1000`.
  3. Segunda corrida `completo` → código 3, «no cuadraron… viajes. Se revirtió todo».
  4. `viajes_id_seq` quedó en **`last_value 5`**. Las filas sí volvieron a las de antes.
- Consecuencia: R18 dice «PostgreSQL queda **exactamente** como antes de la corrida», y no queda así. La identidad puede quedar **por debajo** de lo que estaba. Si en PostgreSQL hay filas con ids mayores, el siguiente `INSERT` sin id chocaría. Lo mismo pasa con cualquier error de código 1 que ocurra después de la línea 335 (por ejemplo, MariaDB que se cae durante la verificación).
- Las pruebas no lo detectan:
  - `importador_verificacion.rs:260` y `:280` comparan solo conteo y huella de las tablas;
  - en `r18_si_una_huella_no_cuadra…` la corrida previa ya dejó las identidades en el mismo valor que pondría la fallida.
- Lo que tiene que cumplir la corrección:
  - (a) tras un código 3, y tras un error a partir de ese punto, el estado de cada identidad del catálogo es el de antes de la corrida;
  - (b) una prueba `r18_…` lo demuestra partiendo de identidades distintas de las que dejaría la corrida, y se vio fallar antes de la corrección;
  - (c) R10 sigue cumpliéndose en las corridas correctas.

**2. R13 en modo incremental: un choque con una fila que ya estaba termina con código 1, sin la lista.**

- Código:
  - `api/src/importador/mod.rs:320-327`: en incremental, `cargar_paso` deja en `paso_<tabla>` solo las filas de la ventana de las 12 tablas por `updated_at`;
  - `buscar_duplicados` (`mod.rs:463-498`, con `destino::duplicados` en `destino.rs:283`) busca choques solo dentro de esa tabla de paso;
  - un choque entre una fila de la ventana y una fila que ya está en PostgreSQL y no está en la ventana no se ve. Aparece después como el error 23505 del upsert (`destino.rs:360-388`). `mod.rs:684-687` lo pasa por `fallo_de` (`mod.rs:255-262`), que lo convierte en código 1.
- Reproducción de punta a punta, en bases de prueba que luego borré:
  1. Origen = esquema + seed sin `uq_clientes_slug`, que es justo el caso «el origen no tiene esa restricción» de R13 y el mismo que usa `HUERFANAS_Y_DUPLICADOS` (`importador_datos.rs:283`) en modo completo. `updated_at` de `clientes` en 2020.
  2. `completo` → código 0.
  3. El «PHP» inserta `clientes (3, 'Copia', 'transportes-del-norte')`, el mismo slug que el id 1.
  4. `incremental` → **código 1**: «error en el PostgreSQL de destino: la base respondió con un error (SQLSTATE 23505, restricción uq_clientes_slug)». No hay `problemas` y no aparecen las claves 1 y 3.
- R13 pide código 2 y que el reporte liste la restricción y las claves de las filas que chocan, sin distinguir modo. La política de la pregunta 2 se basa en esa lista («una huérfana así indica datos corruptos que conviene ver antes del corte»). El job de `migracion-convivencia-lectura` solo correrá `incremental`, así que en producción este caso daría un error genérico.
- La «limitación conocida» del diseño (dos filas que intercambian un valor único) es otro caso y sí está aceptada.
- Las pruebas no lo cubren: `importador_datos.rs:294` (`r13_…`) solo corre `Modo::Completo`.
- Lo que tiene que cumplir la corrección:
  - (a) en incremental, un choque de una fila de la ventana con una fila existente (y entre filas de la ventana) da código 2, sin cambios, y en `problemas` aparecen la restricción y las claves de las filas que chocan;
  - (b) una prueba `r13_…` en modo incremental lo demuestra;
  - (c) R20 y R23 siguen en verde.

**3. C10: líneas de más de 100 caracteres en archivos formateados a mano** (`harness-code-format` §4.1, regla 4):

| Archivo | Líneas (largo) |
|---|---|
| `db/dev/volumen/generar.sql` | 133 (125), 134 (124), 135 (125), 136 (125), 137 (125), 140 (123) |
| `db/dev/volumen/conteos-produccion.sql` | 7 (101) |
| `scripts/volumen-sintetico` | 87 (104), 143 (123) |
| `scripts/linea-base-php` | 143 (143), 144 (125), 198 (115), 201 (195) |

**4. Correcciones menores** (en la misma vuelta):

- (a) `compose.linea-base.yml:16`: el ejemplo `run --rm medidor medir --dia AAAA-MM-DD --viajes 1,2,3` falla. `linea-base-php` no tiene `--viajes` (`scripts/linea-base-php:87`, «opción desconocida»).
- (b) `db/dev/volumen/conteos-produccion.sql:75-79`, el bloque 6 (`SELECT role … GROUP BY role`), devuelve los valores de texto de la columna `role`. Eso contradice:
  - la cabecera del propio archivo (líneas 9-11: «Ningún SELECT devuelve un valor de texto de las filas»);
  - el entregable de la spec («No devuelve ningún valor de texto de las filas»).

  Además, no está entre los agregados que pide la spec. Son etiquetas del ENUM, no datos personales, pero el humano lo va a correr en producción confiando en esa promesa. O se quita el bloque, o la cabecera dice la verdad y el humano lo acepta.
- (c) `docs/security.md:39`: la fila del importador tiene que nombrar los argumentos de CLI como entrada:
  - `importar <completo|incremental> [--reporte <ruta>]`;
  - cómo se validan: modo y opciones; carpeta del reporte que debe existir; uso y código 1 antes de conectarse;
  - que el reporte se escribe en la ruta que da el operador.
- (d) `specs/migracion-importador/tasks.md`: los «(1) Escribir test que falla» de los requisitos cuyo test no se vio en rojo tienen que reflejar lo que pasó. Una nota por requisito, o una nota general que remita al informe. Para las correcciones 1 y 2, el rojo previo queda registrado en `progress/impl_migracion-importador.md`.
- (e) Prueba para `nulo_en_columna_obligatoria`, dentro de la de R12 (código 2, caso listado con tabla, columna y clave) o en la función pura de `importador_conversion.rs`. Es comportamiento nuevo sin ninguna prueba.

### Observación C4 (decide el humano; no se corrige reescribiendo commits)

- El TDD de esta feature fue «implementación primero». En la feature anterior acepté un commit por requisito con su test y su código juntos, con el rojo declarado. Aquí el código de R4–R25 entró en `c90c300`, antes que sus pruebas, y casi todas pasaron a la primera.
- Eso incumple C4 y la regla 1 de `docs/verification.md`. **No hay que rehacer el historial para simularlo:** sería falsear la evidencia.
- Lo que resta es:
  1. que el humano decida si acepta la desviación para esta feature (queda anotado en `progress/current.md` o en el cierre);
  2. que las correcciones 1 y 2 se hagan test primero, con el rojo registrado.
- Compensé leyendo cada prueba contra su EARS y probando a mano los dos caminos que me parecieron más frágiles. Los dos fallaron (bloqueantes 1 y 2): son justo lo que una prueba escrita antes del código obliga a plantear.
- Fuera de eso, las pruebas sí discriminan. Ejemplos: R16 con 8 mutaciones, R20 con `ctid`, R2 con el puerto espía. El implementer también desactivó R14d y vio fallar su prueba.

### No bloqueantes (para el leader o el humano)

1. **`tracker.importando` en «Riesgos aceptados».** Está descrito en `docs/security.md:39` y en el diseño aprobado, pero no en la tabla «Riesgos aceptados», que lleva fecha de revisión. Las opciones:
   - que el humano lo acepte ahí;
   - que se cierre en `migracion-auth-roles` (por ejemplo, limitando quién puede usarlo).

   Es pregunta del implementer y la decide el humano, no el implementer.
2. **Reporte no escrito tras confirmar.** `api/src/main.rs:63-78`: si no se puede escribir el `--reporte` **después** de confirmar, la salida es 1. La tabla de códigos dice que 1 es «nada se confirmó», y los datos sí se confirmaron. Es un caso raro: la carpeta se valida antes, pero quedan permisos o disco lleno. Convendría dejarlo claro en el mensaje o en la spec.
3. **`medir_importador` en la limpieza.** Añadir `api/examples/medir_importador.rs` a la lista de `migracion-limpieza` del diseño.
4. **R8, caso `TIMESTAMP`.** No discrimina la zona de la sesión: el `legacy-db` de desarrollo usa `TZ=America/Mexico_City`, que en diciembre de 2026 ya es −06:00. El código sí fija la sesión (`origen.rs:46`). Un `TIMESTAMP` de julio de 2022 lo habría discriminado. No es obligatorio: la spec solo pide el caso de 2026.
5. **R3, contraseña de PostgreSQL.** En la prueba de MariaDB que rechaza la conexión no se busca la contraseña de PostgreSQL (`tracker`, indistinguible de otros textos). El código tacha las dos.
6. **R23.** La foto canónica de la prueba excluye las columnas JSON. La verificación sí las compara aparte (`r18_un_json_distinto_tambien_descuadra`), así que el riesgo es bajo.
7. **Incremental de ~10 s sin cambios.** `despachos` y `unidades` se recargan siempre por `limpiar_historico_google_sheets.php`. Es pregunta 3 del implementer y la decide el humano en `migracion-convivencia-lectura`.
8. **Cierre.** `init.sh` avisa que el grafo de graphify quedó viejo (32 archivos): `bash scripts/project-maps graph` al cerrar.
9. **Estado de la máquina.** Dejé `legacy-db` y `db` como estaban: creé y borré mis bases de prueba (`revisor_r18` y `revisor_r13`) y revoqué el permiso temporal. `bitacora_volumen` y `tracker_volumen` siguen ahí.

---

## Output de ./init.sh

Ejecutado por mí, fuera del sandbox, sobre `f0ee735`, con `db` y `legacy-db`
arriba (última corrida, 20:00). Salió con código 0. Salida resumida: quité
los colores, las líneas `test … ok` individuales y las de vite/cargo sin
información. oxfmt cuenta 25 archivos porque incluye este informe.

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
✓ Lockfile passes supply-chain policies
· Lockfile is up to date, resolution step is skipped
Packages awaiting approval:
  @tanstack/react-router  skills
  @tanstack/router-plugin  skills
Done in 48ms using pnpm v12.26.0
✅ Dependencias instaladas (1 s)
→ Verificando coherencia del harness...
✅ Archivos del harness presentes
✅ Sin secretos versionados
✅ feature_list.json válido
⚠️  Feature en progreso: migracion-importador
✅ Feature 'migracion-preparacion' supera los gates para done
✅ Feature 'migracion-importador' supera los gates para in_progress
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
⚠️  Mapas: grafo: 32 archivo(s) de código cambiaron después del grafo. Ejecuta: bash scripts/project-maps graph
✅ Mapas: diagramas no configurados (opcional; ver skill docs-project-maps)
✅ Mapas: diagrama del stack no configurado (opcional; ver skill docs-project-maps)
→ Build...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.07s
$ vite build
✓ 159 modules transformed.
dist/assets/index-Bow86K-v.js   321.55 kB │ gzip: 102.87 kB
✓ built in 164ms
✅ Build exitoso (1 s)
→ Ejecutando tests...
tests/calidad.rs                test result: ok. 26 passed; 0 failed
tests/config.rs                 test result: ok.  6 passed; 0 failed
tests/entorno_dev.rs            test result: ok.  4 passed; 0 failed
tests/esquema_paridad.rs        test result: ok. 23 passed; 0 failed (2.33s)
tests/importador_cli.rs         test result: ok. 13 passed; 0 failed (1.67s)
tests/importador_conversion.rs  test result: ok.  7 passed; 0 failed (0.94s)
tests/importador_datos.rs       test result: ok.  8 passed; 0 failed (2.25s)
tests/importador_esquema.rs     test result: ok.  9 passed; 0 failed (2.62s)
tests/importador_modos.rs       test result: ok.  8 passed; 0 failed (3.95s)
tests/importador_verificacion.rs test result: ok. 6 passed; 0 failed (1.88s)
tests/importador_volumen.rs     test result: ok.  1 passed; 0 failed (1.20s)
tests/salud.rs                  test result: ok.  5 passed; 0 failed (2.00s)
$ vitest run
 Test Files  1 passed (1)
      Tests  5 passed (5)
✅ Tests pasados (20 s)
→ Lint...
$ oxlint --deny-warnings
✅ Lint sin errores
→ Formato...
→ oxfmt (JS/TS y web): 25 archivo(s)
→ rustfmt (Rust): 37 archivo(s)
→ shfmt (Shell): 2 archivo(s)
AVISO sin formateador automático: Dockerfile (1), SQL (5). Los formatea el agente con la skill harness-code-format
OK formato al día
✅ Código con formato
→ Typecheck...
$ tsc --noEmit
✅ Typecheck sin errores
→ Auditoría de dependencias...
      Loaded 1641 security advisories (from /home/pakotako/.cargo/advisory-db)
    Scanning api/Cargo.lock for vulnerabilities (180 crate dependencies)
No known vulnerabilities found
✅ Sin vulnerabilidades sobre el umbral (o solo riesgos aceptados y vigentes)
══════════════════════════════════════════
✅ Todo verde. Listo para trabajar.
  Features: 1/21 completadas | 19 pendientes
  Próxima feature:
  [#3] migracion-inventario-legacy (P1)
```

Verde, pero no basta para aprobar: las bloqueantes 1 y 2 son requisitos que
no se cumplen y que la suite no ejercita.

---

# Revisión 2

Fecha: 2026-12-14 09:00 (America/Mexico_City)
Veredicto: **APROBADO**

Alcance: `f0ee735..bac1776` (6 commits: `b2f6395`, `259bb4a`, `92ffdd0`,
`b6ea900` y `2810e3a` del implementer; `bac1776` del leader). Leí las
correcciones contra el código y no solo contra el informe del implementer.

Resumen: las dos bloqueantes quedan corregidas. Las reproduje de punta a punta
como en la revisión 1, y vi que las pruebas nuevas fallan contra el código
anterior. Las correcciones 3 y 4a–4e también están hechas. Mi `./init.sh`
completo sale en verde con 122 pruebas de la API (6 más que en la revisión 1)
y 5 de Vitest, sin regresiones en R1–R25. Quedan observaciones que no
bloquean (abajo).

## Bloqueante 1 — R18 y R3: identidades tras una corrida que no se confirma

- **Código** (`b2f6395`):
  - `destino::ajustar_identidad` (`api/src/importador/destino.rs:454-495`)
    usa `ALTER SEQUENCE <secuencia> RESTART WITH n`, y solo si el siguiente
    valor cambia;
  - `mod.rs::ejecutar` lo llama una sola vez (`mod.rs:363-365`): después de
    la verificación y de la recarga de R21, justo antes de registrar la
    corrida y confirmar;
  - la secuencia sale de `pg_get_serial_sequence`, ya entre comillas, y `n`
    es un `i64`: no hay SQL armado con datos externos.
- **Reproducción de punta a punta.** Usé una base de prueba `revisor_r18`,
  que ya borré, con el origen `bitacora`:
  1. `completo` → código 0.
  2. Las 23 identidades del catálogo pasan a 5000–5022 y quedan guardadas en
     una tabla de foto.
  3. Con el trigger que altera `viajes.notas`, `completo` → **código 3**. Las
     23 identidades quedan iguales (0 distintas); por ejemplo, `viajes` sigue
     en 5022.
  4. Con un `CONSTRAINT TRIGGER … DEFERRABLE INITIALLY DEFERRED` que falla en
     el `COMMIT` sobre `viaje_tramos`, `completo` → **código 1** (SQLSTATE
     P0001). Las 23 quedan iguales: el ajuste se hizo y se deshizo con el
     `COMMIT` fallido.
  5. Sin triggers, `completo` → código 0, y R10 se cumple. Las identidades
     quedan en el `AUTO_INCREMENT` del origen: `viajes` 5, `viaje_tramos`
     12, `despachos` 12, `clientes` 3 y `contactos` 1. `operadores` queda en
     1 porque no existe en el origen.
- **Código 2:** lo comprobé en la reproducción de la bloqueante 2, con las
  identidades en 7000–7022. Tras el código 2 hubo 0 distintas.
- `importador_corridas` salta un id tras el fallo del `COMMIT`: el registro
  dentro de la transacción usó uno que se revirtió. No es una identidad del
  catálogo, y R22 solo pide registrar la corrida. No es un problema.

## Bloqueante 2 — R13 en modo incremental

- **Código** (`259bb4a`):
  - `buscar_duplicados` recibe `ventana_tabla.is_some()` (`mod.rs:327`);
  - para las claves únicas, no para la primaria (donde coincidir es
    actualizar), `destino::duplicados` (`destino.rs:289-349`) agrupa las
    filas del paso junto con las de PostgreSQL que no están en el paso y
    chocan con alguna de él;
  - la recarga de R21 sigue con `false` (`mod.rs:732`);
  - la comparación `p.col = d.col` usa la collation de la columna, igual que
    el índice único.
- **Reproducción de punta a punta.** Usé `revisor_r13` en las dos bases, ya
  borradas, y revoqué el permiso:
  1. Origen sin `uq_clientes_slug`, con `updated_at` de 2020. `completo` →
     código 0.
  2. Se inserta `clientes (3, 'Copia', 'transportes-del-norte')` y se corre
    `incremental`. Resultado: **código 2**, «problema: clientes.slug
     duplicada: 1 casos», «no se escribió nada». En la revisión 1, el mismo
     caso daba código 1 con SQLSTATE 23505.
  3. `clientes` en PostgreSQL quedó igual (0 filas cambiadas, según
     `EXCEPT` contra una foto), y las identidades también.
  4. `importador_corridas` registra la corrida con código 2, sin marca y
     solo con el conteo: lo que pide R22.
- **Las claves en el reporte JSON** las comprueba la prueba
  `r13_en_incremental_un_choque_con_una_fila_que_ya_estaba_termina_con_2`
  (`api/tests/importador_datos.rs`):
  - restricción `uq_clientes_slug` con `[{"id":"1"},{"id":"3"}]`;
  - en un segundo paso, dos filas nuevas que chocan entre sí, con sus claves;
  - conteos y filas de `clientes` sin cambios.

  `medir_importador` no escribe el reporte JSON, así que en mi corrida de
  punta a punta solo vi el texto.
- **Rendimiento:** un incremental sobre el volumen sintético (`bitacora_volumen`
  → `tracker_volumen`) tardó 10.3 s con 26 MiB de pico. Es igual que antes
  (10.4–10.7 s).

## C4 — Las correcciones se hicieron con la prueba primero

El humano ya aceptó la desviación de `c90c300`. Para las correcciones, comprobé
el rojo de forma independiente:

- Exporté `f0ee735` (el código de antes de la corrección) a un directorio
  temporal. Le puse los archivos de prueba de `HEAD` y corrí esas pruebas:
  - `r18_tras_un_codigo_3_las_identidades_quedan_como_antes`,
    `r18_tras_un_codigo_3_en_incremental_con_recarga_…` y
    `r3_si_falla_el_commit_las_identidades_quedan_como_antes` **fallan**,
    con el mismo mensaje y valores que registra el informe
    (`left: [("clientes", (3, false)) … ("viajes", (5, false))]`,
    `right: [("clientes", (1000, false)) … ("viajes", (1023, false))]`);
  - `r13_en_incremental_un_choque_con_una_fila_que_ya_estaba_termina_con_2`
    **falla** con código 1 (SQLSTATE 23505, `uq_clientes_slug`) en lugar de
    2;
  - `r13_con_codigo_2_las_identidades_quedan_como_antes` y
    `r12_un_nulo_en_una_columna_obligatoria_de_postgres_termina_con_2`
    pasan contra el código viejo, como declara el informe: el comportamiento
    ya existía. Quedan como pruebas de regresión. En la de
    `nulo_en_columna_obligatoria`, el implementer comprobó con una mutación
    que la prueba falla si el NULL pasa.
- Cada `fix(...)` trae su prueba y su corrección juntas, y el rojo está
  registrado en el informe. Es la misma práctica que acepté en
  `migracion-preparacion`.
- Borré el directorio temporal y su carpeta de compilación.

## Correcciones 3 y 4

- [x] **3 (C10):** ninguna línea pasa de 100 caracteres en `generar.sql`,
  `conteos-produccion.sql`, `volumen-sintetico`, `linea-base-php` ni
  `compose.linea-base.yml` (lo comprobé con `awk`). Los cambios de
  `generar.sql` son equivalentes:
  - `h + 6..9 h` = `6 + 4·(t−1)` horas;
  - 370, 425, 500, 555 y 590 min = 6 h 10, 7 h 5, 8 h 20, 9 h 15 y 9 h 50;
  - 390 min = 6 h 30;
  - la prueba de R25 sigue en verde.

  `bash -n` pasa en los dos scripts. Corrí `linea-base-php medir --dia
  2026-12-11` con el servicio `medidor`: funciona igual (listado p50/p95
  103/106 ms, detalle 3/3 ms). Después quité los contenedores.
- [x] **4a:** el ejemplo de `compose.linea-base.yml` ya no usa `--viajes`. El
  script sigue rechazando esa opción con «opción desconocida».
- [x] **4b:** se quitó el bloque 6 de `conteos-produccion.sql`. La cabecera
  dice qué devuelve: agregados más los nombres de tabla del bloque 1, que
  salen de `information_schema`.
- [x] **4c:** la fila de `docs/security.md:39` nombra
  `importar <completo|incremental> [--reporte <ruta>]`. Dice cómo se
  valida, que el reporte sobrescribe lo que haya en la ruta del operador, y
  que las secuencias se ajustan con `ALTER SEQUENCE … RESTART`.
- [x] **4d:** `tasks.md` tiene la «Nota TDD», y cada paso (1) remite a ella.
- [x] **4e:** nueva prueba
  `r12_un_nulo_en_una_columna_obligatoria_de_postgres_termina_con_2`, en los
  dos modos: código 2, el caso con tabla, columna, clave y tipo, y conteos
  sin cambios.

## Checklists (lo que cambia respecto de la revisión 1)

- **C2:** sigue habiendo una sola feature `in_progress`. `progress/current.md`
  registra la revisión 1 y las decisiones del humano.
- **C3:** el cambio está solo en `api/src/importador/`, sin `unwrap` ni
  `expect` (clippy `--all-targets -D warnings` pasa en `init.sh`).
- **C4:** [x] La desviación de `c90c300` está aceptada por el humano, como
  consta en `bac1776` y en `progress/current.md`. Las correcciones se
  hicieron con la prueba primero, y verifiqué el rojo arriba.
- **C5:** `traceability.md` nombra las 5 pruebas nuevas y los commits
  `b2f6395`, `259bb4a` y `92ffdd0`, que existen. No hay filas «pendiente».
  Los commits llevan sus R-ids.
- **C6:** `requirements.md` no cambia en `8dc370b..HEAD`. `design.md` cambia
  en una sola viñeta («Identidades (R10)»): la cambió el leader y la anota
  como cambio del 2026-12-14 sobre el diseño aprobado. Esa viñeta coincide
  con el código.
- **C8:** `tracker.importando` está en «Riesgos aceptados», con revisión el
  2027-03-14. El criterio para cerrarlo está en `migracion-auth-roles`
  (`feature_list.json`). `init.sh`: «Sin riesgos aceptados vencidos». La
  auditoría de dependencias no cambia: 180 crates, 0 vulnerabilidades.
- **C9:** sin dependencias nuevas. `scripts/stack-check`: «higiene del stack
  sin avisos».
- **C10:** [x] `scripts/format --check` sobre los archivos cambiados da «OK
  formato al día». No hay líneas largas en los archivos que se formatean a
  mano.
- **C7 y C11:** sin cambios; no aplican, porque la feature no tiene interfaz.
- `legacy/` no aparece en el diff y los submódulos siguen en `e642ebd` y
  `9589aa6`. No hay archivos fantasma del sandbox en los commits.

## Observaciones (no bloquean)

1. **R13 incremental con PostgreSQL desfasado.** El choque se calcula contra
   lo que ya está en PostgreSQL. Si esa fila cambió en el origen sin tocar
   `updated_at`, el resultado es un falso positivo. Lo reproduje:
   - el cliente 1 cambia de slug con `updated_at = updated_at`, y un cliente
     3 nuevo toma el slug viejo;
   - el incremental da código 2 y lista un choque `[1,3]` que el origen ya
     no tiene;
   - un `completo` lo resuelve: dio código 0.

   Una fila borrada en el origen de una tabla por `updated_at` daría lo
   mismo. Antes de la corrección este caso daba código 1, y el resultado es
   seguro: no escribe nada y el código no es 0. Es una variante de la
   «limitación conocida» del diseño. Conviene que el leader la anote ahí,
   junto a la del intercambio de valores.
2. **Nota TDD de `tasks.md`.** Dice que la corrección de
   `nulo_en_columna_obligatoria` se hizo «con la prueba primero» y con rojo
   registrado. En realidad, la prueba pasó a la primera y el rojo se vio con
   una mutación, como dice bien el informe del implementer. Es un matiz de
   redacción.
3. **`docs/security.md:39`.** La fila del importador todavía dice «riesgo
   descrito en el diseño aprobado». Podría remitir a la nueva fila de
   «Riesgos aceptados».
4. **Pendientes de la revisión 1, para el leader:**
   - `api/examples/medir_importador.rs` sigue sin estar en la lista de
     `migracion-limpieza`;
   - `main.rs:63-78` sigue saliendo con 1 si falla la escritura del reporte
     después de confirmar;
   - `bash scripts/project-maps graph` al cerrar (el grafo está viejo: 32
     archivos).
5. **Estado de la máquina:**
   - `db` y `legacy-db` quedan como estaban: `revisor_r18` y `revisor_r13`
     borradas y el permiso revocado;
   - no queda ningún contenedor de la línea base;
   - el directorio temporal está borrado;
   - en `tracker_volumen` queda una corrida incremental más en
     `importador_corridas`, de mi medición, sin cambios en el catálogo.

## Output de ./init.sh (revisión 2)

Ejecutado por mí, fuera del sandbox, sobre `bac1776`, con `db` y `legacy-db`
arriba. Salió con código 0. Salida resumida: quité los colores y las líneas
`test … ok` individuales.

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
✓ Lockfile passes supply-chain policies
· Lockfile is up to date, resolution step is skipped
Packages awaiting approval:
  @tanstack/react-router  skills
  @tanstack/router-plugin  skills
Done in 49ms using pnpm v12.26.0
✅ Dependencias instaladas (0 s)
→ Verificando coherencia del harness...
✅ Archivos del harness presentes
✅ Sin secretos versionados
✅ feature_list.json válido
⚠️  Feature en progreso: migracion-importador
✅ Feature 'migracion-preparacion' supera los gates para done
✅ Feature 'migracion-importador' supera los gates para in_progress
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
⚠️  Mapas: grafo: 32 archivo(s) de código cambiaron después del grafo. Ejecuta: bash scripts/project-maps graph
✅ Mapas: diagramas no configurados (opcional; ver skill docs-project-maps)
✅ Mapas: diagrama del stack no configurado (opcional; ver skill docs-project-maps)
→ Build...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.06s
$ vite build
✓ 159 modules transformed.
dist/assets/index-Bow86K-v.js   321.55 kB │ gzip: 102.87 kB
✓ built in 160ms
✅ Build exitoso (1 s)
→ Ejecutando tests...
tests/calidad.rs                 test result: ok. 26 passed; 0 failed
tests/config.rs                  test result: ok.  6 passed; 0 failed
tests/entorno_dev.rs             test result: ok.  4 passed; 0 failed
tests/esquema_paridad.rs         test result: ok. 23 passed; 0 failed (2.44s)
tests/importador_cli.rs          test result: ok. 13 passed; 0 failed (1.74s)
tests/importador_conversion.rs   test result: ok.  7 passed; 0 failed (0.97s)
tests/importador_datos.rs        test result: ok. 11 passed; 0 failed (2.91s)
tests/importador_esquema.rs      test result: ok.  9 passed; 0 failed (2.58s)
tests/importador_modos.rs        test result: ok.  8 passed; 0 failed (4.05s)
tests/importador_verificacion.rs test result: ok.  9 passed; 0 failed (2.59s)
tests/importador_volumen.rs      test result: ok.  1 passed; 0 failed (1.29s)
tests/salud.rs                   test result: ok.  5 passed; 0 failed (2.00s)
$ vitest run
 Test Files  1 passed (1)
      Tests  5 passed (5)
✅ Tests pasados (22 s)
→ Lint...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
$ oxlint --deny-warnings
✅ Lint sin errores
→ Formato...
→ oxfmt (JS/TS y web): 24 archivo(s)
→ rustfmt (Rust): 37 archivo(s)
→ shfmt (Shell): 2 archivo(s)
AVISO sin formateador automático: Dockerfile (1), SQL (5). Los formatea el agente con la skill harness-code-format
OK formato al día
✅ Código con formato
→ Typecheck...
$ tsc --noEmit
✅ Typecheck sin errores
→ Auditoría de dependencias...
      Loaded 1644 security advisories (from /home/pakotako/.cargo/advisory-db)
    Scanning api/Cargo.lock for vulnerabilities (180 crate dependencies)
No known vulnerabilities found
✅ Sin vulnerabilidades sobre el umbral (o solo riesgos aceptados y vigentes)
══════════════════════════════════════════
✅ Todo verde. Listo para trabajar.
  Features: 1/21 completadas | 19 pendientes
  Próxima feature:
  [#3] migracion-inventario-legacy (P1)
```

Las nuevas pruebas del importador son: datos 8 → 11, verificación 6 → 9. El
total de la API pasa de 116 a 122. Con build, pruebas, lint, formato, tipos y
auditoría en verde, las bloqueantes reproducidas y corregidas, y las pruebas
nuevas viéndose fallar contra el código anterior, la feature puede pasar a
`done`. El cierre (STATUS, history, mapas) le toca al leader.
