---
name: docs-project-maps
description: Keep the project's maps up to date as it grows — a graphify knowledge graph so agents can navigate the code without grepping everything, archify diagrams (docs/maps/) so people can understand how the code is structured, and an optional stack-diagram picture of the technologies and services with their official logos. Use when setting them up, when init.sh warns that the graph or the diagrams are stale, when closing a feature that changed the architecture or the stack, or when someone asks to explain the project visually.
---

# docs-project-maps

| Mapa | Para quién | Herramienta | Dónde vive | Cuándo se actualiza |
|---|---|---|---|---|
| **Grafo** | Agentes de IA | [graphify](https://github.com/Graphify-Labs/graphify) (`graphifyy` en PyPI) | `graphify-out/GRAPH_REPORT.md`, `graphify-out/graph.json` | En cada commit (hook opcional) y siempre al cerrar una feature |
| **Diagramas** | Personas | [archify](https://github.com/tt-a1i/archify) | `docs/maps/<nombre>.html` + fuente `docs/maps/src/<nombre>.<tipo>.json` | Al cerrar una feature que cambia la arquitectura, y cuando `init.sh` avisa |
| **Diagrama del stack** | Personas | [stack-diagram](https://github.com/caru-ini/stack-diagram) | `docs/maps/<nombre>.html` + fuente `docs/maps/src/<nombre>.stack.html` y `<nombre>.icons` | Al aprobar o cambiar el stack (`docs/stack.md`), al añadir o quitar un servicio externo, y cuando `init.sh` avisa |

Las tres herramientas son opcionales e independientes. `bash scripts/project-maps
doctor` dice cuáles están disponibles.

**Archify o stack-diagram.** Archify dibuja la estructura del código (capas,
módulos, flujos, datos) a partir del propio código. stack-diagram dibuja qué
tecnologías y servicios usa el proyecto y cómo se conectan, con sus logotipos
oficiales, al estilo de los diagramas de los proveedores de nube. "El diagrama de
arquitectura" es archify; "el stack", "la infraestructura" o "dónde corre cada
cosa" es stack-diagram.

---

## 1. Puesta en marcha (una vez, con aprobación humana)

Las tres son software de terceros: se proponen en `.claude/stack-profile.md`
(sección "Herramientas propuestas") y se instalan solo si el humano las marca.

### Graphify

1. El humano instala la herramienta (es global, no del proyecto):
   `uv tool install graphifyy` o `pipx install graphifyy`. El único repositorio
   oficial es `Graphify-Labs/graphify`; otros paquetes `graphify*` de PyPI no
   están afiliados.
2. Construye el grafo: `bash scripts/project-maps graph`. Por defecto hace dos
   pasos: `graphify extract . --code-only` (escribe `graph.json`) y
   `graphify cluster-only .` (escribe `GRAPH_REPORT.md`), ambos con
   `GRAPHIFY_BACKEND=none`: **solo código, sin modelos, nada sale de la máquina**. Para incluir documentación y PDFs (que sí
   se envían a un modelo), el humano debe cambiar `GRAPH_BUILD_CMD` en
   `init.config.sh` sabiéndolo.
   Sin modelo, las comunidades del informe se llaman "Community N". Para
   nombres descriptivos sin enviar código fuera, usa un modelo local
   (`GRAPHIFY_BACKEND=ollama` en `GRAPH_BUILD_CMD` y `GRAPH_UPDATE_CMD`).
   **No quites `GRAPHIFY_BACKEND=none` sin decidirlo:** graphify usa
   automáticamente cualquier clave de API presente en el entorno
   (`ANTHROPIC_API_KEY`, `GEMINI_API_KEY`, `OPENAI_API_KEY`…).
3. Opcional, para que se actualice solo en cada commit, checkout, merge y
   rebase: `graphify hook install` (hooks locales de git; cada persona lo
   ejecuta en su clon).
4. **No ejecutes `graphify install` ni `graphify claude install` por defecto.**
   Escriben en `CLAUDE.md`/`AGENTS.md` y añaden hooks a `.claude/settings.json`,
   que son archivos del harness. Si el humano los quiere (dan avisos automáticos
   antes de cada búsqueda), que sea con `--project` y **sin** `--strict`, y después:
   - revisa `git diff` de esos archivos y del nuevo `.claude/skills/graphify/`,
   - registra la skill: `bash scripts/skills-lock adopt graphify pypi:graphifyy <versión>`
     (`graphify --version`),
   - acepta que `apply-template.sh --upgrade` mostrará esos archivos como
     modificados.

### Archify

1. Elige el commit a instalar y **revisa** `archify/SKILL.md` y `archify/bin/`
   en esa revisión (criterios de `harness-stack-skills/sources.md`).
2. Instala fijando ese commit (nunca con `npx skills add`):
   ```bash
   bash scripts/skills-lock install archify https://github.com/tt-a1i/archify <sha-40> archify
   ```
3. Comprueba: `bash scripts/project-maps doctor`. Archify necesita Node.js 18+
   y **Chrome o Chromium**: verifica cada diagrama en un navegador sin ventana
   antes de darlo por bueno. Si el navegador no está en el PATH, define
   `ARCHIFY_CHROME` con su ruta. En contenedores o CI sin sandbox puede hacer
   falta `ARCHIFY_CHROME_NO_SANDBOX=1`.
4. El script desactiva la comprobación de actualizaciones de archify
   (`ARCHIFY_UPDATE_CHECK_DISABLED=1`), así no hace llamadas de red.
5. Ocupa unos 26 MB dentro de `.claude/skills/archify/`, porque trae sus
   dependencias incluidas y no necesita `pnpm install`. Su `package.json` y su
   `package-lock.json` no cuentan como stack del proyecto: `detect-stack`,
   `stack-check` y `audit-deps` ignoran `.claude/`, y graphify también
   (`.graphifyignore`).

### stack-diagram

1. **Revisión hecha el 10-12-2026** sobre el commit
   `7165b892bfabc6541da626d64e2821d6e007f971` (v0.10.0, licencia MIT): scripts
   en Python con la biblioteca estándar, sin dependencias salvo Playwright, que
   es opcional y solo sirve para las capturas. Puntuación con la tabla de
   `harness-stack-skills/sources.md`: **43/100**.

   | Señal | Puntos | Motivo |
   |---|---|---|
   | Origen | 0 | autor individual |
   | Auditorías | 8 | Socket y Gen Agent Trust Hub `pass`; Snyk `warn` (riesgo bajo, 0,10, de inyección indirecta: descarga SVG de terceros) |
   | Instalaciones | 12 | 3,5K |
   | Estrellas | 8 | 3,2K |
   | Mantenimiento | 10 | actualizada el mismo día de la revisión |
   | Ajuste | 5 | genérica, sin versión de tecnología |

   Queda por debajo de 60, así que **solo se instala si el humano la acepta
   expresamente** en `.claude/stack-profile.md` ("Herramientas propuestas").
   Para instalar otra revisión, repite la revisión completa.
2. Instala fijando ese commit (nunca con `npx skills add`):
   ```bash
   bash scripts/skills-lock install stack-diagram https://github.com/caru-ini/stack-diagram 7165b892bfabc6541da626d64e2821d6e007f971 skills/stack-diagram
   ```
3. Comprueba: `bash scripts/project-maps doctor`. Necesita **Python 3.9 o
   posterior**. Para las capturas de revisión usa Playwright si está instalado
   (`pip install playwright && python3 -m playwright install chromium`), que
   recorta exactamente el lienzo. Si no, usa el mismo Chrome o Chromium que archify.
4. Descarga los logotipos de svgl.app, GitHub y jsDelivr y, en diagramas de
   nube, de los paquetes oficiales de AWS, Google Cloud o Azure.
   `project-maps stack` corre fuera del sandbox de Claude Code, igual que
   `render`, porque Chrome no arranca dentro del sandbox en Linux.
5. **Su galería pública no se ofrece en este harness.** La skill propone
   publicar el diagrama en stacks.caru.moe (paso 7 de su `SKILL.md`). No lo
   ofrezcas: publicaría la arquitectura del proyecto. Solo si el humano lo pide
   por su cuenta, y aun así el guardián (`.claude/hooks/guard`) pedirá su
   confirmación antes de `share.py submit`.

---

## 2. Usar el grafo (todos los agentes)

Antes de buscar a mano en el código:

1. Lee `graphify-out/GRAPH_REPORT.md` para orientarte (módulos, nodos centrales).
2. Pregunta al grafo en vez de recorrer archivos:
   - `graphify query "<pregunta>"`
   - `graphify explain "<símbolo>"` · `graphify def <nombre>` · `graphify callers <nombre>`
   - `graphify importers <archivo-o-módulo>` · `graphify tests <nombre>`
   - `graphify path <A> <B>` (cómo se conectan dos piezas)
3. Abre solo los archivos que el grafo señala. El grafo orienta; la verdad es el
   código: verifica antes de afirmar algo.

Si `init.sh` dice que el grafo está desactualizado, ejecuta
`bash scripts/project-maps graph` antes de usarlo.

---

## 3. Diagramas para personas

### Conjunto base

Empieza con pocos diagramas y mantenlos vivos. Más vale tres fieles que diez viejos.

| Fuente | Tipo | Qué muestra | Cuándo |
|---|---|---|---|
| `docs/maps/src/arquitectura.architecture.json` | architecture | Capas (domain / application / infrastructure, ver `docs/architecture.md`), módulos y servicios externos | Siempre |
| `docs/maps/src/flujo-principal.dataflow.json` | dataflow | Cómo viaja un dato desde la entrada externa hasta la persistencia | Cuando exista el primer flujo completo |
| `docs/maps/src/modelo-datos.erd.json` | erd | Entidades y relaciones | Si hay base de datos |
| `docs/maps/src/<feature>.sequence.json` | sequence | Interacción paso a paso de una feature compleja | Solo para features que lo merecen |

Nombres en minúsculas con guiones; el tipo va en el nombre del archivo porque
`project-maps render` lo usa para llamar a archify.

### Crear o actualizar un diagrama

1. Sigue `.claude/skills/archify/SKILL.md` para el formato del JSON (campos
   obligatorios: `schema_version`, `diagram_type`, `meta.title` y
   **`meta.output`, que debe ser `docs/maps/<nombre>.html`**;
   `meta.quality_profile` es `showcase` salvo un ERD denso en su primera
   pasada, que puede ir en `standard`; para
   architecture: `components`, `boundaries`, `connections`, y
   `"layout": {"mode": "auto"}` en diagramas nuevos). Los ejemplos de
   `.claude/skills/archify/examples/` sirven de plantilla.
2. **Deriva el contenido del código real**, no de la spec ni de lo que debería
   existir. Usa el grafo para encontrar módulos y dependencias, y cita las rutas
   en el campo `sources` de cada componente cuando el esquema lo permita.
3. Para actualizar, **edita** la fuente existente (añade, quita o renombra lo
   que cambió). No crees un diagrama nuevo: perderías la disposición y el historial.
4. Escribe títulos y etiquetas en el idioma del equipo.
5. Genera: `bash scripts/project-maps render` (o `render <nombre>` para uno).
   Si archify rechaza el JSON, lee el diagnóstico que indica el script
   (`.archify/render/<nombre>/<fecha>/<nombre>.finalize-summary.json`),
   corrige y repite: un error nunca es éxito. Cada ejecución guarda su
   evidencia en una carpeta nueva, y al terminar bien se borran las anteriores.
6. Opcional, vista de módulos, dependencias cíclicas y puntos calientes:
   `bash scripts/project-maps analysis`. El HTML queda en
   `.archify/analysis/analysis/repo.analysis.html` y el resumen con los
   hallazgos principales en `.archify/analysis.log`. **Es local y no se
   versiona**: incluye extractos del código y rutas de tu máquina, y archify
   pide no compartirlo. Úsalo para orientarte o revisar el diseño, y lleva
   las conclusiones a `docs/architecture.md` o a una feature.
   El script excluye `.claude/`, `graphify-out/`, `.archify/` y `docs/maps/`.
   Sin esas exclusiones archify analizaría también su propio código.
   Para ajustar umbrales o reglas, crea un JSON (p. ej.
   `docs/maps/analysis.config.json`) y apúntalo con `MAPS_ANALYSIS_CONFIG` en
   `init.config.sh`. Esas exclusiones se añaden siempre.
7. `docs/maps/README.md` se actualiza solo (tabla entre los marcadores
   `maps:index`). Añade arriba, a mano, dos o tres frases para quien llega nuevo.

### Qué se versiona

- **Grafo:** solo `graphify-out/graph.json` y `graphify-out/GRAPH_REPORT.md`.
  El resto de `graphify-out/` (caché, `.graphify_*`, `manifest.json`,
  `graph.html` y las copias de seguridad con fecha que crea cada `update`) está
  en `.gitignore`. En un clon nuevo, el primer `update` reprocesa todo.
- **Análisis de código:** nada; vive en `.archify/`.
- **Diagramas:** las fuentes JSON, los HTML (para que cualquiera los abra sin
  instalar nada), `docs/maps/README.md` y `docs/maps/maps-state.tsv`. Se
  ignoran `.archify/` (evidencia de cada verificación) y los recibos que
  archify deja junto al HTML (`*.delivery.json`, `*.finalize.json`,
  `*.finalize-summary.json`, `*.browser-check.json`): se regeneran en cada
  `render` y pueden contener rutas locales de tu máquina.

---

## 4. Diagrama del stack (stack-diagram)

Suele bastar uno: `docs/maps/src/stack.stack.html`. En una migración
(`harness-stack-advisor`, modo C) conviene un par: `stack-actual` y
`stack-destino`.

### Crear o actualizar

1. **Contenido desde lo decidido y lo real:** las tecnologías aprobadas en
   `docs/stack.md` y lo que el proyecto usa de verdad (`bash scripts/detect-stack`,
   manifiestos, configuración de despliegue). Si no coinciden, dibuja lo real
   y avisa de la diferencia.
2. **Nada interno:** ni hostnames, ni IPs, ni nombres de clientes, cuentas o
   URLs privadas. El HTML se versiona y se comparte.
3. **Borrador:** la primera vez, copia `.claude/skills/stack-diagram/assets/template.html`
   a `docs/maps/src/<nombre>.stack.html` y sigue los pasos 1, 3 y 4 del
   `SKILL.md` de la skill (nodos, grupos, flechas, `references/geometry.md`).
   Pon el título en `<title>`: es el que aparece en el índice. Para
   actualizar, **edita** el borrador en vez de empezar de cero.
4. **Iconos:** en `docs/maps/src/<nombre>.icons`, una especificación por línea
   con el formato de `fetch_icons.py` (`nextjs`, `betterauth:better-auth`,
   `s3:aws/s3`, `orpc=https://…/logo.svg`). Los glifos genéricos de la skill
   (usuario, navegador, servidor, dispositivo, internet) se escriben como
   `user:generic/user`. Cada `%%ICON_<nombre>%%` del borrador necesita su
   línea: si falta alguna, `stack` lo dice antes de descargar nada.
5. **Genera:** `bash scripts/project-maps stack` (o `stack <nombre>`). Descarga
   solo los logotipos nuevos o cambiados, construye `docs/maps/<nombre>.html`
   y hace dos capturas en `.stack-diagram/check/`, con tema claro y oscuro.
6. **Mira las dos capturas** (ábrelas como imagen) y repasa la lista del paso 5
   del `SKILL.md` de la skill:
   - ninguna flecha cruza texto;
   - todos los iconos se ven, también en oscuro (un logotipo negro en la
     etiqueta de un grupo desaparece si no usas la pareja `lt`/`dk`);
   - nada se sale de su grupo.

   Corrige el borrador y repite hasta que esté limpio. Un error de `stack`
   nunca es éxito.
7. **No leas entero el HTML generado:** lleva las fuentes y los logotipos en
   base64, más de 100 KB. Edita el borrador.

### Qué se versiona

- El borrador (`<nombre>.stack.html`), sus iconos (`<nombre>.icons`), el HTML
  final y `docs/maps/stack-state.tsv`. Este último guarda contra qué versión de
  `docs/stack.md` y qué dependencias se revisó el diagrama.
- `.stack-diagram/` no se versiona. Guarda la caché de logotipos (los de AWS,
  Google Cloud y Azure no se pueden redistribuir), las capturas y los
  registros. En un clon nuevo, el primer `stack` vuelve a descargarlos.

---

## 5. En el ciclo del harness

- **Cierre de cada feature** (`leader`, tras la aprobación del reviewer):
  1. `bash scripts/project-maps graph` si graphify está instalado.
  2. Si la feature añadió o quitó un módulo, una capa, un servicio externo, una
     entidad o un endpoint público, actualiza los diagramas afectados y ejecuta
     `render`, en el mismo cierre.
  3. Si no cambió nada de eso y `status` avisa solo por "se cerraron features",
     ejecuta igualmente `render`: deja constancia de que se revisaron.
  4. Si hay diagrama del stack y la feature añadió, quitó o cambió una
     tecnología o un servicio externo, actualízalo y ejecuta `stack`. `status`
     avisa cuando cambian `docs/stack.md` o las dependencias.
- **`./init.sh`** muestra `bash scripts/project-maps status` como aviso, nunca bloquea.
- Las salidas del grafo y de los diagramas no son código de la aplicación: el
  leader puede generarlas y editarlas.
