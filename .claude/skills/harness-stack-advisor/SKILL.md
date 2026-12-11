---
name: harness-stack-advisor
description: Recommend the best stack for a new idea, diagnose an existing project's stack and propose improvements (or how to harden it if the team keeps it), or plan a migration to a target stack the team already chose — mapping, incremental strategy, parity tests, phases as features, rollback. Favors scalable, optimized, stable stacks that install without friction, and always pnpm for JS/TS. Writes docs/stack.md and stops for human approval. Use at project start, when init.sh says the stack is undecided, undiagnosed or changed, before adding a new stack piece, when asked which stack to use or whether the current one is good, or when asked to migrate to a specific technology.
---

# harness-stack-advisor

Ejecuta el `leader`. Escribe `docs/stack.md` y se detiene. **Nunca instala,
migra ni crea código:** lo que se apruebe se convierte en features del ciclo
normal (spec → gate → TDD → revisión).

Material de apoyo: `criteria.md` (matriz de evaluación, señales de alerta,
reglas de pnpm, perfiles de partida) y `migration.md` (Modo C: equivalencias,
estrategias, red de seguridad, fases, criterios de terminado).

| El humano dice… | Modo |
|---|---|
| "Tengo una idea", o no hay código | A — Desde cero |
| "Revisa mi stack", "¿está bien lo que tengo?" | B — Proyecto existente |
| "Quiero migrar a X", "pasar de X a Y" | C — Migración dirigida |

## Principios

1. **Probado antes que novedoso.** Versiones estables o LTS; nunca beta, rc,
   canary ni nightly como base del proyecto.
2. **Lo justo, no más.** Monolito modular con la Clean Architecture de
   `docs/architecture.md` primero. Microservicios, colas, cachés o Kubernetes
   solo con evidencia de que hacen falta.
3. **Instalación sin fricción.** Un solo comando en Linux, macOS y Windows, sin
   compiladores nativos cuando hay alternativa precompilada, y con el runtime y
   el gestor de paquetes en versiones fijadas.
4. **JS/TS: siempre pnpm.** Los demás ecosistemas usan su gestor estándar con
   lockfile (uv en Python, cargo, go modules). Ver `criteria.md` §pnpm.
5. **Escalable y optimizado sin sobreingeniería.** Servicios sin estado en
   memoria, PostgreSQL por defecto, SSR/SSG cuando hay SEO.
6. **Decide el humano.** Conservar su stack es siempre una opción válida; en ese
   caso el trabajo es dejarlo bien, no cambiarlo.
7. **Verifica, no recuerdes.** Versiones, fechas de soporte (EOL) y estado de
   mantenimiento se comprueban en el momento (`pnpm view <paquete> version time
   deprecated`, páginas oficiales de releases). No escribas una versión de memoria.

---

## Modo A — Desde cero (una idea)

1. **Entender la idea.** Lee `docs/product.md` (si está `approved`, ya dice
   qué es, para quién, en qué superficies y con qué restricciones: no lo
   vuelvas a preguntar), `docs/stack.md` §1 y lo que el humano haya contado.
   Pregunta **solo lo que falte y cambie la decisión**, en una sola tanda de
   como máximo 6 preguntas:
   - Qué es (web, API, móvil, escritorio, CLI, datos/IA) y quién lo usa.
   - ¿Público e indexable por buscadores, o interno? (Reutiliza `exposure` de
     `.claude/stack-profile.md` si ya existe.)
   - Escala realista a 6 y a 24 meses: usuarios, volumen de datos, picos;
     ¿tiempo real u offline?
   - Equipo: cuántas personas y qué lenguajes dominan.
   - Restricciones: hosting o presupuesto, datos personales o pagos,
     integraciones obligatorias.
   Si el humano no sabe algo, asume lo prudente (escala moderada, equipo
   pequeño) y anótalo en §1 como **supuesto**.
2. **Partir de un perfil** de `criteria.md` §Perfiles y adaptarlo.
3. **Evaluar 2 o 3 opciones** con la matriz ponderada de `criteria.md`. Una de
   ellas debe ser la más simple que cumpla los requisitos.
