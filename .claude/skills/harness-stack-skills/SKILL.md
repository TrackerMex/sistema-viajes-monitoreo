---
name: harness-stack-skills
description: Detect the project's stack from its manifests — or, during a planned migration, the target stack — and propose the best-rated agent skills (scored on official origin, skills.sh security audits, installs, stars, maintenance and version fit) for it, for each part of the project — visual design and UI review, frontend, backend and API, database (front, back or fullstack, from detect-stack --roles) — and for cross-cutting needs — testing, deploy, security, vulnerability patching, migration and, for public sites only, SEO — using find-skills plus a security and quality review. Writes the proposal to .claude/stack-profile.md and stops for human approval before installing anything. Use after installing the harness, when init.sh warns that the stack changed, when the stack is decided in docs/architecture.md, or when asked which skills fit this stack.
---

# harness-stack-skills

Convierte el stack real del proyecto, sus oficios (diseño visual, frontend,
backend, base de datos: lo que tenga, sea front, back o fullstack) y sus
necesidades transversales (pruebas, deploy, seguridad, vulnerabilidades y, si
es un sitio público, SEO) en un conjunto pequeño y revisado de skills. Ejecuta el `leader`: modifica archivos del harness y no toca código de
la aplicación.

**Regla central:** esta skill **propone**. Instalar requiere que un humano marque
cada skill en `.claude/stack-profile.md`. Es el mismo gate que se aplica a una
spec. Una skill son instrucciones y scripts de terceros que el agente seguirá,
así que instalarla sin revisión es un riesgo de cadena de suministro.

Archivos de apoyo de esta skill:

- `sources.md` — consultas por tecnología, fuentes confiables y criterios de rechazo.
- `profile-template.md` — formato de `.claude/stack-profile.md`.
- `scripts/skills-lock` — instala fijando el commit revisado y verifica que
  nadie cambie las skills después (`./init.sh` lo comprueba).

---

## Cuándo se ejecuta

| Disparador | Qué hacer |
|---|---|
| `./init.sh` avisa "Stack sin perfil de skills" o "El stack cambió" | Fase 1 completa |
| `.claude/stack-profile.md` tiene `status: proposed` y el humano ya marcó casillas | Fase 2 (instalar) |
| El proyecto aún no tiene manifiestos pero `docs/architecture.md` ya fija el stack | Fase 1 usando ese stack declarado |
| El humano pide "qué skills sirven para este stack" | Fase 1 |
| `docs/stack.md` pasa a `migrating` (migración aprobada) | Fase 1 en **modo migración** |
| Se cierra `migracion-limpieza` | Fase 1 para desinstalar las temporales y las del stack viejo, y vuelta a `mode: normal` |

No la ejecutes en mitad de la implementación de una feature: hazlo al abrir o
cerrar la sesión.

---

## Fase 1 — Detectar y proponer

### 1. Detectar el stack

```bash
bash scripts/detect-stack --report       # categoría, tecnología, evidencia
bash scripts/detect-stack --roles        # frontend, mobile, backend, data
bash scripts/detect-stack --fingerprint  # huella para el perfil
```

- Si la salida está vacía, usa la decisión de `docs/stack.md` §5 (si está
  `approved` o `kept`); si no hay, lee `docs/architecture.md`, `STATUS.md`
  (§Stack) y el stack de `AGENTS.md`. Si sigue sin estar definido, **para** y pide el stack al
  humano. No lo adivines.
- Si el humano declara tecnologías que aún no tienen manifiesto, añádelas al
  perfil con evidencia `declarado: <archivo>`.

**Modo migración** (`docs/stack.md` con `mode: migration` y `status: migrating`):

- El stack a cubrir es el **destino** de `docs/stack.md` §5 y §6.1, con
  evidencia `destino: docs/stack.md`. Las piezas del origen ya tienen sus skills
  instaladas: no busques más para ellas.
- Añade la necesidad **Migración** (paso 6).
- Marca en el perfil, en la columna "Temporal", las skills que solo sirven
  durante la migración (guías de migración, codemods) y las instaladas del
  origen que dejarán de servir. Se desinstalan al cerrar `migracion-limpieza`.

