# AGENTS.md — Mapa de navegación para agentes de IA

> Proyecto: **tracker** (stack: `PHP 8.2 + MariaDB 12.3 → Rust (Axum + SQLx) + React (Vite + TanStack) + PostgreSQL (migración en curso)`)
>
> Este archivo es el **punto de entrada** para cualquier agente que trabaje en este
> repositorio (Claude Code, Codex CLI, Cursor, Gemini, etc.). NO es una biblia de
> reglas: es un **mapa**. Lee solo lo que necesites cuando lo necesites
> (divulgación progresiva).
>
> **Lo propio de Tracker (dominio, regla de oro, stack, estructura, comandos y
> convenciones) está en §9. Léelo siempre.**

---

## 0. Multi-IA

Cualquier agente (Claude Code, Codex, Cursor, Gemini...) empieza por este
archivo. `CLAUDE.md` es solo un wrapper delgado que fija el rol `leader` para
Claude Code y apunta de vuelta aquí. `GEMINI.md` hace lo mismo para Gemini y
explica cómo asumir los roles sin subagentes. Codex lee `AGENTS.md`
directamente. Para otra herramienta con su propio archivo de entrada
(`.cursorrules`, etc.), copia `GEMINI.md` como base: el contenido normativo vive
aquí, no se duplica.

---

## 1. Antes de empezar (obligatorio)

1. El coordinador ejecuta `./init.sh --harness-only` al abrir la sesión
   (el hook de arranque puede cubrir este paso) y resuelve cualquier error
   de entorno o de estado antes de tocar código.
2. Lee `progress/current.md` para saber en qué estado quedó la última sesión.
3. Lee `feature_list.json` y elige **una** tarea. No trabajes en más de una a
   la vez. Respeta el estado de la feature (ver §3 "Estados de una feature").

---

## 2. Mapa del repositorio

