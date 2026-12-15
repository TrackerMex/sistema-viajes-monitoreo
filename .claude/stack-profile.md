---
status: approved      # proposed | approved
exposure: internal    # public (indexable, se propone SEO) | internal | unknown
fingerprint: 207586731  # salida de: bash scripts/detect-stack --fingerprint
mode: migration       # normal | migration (stack destino de docs/stack.md)
updated: 2026-12-15
---

# Perfil de stack y skills

> Generado por la skill `harness-stack-skills` (modo migración). Para aprobar,
> marca `[x]` en cada skill o herramienta que quieras instalar y pide al leader
> la Fase 2. Lo que no marques se registrará como rechazado.
>
> La revisión completa (SKILL.md y todos los archivos de cada candidata,
> señales de skills.sh, diff desde la revisión de referencia y comandos de
> instalación) está en `progress/skills_candidatas.md`.
>
> **Aprobación (2026-12-11):** el humano eligió en el chat de Claude Code las 12
> skills y las 6 herramientas (dependabot, AUDIT_CMD, cargo-deny, gitleaks,
> zizmor, archify); las casillas las marcó el leader a su pedido.
>
> **Fase 2 (2026-12-13):** las 12 skills quedaron instaladas con `skills-lock`
> (ver «Instaladas») y dependabot y `AUDIT_CMD` aplicados. Pendientes de
> aplicar: ninguno. cargo-deny 0.22.3, gitleaks 8.30.1 y zizmor 1.33.1 corren en
> el job de PR (`progress/impl_herramientas-seguridad.md`). archify: revisado,
> 53/100, pospuesto por el humano. Huella recalculada con `api/` y `web/` ya creados.
>
> **shadcn (2026-12-15):** el humano pidió en el chat agregar la skill oficial de
> shadcn/ui y usar esa librería para los componentes. En skills.sh tiene Socket
> `fail` y Snyk `warn` (normalmente motivo de rechazo): los dos señalan la directiva
> que corre `npx shadcn@latest` sin versión al cargarse, el `allowed-tools` que deja
> correr `mcp init` sin preguntar y los registros de la comunidad. El humano eligió
> instalarla **con parche local** que quita las dos primeras y prohíbe la tercera
> (`skills-lock relock`, motivo en `.claude/skills/README.md`).

## Stack detectado

Hoy `detect-stack` solo ve el origen dentro de `legacy/` (submódulos de solo
lectura). En modo migración se cubre el **destino**.

| Categoría | Tecnología | Evidencia |
|---|---|---|
| lang (origen) | php | legacy/bitacora/composer.json — no se buscan skills |
| infra (origen) | docker, docker-compose | legacy/bitacora/Dockerfile, legacy/planificador/docker-compose.yml |
| framework | axum 0.8 (Rust 1.100, Tokio, SQLx 0.9, tower-http, utoipa) | destino: docs/stack.md |
| framework | react 19 + vite 8 + TanStack Router/Query/Table/Form | destino: docs/stack.md |
| ui | tailwind 4, maplibre-gl 6 | destino: docs/stack.md |
| data | postgresql 18 + postgis 3.7 | destino: docs/stack.md |
| testing | cargo test, vitest 5, playwright 1 | destino: docs/stack.md |
| infra | docker (imagen única) en Dokploy, GitHub Actions | destino: docs/stack.md |

## Exposición

- [ ] `public` — sitio o API en internet, debe aparecer en buscadores (se propone SEO)
- [x] `internal` — uso del centro de monitoreo y de los clientes con sesión; el enlace público `/s/{token}` no se indexa (ver `docs/security.md`, aprobado). No se propone SEO.

## Skills propuestas

Puntuación sobre 100 según `sources.md` §Puntuación: **O**rigen, **A**uditorías
de skills.sh, **I**nstalaciones, **E**strellas, **M**antenimiento, **Aj**uste.
Todas con 60 o más y auditorías pass/pass/pass. Ninguna trae scripts que se
ejecuten al usarla, salvo `docker-build-strategies` (ver su fila).

