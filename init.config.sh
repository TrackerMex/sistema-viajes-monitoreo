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
# tracker: api/ (Rust) y web/ (React) todavía no existen. La feature
# migracion-preparacion activa estos comandos cuando los cree:
#   INSTALL_CMD="pnpm --dir web install --frozen-lockfile"
#   BUILD_CMD="cargo build --manifest-path api/Cargo.toml && pnpm --dir web build"
#   TEST_CMD="cargo test --manifest-path api/Cargo.toml && pnpm --dir web test"
#   LINT_CMD="cargo clippy --manifest-path api/Cargo.toml -- -D warnings && pnpm --dir web lint"
#   TYPECHECK_CMD="pnpm --dir web typecheck"
#   FORMAT_CMD="bash scripts/format --check"
INSTALL_CMD=""
BUILD_CMD=""
TEST_CMD=""
LINT_CMD=""
TYPECHECK_CMD=""

# Formato del código (skill harness-code-format). El hook .claude/hooks/format
# ya formatea cada archivo que edita el agente; esto comprueba el proyecto
# entero en init.sh y en CI. Actívalo después de formatearlo una vez:
#   FORMAT_CMD="bash scripts/format --check"
FORMAT_CMD=""
# Rutas propias que no se formatean (patrones separados por espacios):
# legacy/ son los repos viejos (submódulos de solo lectura): nunca se formatean.
# web/src/routeTree.gen.ts lo regenera el plugin de TanStack Router con su estilo.
FORMAT_EXCLUDE="legacy/* web/src/routeTree.gen.ts"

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
AUDIT_CMD=""