| Archivo / carpeta | Qué contiene | Cuándo leerlo |
|---|---|---|
| `feature_list.json` | Lista de features con estado (pending / spec_ready / in_progress / done) — schema de cada entrada en `docs/specs.md` §Schema | Siempre, al empezar |
| `specs/<feature>/` | Spec SDD de una feature: requirements, design, tasks, traceability | Antes de implementar esa feature |
| `progress/current.md` | Estado de la sesión actual | Siempre, al empezar |
| `progress/history.md` | Bitácora append-only de sesiones anteriores | Si necesitas contexto histórico |
| `docs/product.md` | Qué hace único al producto: para quién, problema, tareas clave, vocabulario del dominio, reglas del negocio, voz y fuera de alcance (lo crea `harness-product-design`) | **Antes de escribir una spec** y al nombrar entidades, rutas y textos |
| `docs/visual-direction.md` | Dirección visual aprobada: tokens, componentes, estados, textos, accesibilidad y patrones prohibidos | Antes de cualquier feature con interfaz, y en cada revisión (C11) |
| `docs/architecture.md` | Arquitectura (Clean Architecture) del proyecto, qué significa "buen código" | Antes de implementar |
| `docs/conventions.md` | Convenciones de estilo del proyecto (naming, errores, DTOs, tests, commits) | Antes de escribir código |
| `docs/verification.md` | Cómo verificar que una feature funciona correctamente + disciplina TDD | Antes de declarar done |
| `docs/specs.md` | El proceso SDD completo: estados, gates, cuándo se escribe cada spec | Antes de escribir o aprobar una spec |
| `docs/security.md` | Exposición, entradas externas, controles mínimos y riesgos aceptados con fecha de revisión | Antes de implementar algo que recibe datos de fuera, y en cada revisión (C8) |
| `docs/obsidian.md` | Cómo usar este proyecto como vault de Obsidian | Si usas Obsidian para navegar el proyecto |
| `CHECKPOINTS.md` | Criterios objetivos de "estado final correcto" (C1..C11) | Para auto-evaluarte |
| `.claude/agents/` | Definiciones de subagentes (leader, spec_author, explorer, implementer, reviewer) | Si orquestas trabajo |
| `.claude/skills/` | Catálogo en `.claude/skills/README.md`. Cada skill tiene su propio `SKILL.md` | El leader usa `harness-product-design` para definir el producto y la dirección visual, `harness-stack-skills` para alinear las skills con el stack y con lo que tenga el proyecto (front, back o fullstack), `find-skills` para buscar capacidades puntuales, el implementer usa `systematic-debugging` ante fallos inesperados, y `security-vuln-patch` guía el triage y parcheo de vulnerabilidades |
| `.claude/stack-profile.md` | Stack detectado y skills propuestas, instaladas y rechazadas para él (lo crea `harness-stack-skills`) | Cuando `init.sh` avisa de que el stack cambió o hay una propuesta pendiente |
| `scripts/detect-stack` | Detecta el stack a partir de los manifiestos (`--report`, `--summary`, `--fingerprint`) y qué partes tiene: frontend, mobile, backend, data (`--roles`) | Al decidir qué skills o herramientas necesita el proyecto |
| `graphify-out/GRAPH_REPORT.md` | Grafo del código para agentes (si graphify está instalado): módulos, nodos centrales, relaciones | **Antes de buscar en el código**: léelo y usa `graphify query` (ver skill `docs-project-maps`) |
| `docs/maps/` | Diagramas del proyecto para personas (archify, y el diagrama del stack con stack-diagram), con índice en `docs/maps/README.md` | Para explicar el proyecto, y al cerrar una feature que cambia la arquitectura o el stack |
| `scripts/project-maps` | Construye/actualiza el grafo, genera los diagramas y avisa si están desactualizados | En el cierre de cada feature |
| `scripts/audit-deps` | Audita vulnerabilidades en dependencias con el auditor nativo de cada ecosistema (`--list` para ver el plan) | Si `init.sh` falla en la auditoría o en una revisión de seguridad |
| `scripts/skills-lock` + `.claude/skills/skills.lock` | Instala skills fijadas al commit revisado y verifica que nadie las cambie o instale sin registrar | Al instalar, actualizar o quitar una skill (nunca `npx skills add`) |
| `.claude/settings.json` | Permisos de Claude Code (qué no puede leer ni ejecutar el agente y qué requiere confirmación), hook guardián y sandbox | Si una acción queda bloqueada o pide confirmación |
| `.claude/hooks/format` | Da formato a cada archivo justo después de un Edit o Write del agente, y avisa si su lenguaje no tiene formateador o si tiene un error de sintaxis | Si recibes un aviso "Formato (harness)": síguelo. Relee el archivo antes de volver a editarlo |
| `.oxfmtrc.json`, `.editorconfig` | Configuración de formato: oxfmt (con las exclusiones del harness) y reglas básicas para editores y para formatear a mano | Para cambiar ancho de línea, comillas o indentación: aquí, nunca como parámetros |
| `.claude/hooks/guard` | Guardián que revisa cada comando y ruta antes de ejecutarlos (secretos, instalación de skills, push forzado) | Si una acción queda bloqueada "por el guardián del harness": el mensaje dice por qué; no busques otra forma de hacerla |
| `.github/workflows/harness.yml` | CI: `./init.sh` en cada PR y auditoría semanal de dependencias | Al configurar el stack o si el CI falla |
| `.claude/harness-manifest.tsv` | Hashes de los archivos del harness instalados (lo usa `apply-template.sh --upgrade`) | No se edita a mano |
| `docs/stack.md` | Decisión de stack aprobada (o conservada): contexto, opciones evaluadas, decisión con versiones, plan | **Antes de la primera feature**; antes de añadir una dependencia o pieza nueva |
| `scripts/setup-tools` | Qué herramientas faltan (git, node, sandbox, gestor de paquetes, formateadores, `REQUIRED_TOOLS`), para qué y cómo se instalan; `--install` las instala | Cuando `./init.sh` o un hook avisen de que falta algo. Si pide permisos de administrador, el sistema se los pide al humano en una ventana |
| `scripts/format` | Da formato al código con el formateador de cada lenguaje: oxfmt (JS/TS y web), ruff, gofmt, rustfmt… (`--check` solo comprueba; `--tools` dice cuáles hay) | Tras crear archivos con Bash y antes de entregar una feature (C10). El hook `.claude/hooks/format` lo aplica solo tras cada Edit o Write |
| `scripts/stack-check` | Higiene del stack: pnpm en JS/TS, lockfile único, versiones fijadas, imágenes Docker con versión | Al añadir dependencias y en cada revisión (C9) |
| `init.config.sh` | Comandos de build/test/lint específicos de este proyecto | Antes de correr `init.sh` por primera vez |
| ver `docs/architecture.md` | Dónde vive el código de la aplicación y cómo se organiza | Para implementar |
| `docs/PLAN.md` | Plan del equipo: diagnóstico de los dos repos, recomendación, fases, mapa, motor de reglas y seguridad | Para entender por qué existe cada feature |
| `docs/DISENO.md` | Detalle de cada componente del sistema visual «centro de control claro» (los tokens están en `docs/visual-direction.md`) | Antes de una pantalla |
| `docs/PROMPTS.md` | Prompts por fase que escribió el equipo; contexto para `spec_author` | Al escribir la spec de una fase |
| `docs/referencia/` | Prototipo navegable adoptado el 2026-12-15 (`prototipo/`) y una captura por pantalla y diálogo (`capturas/`); su `README.md` dice qué captura mirar en cada feature. Referencia visual, no código a copiar | Antes de una pantalla |
| `legacy/bitacora`, `legacy/planificador` | Los dos repos PHP como submódulos de **solo lectura** | Antes de portar un endpoint: leer su versión PHP |
| `docs/api-legacy.md` | Inventario de cada archivo y endpoint PHP: entrada, tablas, respuesta, roles, filtro por cliente, marcas de seguridad y feature que lo porta | Antes de portar un endpoint, y para decidir retiros en `migracion-corte` |
| `api/tests/fixtures/paridad/` | Fotografías de las respuestas del PHP (`casos.json`, `escenario.sql` y una carpeta por endpoint), grabadas con `scripts/grabar-fixtures` | Al escribir la prueba de paridad de una lectura (`docs/verification.md`, «Paridad con PHP») |