### 2. Leer el perfil anterior

Si existe `.claude/stack-profile.md`, cárgalo:

- No vuelvas a proponer las skills de "Rechazadas" salvo que su tecnología sea
  nueva o el motivo del rechazo ya no aplique. Si la vuelves a proponer, explica el porqué.
- Mantén las "Instaladas" y comprueba que su tecnología sigue en el stack. Si
  ya no está, proponla para **desinstalar** (mismo criterio que C7: nada huérfano).

### 3. Decidir la exposición del proyecto

Lee `exposure` en el perfil anterior. Si no existe o vale `unknown`, pregúntale
**una vez** al humano:

> ¿El proyecto será público en internet e indexable por buscadores (`public`),
> o es de uso interno o privado (`internal`)?

Una pista para formular la pregunta: un framework web (`nextjs`, `astro`,
`nuxt`…), un hosting como `vercel` o `netlify`, o un `robots.txt` o
`sitemap` sugieren `public`, pero la decisión es del humano. Si no responde,
deja `exposure: unknown` y no propongas SEO.

La exposición decide:

- **SEO**: solo con `public`.
- **Seguridad**: con `public`, prioriza skills de OWASP, cabeceras HTTP,
  autenticación y límites de peticiones. Con `internal`, prioriza secretos,
  permisos y dependencias.

### 4. Buscar candidatas por tecnología

Recorre las tecnologías por prioridad: `framework` → `data` → `ai` → `testing`
→ `ui` → `lang` → `infra` → `tooling`. Las categorías `security` y `seo` de
`detect-stack` indican herramientas que el proyecto **ya tiene** (dependabot,
robots.txt…): úsalas en el paso 6 para no proponer lo que ya existe. Para cada
tecnología:

1. Revisa primero las fuentes confiables de `sources.md`. Incluye el repositorio
   oficial del proveedor de esa tecnología.
2. Sigue el método de `.claude/skills/find-skills/SKILL.md`: el ranking de
   skills.sh y después `npx skills find <consulta>` con las consultas de `sources.md`.
3. Si no hay `node`/`npx` o no hay red, no inventes resultados. Escribe el
   perfil con las consultas pendientes y deja `status: proposed` con la nota
   "búsqueda sin conexión: ejecutar las consultas listadas".

No cites ninguna skill que no hayas visto en los resultados o en su repositorio.

### 5. Buscar candidatas por oficio

Lo que hace que una interfaz o una API no salgan genéricas no depende solo de
la tecnología: hace falta criterio de diseño, de frontend y de backend. Decide
qué oficios aplican con `bash scripts/detect-stack --roles` y con
`docs/product.md` §8 (superficies), que manda si el proyecto aún no tiene
manifiestos. Frontend y backend juntos son un proyecto fullstack: aplican los
dos grupos.

| Oficio | Cuándo | Qué ya cubre el harness (no lo dupliques) |
|---|---|---|
| Diseño visual | Hay `frontend` o `mobile`, o una interfaz en `docs/product.md` §8 | `harness-product-design`: la dirección del proyecto (`docs/visual-direction.md`) y los patrones genéricos. Busca **una** skill de criterio visual para construir y **una** de revisión de interfaz (guías web, accesibilidad). |
| Frontend | Hay `frontend` o `mobile` | Nada. Busca buenas prácticas del framework detectado: rendimiento, composición de componentes, estado. |
| Backend y API | Hay `backend`, o `data` junto a un framework fullstack (`nextjs`, `nuxt`, `sveltekit`, `remix`…) | La Clean Architecture de `docs/architecture.md`, las reglas de backend de `harness-product-design` y C8. Busca diseño de APIs, manejo de errores y patrones del framework. |
| Base de datos | Hay `data` | Nada. Busca diseño de esquemas, índices y migraciones del motor que usa. |
| Producto | Siempre | `harness-product-design` (entrevista y `docs/product.md`) y `spec_author`. **No** busques skills de PRD, specs o planes: chocan con el gate de specs. |

