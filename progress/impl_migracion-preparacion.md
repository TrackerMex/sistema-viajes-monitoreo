# Implementación — migracion-preparacion

> Implementer, 2026-12-11. Rama `feat/migracion-preparacion`, commits locales sin push.
> Estado: **R1–R14 implementados con TDD; `./init.sh` completo en verde.**
> Las bases de `compose.dev.yml` quedan arriba y sanas para el reviewer.

## Archivos creados

- Raíz: `package.json`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`, `.nvmrc`,
  `.cargo/config.toml`, `rustfmt.toml`, `compose.dev.yml` y `.env.example`.
- `db/dev/`: `Dockerfile`, `aplicar-migraciones.sh` y `migraciones-al-dia.sh`.
- `db/migrations/0001_base.sql` y `db/migrations/README.md`.
- `api/`:
  - Raíz del crate: `Cargo.toml`, `Cargo.lock`, `build.rs` y `rust-toolchain.toml`.
  - `src/`: `lib.rs`, `main.rs`, `config.rs`, `error.rs` y `domain/mod.rs`.
  - `src/db/`: `mod.rs` y `salud.rs`.
  - `src/casos/`: `mod.rs`, `salud/mod.rs` y `salud/comprobar_base.rs`.
  - `src/routes/`: `mod.rs` y `salud.rs`.
- `api/tests/`:
  - `comun/mod.rs`
  - `entorno_dev.rs`
  - `config.rs`
  - `salud.rs`
  - `esquema_paridad.rs`
  - `calidad.rs`
- `web/`:
  - Raíz: `package.json`, `tsconfig.json`, `vite.config.ts` e `index.html`.
  - `src/`: `main.tsx`, `styles.css` y `routeTree.gen.ts` (generado y versionado).
  - `src/routes/`: `__root.tsx` e `index.tsx`.
  - `src/lib/dominio/`: `fechas.ts` y `fechas.test.ts`.

## Archivos modificados

- `.gitignore`: `web/node_modules/` pasa a `node_modules/`.
- `init.config.sh`: los comandos INSTALL, BUILD, TEST, LINT, TYPECHECK, FORMAT y AUDIT, y `FORMAT_EXCLUDE`.
- `.github/workflows/harness.yml` (R14).
- `docs/conventions.md`:
  - variables `DATABASE_URL`, `LEGACY_DATABASE_URL`, `API_ADDR`, `RUST_LOG`, `SQLX_OFFLINE` y `CARGO_AUDIT_VERSION`;
  - `AppError::BaseNoDisponible`.
- `docs/stack.md` §6.3: la línea base.
- `docs/verification.md` y `AGENTS.md` §9.4: `up -d --wait` y `down -v`.
- `README.md`: solo la alineación de su tabla, porque `FORMAT_CMD` lo marcaba.
- `specs/migracion-preparacion/tasks.md`: todas las casillas marcadas.
- `specs/migracion-preparacion/traceability.md`: todas las filas rellenas.

## Requisitos cubiertos (R-id → test → commit)

| R | Qué se hizo | Tests | Commit |
|---|---|---|---|
| R1 | `0001_base.sql` traduce las 28 tablas con los mismos nombres de columnas, PK, UNIQUE, índices y FK (incluido el índice que InnoDB crea solo para una FK). | `api/tests/esquema_paridad.rs::r1_*` (5). Comparan `information_schema` de `legacy-db` con el catálogo de PG, con la lista explícita de diferencias esperadas. | `23728d2` |
| R2 | Tipos según `design.md`: identity BY DEFAULT, enums `<tabla>_<columna>`, boolean, timestamptz, jsonb, numeric. | `r2_*` (3): tipo, nulabilidad y DEFAULT de cada columna; valores de los enums; **copia todo el seed legacy a PG**. | `23728d2` |
| R3 | `tocar_updated_at()` más 14 triggers `BEFORE UPDATE`. | `r3_*` (5): un trigger por cada `ON UPDATE` de MariaDB; hora del UPDATE; un cambio de solo mayúsculas cuenta; un UPDATE sin cambios no toca la fila; se respeta un `updated_at` explícito. | `61be079` |
| R4 | 12 diferencias del PHP: tabla `operadores` y 11 columnas. `db/migrations/README.md` las lista con su archivo:línea. | `r4_las_columnas_que_usa_el_php_existen_con_su_tipo`; `r4_el_readme_lista_cada_diferencia_con_su_archivo_y_linea_php`, que abre cada archivo PHP citado y verifica que esa línea menciona la columna. | `33d2f51` |
| R5 | `operadores` con FK a `clientes` (CASCADE) y `unidades.operador_id` con FK (SET NULL), más sus índices. | `r5_*` (3). | `33d2f51` |
| R6 | `CREATE EXTENSION IF NOT EXISTS postgis` en 0001. | `r6_postgis_queda_habilitada_al_migrar_una_base_vacia` (versión 3.7 y `ST_MakePoint`). | `7ed5b9b` |
| R7 | Collation ICU `ci_ai` (`und-u-ks-level1`, no determinista), ver Decisiones. | `r7_*` (4), entre ellos: dos correos que solo difieren en mayúsculas dan 23505 en `uq_usuarios_email`; `=` y `LIKE` sin acentos. | `8749b62` |
| R8 | `compose.dev.yml`: `db` (imagen propia sobre `postgis/postgis:18-3.7` con sqlx-cli; aplica las migraciones al arrancar) y `legacy-db` (`mariadb:11.8.6` con 01_schema y 02_seed). | `api/tests/entorno_dev.rs::r8_*` (3). | `f3c7c61` |
| R9 | `GET /api/v2/salud` → 200 `{"estado":"ok","base":"ok"}`. | `api/tests/salud.rs::r9_*` (2), incluido el binario real en `API_ADDR`. | `33b3e4a` |
| R10 | 503 con el cuerpo exacto a los 2 s, sin detalles. | `r10_*` (2): servidor mudo, que tarda 2,00 s, y puerto cerrado. | `33b3e4a` |
| R11 | Config por entorno; si falta, el binario sale con código ≠ 0 y nombra la variable. | `api/tests/config.rs::r11_*` (6), con `env_clear()`. | `1c1e2d5` |
| R12 | `formatearFechaHora()` con `Intl.DateTimeFormat('es-MX', {timeZone:'America/Mexico_City', hourCycle:'h23'})` y `formatToParts`. | `web/src/lib/dominio/fechas.test.ts` (5 «R12: …»): el ejemplo de la spec, `Date`, verano 2022 (UTC-5), medianoche y `-06:00`. | `1e89c32` |
| R13 | Comandos activados en `init.config.sh`. | `api/tests/calidad.rs::r13_*` (7), más `./init.sh` completo en verde. | `87b8a0b` |
| R14 | El workflow se describe en la sección Desviaciones. | `api/tests/calidad.rs::r14_*` (4), que validan el texto del workflow y `rust-toolchain.toml`. | `a2d7614` |

## Commits (más antiguo primero)

`b20a7da` chore pnpm raíz · `f3c7c61` R8 · `1c1e2d5` R11 · `33b3e4a` R9,R10 ·
`23728d2` R1,R2 · `61be079` R3 · `33d2f51` R4,R5 · `7ed5b9b` R6 · `8749b62` R7 ·
`1e89c32` R12 · `87b8a0b` R13 · `a2d7614` R14 · `5e68ced` docs línea base ·
`0a5ce0a` docs variables del CI.

`progress/current.md` tiene cambios sin commitear que son del leader: no los toqué.

## Dependencias añadidas y por qué

**Las que fija `docs/stack.md` §5**, con su versión exacta:

| Parte | Paquetes |
|---|---|
| API | axum 0.8.9, tokio 1.54.1, sqlx 0.9.1 |
| Web | react / react-dom 19.3.1, @tanstack/react-router 1.171.0, @tanstack/react-query 5.108.7 |
| Web, desarrollo | vite 8.4.2, tailwindcss y @tailwindcss/vite 4.3.5, typescript 7.0.2, vitest 5.1.2, oxlint 1.97.0 |
| Raíz | oxfmt 0.82.0 |

**Acompañantes que no aparecen en §5.** No son framework, base, servicio ni runtime nuevos:

- `serde 1.0.230`: la respuesta JSON.
- `tracing-subscriber 0.3.23`: §5 trae `tracing`, y este crate es el que lo imprime.
- Dev-dependencies de Rust:
  - `tower 0.5.3`: `oneshot` en las pruebas; ya es dependencia de axum.
  - feature `mysql` de sqlx: para leer `legacy-db` en las pruebas. El importador la llevará a dependencias normales.
- En web:
  - `@vitejs/plugin-react 6.3.1`: JSX y fast refresh en Vite 8.
  - `@types/react 19.3.3` y `@types/react-dom 19.3.0`.

**`@tanstack/router-plugin` va en 1.170.1, no en la 1.171.0 de §5.** El plugin no publicó 1.171.0. La 1.170.1 es la última y declara peer `@tanstack/react-router ^1.171.0`: es su pareja.

**Herramientas fuera de las dependencias del proyecto:**

- `sqlx-cli 0.9.1`, dentro de la imagen de desarrollo de `db`.
- `cargo-audit 0.23.0`: lo instalé en local (`~/.cargo/bin`) y el CI lo instala también.
- Imagen `rust:1.100.1-slim-trixie`, solo como etapa de construcción de sqlx-cli.
- Actions: `actions/setup-node@v7`, `pnpm/action-setup@v6` y `actions/cache@v6`. `checkout@v5` queda como en la plantilla.

## Decisiones de diseño

- **Traducción del esquema:** la tabla de `db/migrations/README.md`. Se apartan de `01_schema.sql` estas, decididas por el leader y todas en el README:
  - `viaje_tramos.ruta` es `varchar(500)`.
  - No se añaden `uq_viaje_tramo`, la UNIQUE de `legacy_key`, `fk_viajes_created_by` ni el nombre único de operador.
  - `migracion_backup_*` queda fuera.
  - La fila baseline de `notificaciones_estado` no se inserta.
- **`tramos_catalogo.origen_tipo`** es `varchar(20) NOT NULL DEFAULT 'manual'`, sin CHECK, para no rechazar datos de producción.
- **`tocar_updated_at()`** compara `NEW::text` con `OLD::text`, como MariaDB, que compara la fila byte a byte. Comparar la fila directamente usaría `ci_ai` y no vería un cambio solo de mayúsculas.
  - Solo toca la columna si el UPDATE no trajo otro `updated_at`: el importador necesita conservar el valor de origen.
  - Diferencia conocida, anotada en el README: con un `updated_at` explícito *igual* al anterior, MariaDB lo respeta y aquí se pisa con `now()`.
- **`ci_ai` (R7)** se aplica con una regla verificable: toda columna de texto que forma parte de una PK o UNIQUE, más las que el PHP busca con `=`/`LIKE` contra lo que escribe el usuario (lista con archivo:línea en el test).
  - La prueba exige exactamente ese conjunto.
  - Son más columnas que los ejemplos de `design.md`, porque toda UNIQUE de texto en MariaDB ya era `_ci`.
  - Queda anotada en el README la diferencia `PAD SPACE`: el importador debe recortar los espacios finales.
- **Migraciones en dev.** La imagen `db/dev` lleva `sqlx migrate run` en un hook `post_start` de compose, y su healthcheck no da `healthy` hasta que estén todas. También quité el script de `postgis/postgis` que creaba la extensión: así la migración es el único camino, como en producción (R6).
- **`.cargo/config.toml` en la raíz, no en `api/`.**
  - Da las URL de desarrollo, porque `cargo --manifest-path` desde la raíz no lee `api/.cargo`. Una variable real del entorno manda sobre ellas.
  - `rustfmt.toml` también va en la raíz, para que `scripts/format` use edition 2024.
- **Lints extra:**
  - `unsafe_code = forbid`;
  - `clippy::unwrap_used` y `expect_used = deny` en el código: «nada de `unwrap()` en rutas»;
  - las pruebas los permiten con `#![allow]`.
