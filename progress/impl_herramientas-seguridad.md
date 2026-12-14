# impl: herramientas-seguridad (cargo-deny, gitleaks y zizmor en el CI)

Fecha: 2026-12-13. Implementer, rama `chore/skills-stack`, commits locales sin push.
Cambio de harness aprobado en `.claude/stack-profile.md` («Herramientas
propuestas»); no es una feature de `feature_list.json`, así que no hay spec ni
R-ids: los tests nuevos se llaman `ci_*`.

Estado: **las tres herramientas corren en el job de PR y bloquean; `./init.sh`
completo en verde.**

## Commits (más antiguo primero)

| Commit | Qué |
|---|---|
| `a19acc2` | cargo-deny: `api/deny.toml`, paso en el job de PR, instalación con versión comprobada (también cargo-audit), `defaults: shell: bash` |
| `afb090f` | gitleaks: binario de la release verificado por sha256, todo el historial |
| `20e794a` | zizmor: paso en el job de PR y corrección de sus 13 hallazgos (SHA, `persist-credentials`, cooldown de Dependabot) |
| `3d9aaab` | `.gitleaks.toml`: reglas para URL de base con contraseña y DSN de Sentry, y permiso exacto para las credenciales de desarrollo |
| `3a63d33` | `docs/security.md`, `docs/conventions.md` y `docs/stack.md` §5 |

## Archivos creados

- `api/deny.toml`: configuración de cargo-deny (avisos, licencias, duplicados y orígenes).
- `.gitleaks.toml`: reglas por defecto más dos propias y el único permiso (credenciales de desarrollo).
- `progress/impl_herramientas-seguridad.md`: este informe.

## Archivos modificados

- `.github/workflows/harness.yml`:
  - `env:`: `CARGO_DENY_VERSION`, `ZIZMOR_VERSION`, `GITLEAKS_VERSION` y `GITLEAKS_SHA256`.
  - `defaults: run: shell: bash`, es decir `bash -eo pipefail`: un paso para en el primer comando que falla. Antes era `bash -e` sin pipefail.
  - Job `harness`, en este orden: checkout, **zizmor**, **gitleaks**, Rust, caché, pnpm, Node, cargo-audit, **cargo-deny**, bases e `./init.sh`.
  - Las 8 `uses:` fijadas por SHA, y `persist-credentials: false` en los dos checkout.
  - La caché de Cargo guarda también `~/.cargo/bin/cargo-deny` y su versión entra en la clave.
  - La instalación de cargo-audit (en los dos jobs) y la de cargo-deny comparan la versión instalada con la fijada (ver Decisiones).
- `.github/dependabot.yml`: `cooldown: default-days: 7` en cargo, npm y github-actions.
- `api/tests/calidad.rs`:
  - Los falsos ahora incluyen `pipx`, `--version` configurable y un `curl` que «descarga» un archivo local.
  - `ejecutar_paso` corre el `run:` como GitHub, con `bash --noprofile --norc -eo pipefail` y el `env:` del workflow. Exige que el workflow fije `shell: bash`.
  - `r14_la_auditoria_semanal_revisa_legacy_y_solo_avisa` usa ahora `ejecutar_paso`.
  - 12 tests nuevos, en la tabla de abajo.
- `docs/security.md`:
  - nueva sección «Controles en el CI»;
  - un aviso de RustSec aceptado se ignora también en `api/deny.toml`.
- `docs/conventions.md`:
  - las 4 variables nuevas del CI;
  - cargo-deny en los criterios de dependencias de `api/`.
- `docs/stack.md` §5: filas «CI» y «Herramientas de desarrollo y CI» con las tres versiones.

## Versiones y SHA fijados

| Pieza | Versión | Cómo se fija |
|---|---|---|
| cargo-deny | 0.22.3 (estable más reciente, 2026-12-03) | `cargo install cargo-deny --version "$CARGO_DENY_VERSION" --locked --force`. Instalado en local igual |
| gitleaks | 8.30.1 (la release más reciente) | `gitleaks_8.30.1_linux_x64.tar.gz` con sha256 `551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb`. Es la línea de `gitleaks_8.30.1_checksums.txt` y coincide con el `digest` del asset en la API de GitHub. Se comprobó en local con `sha256sum --check --strict` |
| zizmor | 1.33.1 (la más reciente de PyPI) | `pipx run "zizmor==$ZIZMOR_VERSION" --offline .github/`. PyPI no deja reemplazar el archivo de una versión publicada |
| actions/checkout | v5 → v5.1.0 | `fbc6f3992d24b796d5a048ff273f7fcc4a7b6c09` |
| actions/cache | v6 → v6.1.0 | `55cc8345863c7cc4c66a329aec7e433d2d1c52a9` |
| actions/setup-node | v7 → v7.2.0 | `8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce` |
| pnpm/action-setup | v6 → v6.1.1 | `73e46992e05b19abd31f2f3c20e0e7370d762115`. El tag es anotado: es el commit pelado, `refs/tags/v6^{}` |

