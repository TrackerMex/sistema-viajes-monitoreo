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