- **`web/src/routeTree.gen.ts`** se versiona, porque `tsc` lo necesita antes del build. Queda en `FORMAT_EXCLUDE`, porque lo regenera el plugin con su estilo.
- **`test:e2e`** solo imprime un aviso, sin pantallas que probar todavía, como dice el diseño.

## Desviaciones de la spec o del diseño

1. **R14: no se usan `services:` de GitHub para las bases.**
   - El CI levanta las dos bases con `docker compose -f compose.dev.yml up -d --wait db legacy-db`.
   - Motivo: los `services:` arrancan antes del checkout y no pueden montar el seed de `legacy/`. Así, además, el CI ejercita R8.
   - Hace checkout con `submodules: true`. checkout reescribe a HTTPS las URL SSH de `.gitmodules`, y los dos repos legacy son públicos.
   - La imagen `db` compila sqlx-cli dentro de Docker: unos minutos más en cada ejecución.
2. **R14 no se ha ejecutado en GitHub Actions.** Sin push, solo está validado:
   - el YAML, con oxfmt;
   - el texto del workflow, con los tests `r14_*`.
   El primer PR lo ejercerá de verdad.
3. **Línea base de `docs/stack.md` §6.3, solo a medias.**
   - Medido: el peso del frontend de Bitácora, unos 1 030 KB gzip (`index.html` 178 KB y 852 KB de CDN).
   - Sin medir: la latencia p95 y la memoria. Hace falta levantar la app PHP, que choca con el puerto 8080 y usa su propio archivo de entorno. Además, con 4 viajes de seed el p95 no representa producción.
   - Dejé el método propuesto para `migracion-importador`.
