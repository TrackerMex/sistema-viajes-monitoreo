# Revisión de archify para instalarla fijada a un commit

- **Fecha:** 2026-12-13
- **Autor:** subagente de investigación del leader. Solo se revisó: no se instaló nada ni se ejecutó archify.
- **Pedido por:** `.claude/skills/docs-project-maps/SKILL.md` §Archify y `.claude/stack-profile.md` (archify aprobada como herramienta el 2026-12-11).

## 1. Commit elegido

| Campo | Valor |
|---|---|
| Repositorio | https://github.com/tt-a1i/archify · ruta `archify` |
| Tag | `v3.3.5` (anotado, sin firma), 2026-12-06 |
| **Commit (sha40)** | **`9045d28304f325409b5170198633bb653fc203b9`** (merge de `release/v3.3.5` en `main`) |
| Árbol de `archify/` | `daf4c4b8f234956f3fe267b5063780040e1e1c00` |
| Versión declarada | `package.json` y `skill-release.json`: 3.3.5, canal `stable` |

**Por qué este commit:** es el commit del último tag de versión y está en `main`.
El árbol de `archify/` es el mismo en el tag, en el último commit que tocó esa
ruta (`716b44ba0c62433f9cf897070dbb61d989f46dae`, 2026-12-06) y en `main` HEAD
(`e49d268e89f10970039b2e14975a2da39720fa73`, 2026-12-12). Los 39 commits que hay
después del tag solo tocan la web y la documentación. Instalar el tag o `main`
copia los mismos bytes. El tag es el ancla de versión estable.

## 2. Licencia

- `archify/LICENSE`: **Apache-2.0** (`package.json`: `"license": "Apache-2.0"`).
  `NOTICE` explica el paso de MIT a Apache-2.0. `LICENSE-MIT` conserva el aviso
  MIT histórico (Cocoon AI 2025 y tt-a1i 2026).
- `modules/code-analysis/`: MIT.
- Terceros incluidos: MIT, Apache-2.0, BSD-2-Clause y BSD-3-Clause, documentados en
  `THIRD_PARTY_NOTICES.md`, `modules/code-analysis/vendor/LICENSES.txt`,
  `story/vendor/*-LICENSE.txt` y `explainer/vendor/pele/LICENSE`.
- Ninguna licencia impide usarla en este proyecto. Se declara la licencia (no aplica el rechazo «sin licencia»).

## 3. Qué se revisó

Se extrajo `archify/` del tag con `git archive`: 671 archivos, 26 MB, **ningún binario**.
`file --mime` dice que todo es texto. No hay `.node`, `.wasm`, `.so`, `.exe`,
`.jar` ni `.zip` dentro de `archify/`. El `archify.zip` de la raíz del repositorio no
se instala.

- **`SKILL.md`** (160 líneas): se leyó completo.
- **`references/*.md`**: se buscaron instrucciones peligrosas en los 11 archivos. Se
  leyeron completos `pr-review.md` (§1 y §5) y `update-awareness.md`.
- **Todo `bin/`**: 33 archivos y 14 547 líneas.
  - Se leyeron completos `archify.mjs`, `update-notice.mjs` y `delivery-update.mjs`.
  - En `finalize.mjs` se revisó cómo conecta la comprobación de actualizaciones (líneas 1000–1145).
  - En `visual-check-browser.mjs` se revisó cómo busca y lanza Chrome y con qué flags.
  - De `open-artifact.mjs`, `export-svg.mjs`, `preview.mjs` y `cli/runtime.mjs` se revisaron los procesos que lanzan y los servidores que abren.
  - Al resto de `bin/` y `bin/cli/` se le buscó red, procesos hijo, `eval`, `new Function`, variables de entorno, rutas de `$HOME` y comandos de git que escriben.
- **Scripts que ejecuta el runtime**:
  - Se leyeron completos `scripts/delivery-update-child.mjs` y `scripts/check-update.mjs` (las partes de corte y de `fetch`).
  - Se leyó `scripts/update-contract.mjs` (URL fija del manifiesto).
  - Se revisaron `modules/code-analysis/extract/rust/index.mjs`, `extract/ts/sdk.mjs` y `lib/task-command.mjs`.
  - De `lib/pull-request.mjs`, `bin/import-review.mjs` y `pr/attach*.mjs` se revisó qué escribe en GitHub o GitLab.
  - Se revisó la descarga de logotipos en `renderers/shared/brand-marks.mjs`.
