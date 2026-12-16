# explore: pantalla-inicio

Fecha: 2026-12-16

## 1. Dependencias de las features 5 y 6 (estado actual)

### De la feature 5 (`migracion-lectura-viajes`, worktree `.claude/worktrees/agent-a4af3c2366888aa7a`)

- **Ya existe en su rama:** rutas de API en `api/src/routes/{viajes,kpis,auth,openapi,parametros,respuestas,mod}.rs` y sus casos de uso en `api/src/casos/{viajes,kpis,auth}/`.
- **Falta todavía en su rama:** la carpeta `web/src/lib/api/` (`openapi.json`, `tipos.ts`, `cliente.ts` de R26–R28) aún no está creada en ese worktree. La feature 7 necesita que la 5 cierre y fusione `web/src/lib/api/` a `main`.

### De la feature 6 (`sistema-de-diseno`, worktree `.claude/worktrees/agent-aed3332a928241dbd`)

- **Ya existe en su rama:**
  - `web/components.json` (`style: "base-maia"`, `iconLibrary: "lucide"`, `rsc: false`, alias `ui: "@/lib/ui/shadcn"`, `utils: "@/lib/utils"`).
  - `web/package.json` con `@base-ui/react` `1.9.0`, `@fontsource-variable/inter` `5.3.2`, `class-variance-authority` `0.7.1`, `clsx` `2.1.1`, `lucide-react` `1.92.0`, `tailwind-merge` `3.7.3`, `shadcn` `4.24.1`, `@testing-library/user-event` `14.6.15`.
  - `web/src/styles/tokens.css`, `tokens.test.ts`, `valores-sueltos.ts` y `valores-sueltos.test.ts`.
  - `web/src/lib/ui/Boton.tsx` (`variante`: `"principal" | "negro" | "borde" | "texto" | "enlace" | "destructivo"`, `cargando`, `icono`, `etiqueta` obligatoria sin `children`), `EnlaceBoton.tsx` (`createLink` de TanStack Router con las mismas variantes), `Logo.tsx`, `limites-shadcn.test.ts`, `foco.test.ts`, y `shadcn/{button,spinner,field,input,input-group,label,native-select}.tsx` (`Campo.test.tsx` presente).
- **Falta todavía en su rama (en implementación):** `ChipEstado.tsx`, `Tarjeta.tsx`, `Aviso.tsx`, `Avatar.tsx`, `EncabezadoPagina.tsx`, `MarcoApp.tsx` (y `shadcn/{badge,card,alert,avatar,dropdown-menu,tooltip,separator}.tsx`).
- **Ya existe en `main`:** `web/src/lib/dominio/fechas.ts` (`ZONA_HORARIA = "America/Mexico_City"`, `formatearFechaHora`), al que la 7 agregará `hoyEnCdmx()`, «hace <n> min» y formatos `HH:MM`, y la ruta de paso `web/src/routes/_monitoreo/inicio.tsx`.

## 2. Playwright y axe

- **Paquetes, versiones y licencias (consultadas con `pnpm view`):**
  - `@playwright/test`: `1.66.0` (licencia `Apache-2.0`; coincide con `docs/stack.md` §5) — incluye `playwright` `1.66.0` (`Apache-2.0`).
  - `@axe-core/playwright`: `4.14.1` (licencia `MPL-2.0`). Al instalarlo como `devDependency` en `web/`, registrar su versión exacta y licencia en `docs/stack.md` §5.
- **Caché local de navegadores:** `~/.cache/ms-playwright/` ya contiene `chromium-1255`, `chromium_headless_shell-1255` y `ffmpeg-1013` (del 2026-12-07). Si `@playwright/test` `1.66.0` requiere otra revisión de Chromium, habrá que ejecutar `pnpm --dir web exec playwright install chromium`.
- **Encaje con `web/package.json` y el CI:**
  - En `web/package.json`, el script `"test:e2e"` es hoy un placeholder (`node -e "console.log('Sin pruebas e2e...')"`). La 7 lo reemplaza por `"playwright test"` con `web/playwright.config.ts`.
  - En `init.config.sh`, `TEST_CMD` ejecuta `cargo test` y `pnpm --dir web test` (Vitest), **no** `test:e2e`. Por lo tanto, `.github/workflows/harness.yml` (que llama a `./init.sh`) no correrá Playwright automáticamente salvo que se añada un paso específico en el workflow con `playwright install chromium`.

## 3. Componentes de shadcn que agrega la 7 (`base-maia`)

Verificado contra el registro oficial (`https://ui.shadcn.com/r/styles/base-maia/<nombre>.json`) según `web/components.json` del worktree de la 6:

- `skeleton` → disponible (HTTP `200`)
- `empty` → disponible (HTTP `200`)
- `dialog` → disponible (HTTP `200`)

Se instalan desde `web/` con `pnpm exec shadcn add skeleton empty dialog` (nunca `npx` ni `@latest`, conforme a `.claude/skills/shadcn/SKILL.md`), se adaptan a los tokens de `tokens.css` y se envuelven en `web/src/lib/ui/{Esqueleto,Vacio,Dialogo}.tsx`.

## 4. Riesgos y dudas para el implementer (con propuesta)

- **Arranque dependiente de 5 y 6:** la 7 no puede compilar contra `web/src/lib/api/` ni importar `ChipEstado`/`Tarjeta`/`MarcoApp`/`EncabezadoPagina` hasta que 5 y 6 se integren en `main`. **Propuesta:** esperar el merge de 5 y 6 antes de iniciar la rama de la 7.
- **Pruebas estrictas de tokens y valores sueltos (`tokens.test.ts`, `valores-sueltos.test.ts`):** la 6 escanea incluso `web/src/lib/ui/shadcn/` y prohíbe clases por defecto de Tailwind (`rounded-md`, `text-sm`, `animate-pulse`, opacidades como `bg-black/50`). **Propuesta:** tras `pnpm exec shadcn add skeleton empty dialog`, limpiar inmediatamente las clases generadas en `lib/ui/shadcn/` usando solo tokens de `tracker`, y agregar el token de velo del diálogo primero en `docs/visual-direction.md` §3 antes de declararlo en `tokens.css`.
- **Dependencia de backend/Clerk en Playwright (`web/e2e/`):** correr E2E contra Docker + Clerk real ralentiza y acopla la prueba de estructura. **Propuesta:** configurar `web/playwright.config.ts` con `webServer` sobre Vite usando el entorno de Clerk falso (`web/src/lib/auth/prueba/`) e interceptación de `/api/v2` (`page.route`), dejando las capturas de 1440 × 900 y 390 × 844 px como artefacto para el reviewer (C11).