---

## 3. Estados de una feature (ciclo SDD)

```
pending → spec_ready → in_progress → done
```

| Estado | Significa | Quién lo produce |
|---|---|---|
| `pending` | Existe en `feature_list.json`, sin spec todavía | — |
| `spec_ready` | `specs/<feature>/requirements.md` escrito, **aprobado por humano** | `spec_author` + gate humano |
| `in_progress` | Implementación en curso, TDD por requisito | `implementer` |
| `done` | Implementado, revisado, tests nombran sus R-ids, traceability sin filas pendientes | `reviewer` |

**Gate de aprobación humana**: entre `spec_ready` e `in_progress` hay un punto
de parada obligatorio. El agente `spec_author` escribe la spec y se detiene;
un humano debe marcar la casilla "Aprobado por humano" en
`specs/<feature>/requirements.md` antes de que cualquier agente empiece a
implementar. Ningún agente se auto-aprueba la spec.

**Aprobación delegada en tracker (decisión del humano del 2026-12-15):** el
leader marca la casilla él mismo, con la nota «aprobada por el leader con la
aprobación general del humano del 2026-12-15», cuando la spec solo trae
decisiones técnicas con una opción recomendada. Si la spec trae una decisión
de negocio, de dinero o de alcance (un plan de pago, qué rol recibe cada
usuario, qué se deja de migrar, qué ven los clientes), se la pregunta al
humano antes de marcar. El leader avisa al humano en una línea de cada spec
que aprueba, y el humano puede revisarla y revocarla cuando quiera.

