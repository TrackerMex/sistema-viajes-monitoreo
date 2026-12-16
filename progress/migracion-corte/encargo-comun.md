# Reglas comunes del encargo

- Rol: **implementer** (`.claude/agents/implementer.md`). Ignora el rol de leader de `CLAUDE.md`.
- Trabaja **solo** dentro del worktree que dice tu encargo. Nunca edites la raíz principal del repo ni otro worktree.
- Antes de escribir: la spec completa (`specs/migracion-corte/{requirements,design,tasks}.md`), tu encargo, `docs/conventions.md` y `docs/architecture.md`. Para telemetría o rutas web también `docs/visual-direction.md`, `docs/DISENO.md` y `docs/product.md` §§5–7.
- TDD: prueba roja que nombra su R-id → mínimo verde → limpieza. Reusa lo que ya existe antes de crear.
- Cumple las reglas duras de `AGENTS.md` §4, incluida la de secretos. No toques `legacy/` (leerlo sí). Solo las dependencias que nombra tu encargo (`@sentry/react` 11.27.0 en la parte 4).
- Nadie edita un archivo ajeno del reparto. Si lo necesitas, dilo en tu informe.
- No hagas `git commit`, `push`, `stash`, `reset` ni `checkout`, salvo que tu encargo diga lo contrario.
- No recrees contenedores ni uses `docker compose down` sobre los contenedores compartidos. No detengas servicios ni procesos ajenos (puertos 5174, 5175, 8181, 8182 y los de otros worktrees).
- Usa `CARGO_BUILD_JOBS=4`.
- Corre solo las pruebas de lo tuyo. La suite completa la corre quien integra.
- Formato: `bash scripts/format <archivos>`. Sin nombres de agentes en el código.
- Al terminar escribe tu informe en la ruta de tu encargo: archivos, R-ids con su prueba (`archivo::nombre`), separación explícita entre lo probado en local y lo que espera datos del dueño del proyecto, comandos corridos con su resultado real, dudas y lo que falta. Responde solo `done → <ruta>`.
