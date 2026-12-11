# Criterios para elegir y revisar un stack

Material de apoyo de `harness-stack-advisor` y del checkpoint C9. Edítalo por
proyecto si tu equipo pondera distinto: queda versionado.

## Matriz ponderada

Puntúa cada opción de 0 a 5 por criterio. Puntuación = Σ(peso × nota) / 5,
sobre 100.

| Criterio | Peso | Qué mira | Cómo se verifica |
|---|---|---|---|
| Estabilidad | 20 | Versión estable o LTS, API estable, uso amplio en producción | Página oficial de releases y política de soporte |
| Mantenimiento y ecosistema | 15 | Releases recientes, respaldo de una organización, documentación, comunidad | Repositorio, `pnpm view <paquete> time`, PyPI |
| Instalación sin fricción | 15 | Binarios precompilados, sin compiladores nativos, funciona con pnpm estricto, pocas dependencias transitivas | Instalación limpia en un directorio vacío, `pnpm why`, leer los scripts de instalación |
| Escalabilidad | 15 | Escala en horizontal (sin estado en memoria), pool de conexiones, tareas en segundo plano cuando hagan falta, sin dependencia innecesaria de un proveedor | Documentación del framework y del hosting |
| Rendimiento y optimización | 15 | SSR/SSG si hay SEO, tamaño del bundle, arranque en frío si es serverless, eficiencia del runtime | Mediciones propias; benchmarks oficiales con cautela |
| Adecuación | 10 | Experiencia del equipo, tamaño del proyecto, hosting y presupuesto | `docs/stack.md` §1 |
| Seguridad | 10 | Historial de vulnerabilidades y tiempo de respuesta, valores por defecto seguros, auditable con `scripts/audit-deps` | Avisos GHSA/OSV del paquete |

**Regla:** ninguna opción con nota menor que 2 en Estabilidad o en Instalación
puede ser la recomendada.

## Señales de alerta

Descartan una pieza, o exigen una justificación escrita en `docs/stack.md`:

- Versión 0.x, beta, rc, canary o nightly como base del proyecto.
- Último release hace más de 12 meses, repositorio archivado o paquete deprecado.
- Una sola persona mantiene una pieza central.
- Necesita compilador nativo (node-gyp, toolchain de Rust, libclang) y existe una
  alternativa con binarios precompilados.
- En JS/TS, exige un gestor distinto de pnpm.
- Arquitectura distribuida (microservicios, event sourcing, Kubernetes) para un
  equipo pequeño sin evidencia de necesidad.
- Dos piezas que resuelven lo mismo.

## pnpm (JS/TS)

- **Siempre pnpm:** `pnpm install`, `pnpm add <paquete>`, `pnpm add -D <paquete>`,
  `pnpm dlx <herramienta>` en lugar de `npx`, y `pnpm create <plantilla>` para
  generar el proyecto.
- **Versión fijada:** `"packageManager": "pnpm@<versión>"` en `package.json`, con
  la versión exacta que da `pnpm --version`. Instala pnpm como indique su
  documentación oficial (Corepack si tu versión de Node lo incluye, o el
  instalador oficial).
- **Node fijado:** `.nvmrc` o `.node-version` con la LTS activa, y
  `"engines": {"node": ">=<LTS>"}` en `package.json`.
- **Un solo lockfile**, `pnpm-lock.yaml`, versionado. Para migrar desde npm o
  yarn: `pnpm import` (lee `package-lock.json` o `yarn.lock`), revisa el
  resultado, borra el lockfile anterior y `node_modules/`, y ejecuta `pnpm install`.
- **CI:** `pnpm install --frozen-lockfile`.
- **Monorepo:** `pnpm-workspace.yaml` con un único lockfile en la raíz.
- **Scripts de instalación de dependencias:** desde pnpm 10 no se ejecutan salvo
  que los apruebes (`pnpm approve-builds`). Apruébalos solo para los paquetes
  que de verdad los necesitan (por ejemplo, los que descargan un binario). Es
  una barrera útil contra paquetes maliciosos.
- **Dependencias aisladas:** con pnpm no se puede importar lo que no está
  declarado. Si una herramienta antigua falla por eso, declara la dependencia
  que falta. `public-hoist-pattern` o `node-linker=hoisted` son el último
  recurso y se documentan en `docs/stack.md`.

## Otros ecosistemas

| Ecosistema | Gestor | Fijar versiones |
|---|---|---|
| Python | uv | `uv.lock` versionado, `.python-version`, `requires-python` |
| Go | go modules | `go.mod` + `go.sum`, directiva `go` |
| Rust | cargo | `Cargo.lock` versionado en aplicaciones, `rust-toolchain.toml` |
| PHP | composer | `composer.lock` versionado, `require.php` |
| Ruby | bundler | `Gemfile.lock` versionado, `.ruby-version` |

## Formato

Cada lenguaje del stack lleva su formateador en `docs/stack.md` §5 ("Lint y
formato"). Se prefiere el oficial o el más extendido, uno solo por lenguaje:

| Lenguaje | Formateador | Por qué |
|---|---|---|
| JS, TS, JSON, CSS, HTML, Vue, YAML, TOML, Markdown | oxfmt (`pnpm add -D --save-exact oxfmt`) | Compatible con Prettier, unas 30 veces más rápido, ordena imports y clases de Tailwind sin plugins. Sustituye a Prettier; si el proyecto lo usa, `oxfmt --migrate prettier` |
| Python | ruff | Formato y lint en una herramienta, compatible con black |
| Go, Rust, Dart, Elixir, Zig, Terraform | El que trae la herramienta (`gofmt`, `rustfmt`, `dart format`…) | Es el estándar de su comunidad |
| Otros | Ver `.claude/skills/harness-code-format/SKILL.md` §2 | — |

## Perfiles de partida

Puntos de partida, no dogmas. Verifica versiones y estado en el momento de
recomendar.

| Tipo de proyecto | Punto de partida | Por qué |
|---|---|---|
| Web pública con SEO | TypeScript + framework con SSR/SSG (Next.js, Nuxt o Astro según el caso) + PostgreSQL + ORM tipado (Prisma o Drizzle) + Tailwind + Vitest + Playwright | SEO y rendimiento con un solo lenguaje de punta a punta |
| Web interna o panel | TypeScript + React + Vite (SPA) + API tipada (Fastify, Hono o NestJS) + PostgreSQL, en un workspace de pnpm | Sin SEO una SPA es más simple; NestJS si el equipo quiere estructura fuerte |
| API o backend | TypeScript + NestJS o Fastify, o Python + FastAPI si el equipo es de Python o hay IA o datos | Ecosistemas maduros con validación y tipos |
| Datos o IA | Python + uv + FastAPI + Polars o pandas + PostgreSQL (pgvector si hay embeddings) | El ecosistema de datos está en Python |
| Móvil | Expo (React Native) + TypeScript | Una base para iOS y Android; comprueba la compatibilidad de Expo con pnpm antes de empezar |
| CLI | TypeScript sobre Node, o Go si se necesita un binario único sin runtime | Distribución sencilla |
| Escritorio | Tauri (binario pequeño) o Electron (si el equipo solo conoce web y necesita APIs de Node) | Compromiso entre tamaño y familiaridad |

- **Base de datos por defecto:** PostgreSQL. SQLite para herramientas locales o
  de un solo usuario. Redis y colas solo con una necesidad medida.
- **Despliegue:** contenedor (Dockerfile con imagen base de versión fijada) o
  la plataforma gestionada del framework. Elige según presupuesto y exposición.
