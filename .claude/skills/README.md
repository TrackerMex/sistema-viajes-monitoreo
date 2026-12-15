# Skills del proyecto

| Skill | Cuándo usarla | Origen |
|---|---|---|
| [find-skills](find-skills/SKILL.md) | El leader busca una capacidad concreta con el catálogo o con `npx skills find`. La instalación de una skill elegida tiene alcance de proyecto. | [Vercel, revisión 57217cf](https://github.com/vercel-labs/skills/tree/57217cf86ba38148a57af9e90d14a4c049558330/skills/find-skills) · [MIT](find-skills/LICENSE) |
| [systematic-debugging](systematic-debugging/SKILL.md) | El implementer reproduce un fallo inesperado, reúne evidencia y comprueba su hipótesis. El TDD y la entrega siguen `docs/verification.md`. | [Superpowers, revisión 22f0b46](https://github.com/obra/superpowers/tree/22f0b463e7a5e579904dd6211a520321035526f7/skills/systematic-debugging) · [MIT](systematic-debugging/LICENSE) |
| [docs-readme-sync](docs-readme-sync/SKILL.md) | Sincronizar los mapas de README.md y AGENTS.md cuando cambia una ruta del harness. | Harness SDD |
| [harness-stack-advisor](harness-stack-advisor/SKILL.md) | Recomendar el stack para una idea, diagnosticar el de un proyecto existente y proponer mejoras (o endurecerlo si se conserva), o planificar la migración a un stack elegido (equivalencias, fases, tests de paridad, rollback). Prioriza stacks estables, escalables, optimizados y sin fricción al instalar; pnpm en JS/TS. Escribe `docs/stack.md` y espera aprobación. | Harness SDD |
| [harness-stack-skills](harness-stack-skills/SKILL.md) | El leader detecta el stack con `scripts/detect-stack`, busca skills para él con `find-skills`, las revisa (calidad, seguridad, compatibilidad) y las propone en `.claude/stack-profile.md`. Cubre cada oficio que tenga el proyecto (diseño visual, frontend, backend y API, base de datos; front, back o fullstack) y necesidades transversales: pruebas, deploy, seguridad, vulnerabilidades y SEO (solo si el proyecto es público). Instala solo lo que el humano aprueba. | Harness SDD |
| [docs-project-maps](docs-project-maps/SKILL.md) | Mantener dos mapas mientras el proyecto crece: el grafo de graphify para que la IA navegue el código y los diagramas de archify en `docs/maps/` para explicarlo a personas. | Harness SDD |
| [harness-product-design](harness-product-design/SKILL.md) | Que features e interfaz no salgan genéricas. Entrevista al humano por rondas para escribir `docs/product.md` (usuarios, problema, qué lo hace distinto, vocabulario, reglas, voz) y, si hay interfaz, propone 2 o 3 direcciones visuales y deja la elegida como tokens y reglas en `docs/visual-direction.md`. Espera aprobación. | Harness SDD |
| [harness-code-format](harness-code-format/SKILL.md) | Que todo el código que escribe el agente quede con formato: oxfmt para JS/TS y web, el formateador oficial para cada lenguaje (ruff, gofmt, rustfmt…) y reglas para formatear a mano los que no tienen. Explica cómo ponerlo en marcha en cada stack. | Harness SDD |
| [security-vuln-patch](security-vuln-patch/SKILL.md) | Auditar dependencias con `scripts/audit-deps`, triar cada hallazgo (severidad, uso real, tipo de salto) y parchearlo con implementer + reviewer. Las versiones mayores pasan por spec. | Harness SDD |
| [react-router](react-router/SKILL.md) | TanStack Router en React: rutas por archivo, hooks, `createLink`, auth en el contexto. Ejemplos con npm: aquí pnpm. | [TanStack, revisión ec04b1f](https://github.com/tanstack/router/tree/ec04b1f65bb3b28ae033d6d8232ec4de90d26eb1/packages/react-router/skills/react-router) · MIT |
| [router-query](router-query/SKILL.md) | TanStack Router + Query: `queryClient` en el contexto, `ensureQueryData` en loaders. Las secciones de SSR no aplican (SPA). | [TanStack, revisión ec04b1f](https://github.com/tanstack/router/tree/ec04b1f65bb3b28ae033d6d8232ec4de90d26eb1/packages/react-router/skills/compositions/router-query) · MIT |
| [rust-best-practices](rust-best-practices/SKILL.md) | Rust idiomático: errores tipados, nada de `unwrap()` en rutas, clippy, tests. | [Apollo GraphQL, revisión 02e1fc5](https://github.com/apollographql/skills/tree/02e1fc572a830921a7109d34b566289d05117389/skills/rust-best-practices) · MIT |
| [rust-async-patterns](rust-async-patterns/SKILL.md) | Tokio: tareas, canales, cancelación y streams (SSE, motor de reglas, sincronización). `async-trait` ya no hace falta. | [wshobson/agents, revisión 31c8c6b](https://github.com/wshobson/agents/tree/31c8c6b062bfdd68486c5af0792d050ea0157213/plugins/systems-programming/skills/rust-async-patterns) · MIT |
| [frontend-design](frontend-design/SKILL.md) | Criterio visual al construir interfaz. Manda `docs/visual-direction.md`. | [Anthropic, revisión c82f95b](https://github.com/anthropics/skills/tree/c82f95bc9d46711013adb11f692bcd915f559ce0/skills/frontend-design) · [Apache-2.0](frontend-design/LICENSE.txt) |
| [web-design-guidelines](web-design-guidelines/SKILL.md) | Revisar interfaz (accesibilidad, foco, formularios, textos) con respuesta `archivo:línea`; la usa el reviewer en C11. | [Vercel, revisión 18e8440](https://github.com/vercel-labs/agent-skills/tree/18e8440f8e9eebe072fe1617bf19af957e942a97/skills/web-design-guidelines) · MIT |
| [vercel-react-best-practices](vercel-react-best-practices/SKILL.md) | Rendimiento de React 19 por impacto. Las reglas `server-*` y de Next.js no aplican a la SPA. | [Vercel, revisión 18e8440](https://github.com/vercel-labs/agent-skills/tree/18e8440f8e9eebe072fe1617bf19af957e942a97/skills/react-best-practices) · MIT |
| [api-design-principles](api-design-principles/SKILL.md) | Diseño de la API: recursos, versionado, paginación y errores (`AppError`). Lo de GraphQL y la plantilla `.py` no aplican. | [wshobson/agents, revisión 31c8c6b](https://github.com/wshobson/agents/tree/31c8c6b062bfdd68486c5af0792d050ea0157213/plugins/backend-development/skills/api-design-principles) · MIT |
| [supabase-postgres-best-practices](supabase-postgres-best-practices/SKILL.md) | PostgreSQL: esquema, índices parciales, RLS, locks, upsert, conexiones. Lo propio de Supabase no aplica. | [Supabase, revisión c9be0e9](https://github.com/supabase/agent-skills/tree/c9be0e931b7930f7d02126d04774d904c381e7d7/skills/supabase-postgres-best-practices) · MIT |
| [vitest](vitest/SKILL.md) | Pruebas de la web con Vitest 5 (filtros, mocks, fixtures). | [Anthony Fu, revisión 4d26183](https://github.com/antfu/skills/tree/4d26183aa3b91563455ad335ddaecd110711b59c/skills/vitest) · MIT |
| [docker-build-strategies](docker-build-strategies/SKILL.md) | Imagen Docker multi-etapa, caché, usuario no root, secretos con `--mount=type=secret`. Su `scripts/verify-build.sh` solo hace `docker build/images/inspect`. | [Docker, revisión 8dda034](https://github.com/docker/skills/tree/8dda0341f9789928a2bc94d76b5fa822500ad830/skills/docker-build-strategies) · Apache-2.0 |
| [github-actions-hardening](github-actions-hardening/SKILL.md) | Revisar y endurecer `.github/workflows/`: inyección en `${{ }}`, permisos mínimos, acciones fijadas por SHA. Solo reporta. | [GitHub, revisión 661f6a7](https://github.com/github/awesome-copilot/tree/661f6a79af554bc8dde726805b757a35b3a6224a/skills/github-actions-hardening) · MIT |
| [shadcn](shadcn/SKILL.md) | Componentes de shadcn/ui en `web/`: agregar, componer, tematizar con los tokens y corregir. **Parche local aprobado por el humano (2026-12-15):** sin la ejecución automática de `npx shadcn@latest` al cargarse ni `allowed-tools` (lo que marcaron Socket «Fail» y Snyk «Warn»); se usa `pnpm exec shadcn` con la versión fijada, solo el registro `@shadcn`, sin `mcp init`. Hash nuevo con `skills-lock relock`. | [shadcn, revisión e6e247e](https://github.com/shadcn-ui/ui/tree/e6e247e855b0a72d056db5645541a39399ddf6da/skills/shadcn) · MIT |

Las skills que instale `harness-stack-skills` se añaden a esta tabla con su
origen, revisión y licencia, como las importadas de arriba.

### Memoria opcional con Claude-Mem

Si quieres recuperar investigaciones de sesiones anteriores, puedes instalar
Claude-Mem por separado para tu agente siguiendo su [guía de instalación](https://docs.claude-mem.ai/installation).
Es un complemento voluntario. La plantilla funciona por sí sola y las decisiones
aprobadas siguen en `specs/`, con el estado compartido en `feature_list.json` y `progress/`.

## Skills propias

> Claude Code descubre skills en `.claude/skills/<nombre>/SKILL.md`,
> **un solo nivel de profundidad**. Carpetas anidadas por categoría
> (`.claude/skills/<categoria>/<nombre>/SKILL.md`) NO se auto-detectan —
> es una limitación conocida y todavía abierta del propio Claude Code
> (anthropics/claude-code#28266, #40640), no un bug de esta plantilla.

## Convención: nombre plano con prefijo de track

En vez de anidar en subcarpetas, cada skill vive directo bajo `skills/` y
codifica su categoría ("track") como prefijo del nombre de carpeta:

```
.claude/skills/
  docs-readme-sync/SKILL.md
  security-audit/SKILL.md
  security-threat-model/SKILL.md
  frontend-a11y-check/SKILL.md
  git-ops-commit-msg/SKILL.md
```

Para skills propias usa `<track>-<skill-name>/SKILL.md`. Las dos skills
importadas conservan su nombre de origen.

## Tracks sugeridos

Punto de partida, no obligatorio — edítalo según las skills reales del
proyecto:

| Track | Prefijo | Para qué |
|---|---|---|
| harness | `harness-` | mantenimiento del propio arnés (stack, skills, estado) |
| agent-llm | `agent-llm-` | patrones de prompting/uso de Claude propios del proyecto |
| debug | `debug-` | triage y reproducción de bugs |
| security | `security-` | auditoría y modelado de amenazas |
| frontend | `frontend-` | React/UI y accesibilidad |
| testing | `testing-` | convenciones de test del stack elegido |
| refactor | `refactor-` | reescrituras seguras |
| docs | `docs-` | READMEs, changelogs, sincronía de docs |
| data | `data-` | consultas y transformaciones de datos |
| git-ops | `git-ops-` | mensajes de commit, PRs, rebases |

## Cómo añadir una skill nueva

1. Crea `.claude/skills/<track>-<nombre>/SKILL.md`.
2. Frontmatter mínimo:
   ```yaml
   ---
   name: <track>-<nombre>
   description: <una frase — qué hace y cuándo usarla; Claude Code la usa para decidir si aplica>
   ---
   ```
3. Verifica que quedó a un solo nivel: `find .claude/skills -mindepth 3 -name SKILL.md` debe salir vacío.
4. Regístrala: `bash scripts/skills-lock add-local <track>-<nombre>`. Si no,
   `./init.sh` falla con "instalada sin registrar".

## Registro de skills (`skills.lock`)

`skills.lock` anota cada skill instalada: origen, commit exacto, ruta y un
hash SHA-256 de sus archivos. `./init.sh` ejecuta `scripts/skills-lock verify`
y falla si:

- hay una skill sin registrar (alguien la instaló saltándose el gate),
- una skill de terceros cambió desde que se revisó, o
- una skill registrada ya no existe.

Las skills de terceros se instalan siempre con
`bash scripts/skills-lock install <nombre> <url> <sha-40> <ruta>`, nunca con
`npx skills add` o `update`, porque esos instalan la última versión y no la
revisada. Si un humano aprueba editar una skill de terceros, se acepta con
`bash scripts/skills-lock relock <nombre>` y se anota el motivo en este catálogo.

## Si la skill genera estado o cache local

Algunas skills crean su propia carpeta de estado o cache en la raíz del
proyecto para guardar configuración, logs, o resultados intermedios (por
ejemplo, una skill de diseño de UI que guarda un historial de revisiones).
Esa carpeta es tooling local, no contenido del proyecto:

1. Al instalar una skill así, añade su carpeta a `.gitignore` **en el mismo
   commit** que instala la skill — no lo dejes para después.
2. Si ya se commiteó por accidente: `git rm -r --cached <carpeta>`, añádela
   a `.gitignore`, commitea ambos cambios juntos.
3. Si no estás seguro de si una skill genera este tipo de carpeta, revisa su
   `SKILL.md` o su documentación antes de la primera vez que la uses.