4. **`README.md` de la raíz reformateado.** Es solo espacio en la tabla; sin eso, `FORMAT_CMD` no quedaba en verde.

## Verificación

`./init.sh` (completo, fuera del sandbox), sobre `0a5ce0a`:

- Entorno, dependencias (`pnpm install --frozen-lockfile`) y coherencia del harness: OK.
  - Avisos ajenos a la feature: propuesta de skills pendiente en `stack-profile.md`, grafo de graphify sin generar y «Feature en progreso».
- Build: `cargo build --locked` y `vite build`, OK.
- Tests: OK.
  - Rust: 11 calidad + 6 config + 3 entorno_dev + 23 esquema_paridad + 4 salud = 47.
  - Vitest: 5.
- Lint (`clippy --all-targets -D warnings` y `oxlint --deny-warnings`), formato (oxfmt, rustfmt, shfmt) y typecheck (`tsc --noEmit`): OK.
- Auditoría: `cargo audit` 0 vulnerabilidades (180 crates); `pnpm audit` sin vulnerabilidades conocidas. `composer audit` de `legacy/` no corrió: composer no está instalado en local.
- Resultado: **«✅ Todo verde. Listo para trabajar.»**

Cada test se vio fallar antes de su implementación. El del README de R4 se probó además con una línea PHP equivocada, y falló como debía.