4. **Verificar cada pieza de la recomendada:** versión estable actual y su
   fecha, ventana de soporte, último release, licencia, binarios precompilados
   para las plataformas del equipo, y compatibilidad entre piezas (qué versión
   de runtime admite cada framework).
5. **Escribir `docs/stack.md`:** §1 contexto y supuestos, §4 matriz, §5 decisión
   con versiones verificadas, §6 plan de arranque. El plan son features que
   todavía **no** se crean, por ejemplo:
   - `bootstrap-proyecto`: scaffolding con `pnpm create …`, lint y formato,
     runner de tests, `.nvmrc`, `packageManager`, CI.
   - `bootstrap-datos`: base de datos, migraciones y su test de conexión.
6. `status: proposed`, `mode: idea`. **Para** y devuelve:
   `"propuesta de stack → docs/stack.md"`.

## Modo B — Proyecto existente

1. **Inventario (solo lectura):**
   - `bash scripts/detect-stack --report` y `bash scripts/stack-check`.
   - Versiones reales: `pnpm list --depth 0`, `pnpm outdated` (o el equivalente
     del ecosistema: `uv tree`, `go list -m all`…).
   - Runtime declarado, CI, Dockerfile, y el grafo si existe
     (`graphify-out/GRAPH_REPORT.md`).
2. **Diagnóstico** (`docs/stack.md` §3). Revisa:
   - **Higiene:** los avisos de `stack-check` (gestor → pnpm, lockfile único,
     versiones fijadas, imágenes base con versión).
   - **Soporte:** runtime o frameworks fuera de soporte o a menos de 6 meses de
     su fin; dependencias deprecadas (`pnpm view <paquete> deprecated`) o sin
     releases en más de 12 meses.
   - **Duplicados:** dos librerías para lo mismo (fechas, HTTP, validación, estado).
   - **Instalación:** dependencias con compilación nativa problemática que tienen
     alternativa precompilada.
   - **Escalabilidad y rendimiento:** estado en memoria que impide escalar en
     horizontal, consultas N+1, bundles excesivos, falta de caché **donde el
     código muestre el problema**. Sin evidencia, no es un hallazgo.
   - **Seguridad:** `bash scripts/audit-deps --list` y hallazgos conocidos.
3. **Clasifica cada hallazgo:** *conservar* (está bien), *mejorar* (cambio acotado
   sin cambiar piezas) o *migrar* (cambiar una pieza). Migrar solo si el beneficio
   está demostrado y quedarse cuesta caro (fin de soporte, vulnerabilidad sin
   arreglo, límite real de escala). Nunca por moda.
4. **Propón siempre al menos dos caminos** en §4 y §6:
   - **Conservar y endurecer** (siempre presente): solo higiene y soporte, sin
     cambiar piezas. Es lo que se hace si el humano quiere quedarse con su stack.
   - **Mejorar** y, si procede, **migrar**: con esfuerzo, riesgo y orden.
5. `status: proposed`, `mode: existing`. **Para** y devuelve la ruta.
   Si el humano elige migrar una pieza, continúa con el Modo C para esa pieza.

## Modo C — Migración dirigida

El humano ya eligió el destino. Sigue `migration.md`.

1. **Precisar el objetivo** (§1 de `docs/stack.md`), con como máximo 5 preguntas,
   solo las que falten: qué pasa a qué (con versión), por qué, qué queda fuera,
   cuánto tiempo sin servicio se tolera (normalmente cero), plazo, y si lo viejo
   y lo nuevo pueden convivir.
2. **Inventario** como en el Modo B, paso 1, y además el grafo
   (`graphify-out/GRAPH_REPORT.md`) para saber qué módulos dependen de cada pieza
   que cambia. Si hay sospecha de ciclos, `bash scripts/project-maps analysis`.
3. **Validar el destino** sin reabrir la decisión (`migration.md` §1): matriz
   actual vs destino en §4 y versiones verificadas en §5. Las señales de alerta
   se informan con evidencia y una alternativa; decide el humano.
4. **Tabla de equivalencias** (§6.1) con la guía oficial de migración y el
   codemod oficial de cada pieza, si existe, para las versiones exactas.