- **Escaneo de todo `archify/`**:
  - módulos de Node importados: `http`, `https`, `net`, `dns` y `child_process` solo aparecen en los lugares de §4;
  - URLs externas;
  - lectura de `$HOME`, secretos y tokens;
  - comandos git que escriben (no hay commit, push, add ni reset; solo `git fetch` a una caché propia en el análisis de PR);
  - balizas o telemetría: no hay ninguna.

### Dependencias incluidas

No trae `node_modules` ni dependencias en tiempo de ejecución: `dependencies` está
vacío y solo hay `devDependencies`. Ningún `package.json` tiene scripts
`preinstall`, `install`, `postinstall` ni `prepare`. Lo que trae incluido:

| Archivo | Contenido | Minificado | Verificación |
|---|---|---|---|
| `modules/code-analysis/vendor/typescript.cjs` (9,9 MB) | typescript 5.9.3 empaquetado con esbuild | No | Se bajó `typescript-5.9.3.tgz` con integridad verificada. El paquete hace las mismas `require` que `lib/typescript.js` (crypto, fs, inspector, os, path, perf_hooks) y tiene el mismo número de `child_process`, `eval` y `new Function` (0, 0 y 0). |
| `modules/code-analysis/vendor/deps.cjs` (1 MB) | java-parser 3.0.1 y chevrotain 11.0.3 (con sus 4 subpaquetes `@chevrotain/*`), chevrotain-allstar 0.3.1, @xmldom/xmldom 0.9.12, ajv 8.20.0, ajv-draft-04 1.0.0, ajv-formats 3.0.1, fast-uri 3.1.9, fast-deep-equal 3.1.3, json-schema-traverse 1.0.0, lodash y lodash-es 4.17.21 | No | Sin red ni `child_process`. Su único `new Function` es el compilador de esquemas de ajv. |
| `modules/code-analysis/overlay/vendor/three.min.js` (603 KB) | three.js r128 | **Sí** | **Idéntico byte a byte** a `three@0.128.0/build/three.min.js` de npm (sha256 `9274bbce…c1ce2`, integridad del tarball verificada). |
| `explainer/vendor/pele/` (21 archivos, ~100 KB) | Pele 1.3.0 (subconjunto de gráficos) | **Sí** | El tarball `pele-1.3.0.tgz` de npm tiene el sha256 que anota su README (`8c55d4f2…55da5`). Los 21 archivos son **idénticos** a `dist/esm/`. |
| `story/vendor/html-parser.mjs` (180 KB) | parse5 7.3.0 y entities 6.0.1, empaquetados con `esbuild --minify` | **Sí** | Se verificó la integridad de los tarballs fuente. **No se pudo reproducir el empaquetado**: el clasificador de permisos denegó ejecutar el binario de esbuild descargado. El escaneo estático no encuentra `import`, `require`, `process`, `fs`, red ni `eval`: es código puro. |
| `renderers/shared/generated-validators.mjs` (1,5 MB, una línea) | Validadores que ajv genera a partir de `schemas/*.json` del propio repositorio | Generado | No se regeneró, porque había que ejecutar ajv descargado. Escaneo estático: un solo `import` local (`./portable-path.mjs`), sin `eval`, `Function`, `process`, `fs` ni red. |
| `assets/template.html` (888 KB) | Plantilla del visor con fuentes woff2 en base64 | — | Son datos de fuente, no código. No carga recursos externos y no tiene `fetch` ni balizas. |
| `modules/code-analysis/extract/rust/` | Ayudante en Rust (syn, proc-macro2, quote, serde_json; 12 crates) | — | No se compila salvo que se analice en modo Rust (ver §4). `Cargo.lock` tiene 12 sumas de comprobación y se usa con `--locked`. |

OSV, a 2026-12-13:

- lodash y lodash-es 4.17.21 tienen GHSA-r5fr-rjxr-66jc (`_.template`) y
  GHSA-xxjr-mmjv-4gpg (`_.unset`, `_.omit` y `_.pullAt`). **No afectan**: esas
  funciones no están en el paquete (lodash entra por módulos y no se incluye
  `template` ni `baseUnset`).
- serde_json 1.0.154, del ayudante de Rust, tiene RUSTSEC-2026-0649, 0650 y 0659
  (corregidas en 1.0.156 y 1.0.157). Solo se usa en modo Rust y lee nuestro
  propio código: riesgo bajo.
- El resto no tiene avisos.

## 4. Hallazgos de seguridad (criterios de `harness-stack-skills/sources.md`)

