# Reglas comunes del encargo

- Rol: **implementer** (`.claude/agents/implementer.md`). Ignora el rol de leader de `CLAUDE.md`.
- Trabaja **solo** dentro del worktree que dice tu encargo. Nunca edites la raíz principal del repo ni otro worktree.
- Base: `main` con la 14, la 24, la 12 y la 15 ya fusionadas. La 19 puede entrar antes o después de esta feature.
- PostgreSQL propio de este worktree (docs/verification.md, «Features en paralelo»): puerto **5439**, `DATABASE_URL=postgres://tracker:tracker@localhost:5439/tracker_dev_16`.
- Playwright: parte 3 con `E2E_PUERTO=4186`. Nunca uses los puertos 4174 a 4180.
- Antes de escribir: la spec completa (`requirements.md`, `design.md`, `tasks.md`), tu encargo, `docs/conventions.md` y `docs/architecture.md`. Para pantallas también `docs/visual-direction.md`, `docs/DISENO.md` y `docs/product.md` §5 a §7.
- TDD: prueba roja que nombra su R-id → mínimo verde → limpieza. Reusa lo que ya existe antes de crear.
- Cumple las reglas duras de `AGENTS.md` §4, incluida la de secretos. No toques `legacy/` (leerlo sí). Solo las dependencias que nombra tu encargo.
- Nadie edita un archivo ajeno del reparto. Si lo necesitas, dilo en tu informe.
- No hagas `git commit`, `push`, `stash`, `reset` ni `checkout`, salvo que tu encargo diga lo contrario.
- No recrees contenedores ni uses `docker compose down`. No detengas servicios ni procesos ajenos (puertos 5174, 5175, 8181, 8182 y los de otros worktrees).
- Hay cuatro features compilando en este equipo: usa `CARGO_BUILD_JOBS=4`.
- Corre solo las pruebas de lo tuyo. La suite completa la corre quien integra.
- Formato: `bash scripts/format <archivos>`. Textos de interfaz en español de México, solo tokens del sistema visual. Sin nombres de agentes en el código.
- Al terminar escribe tu informe en la ruta de tu encargo: archivos, R-ids con su prueba (`archivo::nombre`), comandos corridos con su resultado real, dudas y lo que falta. Responde solo `done → <ruta>`.