Cada SHA salió de `git ls-remote` contra el repositorio de la acción. Es el
tag que ya se usaba (`v5`, `v6`, `v7`, `v6`), y el comentario lleva el tag
exacto que apunta al mismo commit. No se subió ninguna versión: eso lo
propondrá Dependabot.

## Lo que reportó zizmor y cómo se corrigió

`zizmor 1.33.1 --offline .github/` sobre el workflow original dio **13
hallazgos**: 8 high y 5 medium. Con las personas `regular`, `pedantic` y
`auditor` sale lo mismo.

| Hallazgo | Cuántos | Corrección |
|---|---|---|
| `unpinned-uses` (high) | 8 | Cada `uses:` va por SHA de 40 caracteres con `# vX.Y.Z` |
| `artipacked` (medium) | 2 | `persist-credentials: false` en los dos checkout. Ningún paso usa el token después: init.sh, gitleaks y C4/C5 solo leen git en local, y los submódulos son públicos |
| `dependabot-cooldown` (medium) | 3 | `cooldown: default-days: 7` en los tres ecosistemas. No aplica a las actualizaciones de seguridad |

Después: «No findings to report» con las tres personas.

Lo que ya estaba bien, revisado con la skill `github-actions-hardening`:

- `permissions: contents: read` en el nivel superior.
- Solo disparadores sin privilegios: `push`, `pull_request`, `schedule` y `workflow_dispatch`. Nada de `pull_request_target` ni `workflow_run`.
- Ningún `${{ }}` dentro de `run:`: las versiones llegan por `env:`. Las expresiones solo están en `key:` y `concurrency`.

No corrí las auditorías en línea de zizmor (`impostor-commit`, `ref-version-mismatch`), que piden token. Los SHA los verifiqué a mano con `git ls-remote`.

## gitleaks: configuración y hallazgos

- **Historial de tracker:** sin hallazgos, con las reglas por defecto (27 commits) y con `.gitleaks.toml` (30 commits). Ejecuté el `run:` real del paso, con el binario descargado y verificado en `$TMPDIR`.
- **Las reglas por defecto no veían los secretos que motivaron la aprobación.** Lo probé en un repo temporal:
  - solo detectaron `DB_PASSWORD=…` (`generic-api-key`);
  - no detectaron `mysql://usuario:contraseña@host` ni `postgres://…`;
  - tampoco el DSN de Sentry.
- **`.gitleaks.toml`** extiende las reglas por defecto (`useDefault = true`) con dos propias:
  - `credencial-en-url-de-base`: la contraseña de una URL `mysql|mariadb|postgres(ql)://usuario:contraseña@host`. Ignora las que empiezan por `$`, que son variables del shell (`db/dev/aplicar-migraciones.sh`).
  - `dsn-de-sentry`: `https://<clave de 32 hex>@<host con «sentry»>/<id>`.
- **Único permiso**, con coincidencia exacta y solo para la primera regla: las credenciales de `compose.dev.yml` contra la máquina local.
  - Son `postgres://tracker:tracker@localhost`, `postgres://tracker:tracker@127.0.0.1` y `mysql://bitacora:bitacora@localhost`.
  - Están en `.env.example`, `.cargo/config.toml`, `api/tests/config.rs` y `api/tests/salud.rs`.
  - `compose.dev.yml` no da hallazgos: usa `POSTGRES_PASSWORD: tracker`, sin URL.
- **Prueba en repo temporal:** detectó las 5 credenciales sembradas y dejó pasar las 4 de desarrollo o de variable. Las sembradas:
  - MariaDB en otro host;
  - PostgreSQL en otra IP;
  - `tracker:tracker` en otro host;
  - otra contraseña en `localhost`;
  - un DSN de Sentry.
- **Paso del CI:** `gitleaks git --no-banner --config .gitleaks.toml --redact --exit-code 1 .`, después de `curl`, `sha256sum --check --strict` y `tar`.

## cargo-deny: lo que encontró

`cargo deny --manifest-path api/Cargo.toml --locked check` da
**«advisories ok, bans ok, licenses ok, sources ok»**. Toma `api/deny.toml`
porque está junto al manifiesto: lo confirma el log `using config from api/deny.toml`.