| Criterio | Resultado |
|---|---|
| Código remoto ejecutado al vuelo | **No.** No hay `curl \| sh`, ni `eval` remoto, ni `npx` o `pipx`, ni comando de instalación o actualización. `update-awareness.md`: «never downloads, installs, or executes an update». La única descarga y compilación es `cargo run --locked` del ayudante de Rust, fijado con sumas, y solo en `code-analysis --language rust`. Aquí no aplica: `analysis_language` elige `ts` y la raíz no tiene `Cargo.toml`. |
| Binarios | **No.** Todo es texto. |
| Código ofuscado o minificado | **Sí, de terceros, y verificado** (tabla de §3). three.min.js y Pele son idénticos al original en npm. html-parser.mjs está documentado y es reproducible (no se reprodujo) y no hace ninguna E/S. El código propio de archify es legible. **Es una desviación del criterio**, más leve que la de `impeccable`, que además bajaba un binario. La auditoría Gen Agent Trust Hub lo marca como OBFUSCATION (media) por los chunks de Pele. |
| Secretos | **No** los lee ni los envía. `GH_TOKEN` o `GITHUB_TOKEN` solo van, como `Authorization`, a `https://api.github.com` (URL fija) en `code-analysis` de un PR pedido de forma explícita (`--pr` o `import-review`). `explainer/sources.mjs` se niega a citar `.env`, claves SSH, `.npmrc` y similares. |
| Envío de datos fuera | **No con nuestro uso.** Llamadas de red posibles: **(a)** la comprobación de actualizaciones, un GET a `https://archify.si/skill-updates/archify/stable.json` sin datos del proyecto, que queda desactivada; **(b)** los logotipos por URL, un GET al sitio de la marca, solo si un JSON usa `brand: {url, sha256}`; **(c)** la API de GitHub o `gh` y `glab`, solo en comandos de PR pedidos de forma explícita. Los servidores `preview` y `start` escuchan solo en `127.0.0.1`. El HTML entregado no hace peticiones. |
| `ARCHIFY_UPDATE_CHECK_DISABLED=1` | **Verificado en el código** (no en ejecución): tres compuertas independientes comparan con `'1'`. **(1)** `bin/delivery-update.mjs`: `startDeliveryUpdateCheck` devuelve `disabled` sin lanzar el proceso hijo; `finalize` y `deliver` la llaman con `process.env`. **(2)** `scripts/check-update.mjs`: `checkForUpdate` devuelve `silent('disabled')` antes del `fetch` y antes de crear la caché `~/.cache/archify-skill`. **(3)** `bin/update-notice.mjs`: no inyecta aviso en la página. `finalize` además fuerza la variable en el `deliver` hijo. `scripts/project-maps` la exporta (línea 68). |
| Instrucciones al agente para saltarse reglas | **No.** Hay dos comportamientos a tener en cuenta (ver §7): el modo `offer` de Explainer y escribir una línea `[archify explainer: …]` en `~/.claude/CLAUDE.md` **solo si el usuario lo pide**. Es el PERSISTENCE de Gen Agent Trust Hub; además, aquí el sandbox ya bloquea escribir ahí. |
| Commits, push, merges o despliegues | **No hace commits ni push.** `pr attach` escribe en el cuerpo o en un comentario de un PR con `gh` o `glab`, y solo se usa si el usuario lo pide. El modo `proactive` solo se activa con una regla personal: una regla del repositorio se rebaja a `ask`. `scripts/project-maps` nunca lo llama. |
| Tests, specs o `feature_list.json` | No los toca. |
| Mantenimiento | Activa: último cambio el 2026-12-06, último push el 2026-12-13, no está archivada. |

## 5. Puntuación (tabla de `sources.md`)

**53 = O0 A8 I20 E10 M10 Aj5**

| Señal | Puntos | Motivo |
|---|---|---|
| Origen | 0 | Autor individual (tt-a1i). Sus otras skills en skills.sh tienen muy pocas instalaciones; misma regla que stack-diagram. |
| Auditorías | 8 | Gen Agent Trust Hub **warn** (MEDIUM); Socket pass; Snyk pass (LOW). |
| Instalaciones | 20 | 204,4K |
| Estrellas | 10 | 109,6K (API de GitHub; skills.sh dice 109,1K) |
| Mantenimiento | 10 | `archify/` cambió el 2026-12-06 |
| Ajuste | 5 | Genérica, sin versión de tecnología (requiere Node 18+ y Chrome) |

**Señales en bruto:** `204.4K inst · 109.6K★ (7.6K forks) · auditorías warn/pass/pass (Gen Agent Trust Hub/Socket/Snyk) · 2026-12 · First Seen 2026-05-11 · Apache-2.0`.

