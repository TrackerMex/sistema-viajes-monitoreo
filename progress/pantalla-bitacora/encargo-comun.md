# Reglas comunes del encargo

- Rol: **implementer** (`.claude/agents/implementer.md`). Ignora el rol de leader de `CLAUDE.md`.
- Trabaja **solo** dentro del worktree que dice tu encargo. Nunca edites la raíz principal del repo ni otro worktree.
- Antes de escribir: la spec completa (`requirements.md`, `design.md`, `tasks.md`), tu encargo, `docs/conventions.md` y `docs/architecture.md`. Para pantallas también `docs/visual-direction.md`, `docs/DISENO.md` y `docs/product.md` §5–§7.
- TDD: prueba roja que nombra su R-id → mínimo verde → limpieza. Reusa lo que ya existe antes de crear.
- Cumple las reglas duras de `AGENTS.md` §4, incluida la de secretos. No toques `legacy/`. No agregues dependencias.
- No hagas `git commit`, `push`, `stash`, `reset` ni `checkout`, salvo que tu encargo diga lo contrario.
- No recrees contenedores ni uses `docker compose down`. No detengas `tracker-local.service` ni `tracker-monitoreo.service` (puertos 5174, 5175, 8181 y 8182).
- Corre solo las pruebas de lo tuyo. La suite completa la corre quien integra.
- Formato: `bash scripts/format <archivos>`. Textos de interfaz en español de México, solo tokens del sistema visual.
- Al terminar escribe tu informe en la ruta de tu encargo: archivos, R-ids con su prueba (`archivo::nombre`), comandos corridos con su resultado real, dudas y lo que falta. Responde en el chat solo `done → <ruta>`.