- **Licencias que usan hoy las dependencias** (`cargo deny list`):
  - Apache-2.0 (110), MIT (141), Unicode-3.0 (21), Zlib (4), BSD-3-Clause (1), BSL-1.0 (2), Unlicense (2), LGPL-2.1-or-later (1) y Apache-2.0 WITH LLVM-exception (1).
  - Además, `tracker-api` sin licencia: `publish = false`, que se ignora con `[licenses.private]`.
- **Permitidas, el mínimo que satisface todas las expresiones:** Apache-2.0, BSD-3-Clause, MIT, Unicode-3.0 y Zlib.
  - BSL-1.0 (ryu, whoami), Unlicense (byteorder, memchr), LGPL (r-efi) y LLVM-exception (wasi) siempre van en un OR con MIT o Apache-2.0: no hacen falta.
  - Comprobé que quitar Zlib hace fallar el chequeo.
  - Ninguna licencia obligó a decidir algo nuevo.
- **Avisos:** ninguno, en 180 crates. No hay nada ignorado y no hizo falta ninguna fila en «Riesgos aceptados».
  - `yanked = "deny"`: una versión retirada de crates.io también bloquea.
  - Los avisos de crate sin mantenimiento y los «unsound» bloquean por defecto.
- **Duplicados:** 2 avisos, `hashbrown` (0.16.1 y 0.17.2) y `syn` (2.0.119 y 3.0.10). Vienen de dependencias transitivas y no bloquean.
- **Orígenes:** solo el índice de crates.io, sin git. Tampoco se permiten comodines (`wildcards = "deny"`).

## Tests nuevos (`api/tests/calidad.rs`)

Todos se vieron en rojo antes de cambiar el workflow. Ejecutan el `run:` real
de cada paso con `ejecutar_paso`.

| Test | Qué comprueba |
|---|---|
| `ci_cargo_deny_revisa_api_con_su_deny_toml_y_version_fijada` | La versión es exacta y corre `cargo deny --manifest-path api/Cargo.toml --locked check`. Con la versión fijada ya instalada no reinstala. Las reglas de `bans` y `sources` están en `api/deny.toml` |
| `ci_cargo_deny_bloquea_si_encuentra_algo` | Si cargo deny falla, el paso falla |
| `ci_la_cache_de_cargo_no_cuela_otra_version_de_cargo_audit_ni_de_cargo_deny` | En los 3 pasos de instalación: otra versión en la caché provoca `cargo install … --version <fijada> --locked --force`; con la fijada, no instala |
| `ci_gitleaks_revisa_todo_el_historial_con_el_binario_verificado` | URL de la release con la versión fijada, `gitleaks git --config .gitleaks.toml --redact --exit-code 1`, `fetch-depth: 0` y las reglas propias en `.gitleaks.toml` |
| `ci_gitleaks_no_ejecuta_un_binario_con_otro_sha256` | Con la release falsa y el sha256 real, el paso falla y gitleaks no llega a ejecutarse |
| `ci_gitleaks_bloquea_si_encuentra_un_secreto` | Si gitleaks sale con 1, el paso falla |
| `ci_gitleaks_fija_la_version_y_el_sha256_sin_la_accion_de_pago` | Versión exacta, sha256 de 64 hex y ningún `uses:` de gitleaks |
| `ci_zizmor_revisa_los_workflows_sin_red_con_version_fijada` | Corre `pipx run zizmor==<versión> --offline .github/` |
| `ci_zizmor_bloquea_si_encuentra_algo` | Si zizmor falla, el paso falla |
| `ci_las_acciones_van_fijadas_por_sha_con_su_version` | Cada `uses:` es `acción@<SHA de 40 hex> # vX.Y.Z` |
| `ci_los_checkout_no_guardan_el_token_en_disco` | `persist-credentials: false` en el checkout de los dos jobs |

Además, comprobé en local cada paso con las herramientas reales:

- el paso de cargo-deny, con el binario 0.22.3;
- el de gitleaks, con la descarga real a `$TMPDIR` y `sha256sum` OK;
- zizmor, con `uvx zizmor==1.33.1`, porque pipx no está instalado en local.

## Decisiones de diseño

- **gitleaks con reglas propias.** Ver arriba: sin ellas no se cumplía el motivo de la aprobación. Las dos reglas y el permiso salen del texto aprobado y de la instrucción del leader. **Revisar:** si se prefiere solo las reglas por defecto, basta con borrar `.gitleaks.toml` y el `--config` del paso.
- **El DSN de Sentry se trata como secreto.** Así lo pide la aprobación, y en tracker va en las variables de Dokploy. Sentry lo considera público en el navegador. Si `web/` necesita versionar su DSN, hay que añadir un permiso exacto con su fila en «Riesgos aceptados».
- **Instalación con la versión comprobada.** `cargo audit --version 2>/dev/null || cargo install …` dejaba pasar cualquier binario que trajera la caché. `restore-keys: cargo-Linux-` restaura la caché anterior al subir `CARGO_AUDIT_VERSION`, así que la versión nueva nunca se instalaba y la caché la perpetuaba.
  - Ahora se compara la última palabra de `--version`, porque cargo-audit imprime `cargo-audit-audit 0.23.0`.
  - Si no coincide, se instala con `--force`: la caché solo restaura el binario, no los metadatos de cargo, y sin `--force` `cargo install` se niega a sobrescribir.