`docker compose -f compose.dev.yml ps`: `db healthy` y `legacy-db healthy`. Se recrearon con `down -v` tras cambiar 0001; si no, el checksum de R8 no coincide.

## Notas para el reviewer

- **`TEST_CMD` necesita las bases arriba.** Corre `cargo test` fuera del sandbox: dentro, la red privada no llega a 5433/3307.
- **`#[sqlx::test]` usa `dotenvy`**, que leería un archivo de entorno si existiera. No hay ninguno; `.cargo/config.toml` da las URL.
- **pnpm dentro del sandbox:**
  - necesita `XDG_RUNTIME_DIR="$TMPDIR"`, porque `/run/user` es de solo lectura;
  - usa otro store, así que un `pnpm install` dentro y otro fuera recrean `node_modules`. Es inocuo.
- **`api/rust-toolchain.toml` solo aplica al trabajar dentro de `api/`.** Desde la raíz, `--manifest-path` usa el stable por defecto, que en local es 1.100.1. `cargo audit`, que corre dentro de `api/`, hizo que rustup instalara el toolchain «1.100.1» con perfil mínimo.
- **pnpm 12 anuncia «Packages awaiting approval: @tanstack/react-router, @tanstack/router-plugin — skills».** Esos paquetes traen skills de agente. **No las aprobé:** por la regla del harness, una skill de terceros necesita aprobación humana en `.claude/stack-profile.md`.
- **El guardián del harness bloqueó dos comandos legítimos** porque su texto contenía la cadena del archivo de entorno: código Rust con `Command::env(` en un heredoc, y una nota de documentación. Los rehíce con Edit o con otra redacción.