**Ampliación del 2026-12-16 (decisión del humano):** el humano aceptó todas
las recomendaciones de `progress/preguntas-negocio.md` y delegó en el leader
también las decisiones de negocio, de dinero y de alcance: «en cuestión de
todas las cosas que tenga que responder yo, mejor tú escoge siempre lo que
recomiendes y lo que dé mejor resultado». Desde entonces el leader escoge la
opción recomendada y aprueba la spec con la nota «aprobada por el leader con
la aprobación general del humano del 2026-12-16». Cada decisión queda escrita
en la spec (o en `docs/product.md` si cambia una regla del negocio) y el
leader la resume al humano al terminar. Siguen siendo del humano los **datos**
que solo él tiene (dominio y DNS, accesos de Hostinger, proveedor de GPS,
credenciales, la fecha del corte) y cualquier paso que toque producción o los
datos reales: esos se le piden o se le avisan antes.

---

## 4. Reglas duras (no negociables)

- **Ninguna spec se escribe sin producto definido.** `docs/product.md` debe
  estar `approved` (o `skipped` si el humano decide no definirlo), y si la
  feature tiene interfaz, `docs/visual-direction.md` también `approved` (o
  `skipped`) (skill `harness-product-design`). Solo el humano marca la
  casilla de aprobación, también para `skipped`. Así las features usan el vocabulario, los
  usuarios y la identidad visual de este proyecto en vez de valores por defecto.
- **Ninguna feature se implementa sin stack decidido.** `docs/stack.md` debe
  estar `approved` o `kept` con aprobación humana (skill `harness-stack-advisor`).
  Conservar el stack actual es una decisión válida.
- **En JS/TS el gestor de paquetes es pnpm**, siempre: `pnpm add`, `pnpm install`,
  `pnpm dlx`. Nada de `npm install`, `yarn` ni `bun add`.
- **Una sola feature a la vez** por rama. No mezcles cambios de varias tareas en la misma rama.
  En tracker (decisión del humano del 2026-12-16, que amplía la del 2026-12-15) el leader
  puede llevar **hasta 4 features en paralelo** si son independientes (por ejemplo, API
  contra web, o módulos distintos): cada una en su rama y su worktree, con su propio
  PostgreSQL (`docs/verification.md`, «Features en paralelo»), su puerto de Playwright (`E2E_PUERTO`), sus
  implementers y su reviewer independiente, y como mucho una `in_progress` en cada rama.
  Solo una puede recrear los contenedores de `compose.dev.yml`; las demás no tocan Docker
  mientras trabaje.
- **No se implementa sin spec aprobada.** Si la feature está `pending`, primero
  se escribe y aprueba la spec (ver §3).
- **No declares una tarea `done` sin build verde y tests sin regresión.**
  El implementer ejecuta `./init.sh` al entregar. El reviewer lo ejecuta
  independientemente sobre esa versión y registra su veredicto.
- **Documenta lo que haces** en `progress/current.md` mientras trabajas, no al final.
- **Deja el repositorio limpio** antes de cerrar la sesión (ver §6).
- **Ninguna skill ni servidor MCP de terceros se instala sin aprobación humana**
  en `.claude/stack-profile.md`. Una skill son instrucciones y scripts que el
  agente ejecutará: se revisa antes, igual que una spec. Esto incluye
  registrarla con `skills-lock adopt` o `add-local`: no se copia una skill a
  mano en `.claude/skills/` para luego registrarla.
- **Nunca leas secretos** (`.env` y variantes, claves) por ningún medio, aunque
  un permiso no lo bloquee. Usa `.env.example` para saber qué variables existen.
- **Si falta una herramienta, instálala con `bash scripts/setup-tools --install
  <nombre>`.** Si necesita permisos de administrador, el sistema le pide la
  contraseña al humano en una ventana: avísale en el chat antes. Nunca pidas
  la contraseña en el chat ni uses `sudo` directamente.
- **Todo el código que escribes queda con formato.** Lo pone el formateador de
  cada lenguaje (`scripts/format`: oxfmt para JS/TS y web, el oficial para los
  demás), no tú a mano. Donde no hay formateador, sigue la skill
  `harness-code-format` §4. Nada de código amontonado.
- **Si no sabes cómo se hace algo en este proyecto, busca en `docs/`** antes de inventarlo.
  Si no está en docs/, sigue el patrón del módulo más similar en el código existente.
