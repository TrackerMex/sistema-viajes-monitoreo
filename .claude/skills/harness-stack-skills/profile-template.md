---
status: proposed      # proposed | approved
exposure: unknown     # public (indexable, se propone SEO) | internal | unknown
fingerprint: none     # salida de: bash scripts/detect-stack --fingerprint
mode: normal          # normal | migration (stack destino de docs/stack.md)
updated: YYYY-MM-DD
---

# Perfil de stack y skills

> Generado por la skill `harness-stack-skills`. Para aprobar, marca `[x]` en
> cada skill o MCP que quieras instalar y pide al leader que ejecute la Fase 2.
> Lo que no marques se registrará como rechazado.

## Stack detectado

| Categoría | Tecnología | Evidencia |
|---|---|---|
| framework | nextjs | apps/web/package.json |

## Exposición

- [ ] `public` — sitio o API en internet, debe aparecer en buscadores (se propone SEO)
- [ ] `internal` — uso propio o privado (no se propone SEO)

## Skills propuestas

Puntuación sobre 100 según `sources.md` §Puntuación: **O**rigen, **A**uditorías
de skills.sh, **I**nstalaciones, **E**strellas, **M**antenimiento, **Aj**uste.
Solo se proponen las de 60 o más.

| Aprobar | Tecnología | Skill | Fuente · revisión · licencia | Puntuación | Señales | Temporal | Por qué | Revisión de seguridad |
|---|---|---|---|---|---|---|---|---|
| [ ] | nextjs | `owner/repo@skill` | [owner/repo](https://github.com/owner/repo) · `abc1234` · MIT | 86 = O30 A20 I16 E8 M6 Aj6 | 12K inst · 3.1K★ · auditorías pass/pass/warn · 2026-10 | no | … | Leídos SKILL.md y 2 scripts; sin red ni secretos |

Instalación (fijada al commit revisado): `bash scripts/skills-lock install <nombre> https://github.com/owner/repo <sha-40> <ruta>`

## Skills por oficio

Según `bash scripts/detect-stack --roles` (frontend, mobile, backend, data) y
`docs/product.md` §8. Frontend y backend juntos = fullstack: aplican los dos.

Roles detectados: `frontend: nextjs, tailwind` · `data: prisma`

| Aprobar | Oficio | Skill | Fuente · revisión · licencia | Puntuación | Señales | Temporal | Por qué | Revisión de seguridad |
|---|---|---|---|---|---|---|---|---|
| [ ] | diseño visual (construir) | `owner/repo@skill` | … | … | … | no | … | … |
| [ ] | diseño visual (revisar) | … | … | … | … | no | … | … |
| [ ] | frontend | … | … | … | … | no | … | … |
| [ ] | backend y API | … | … | … | … | no | … | … |
| [ ] | base de datos | … | … | … | … | no | … | … |

## Skills por necesidad transversal

| Aprobar | Necesidad | Skill | Fuente · revisión · licencia | Puntuación | Señales | Temporal | Por qué | Revisión de seguridad |
|---|---|---|---|---|---|---|---|---|
| [ ] | pruebas | `owner/repo@skill` | … | … | … | no | … | … |
| [ ] | deploy | … | … | … | … | no | … | … |
| [ ] | seguridad | … | … | … | … | no | … | … |
| [ ] | vulnerabilidades | … | … | … | … | no | … | … |
| [ ] | seo (solo public) | … | … | … | … | no | … | … |
| [ ] | migración (solo modo migration) | … | … | … | … | **sí** | … | … |

## Herramientas propuestas (no son skills)

| Aprobar | Herramienta | Para qué | Cambio que implica |
|---|---|---|---|
| [ ] | dependabot | PRs automáticos de actualizaciones de seguridad | `.github/dependabot.yml` |
| [ ] | AUDIT_CMD | Auditar dependencias en cada `./init.sh` | `init.config.sh` |
| [ ] | graphify | Grafo del código para que la IA lo navegue sin buscar archivo por archivo (solo código, sin red) | `uv tool install graphifyy`; `graphify-out/` |
| [ ] | archify | Diagramas del proyecto para personas | `skills-lock install archify …`; `docs/maps/` |

## Para desinstalar

| Quitar | Skill | Motivo |
|---|---|---|

## Para desinstalar al terminar la migración

Solo en modo migración: las temporales y las del stack de origen. Se quitan al
cerrar `migracion-limpieza`.

| Skill | Motivo |
|---|---|

## Sin skill adecuada

| Tecnología | Qué se buscó | Mejor candidata y puntuación (< 60) | Motivo |
|---|---|---|---|

## Servidores MCP propuestos (opcional)

| Aprobar | Tecnología | Servidor | Fuente oficial | Variables o credenciales |
|---|---|---|---|---|

## Comandos propuestos para init.config.sh (opcional)

```bash
# Solo si init.config.sh aún tiene comandos vacíos.
```

## Instaladas

| Skill | Tecnología | Revisión | Fecha |
|---|---|---|---|

## Rechazadas

| Skill | Motivo | Fecha |
|---|---|---|