5. **Estrategia** (§6.2): incremental por defecto; justifica cualquier otra.
6. **Red de seguridad** (§6.3): qué flujos cubrirán los tests de paridad y qué
   métricas forman la línea base. Se miden en la feature de preparación, no ahora.
7. **Fases** (§6.4) con el orden de `migration.md` §5, **rollback** (§6.5) y
   **criterios de terminado** (§6.6).
8. `status: proposed`, `mode: migration`. **Para** y devuelve
   `"plan de migración → docs/stack.md"`.

---

## Fase 2 — Tras la aprobación humana

1. Comprueba `- [x] Aprobado por humano (fecha: AAAA-MM-DD)` y la opción
   elegida en §7. Si eligió conservar el stack: `status: kept`; si aprobó una
   migración: `status: migrating`; si no: `approved`.
2. Si el frontmatter tiene `exenta:` (lo añade `apply-template.sh --upgrade`
   cuando una feature ya estaba en curso), bórralo: con la decisión aprobada ya
   no hace falta. Escribe en el frontmatter el `fingerprint` actual
   (`bash scripts/detect-stack --fingerprint`). Durante `migrating` el stack
   cambia en cada fase: `init.sh` no avisa de la diferencia hasta terminar.
3. Propaga la decisión (son archivos del harness: los edita el leader):
   - `AGENTS.md`: la línea `stack:` del encabezado (en una migración:
     `stack: <origen> → <destino> (migración en curso)`).
   - `STATUS.md` §Stack.
   - `docs/architecture.md`: "Estructura de módulo en <stack>".
   - `docs/conventions.md`: gestor de paquetes, comandos, runner de tests.
   - `init.config.sh`: `REQUIRED_TOOLS` y comandos (`pnpm install --frozen-lockfile`,
     `pnpm run build`, …). Solo scripts que **ya existen**; en modo idea se
     rellenan al cerrar el bootstrap. Formato: instala el formateador decidido
     (oxfmt en JS/TS; `bash scripts/setup-tools --install oxfmt`; ver skill
     `harness-code-format` §2), formatea el
     proyecto una vez en un commit aparte y pon
     `FORMAT_CMD="bash scripts/format --check"`.
   - `.github/workflows/harness.yml`: instalación del runtime y de pnpm.
   En una migración, `docs/architecture.md`, `docs/conventions.md`,
   `init.config.sh` y el CI se cambian **en la feature de corte**, no ahora:
   hasta entonces el proyecto sigue construyéndose con el stack de origen.
4. Convierte §6 en features `pending` en `feature_list.json` (una por mejora,
   bloque de bootstrap o fase de migración) y sincroniza `STATUS.md`. Cada una
   pasa por spec y gate.
5. Ejecuta `harness-stack-skills` (skills para el stack decidido; en una
   migración, en su modo migración) y `./init.sh --harness-only`.
   Si stack-diagram está instalado, dibuja el stack aprobado
   (`docs-project-maps` §4). En una migración, dibuja dos diagramas: el actual
   y el de destino.
6. **Modo idea:** al cerrar la feature de bootstrap, vuelve a escribir el
   `fingerprint` y comprueba que lo instalado coincide con §5 (mismas piezas y
   versiones mayores). Si no coincide, corrige el código o actualiza la
   decisión con aprobación.

7. **Modo migración, al cerrar `migracion-limpieza`:** comprueba los criterios
   de terminado de §6.6 (`migration.md` §6). Si se cumplen: `status: approved`,
   `mode: existing`, `fingerprint` nuevo, línea `stack:` de `AGENTS.md` con el
   stack final, y ejecuta `harness-stack-skills` para desinstalar las skills
   temporales y las del stack viejo, y `docs-project-maps` para regenerar los mapas.

## Cuándo volver a ejecutarla

- `./init.sh` avisa de que el stack cambió desde la decisión.
- Antes de añadir una pieza nueva de stack (framework, base de datos, servicio
  externo, runtime): actualiza `docs/stack.md` y pasa por aprobación (C9).
- Revisión periódica (por ejemplo, cada 6 meses) de soporte y fin de vida.
