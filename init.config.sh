#!/usr/bin/env bash
# init.config.sh — Comandos específicos del proyecto. Editar al instalar.

PROJECT_NAME="tracker"

# Binarios del stack que deben existir en PATH. El harness detecta
# automáticamente node o python3 para validar feature_list.json. Si falta
# alguno, bash scripts/setup-tools dice cómo instalarlo (--install lo hace).
REQUIRED_TOOLS=("git" "cargo" "pnpm" "docker")

# Variables de entorno críticas, ej: ("DATABASE_URL" "JWT_SECRET")
REQUIRED_ENV_VARS=()

# Comandos del stack. Vacío = saltar con aviso. Rellenar cuando el proyecto
# tenga manifest. Ejemplo NestJS/pnpm:
#   REQUIRED_TOOLS=("node" "pnpm")
#   INSTALL_CMD="pnpm install"
#   BUILD_CMD="pnpm run build"
#   TEST_CMD="pnpm test -- --passWithNoTests"
#   LINT_CMD="pnpm run lint"
#   TYPECHECK_CMD="pnpm exec tsc --noEmit"
#   FORMAT_CMD="bash scripts/format --check"
#   AUDIT_CMD="bash scripts/audit-deps"   # usa red; ver scripts/audit-deps --help
# tracker: api/ (Rust, sin workspace de Cargo: --manifest-path) y web/ (React,
# workspace de pnpm en la raíz). TEST_CMD necesita las bases de desarrollo:
#   docker compose -f compose.dev.yml up -d --wait db legacy-db
# Los tipos de api/ los revisa el compilador en BUILD_CMD.
INSTALL_CMD="pnpm install --frozen-lockfile"
BUILD_CMD="cargo build --locked --manifest-path api/Cargo.toml && pnpm --dir web build"
TEST_CMD="cargo test --locked --manifest-path api/Cargo.toml && pnpm --dir web test"
LINT_CMD="cargo clippy --locked --manifest-path api/Cargo.toml --all-targets -- -D warnings && pnpm --dir web lint"
TYPECHECK_CMD="pnpm --dir web typecheck"

# Formato del código (skill harness-code-format). El hook .claude/hooks/format
# ya formatea cada archivo que edita el agente; esto comprueba el proyecto
# entero en init.sh y en CI: rustfmt para api/ y oxfmt para web/.
FORMAT_CMD="bash scripts/format --check"
# Rutas propias que no se formatean (patrones separados por espacios):
# legacy/ son los repos viejos (submódulos de solo lectura): nunca se formatean.
# web/src/routeTree.gen.ts lo regenera el plugin de TanStack Router con su estilo.
# db/dev/produccion/estructura.sql lo genera scripts/estructura-produccion: no se edita a mano.
FORMAT_EXCLUDE="legacy/* docs/referencia/* web/src/routeTree.gen.ts db/dev/produccion/estructura.sql"

# Mapas del proyecto (skill docs-project-maps). Opcional: si no se definen,
# scripts/project-maps usa estos valores. Cambiar GRAPH_BUILD_CMD para incluir
# docs o PDFs ENVÍA ese contenido a un modelo; por defecto solo se lee código.
# GRAPH_BUILD_CMD="GRAPHIFY_BACKEND=none graphify extract . --code-only && GRAPHIFY_BACKEND=none graphify cluster-only ."
# GRAPH_UPDATE_CMD="GRAPHIFY_BACKEND=none graphify update ."
# Archivos que parecen secretos pero se versionan por convención del framework
# y no contienen credenciales reales (rutas exactas, separadas por espacios):
# SECRETS_ALLOW=".env .env.test"

# MAPS_ANALYSIS_LANGUAGE="ts"   # ts|py|java|go|rust|c|cpp (si no, se deduce del stack)
# MAPS_ANALYSIS_CONFIG="docs/maps/analysis.config.json"  # umbrales y reglas de archify code-analysis

# Auditoría de vulnerabilidades en dependencias. Vacío = saltar con aviso.
# Si se rellena, una vulnerabilidad sobre AUDIT_LEVEL bloquea ./init.sh
# (y por tanto la entrega y la revisión). AUDIT_LEVEL por defecto: high.
# tracker audita solo lo propio, y los dos auditores bloquean: cargo audit
# (api/Cargo.lock) y pnpm audit (pnpm-lock.yaml de la raíz, que cubre web/).
# No usa scripts/audit-deps porque este audita todo composer.lock que
# encuentra, también los de legacy/. legacy/ se audita aparte cada semana y
# solo avisa (docs/security.md, «Dependencias de legacy/»). Un riesgo aceptado
# de api/ o web/ se ignora en su auditor: [advisories] ignore de
# .cargo/audit.toml o auditConfig.ignoreGhsas de pnpm-workspace.yaml.
AUDIT_CMD='cargo audit --file api/Cargo.lock && pnpm audit --audit-level "${AUDIT_LEVEL:-high}"'