| Aprobar | Tecnología | Skill | Fuente · revisión · licencia | Puntuación | Señales | Temporal | Por qué | Revisión de seguridad |
|---|---|---|---|---|---|---|---|---|
| [x] | TanStack Router | `react-router` | [tanstack/router](https://github.com/tanstack/router) · `ec04b1f` · MIT | 86 = O30 A20 I6 E10 M10 Aj10 | 713 inst · 15.5K★ · pass/pass/pass · 2026-10 | no | **Oficial.** Rutas por archivo con el plugin de Vite, tipos, `createLink`, auth en el contexto del router (v1.166, mismo mayor que 1.171) | Un `SKILL.md`; sin red ni scripts. Ejemplos con npm: aquí manda pnpm |
| [x] | TanStack Router + Query | `router-query` | [tanstack/router](https://github.com/tanstack/router) · `ec04b1f` · MIT | 86 = O30 A20 I6 E10 M10 Aj10 | 499 inst · 15.5K★ · pass/pass/pass · 2026-10 | no | **Oficial.** `queryClient` en el contexto, `ensureQueryData` en loaders: el flujo de la arquitectura (caché invalidada por SSE) | Un `SKILL.md`; las secciones de SSR no aplican (SPA) |
| [x] | Rust | `rust-best-practices` | [apollographql/skills](https://github.com/apollographql/skills) · `02e1fc5` · MIT | 71 = O10 A20 I16 E5 M10 Aj10 | 26.0K inst · 141★ · pass/pass/pass · 2026-09 | no | Errores tipados, nada de `unwrap()`, clippy `-D warnings`, tests: coincide con `docs/conventions.md` | 10 `.md`; `allowed-tools` limitado a cargo, rustc, rustfmt y clippy |
| [x] | Rust async (Tokio) | `rust-async-patterns` | [wshobson/agents](https://github.com/wshobson/agents) · `31c8c6b` · MIT | 72 = O10 A20 I16 E10 M6 Aj10 | 23.4K inst · 43.4K★ · pass/pass/pass · 2026-05 | no | Tareas, canales, cancelación, streams: SSE, motor de reglas y sincronización | 2 archivos; usa `async-trait` (innecesario hoy): se ajusta al `Cargo.toml` |

Instalación (fijada al commit revisado; SHA de 40 caracteres en `progress/skills_candidatas.md`):
`bash scripts/skills-lock install <nombre> https://github.com/<owner>/<repo> <sha-40> <ruta>`

## Skills por oficio

Roles: `detect-stack --roles` aún vacío (no hay manifiestos del destino);
`docs/product.md` §8 declara superficie web, y el destino es fullstack (Axum +
React + PostgreSQL): aplican diseño visual, frontend, backend y base de datos.

| Aprobar | Oficio | Skill | Fuente · revisión · licencia | Puntuación | Señales | Temporal | Por qué | Revisión de seguridad |
|---|---|---|---|---|---|---|---|---|
| [x] | diseño visual (construir) | `frontend-design` | [anthropics/skills](https://github.com/anthropics/skills) · `c82f95b` · Apache-2.0 | 81 = O20 A20 I20 E10 M6 Aj5 | 1.2M inst · 206.7K★ · pass/pass/pass · 2026-09 | no | Criterio visual y patrones genéricos a evitar. Manda `docs/visual-direction.md` | Solo `SKILL.md`; sin cambios desde la revisión de referencia |
| [x] | diseño visual (revisar) | `web-design-guidelines` | [vercel-labs/agent-skills](https://github.com/vercel-labs/agent-skills) · `18e8440` · MIT | 85 = O20 A20 I20 E10 M10 Aj5 | 971.9K inst · 35.8K★ · pass/pass/pass · 2026-11 | no | Revisión de UI con `archivo:línea`: accesibilidad, foco, formularios, textos | Reglas fijadas por SHA-256 en `references/command.md`; no descarga nada al usarse |
| [x] | frontend (React 19) | `vercel-react-best-practices` | [vercel-labs/agent-skills](https://github.com/vercel-labs/agent-skills) · `18e8440` · MIT | 90 = O20 A20 I20 E10 M10 Aj10 | 981.6K inst · 35.8K★ · pass/pass/pass · 2026-12 | no | Rendimiento por impacto. Las reglas `server-*` y de Next.js no aplican a la SPA | 72 reglas `.md`; diff desde la referencia: solo renombra `AGENTS.md` → `REFERENCE.md` |
| [x] | backend y API | `api-design-principles` | [wshobson/agents](https://github.com/wshobson/agents) · `31c8c6b` · MIT | 71 = O10 A20 I16 E10 M10 Aj5 | 32.9K inst · 43.4K★ · pass/pass/pass · 2026-10 | no | Recursos, versionado, paginación, errores: encaja con `AppError` | Plantilla `.py` en `assets/` que no se ejecuta |
| [x] | base de datos (PostgreSQL) | `supabase-postgres-best-practices` | [supabase/agent-skills](https://github.com/supabase/agent-skills) · `c9be0e9` · MIT | 69 = O10 A20 I20 E8 M6 Aj5 | 517.7K inst · 3.2K★ · pass/pass/pass · 2026-07 | no | Índices parciales, restricciones, RLS (la usa `migracion-auth-roles`), locks, upsert | 36 `.md`, sin scripts. Descripción insistente y menciones a Supabase que no aplican |
| [x] | componentes de interfaz (shadcn/ui) | `shadcn` | [shadcn-ui/ui](https://github.com/shadcn-ui/ui) · `e6e247e` · MIT | 80 = O30 A0 I20 E10 M10 Aj10 (un `fail` es rechazo: la aceptó el humano con parche) | 187.5K inst · 130.6K★ · pass/**fail**/warn · 2026-12 | no | Pedida por el humano (2026-12-15): componentes base desde shadcn/ui, tematizados con los tokens | 22 archivos; un script (`showcase-coverage.mjs`, solo lee archivos). Directiva `!npx shadcn@latest info` al cargarse y `allowed-tools` con `@latest`: **quitadas con parche local** aprobado por el humano |

## Skills por necesidad transversal

| Aprobar | Necesidad | Skill | Fuente · revisión · licencia | Puntuación | Señales | Temporal | Por qué | Revisión de seguridad |
|---|---|---|---|---|---|---|---|---|
| [x] | pruebas (web) | `vitest` | [antfu/skills](https://github.com/antfu/skills) · `4d26183` · MIT | 74 = O10 A20 I16 E8 M10 Aj10 | 51.6K inst · 6.1K★ · pass/pass/pass · 2026-10 | no | Generada de la documentación de Vitest 5.1 (el proyecto usa 5.1.2). Si sobra una del presupuesto, es esta | 21 `.md`, sin scripts |
| [x] | deploy (Docker) | `docker-build-strategies` | [docker/skills](https://github.com/docker/skills) · `8dda034` · Apache-2.0 | 82 = O30 A20 I12 E5 M10 Aj5 | 3.3K inst · 678★ · pass/pass/pass · 2026-12 | no | **Oficial de Docker.** Multi-etapa, caché de BuildKit, usuario no root, secretos con `--mount=type=secret` | `scripts/verify-build.sh` leído: solo `docker build/images/inspect`, sin red ni secretos. Su consejo de `ssh-add -l` no aplica (el guardián lo bloquea) |
| [x] | seguridad (CI, secretos, permisos) | `github-actions-hardening` | [github/awesome-copilot](https://github.com/github/awesome-copilot) · `661f6a7` · MIT | 83 = O30 A20 I12 E10 M6 Aj5 | 3.8K inst · 42.0K★ · pass/pass/pass · 2026-06 | no | **Oficial de GitHub.** Inyección por `${{ }}`, `permissions:` mínimos, acciones fijadas por SHA. Con `internal`, lo prioritario | 6 `.md`, sin scripts; solo reporta («Never auto-apply changes») |
| — | vulnerabilidades | — | — | — | — | — | Sin skill ≥ 60 para Rust: se cubre con herramientas (abajo) + `security-vuln-patch` + `scripts/audit-deps` | — |
| — | migración | — | — | — | — | — | No existe skill para MariaDB → PostgreSQL (la más cercana saca 55 y trata otro problema). Guían `docs/stack.md` §6 y `harness-stack-advisor/migration.md` | — |

## Herramientas propuestas (no son skills)

| Aprobar | Herramienta | Para qué | Cambio que implica |
|---|---|---|---|
| [x] | dependabot | PRs de seguridad y versiones para cargo, pnpm, GitHub Actions y Docker (hoy no hay ninguno) | `.github/dependabot.yml` |
| [x] | AUDIT_CMD | Auditar dependencias en cada `./init.sh` | `AUDIT_CMD="bash scripts/audit-deps"` en `init.config.sh` |
| [x] | cargo-deny | Avisos de RustSec, licencias permitidas, crates duplicados y orígenes no confiables (complementa a `cargo audit`, que ya va en CI por R14) | `api/deny.toml` y un paso en `harness.yml` |
| [x] | gitleaks | Secretos en commits y CI (credenciales de MariaDB de producción, Dokploy, DSN de Sentry) | Paso en `harness.yml`: binario 8.30.1 bajado de su release y ejecutado solo si coincide su sha256 (la acción oficial pide licencia en organizaciones); `.gitleaks.toml` añade reglas para contraseñas en URL de MariaDB/PostgreSQL y DSN de Sentry, y solo permite las credenciales de desarrollo de compose |
| [x] | zizmor | Análisis estático de los workflows de GitHub Actions | Paso en `harness.yml` |
| [ ] | archify | Diagramas del proyecto para personas (`graphify` ya está instalado) | **Pospuesta por el humano (2026-12-13)** tras la revisión: 53/100 (`progress/archify_revision.md`, commit v3.3.5 `9045d28`) |

## Para desinstalar

| Quitar | Skill | Motivo |
|---|---|---|

## Para desinstalar al terminar la migración

Ninguna temporal propuesta. No hay skills del origen instaladas.

| Skill | Motivo |
|---|---|

## Sin skill adecuada

| Tecnología | Qué se buscó | Mejor candidata y puntuación (< 60) | Motivo |
|---|---|---|---|
| Axum 0.8 / tower-http | `axum`, `rust backend`, `tower` | `axum-web-framework` (luxor-claude-marketplace) ≤ 46 | Solo autores sueltos con poca adopción |
| SQLx 0.9 | `sqlx`, `sqlx postgres` | `sqlx-postgres` (daiki48/dotfiles) ≤ 46 | Sin origen ni adopción |
| utoipa / OpenAPI | `openapi`, `utoipa` | `utoipa-axum` (suryavirkapur/skills) < 50 | Sin candidata viable |
| TanStack Query (sola) | `tanstack query` | `tanstack-query-best-practices` (deckardger) 57 | TanStack no publica una oficial; la integración la cubre `router-query` |
| TanStack Table / Form | `tanstack table`, `tanstack form` | tanstack-skills (no oficial) ≤ 52 | Sin oficial; las comunitarias no llegan a 60 |
| Vulnerabilidades de Rust | `cargo audit`, `cargo deny` | `rust-supply-chain` (rewrite-rs) ≤ 34, Snyk `warn` | Mejor como herramientas |
| Seguridad de API en Rust (OWASP) | `security review`, `owasp`, `secure code rust` | `security-best-practices` (openai/skills) 67, no cubre Rust | Solo cubriría la mitad web |
| Migración MariaDB → PostgreSQL | `mysql to postgres`, `pgloader` | `postgres-database-migration` (timescale) 55 | Trata migraciones de esquema dentro de Postgres |

**Reserva para features posteriores** (≥ 60, revisadas, fuera del presupuesto
de hoy; se proponen al abrir la feature): `tailwind-design-system` (76,
`sistema-de-diseno`), `vercel-composition-patterns` (90, `sistema-de-diseno`),
`maplibre-source-wiring` (76, oficial) y `postgis` (75, oficial) para
`mapa-en-vivo`, `e2e-testing-patterns` (71, pantallas), `auth-implementation-patterns`
(71, `migracion-auth-roles`). Detalle en `progress/skills_candidatas.md`.

## Servidores MCP propuestos (opcional)

Ninguno se propone para instalar ahora. Existen oficiales de GitHub, Playwright,
Sentry, Dokploy, TanStack (documentación) y Docker Hub; se listan con sus
credenciales en `progress/skills_candidatas.md` por si se necesitan más adelante.
Dokploy MCP puede desplegar y borrar: solo con aprobación humana de cada despliegue.

| Aprobar | Tecnología | Servidor | Fuente oficial | Variables o credenciales |
|---|---|---|---|---|

## Comandos propuestos para init.config.sh (opcional)

```bash
# Los activa la feature migracion-preparacion (R13), con los scripts que existan.
```

## Instaladas

| Skill | Tecnología | Revisión | Fecha |
|---|---|---|---|
| `react-router` | TanStack Router | `ec04b1f` | 2026-12-13 |
| `router-query` | TanStack Router + Query | `ec04b1f` | 2026-12-13 |
| `rust-best-practices` | Rust | `02e1fc5` | 2026-12-13 |
| `rust-async-patterns` | Rust async (Tokio) | `31c8c6b` | 2026-12-13 |
| `frontend-design` | diseño visual (construir) | `c82f95b` | 2026-12-13 |
| `web-design-guidelines` | diseño visual (revisar) | `18e8440` | 2026-12-13 |
| `vercel-react-best-practices` | frontend (React 19) | `18e8440` | 2026-12-13 |
| `api-design-principles` | backend y API | `31c8c6b` | 2026-12-13 |
| `supabase-postgres-best-practices` | base de datos (PostgreSQL) | `c9be0e9` | 2026-12-13 |
| `vitest` | pruebas (web) | `4d26183` | 2026-12-13 |
| `docker-build-strategies` | deploy (Docker) | `8dda034` | 2026-12-13 |
| `github-actions-hardening` | seguridad (CI) | `661f6a7` | 2026-12-13 |
| `shadcn` | componentes de interfaz (shadcn/ui) | `e6e247e` + parche local | 2026-12-15 |

## Rechazadas

En la revisión (no las rechazó el humano):

| Skill | Motivo | Fecha |
|---|---|---|
| `microsoft/playwright-cli@playwright-cli` | Auditoría Snyk `fail`; además automatiza un navegador, no escribe la suite | 2026-12-11 |
| `getsentry/skills@security-review` | Auditoría Socket `fail` | 2026-12-11 |
| `cloudflare/security-audit-skill@security-audit` | Auditoría Snyk `fail` | 2026-12-11 |
| `maplibre/maplibre-agent-skills@maplibre-tile-sources` | Auditoría Snyk `fail` | 2026-12-11 |
| `neondatabase/postgres-skills@postgres-best-practices` | Auditoría Snyk `fail` | 2026-12-11 |
| `tanstack/router@router-core` | 9 `SKILL.md` anidados: rompe la regla de un solo nivel | 2026-12-11 |
| `owasp/secure-agent-playbook@web-security-review` | Incompleta al instalarla sola (su procedimiento vive fuera de su carpeta); cubre OWASP 2021 | 2026-12-11 |
| `semgrep/skills@semgrep` y `@code-security` | Captura cualquier petición de revisión (choca con `reviewer`), requiere CLI o MCP externo, licencia no OSI; `code-security` con Socket `warn` | 2026-12-11 |
| `anthropics/skills@webapp-testing` | Socket y Snyk `warn`; scripts de Playwright en Python, no la suite TS | 2026-12-11 |
| `docker/skills@docker-compose-patterns` | Snyk `warn`; no compensa el cupo | 2026-12-11 |
| archify (herramienta, `tt-a1i/archify@9045d28`) | Pospuesta por el humano: 53/100 (O0 A8 I20 E10 M10 Aj5), código minificado de terceros y Gen Agent Trust Hub `warn`. Revisión reutilizable en `progress/archify_revision.md` | 2026-12-13 |
| Otras por solapamiento o menor puntuación | Ver `progress/skills_candidatas.md` §Rechazadas | 2026-12-11 |