## Preguntas para el humano

1. **Volcado de estructura de producción.** Decide lo pendiente de R4 (ver «Pendiente del volcado» en `db/migrations/README.md`):
   - DDL de `operadores`;
   - `uq_viaje_tramo`;
   - UNIQUE de `legacy_key`;
   - `fk_viajes_created_by`;
   - tipo de `origen_tipo`;
   - las FK de las tablas de importación.
2. **`composer audit` de `legacy/` en el CI.**
   - En el runner de GitHub composer sí está, así que `audit-deps` auditará los `composer.lock` legacy: sentry 4.29, google/apiclient 2.18, phpseclib 3.0.48, guzzle 7.10…
   - Si alguno tiene un aviso, el CI falla por código que no podemos tocar.
   - ¿Se acepta en `docs/security.md` cuando ocurra, o se excluye `legacy/` de la auditoría? `scripts/audit-deps` no tiene forma de excluir, y es del harness.
3. **Latencia p95 y memoria de la línea base.** ¿Está bien medirlas en `migracion-importador`, con el volcado importado, según el método anotado en §6.3?
4. **Versiones.** ¿Se acepta `@tanstack/router-plugin` 1.170.1 (pareja de router 1.171.0) y los acompañantes de la sección de dependencias? ¿Se actualiza `docs/stack.md` §5 con ellos?
5. **Skills de `@tanstack/*` anunciadas por pnpm.** ¿Se revisan para `.claude/stack-profile.md`, o se ignoran?

## Correcciones tras la revisión 1

Parto de `6d3cc41`, el commit del leader con la revisión, y no toco `feature_list.json` ni `progress/current.md`.

| Commit | Qué |
|---|---|
| `3b537f7` | **Bloqueante 1 (R13, R14).** Ver abajo. |
| `16052b9` | **Bloqueante 2 (C8).** Ver abajo. |
| `d77b9d5` | **No bloqueante: puertos.** `compose.dev.yml` publica 5433 y 3307 solo en `127.0.0.1`. Nueva prueba `r8_las_bases_solo_se_publican_en_127_0_0_1` con `docker compose port`: roja con `0.0.0.0`, verde tras recrear los contenedores (los volúmenes se conservan). Las URL con `localhost` siguen funcionando, también en el CI. |
| `2d4f3be` | **No bloqueante: `docs/stack.md` §5.** Ver abajo. |
| `b304638` | Trazabilidad de R8, R9, R13 y R14 con los tests y commits nuevos. |

**Bloqueante 1: la auditoría ya no bloquea por `legacy/`.**