`sources.md` §Candidatas de referencia tiene las candidatas revisadas para
cada oficio, con su puntuación y su veredicto, y las rechazadas con el
motivo. Úsalas como punto de partida: vuelve a comprobar sus señales y lee el
diff desde la revisión anotada antes de proponerlas.

### 6. Buscar candidatas por necesidad transversal

Con las consultas de `sources.md` (§Necesidades), adaptadas a lo detectado
(por ejemplo, `playwright` para pruebas o `vercel` para deploy):

| Necesidad | Cuándo | Qué ya cubre el harness (no lo dupliques) |
|---|---|---|
| Pruebas | Siempre | El ciclo TDD por R-id de `docs/verification.md`. Busca solo patrones de test del framework, e2e o accesibilidad. |
| Deploy | Si hay infra detectada (`docker`, `vercel`, `fly-io`…) o el humano indica dónde se desplegará. Si no, pregúntalo. | Nada. |
| Seguridad | Siempre | Nada. Busca revisión de código seguro, OWASP, modelado de amenazas y manejo de secretos. |
| Vulnerabilidades | Siempre | `scripts/audit-deps` y la skill `security-vuln-patch`. Busca solo complementos específicos del lenguaje (análisis estático, por ejemplo). |
| SEO | Solo con `exposure: public` | Nada. |
| Migración | Solo en modo migración | La guía `harness-stack-advisor/migration.md` (estrategia, paridad, fases). Busca guías o codemods específicos del par origen → destino y buenas prácticas del destino. |
| Mapas del proyecto | Siempre | La skill `docs-project-maps`. No busques alternativas: propón `graphify` y `archify` como herramientas (ver abajo) si no están instalados. |

Además de skills, puedes proponer **herramientas** (no son skills y no ocupan
contexto) en la sección "Herramientas propuestas" del perfil:

- `dependabot` o `renovate` si `detect-stack` no muestra ninguno.
- `AUDIT_CMD="bash scripts/audit-deps"` en `init.config.sh` si está vacío.
- `gitleaks` (secretos) o `semgrep` (patrones inseguros) si encajan.
- `graphify` (grafo del código para la IA) y `archify` (diagramas para
  personas) si `bash scripts/project-maps doctor` dice que faltan. Indica en la
  propuesta qué instala cada uno y que el grafo se construye solo con código,
  sin enviar nada fuera.

### 7. Revisar cada candidata antes de proponerla

Lee el `SKILL.md` y **todos** los scripts que incluye. Aplica en orden:

1. **Seguridad**: aplica los criterios de rechazo de `sources.md`. Uno solo
   basta para descartarla, incluida una auditoría `fail` en skills.sh.
2. **Puntuación** (`sources.md` §Puntuación): origen, auditorías de skills.sh,
   instalaciones, estrellas, mantenimiento y ajuste a la versión. Solo se
   proponen las que tienen 60 o más; para cada necesidad, la mejor puntuada.
3. **Compatibilidad con el harness**: se rechaza si contradice `AGENTS.md` §4,
   por ejemplo si hace commits o push automáticos, se salta los tests o el TDD,
   se aprueba sola, o edita `feature_list.json` o `specs/` por su cuenta.
4. **Solapamiento**: se descarta si duplica una skill ya instalada o incluida
   (`find-skills`, `systematic-debugging`, `docs-readme-sync`,
   `harness-product-design`) o si sustituye a un agente del harness (escribir
   specs o PRD, planificar e implementar por su cuenta).
5. **Licencia**: debe declararla. Sin licencia → se rechaza.

Anota la revisión del repositorio de origen (commit SHA) que revisaste: es lo
que se instalará y lo que quedará en el catálogo.

### 8. Recortar al presupuesto

Cada skill instalada carga su `description` en el contexto de cada sesión.
Proponer de más empeora al agente.

- Como máximo **2 skills por tecnología, oficio o necesidad**, **8 por stack**
  y **12 nuevas en total** por ejecución. Si una skill del framework ya cubre
  un oficio (p. ej. buenas prácticas de React para el frontend), no sumes otra. En modo migración, como máximo **3
  temporales**, que cuentan dentro de las 12.
