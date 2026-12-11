# Instrucciones para Gemini — tracker

> Puntero delgado. Las reglas viven en un solo lugar: **`AGENTS.md`**. Léelo
> completo antes de hacer nada; este archivo no añade ni cambia reglas.

## Lo mínimo que no puedes saltarte

1. Ejecuta `./init.sh --harness-only` al empezar y resuelve cualquier error.
2. Antes de la primera spec: producto (`docs/product.md`), stack
   (`docs/stack.md`) y, si hay interfaz, dirección visual (`docs/visual-direction.md`),
   aprobados por un humano (`AGENTS.md` §6 paso 0).
3. Lee `progress/current.md` y `feature_list.json`; trabaja en **una** feature.
4. No implementes una feature sin spec aprobada por un humano
   (`specs/<feature>/requirements.md`).
5. No instales skills, MCP ni dependencias nuevas sin aprobación humana.

## Roles

Los roles de `.claude/agents/` (`leader`, `spec_author`, `explorer`,
`implementer`, `reviewer`) son instrucciones en Markdown. Si tu herramienta no
lanza subagentes, asume **un rol a la vez**, di cuál y sigue su archivo. Nunca
apruebes como `reviewer` tu propio trabajo de `implementer` en la misma sesión:
deja la revisión a otra sesión o a una persona.

Las skills de `.claude/skills/<nombre>/SKILL.md` también son Markdown: léelas
cuando `AGENTS.md` o un rol las mencionen.