**Informe warn de Gen Agent Trust Hub** (analizado el 2026-11-10, antes de v3.3.5). Hallazgos:

- **PERSISTENCE:** cambio de modo en los archivos globales de reglas.
- **EXTERNAL_DOWNLOADS:** logotipos por URL y manifiesto de actualizaciones. Reconoce las protecciones SSRF.
- **COMMAND_EXECUTION:** subprocesos de Node, y `powershell.exe` en Windows para abrir.
- **OBFUSCATION:** chunks minificados de Pele.

Ninguno es `fail`. Los cuatro coinciden con lo revisado en §4 y tienen mitigación en §7.

Socket y Snyk auditaron el 2026-11-10, también una versión anterior a la elegida.
**Ninguna auditoría cubre exactamente v3.3.5.**

## 6. Veredicto

**Instalar**, con dos condiciones que debe confirmar el humano:

1. **La puntuación es 53, por debajo de 60.** Según `sources.md` solo se instala
   con aceptación expresa. La aprobación del 2026-12-11 en `stack-profile.md` se
   dio sin la puntuación calculada: conviene que el humano la confirme sabiéndola,
   como se hizo con stack-diagram (43).
2. **Hay código minificado de terceros**: three.js, Pele y el parser HTML. Tres de
   ellos se verificaron idénticos a npm; el parser HTML está documentado y no hace
   E/S, pero no se reprodujo. El humano debe aceptar esta excepción al criterio.

No se cumple ningún otro criterio de rechazo: no ejecuta código remoto, no trae
binarios, no toca secretos, no hace commits ni push y no tiene ninguna auditoría
en `fail`.

Comando (solo tras la confirmación):

```bash
bash scripts/skills-lock install archify https://github.com/tt-a1i/archify 9045d28304f325409b5170198633bb653fc203b9 archify
```

## 7. Recomendaciones al instalar

1. Añadir a `AGENTS.md` §9.6 (u otro archivo de reglas del proyecto) dos líneas
   que la skill respeta:
   - `[archify explainer: on-demand]`: sin esta línea, la descripción de la skill
     pide **ofrecer** una página Explainer al final de respuestas complejas en
     cualquier sesión.
   - `[archify pr: on-demand]`: no ofrecer adjuntar diagramas a PR.
2. En `docs/maps/src/*.json`, usar solo **IDs de marca incluidos** (`archify brands`), nunca
   `brand: {url, sha256}`. Así `render` no sale a la red.
3. Mantener el análisis en `ts`: `MAPS_ANALYSIS_LANGUAGE` sin definir, o `ts`. En
   modo `rust`, archify baja 12 crates de crates.io y compila su ayudante en `/tmp`.
4. No usar `pr attach`, `start`, `preview --open` ni `code-analysis import-review` salvo que el humano lo pida.
5. Tras instalar:
   - ejecutar `bash scripts/project-maps doctor` y `node .claude/skills/archify/bin/archify.mjs doctor`;
   - en el primer `render`, comprobar que no aparece ningún `<sandbox_violations>` de red.
   Archify no se ejecutó en esta revisión.
6. Detalle menor de `scripts/project-maps`: `find_browser` busca `chrome` en
   Linux, que archify no busca ahí, y no busca `microsoft-edge`, que archify sí
   busca. En esta máquina no importa (ambos encuentran `/usr/bin/google-chrome`).
   Si algún día solo hubiera un `chrome` en el PATH, habría que definir `ARCHIFY_CHROME`.

## 8. Qué hay en esta máquina

| Requisito | Estado |
|---|---|
| Node.js 18+ | `node v26.14.0`: OK |
| Chrome o Chromium | `google-chrome` y `google-chrome-stable` en `/usr/bin` (Google Chrome 159.0.8154.58): OK. No hay `chromium` ni `chromium-browser`, y no hacen falta. También hay Chromium de Playwright en `~/.cache/ms-playwright` (no está en el PATH). |
| git | 2.47.3: OK (lo usa para la evidencia del repositorio con `--repo-root`) |
| cargo y rustc | 1.100.1: solo para el modo de análisis `rust`, que no se usa |

**No falta nada.** Hay una posible excepción, no verificada porque no se ejecutó:
si Chrome no arranca dentro del sandbox del agente (bubblewrap), puede hacer falta
`ARCHIFY_CHROME_NO_SANDBOX=1` al llamar a `project-maps render`. Archify ya lo
documenta para contenedores y CI.