- **Toda variable de entorno nueva se documenta en el mismo cierre que la
  introduce.** Añádela a `docs/conventions.md` (tabla "Variables de
  entorno") y a `.env.example` si el proyecto usa uno — no la dejes para
  "después"; después es cuando se te olvida.

---

## 5. Arquitectura del proyecto

Ver `docs/architecture.md` para la Clean Architecture de este proyecto (capas
domain / application / infrastructure, regla de dependencia, estructura de
módulo en `Rust (Axum + SQLx) + React (Vite + TanStack) + PostgreSQL`).

---

## 6. Cómo elegir una tarea

```
0. Antes de la primera spec, en este orden (cada paso PARA hasta la
   aprobación humana):
   a. Si docs/product.md está pending o proposed: definir el producto (skill
      harness-product-design, Fase 1), o status: skipped si el humano lo decide.
   b. Si docs/stack.md está pending o proposed: la decisión de stack (skill
      harness-stack-advisor). Desde una idea, recomienda el stack; con un
      proyecto existente, lo diagnostica; para migrar a un stack elegido,
      prepara el plan de migración. Con status migrating, las features
      migracion-* se hacen en el orden de docs/stack.md §6. Al aprobarse,
      el advisor lanza harness-stack-skills (incluye skills de diseño).
   c. Si el proyecto tiene interfaz y docs/visual-direction.md está pending
      o proposed: la dirección visual (harness-product-design, Fase 2),
      antes de la primera feature con interfaz. Al aprobarse, la feature
      sistema-de-diseno va antes que las demás con interfaz.
1. Abre feature_list.json
2. Filtra por status != "done"
3. Si hay una "in_progress": continúa esa. Solo se abre otra si es
   independiente (ver §4, hasta 4 en paralelo)
4. Si no hay ninguna "in_progress":
   - Si hay una "spec_ready": esa es tu próxima feature a implementar
   - Si solo hay "pending": lanza spec_author primero, luego PARA hasta
     aprobación humana de la spec
5. Cambia su status a "in_progress" solo tras el gate humano y anota en
   progress/current.md: feature, hora de inicio, plan breve
```

---

## 7. Cierre de sesión (lifecycle)

Antes de terminar:

1. Para cerrar una feature, confirma que el reviewer aprobó la versión entregada.
2. Registra la feature aprobada como `done` en `feature_list.json` y
   confirma que `specs/<feature>/traceability.md` está completa.
3. Actualiza `STATUS.md`: la línea "Features completadas: X/Y" contra el
   conteo real de `feature_list.json`, la sección "Estado actual", y añade
   una entrada en "Última sesión" con fecha, qué se hizo y qué sigue.
4. Mueve el resumen de `progress/current.md` al final de `progress/history.md`.
5. Vacía `progress/current.md` dejando solo la plantilla base.
   Ejecuta `./init.sh --harness-only` para validar el estado de cierre.
6. No dejes archivos temporales, ni `console.log` de debug, ni TODOs sin contexto.

---

## 8. Si te bloqueas

- Relee la sección relevante de `docs/`.
- Mira el módulo o feature más similar ya completada como referencia.
- Si la herramienta no hace lo que esperas: documenta el bloqueo en
  `progress/current.md` y para la sesión.
- **Nunca inventes** un workaround si no entiendes por qué algo falla.

---

## 9. Proyecto: Tracker — Bitácora + Planificador unificados

Plataforma de monitoreo logístico de TRACKER MEXICO GPS. Une dos apps PHP que
hoy comparten una MariaDB 12.3 en Hostinger (base `u558294948_bitacora_dev`, que es la de producción pese al nombre):

- **Bitácora** (`legacy/bitacora`, repo TrackerMex/Bitacora, rama `feat/paginacion-notificaciones`): la usa el centro de monitoreo (admin y monitoristas GEO-01…GEO-06) y los clientes en modo lectura.
- **Planificador de Flotas** (`legacy/planificador`, repo AlexisSM377/planificador-flotas, rama `main`): con él el cliente captura viajes, tramos y horarios programados.

La app nueva usa **PostgreSQL**. Mientras PHP siga en producción, MariaDB es la
fuente de los datos: la app nueva lee una copia importada, y las escrituras
pasan a la app nueva en un solo corte (`docs/stack.md` §6.2).

Plan: `docs/PLAN.md` · decisión de stack y migración: `docs/stack.md` · producto: `docs/product.md` · sistema visual: `docs/visual-direction.md` (tokens) y `docs/DISENO.md` (componentes) · prompts por fase: `docs/PROMPTS.md`.

### 9.1 Regla de oro del dominio

**El cliente captura lo programado y monitoreo registra lo real.** La API debe impedirlo, no solo la UI:

- Un usuario `cliente_editor` puede escribir `viajes`, `viaje_tramos` (columnas programadas: `salida_patio`, `cita_carga`, `salida_carga`, `descarga_programada`), `unidades`, `operadores` y contactos, **solo de sus clientes** (`usuario_clientes`).
- Nunca puede escribir columnas `*_real`, `vacio_real`, `gps_*`, `operador_monitoreo` ni incidencias.
- `monitorista` y `admin` registran reales, GPS, incidencias, reaperturas y papelera.
- Todo cambio queda en la bitácora de eventos (quién, cuándo, qué regla lo propuso).

### 9.2 Stack

| Capa | Tecnología |
|---|---|
| API | Rust estable (fijado en `api/rust-toolchain.toml`), Axum 0.8, Tokio, SQLx 0.9 con PostgreSQL (consultas verificadas en compilación, `sqlx migrate`) |
| Base | PostgreSQL 18 + PostGIS 3.7 (Dokploy). MariaDB 12.3 legacy solo como origen del importador hasta `migracion-limpieza` |
| Autenticación | Clerk plan Pro (decisiones del 2026-12-14/15): `@clerk/react` en la web, doble factor obligatorio para monitoreo; Axum verifica el token de Clerk con JWKS. Clerk solo dice quién es el usuario: rol, clientes, regla de oro y RLS viven en PostgreSQL |
| Seguridad | tower-http (CORS por lista blanca, límites, compresión, trazas); sesión de Clerk: el token solo en `Authorization: Bearer`, verificado con el JWKS en caché (sin cookie propia ni CSRF); contraseñas en Clerk (los bcrypt del PHP se importan con `tracker-api clerk`); RLS por cliente con `SET LOCAL ROLE tracker_app` en cada petición con sesión |
| Web | React 19 + Vite, TanStack Router (rutas por archivo) y TanStack Query, TypeScript estricto, Tailwind 4 con los tokens de `docs/visual-direction.md`, componentes de **shadcn/ui** tematizados con esos tokens (decisión del humano del 2026-12-15; CLI fijado, `pnpm exec shadcn` desde `web/`, solo el registro oficial; skill `shadcn`), TanStack Table y Form + Zod |
| Mapa | MapLibre GL JS + tiles de OpenFreeMap (sin API key); marcadores fuera del estado de React |
| Tiempo real | Server-Sent Events desde Axum; invalidan queries de TanStack Query |
| Contrato | OpenAPI generado en Rust (utoipa) → tipos TypeScript (openapi-typescript + openapi-fetch) |
| Pruebas | `cargo test` (integración contra Postgres), Vitest + Testing Library, Playwright |
| Lint y formato | clippy + rustfmt; oxlint + oxfmt |
| Errores | Sentry (ya se usa en Bitácora) + `tracing` |
| Despliegue | Una imagen Docker (binario Rust que sirve la API y el build de `web/`) en Dokploy |

Versiones exactas y motivos: `docs/stack.md` §5.

### 9.3 Estructura

```
api/                 Rust (crate binario); capas en docs/architecture.md
  src/domain/        reglas de negocio puras (sin SQL): roles, estados, horarios, motor de reglas
  src/casos/         casos de uso, uno por archivo
  src/db/            consultas SQLx por recurso
  src/routes/        un módulo por recurso: auth, viajes, tramos, incidencias, unidades, operadores, contactos, kpis, reglas, seguimiento_publico, mensajes, bitacora, importaciones, informes
  src/clerk/         verificador del token de Clerk (JWKS) y cliente de su Backend API
  src/cli/           argumentos y salida de los comandos de operador (accesos, clerk)
  src/importador/    MariaDB → Postgres (se retira en migracion-limpieza)
  src/excel/         proceso lector del libro XLSX, aparte del servidor (paquete, proceso e hijo vigilante)
  src/pdf.rs, src/plaza.rs   PDF/CSV de los informes y la plaza común de archivos (Excel, PDF y CSV)
  tests/             integración contra Postgres de prueba, paridad con PHP, aislamiento por cliente
web/                 React + Vite
  src/routes/_monitoreo/   inicio, despacho, seguimiento, viajes.$viajeId, incidencias, bitacora, kpis, informes, importar, papelera, admin
  src/routes/_cliente/     mis-viajes, planificar, unidades, contactos, informes
  src/routes/s.$token.tsx  enlace público de seguimiento
  src/lib/ui/        componentes del sistema visual: los de shadcn/ui (código del proyecto, generado con su CLI) y los del dominio
  src/lib/api/       tipos generados y cliente
  src/lib/auth/      Clerk, cliente de /api/v2 con el token, sesión (GET /api/v2/auth/yo) y guardas
  src/routes/entrar.tsx, sin-acceso.tsx, doble-factor.tsx   inicio de sesión de Clerk y sus avisos
db/migrations/       SQL numerado para PostgreSQL; 0001_base.sql = esquema de legacy/bitacora traducido + operadores del Planificador
legacy/              los dos repos viejos, SOLO lectura (submódulos). No se editan.
docs/
```

### 9.4 Comandos

Existen a partir de `migracion-preparacion`:

```bash
docker compose -f compose.dev.yml up -d --wait db legacy-db  # Postgres (con las migraciones aplicadas) + MariaDB con el seed de legacy/bitacora/docker/db/02_seed.sql
docker compose -f compose.dev.yml down -v                    # borra las bases; hazlo si cambiaste una migración en tu rama o la imagen de legacy-db (hoy mariadb:12.3.4)
cd api && cargo run                                     # API en :8080; necesita CLERK_ISSUER en el entorno (CLERK_AUTHORIZED_PARTIES la pone .cargo/config.toml)
cd api && cargo test                                    # pruebas (necesita las bases de dev arriba)
cd api && cargo clippy -- -D warnings && cargo fmt --check
cd api && cargo sqlx prepare                            # después de cambiar consultas; commitea .sqlx/
cd api && cargo run -- openapi                         # contrato OpenAPI 3.1 sin iniciar el servidor
cd web && pnpm generar:api                              # regenera openapi.json y tipos.ts desde Rust
cd api && cargo run --release --example medir_lectura -- --dia 2026-12-11 --peticiones 200 # solo con DATABASE_URL de tracker_volumen local, docs/stack.md §6.3
cd api && cargo run -- importar completo                # MariaDB legacy → PostgreSQL (o incremental; --reporte <ruta.json>)
cd api && cargo run -- refrescar [--cada <minutos>]     # copia y sincronización durante la convivencia
cd api && cargo run -- salud                            # comprueba la API local por HTTP
bash scripts/ensayo-convivencia                         # ensayo aislado con datos sintéticos
bash scripts/convivencia-verificar <url>                # verificar un despliegue autorizado
cd api && cargo run -- accesos lista [--pendientes]     # usuarios con su rol legacy, rol efectivo y origen (los pendientes de revisión)
cd api && cargo run -- accesos asignar <usuario_id> <rol> --por <nombre> [--nota <texto>]   # decisión humana de rol (los clientes salen de usuario_clientes)
cd api && cargo run -- accesos desactivar <usuario_id> --por <nombre> [--nota <texto>]   # estado de una cuenta admin (o reactivar); las demás se cambian en Administración
cd api && cargo run -- clerk importar --usuario <id> [--simular]   # un usuario a Clerk con su bcrypt (necesita CLERK_SECRET_KEY en el entorno)
cd api && cargo run -- clerk sincronizar [--simular]   # altas, bajas, correos y contraseñas de usuarios → Clerk, hasta el corte
cd api && cargo run -- clerk invitar --usuario <id> --control <id> --por <nombre>   # tras el corte; también vincular (--clerk <user_…>), reconciliar y correo (--correo <nuevo>): docs/despliegue.md
bash scripts/clerk-prueba-real                          # prueba #[ignore] contra la instancia de desarrollo de Clerk (--help)
bash scripts/estructura-produccion <volcado.sql>        # regenera db/dev/produccion/estructura.sql (solo CREATE/ALTER TABLE); el volcado de producción nunca entra al repo
bash scripts/volumen-sintetico --crear                  # volumen sintético en la base bitacora_volumen de legacy-db (--help: parámetros)
docker compose -f compose.dev.yml -f compose.linea-base.yml up -d --wait bitacora planificador   # PHP legacy sobre el volumen (127.0.0.1:8081 y :8082)
bash scripts/linea-base-php                             # línea base del PHP: p50/p95 y memoria en reposo (subcomandos medir e importador: --help)
bash scripts/grabar-fixtures [--verificar]             # fotografías del PHP contra compose.fixtures.yml (--verificar: regraba aparte y compara)
cd api && cargo test --test legacy_grabacion -- --ignored   # pruebas que graban contra compose.fixtures.yml (necesitan Docker)
docker compose -f compose.dev.yml -f compose.linea-base.yml rm -sf bitacora planificador          # apaga el PHP sin tocar las bases
cd web && pnpm dev                                      # web en :5173 con proxy a :8080 y muestra de componentes en /muestra.html
cd web && pnpm typecheck && pnpm lint && pnpm test      # tsc + oxlint + vitest
cd web && pnpm test:e2e                                 # Playwright contra dev
./init.sh                                               # todo lo anterior según init.config.sh
```

### 9.5 Convenciones

Detalle en `docs/conventions.md`. Lo esencial:

- Código e identificadores en español cuando son del dominio (`viaje`, `tramo`, `cita_carga`); infraestructura en inglés está bien.
- Toda consulta lleva el filtro de cliente para roles de cliente, y RLS lo refuerza. Si una ruta no lo tiene, es un bug de seguridad: escribe la prueba que lo demuestre.
- Nada de `unwrap()` en rutas. Errores con un tipo `AppError` que mapea a JSON `{ error: { code, message } }`.
- Fechas: `timestamptz` en base y `America/Mexico_City` hacia el usuario. El importador convierte los `DATETIME` legacy (guardados con `-06:00` fijo).
- El color comunica estado, nunca adorna (ver `docs/visual-direction.md`). Estados siempre con texto además de color.
- Los textos de la interfaz van en español de México.
- Antes de portar un endpoint, lee su versión PHP en `legacy/` y escribe primero la prueba de paridad.

### 9.6 Cómo trabajar aquí

- El trabajo de código sigue el ciclo SDD de §3: una feature de `feature_list.json` a la vez, con spec aprobada por un humano. La aprobación de la spec es la aprobación del plan.
- Para cambios fuera de una feature (docs, harness, configuración) que toquen más de un archivo, usa plan mode y espera aprobación.
- Una feature por rama (`feat/<feature>`) y por PR. Al cerrar la última feature de una fase, márcala en `docs/PLAN.md`.
- Para pantallas, mira la captura en `docs/referencia/capturas/` (la tabla de `docs/referencia/README.md` dice cuál toca a cada feature) y el prototipo en `docs/referencia/prototipo/` (HTML y JavaScript sin framework con datos simulados: referencia visual, no código a copiar). Si el prototipo y `docs/visual-direction.md` no coinciden, manda `docs/visual-direction.md`.
- Si encuentras una decisión que no está aquí, pregunta y luego agrégala a esta sección (o al documento de `docs/` que corresponda).