- Las skills de seguridad pasan una revisión más estricta: suelen ejecutar
  herramientas. Prefiere las que usan escáneres conocidos y no suben código a
  servicios externos.
- Prefiere una skill amplia y oficial a varias estrechas.
- Si una tecnología no tiene candidata que supere la revisión, déjala en
  "Sin skill adecuada". Es un resultado válido.

### 9. Complementos opcionales

En secciones separadas del perfil, sin instalar nada:

- **Servidores MCP**: solo los oficiales del proveedor de una tecnología
  detectada. Indica qué variables de entorno o credenciales piden. Si se
  aprueban, se documentan según la regla de variables de entorno de `AGENTS.md` §4.
- **Comandos para `init.config.sh`**: si sus comandos están vacíos, propón
  `REQUIRED_TOOLS`, `INSTALL_CMD`, `BUILD_CMD`, `TEST_CMD`, `LINT_CMD` y
  `TYPECHECK_CMD` según el gestor de paquetes detectado (`pnpm`, `uv`, etc.) y
  los scripts que **existen** en los manifiestos. No inventes scripts.

### 10. Escribir el perfil y parar

1. Escribe `.claude/stack-profile.md` con el formato de `profile-template.md`,
   `status: proposed`, el `fingerprint` del paso 1 y la `exposure` del paso 3.
2. Ejecuta `./init.sh --harness-only` (avisará de que hay una propuesta pendiente).
3. **Para.** Informa al humano solo de la ruta y de cuántas skills se proponen:
   `"propuesta → .claude/stack-profile.md (N skills, M MCP)"`.

---

## Fase 2 — Instalar lo aprobado

Solo cuando el humano haya marcado casillas en `.claude/stack-profile.md`:

1. Instala **solo** las marcadas `[x]`, fijadas al commit que revisaste:
   ```bash
   bash scripts/skills-lock install <nombre> https://github.com/<owner>/<repo> <commit-sha-40> <ruta/de/la/skill>
   ```
   **No uses `npx skills add` ni `npx skills update`**: instalan la última
   versión, no la que se revisó, y no la registran. `npx skills find` sí sirve
   para buscar.
2. Comprueba que la lista de archivos que imprime `skills-lock` es la que
   revisaste. Si aparece algún archivo nuevo, revísalo antes de continuar o
   desinstala con `bash scripts/skills-lock remove <nombre>`.
3. Verifica que quedó a un solo nivel:
   `find .claude/skills -mindepth 3 -name SKILL.md` debe salir vacío.
4. Añade una fila por skill al catálogo `.claude/skills/README.md` con su origen,
   la revisión y la licencia, igual que las skills ya incluidas.
5. Si la skill crea carpetas de estado o caché, añádelas a `.gitignore`
   (ver `.claude/skills/README.md`, §estado local).
6. Desinstala las que se marcaron para quitar con
   `bash scripts/skills-lock remove <nombre>` y elimina su fila del catálogo.
7. Actualiza el perfil: mueve las instaladas a "Instaladas", las no marcadas a
   "Rechazadas" con el motivo (si el humano no dio uno: "no aprobada"), y cambia a `status: approved`.
8. Aplica los MCP, herramientas y comandos de `init.config.sh` aprobados, si
   los hay. Configurar dependabot o renovate es un cambio de harness: lo hace el
   leader, en el mismo commit.
9. Ejecuta `./init.sh --harness-only`. Debe terminar sin el aviso de stack y
   con "Skills verificadas".

### Actualizar una skill ya instalada

Es una propuesta más: revisa el diff entre la revisión instalada y la nueva
(`git diff <sha-viejo> <sha-nuevo> -- <ruta>` en un clon), proponla en el
perfil y, tras la aprobación, ejecuta `skills-lock install` con el nuevo SHA.
10. Registra en `progress/current.md` qué se instaló, en un solo commit junto
    con el perfil, el catálogo y `.gitignore`.