- **`defaults: shell: bash`.** Así los guiones de varias líneas (gitleaks) paran en el primer error también dentro de una tubería (`echo | sha256sum`), y la prueba puede emular a GitHub exactamente. Los pasos que ya existían no cambian de comportamiento.
- **cargo-deny solo en el CI**, como pidió el leader, no en `AUDIT_CMD`. En local se corre a mano (comando en `api/deny.toml` y en `docs/security.md`).
- **zizmor sobre `.github/` y no solo `.github/workflows/`**, para que revise también `dependabot.yml`.
- **Orden en el job:** zizmor y gitleaks justo después del checkout (segundos, sin Rust); cargo-deny después de instalar el toolchain. Si alguno falla, `./init.sh` no corre.

## Verificación de la entrega

`./init.sh` completo (fuera del sandbox), sobre `3a63d33`:

```
→ Verificando entorno / dependencias / coherencia del harness: OK
  Avisos que no son de este cambio:
  - propuesta de skills pendiente en stack-profile.md;
  - grafo de graphify desactualizado (16 archivos);
  - REQUIRED_ENV_VARS vacío.
→ Build: cargo build --locked + vite build ✅ (1 s)
→ Tests ✅ (6 s)
  Rust: 26 calidad + 6 config + 4 entorno_dev + 23 esquema_paridad + 5 salud = 64
  Vitest: 5
→ Lint (clippy -D warnings, oxlint) ✅ · Formato (oxfmt, rustfmt, shfmt) ✅ · Typecheck ✅
→ Auditoría: cargo audit sin vulnerabilidades (180 crates); pnpm audit sin avisos ✅
✅ Todo verde. Listo para trabajar.
```

- **Base `db` recreada.** Antes de `./init.sh`, `db` estaba `unhealthy`: el montaje `./db/migrations:/migraciones` del contenedor estaba vacío. El directorio del host se recreó después de arrancarlo, probablemente al cambiar de rama, y el healthcheck contaba 0 archivos frente a 1 migración aplicada. Lo recreé con `docker compose -f compose.dev.yml up -d --force-recreate --wait db`; el volumen se conserva. Las dos bases quedan `healthy`.
- **Formato:** `bash scripts/format --check` sobre los archivos tocados dice «OK formato al día».

## Notas para el reviewer y el leader

1. **Nada de esto ha corrido en GitHub Actions todavía:** no hay push. Dos supuestos que solo el primer PR confirma:
   - `pipx` viene preinstalado en `ubuntu-latest`;
   - `cargo install cargo-deny` compila en unos 1,5 min en la primera ejecución; luego sale de la caché.
2. **Diferencia con `.claude/stack-profile.md`.** La fila de gitleaks dice «con la acción fijada por SHA». Por instrucción del leader se usa el binario de la release verificado por sha256, porque la acción pide licencia de pago en organizaciones. No toqué `stack-profile.md`.
3. **`.claude/stack-profile.md` tiene cambios sin commitear que no son míos** (archify pospuesta). No los añadí a ningún commit.
4. **Fuera de este repo, en los submódulos de `legacy/`, a verificar en los repos originales.** Pasé `gitleaks dir` sobre el árbol de trabajo para probar la configuración. Además de artefactos de `api/target/` (ignorados por git), marcó:
   - `gcp-api-key` en documentación de `legacy/bitacora`: `SETUP_RAPIDO.md`, `PRODUCCION.md`, `ARCHIVOS_CREADOS.txt`, `ESTRUCTURA_PRODUCCION.txt` y `CAMBIOS_REQUIRED_INDEX_HTML.md`;
   - `curl-auth-header` (`X-API-Key`) en varios `.md` de `legacy/planificador`.

   No comprobé si son claves reales o de ejemplo. Si son reales, hay que rotarlas en TrackerMex/Bitacora y AlexisSM377/planificador-flotas. El paso del CI no revisa los submódulos: son otros repositorios.
5. **zizmor también revisa `dependabot.yml`.** Por eso añadí `cooldown` allí, aunque el encargo hablaba de `harness.yml`.