- `AUDIT_CMD` pasa a ser `cargo audit --file api/Cargo.lock && pnpm audit --audit-level "${AUDIT_LEVEL:-high}"`. Los dos auditores bloquean y no se audita `legacy/`.
- Ya no usa `scripts/audit-deps` (sin tocarlo): no permite excluir carpetas y con la raíz encuentra los `composer.lock` de `legacy/`. `audit-deps api` sí funcionaría, pero el `pnpm-lock.yaml` está en la raíz, y con otra raíz `audit-deps` busca los riesgos aceptados en `<raíz>/docs/security.md`.
- Consecuencia: un riesgo aceptado de `api/` o `web/` necesita, además de su fila en «Riesgos aceptados», su ID en `.cargo/audit.toml` o en `auditConfig` de pnpm. Queda escrito en `docs/security.md` y en `init.config.sh`.
- Job semanal `audit`:
  - paso «Audit legacy/ (solo avisa)»: `audit-deps --strict` por cada repo de `legacy/`, que deja un `::warning`;
  - después, paso «Audit api/ y web/ (bloquea)», con la misma línea que init.sh.
  - El job de PR no menciona `audit-deps`.
- Tests:
  - `r13_la_auditoria_de_init_sh_*` (4) y `r14_la_auditoria_semanal_*` (2) ejecutan los comandos reales con un `cargo`, un `pnpm` y un `composer` falsos en el PATH, que anotan cómo los llamaron.
  - Los 4 que dependían del cambio fallaron antes de corregir. Uno lo mostró claro: con `audit-deps`, un `cargo audit` que falla se tomaba como «herramienta ausente» y no bloqueaba.

**Bloqueante 2: `docs/security.md`.**

- Agregué las filas `GET /api/v2/salud` (pública, sin parámetros, solo GET, error fijo sin detalles) y las variables de arranque de `config.rs`.
- Corregí la frase: ahora todas las rutas `/api/v2/…` piden sesión salvo login y salud.
- Nueva sección «Dependencias de legacy/» con la decisión del humano y los avisos HIGH conocidos, que se corrigen en los repos originales.
- Prueba de caracterización `r9_salud_solo_acepta_get` (405 con POST, PUT y DELETE). Pasó desde el principio: axum ya rechazaba esos métodos. Fija lo que afirma la tabla.

**No bloqueante: `docs/stack.md` §5.**

- `packageManager` está en el `package.json` de la raíz, con Node 26.14.0.
- Registré `@tanstack/router-plugin` 1.170.1 y `tracing-subscriber` 0.3.23.
- Nueva fila de acompañantes: `@vitejs/plugin-react` 6.3.1, `@types/react` 19.3.3, `@types/react-dom` 19.3.0 y `tower` 0.5.3.
- Nueva fila de herramientas: `sqlx-cli` 0.9.1 y `cargo-audit` 0.23.0.
- La fila del CI explica que `legacy/` solo avisa.

### `./init.sh` (completo, sobre `b304638`)

- Entorno, dependencias y harness: OK, con los mismos avisos ajenos a la feature que antes.
- Build: OK.
- Tests: OK.
  - Rust: 15 calidad + 6 config + 4 entorno_dev + 23 esquema_paridad + 5 salud = 53.
  - Vitest: 5.
- Lint, formato y typecheck: OK.
- Auditoría: `cargo audit` sobre `api/Cargo.lock` sin vulnerabilidades (180 crates); `pnpm audit`: «No known vulnerabilities found». Ya no aparece composer.
- Resultado: **«✅ Todo verde. Listo para trabajar.»**
- `docker compose ps`: `db healthy 127.0.0.1:5433` y `legacy-db healthy 127.0.0.1:3307`. Las dejo arriba.

Queda pendiente de la revisión: el primer PR debe correr el workflow de verdad en GitHub (no bloqueante 3 del reviewer).
