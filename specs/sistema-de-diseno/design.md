---
feature: "sistema-de-diseno"
status: draft # draft | approved
tags: [harness, spec]
---

# Diseño — [[sistema-de-diseno]]

> **Revisado el 2026-12-15: prototipo nuevo y shadcn/ui (decisiones del humano en el chat).**
>
> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Fuentes: [[../../docs/visual-direction|visual-direction]] (tokens, alias de shadcn, §4 a §9),
> [[../../docs/DISENO|DISENO]] (componentes), las capturas de `docs/referencia/capturas/`
> (`01-inicio.webp`, `16-movil-inicio.webp` y `18-movil-cliente.webp` para el marco), el
> prototipo de `docs/referencia/prototipo/` (referencia visual, no código), el análisis
> `progress/explorer_prototipo-nuevo.md`, la documentación de shadcn/ui y las skills
> `frontend-design`, `web-design-guidelines`, `vercel-react-best-practices`, `react-router` y `vitest`.

## Lo que hay hoy (medido el 2026-12-15)

- **`web/src/styles/tokens.css`** tiene un solo token: `--text-titulo-pagina` (40 px, tracking −0.02em). `styles.css` importa Tailwind y luego `tokens.css`. No hay reinicio de la paleta por defecto ni alias de importación (`@/`): las importaciones son relativas.
- **Las pantallas de `migracion-auth-roles`** usan clases sueltas: `rounded-full border px-4 min-h-11`, `underline` y el borde por defecto, que con Tailwind 4 es `currentColor`. Sus comentarios ya dicen que esta feature las reviste. Son estas:
  - `pantallas.tsx` (`CargandoSesion`, `FallaDeClerk` y `FallaDeSesion`);
  - `marco.tsx` (`MarcoDeUsuario`: un `header` con el nombre, «Mi cuenta» y «Cerrar sesión»);
  - `guardas.tsx` (`AvisoDeGrupo`, que se dibuja como `errorComponent`, fuera del layout);
  - las rutas `entrar`, `sin-acceso`, `doble-factor`, `inicio` y `mis-viajes`.
- **`COLOR_ACENTO = "#5B41F2"`** está repetido en `web/src/lib/auth/aplicacion.tsx`. Ninguna prueba lo importa. `entrar.test.tsx` comprueba el valor literal `#5B41F2` con `toMatchObject`, que sigue pasando si el valor sale del token.
- **Bundle principal:** `web/dist/assets/index-DMK6_DQy.js` pesa 505 328 bytes minificado (148 004 con gzip). Pasa de los 500 kB del criterio, así que la carga aparte de Clerk es obligatoria (R30–R32), no condicional.
  - En ese chunk están `ClerkProvider`, los hooks de `@clerk/react` y `@clerk/shared`, y `esMX` de `@clerk/localizations` (85 kB sin minificar).
  - La interfaz de Clerk (clerk-js) no va en el bundle: `@clerk/react` la descarga del Frontend API de Clerk al montar.
  - shadcn/ui y Base UI suman al bundle principal (el marco se ve en cada pantalla): la carga aparte de Clerk deja el margen.
- **Las pruebas de `migracion-auth-roles`** reemplazan `@clerk/react` con `vi.mock` y montan la app con `prueba/entorno.tsx`.
  - Varias comprueban de forma síncrona justo después de montar. Por ejemplo, «si el script de Clerk falla avisa sin esperar» y la de los 10 s con temporizadores falsos. Por eso la carga aparte debe poder renderizar de forma síncrona cuando el módulo ya está en memoria (ver «Carga aparte de Clerk»).
  - `cerrar-sesion.test.tsx` busca el nombre del usuario como texto visible y «Mi cuenta» y «Cerrar sesión» como `button`. Con el menú de la cuenta (decisión del humano) el nombre y los dos controles solo están en el menú abierto, y son `menuitem`: es el único cambio a esas pruebas (R34).
  - `sin-acceso.test.tsx` exige que la pantalla no tenga enlaces: el logo de `PantallaDePaso` es una imagen, no un enlace.
  - `cargando.test.tsx` exige que el espacio reservado no tenga títulos, enlaces ni botones: va sin logo.
- **`variables.test.ts` (R35 de migracion-auth-roles)** ya construye la web con `vite build` dentro de Vitest. Es el precedente de la prueba de la salida del build de esta feature.

## Decisiones técnicas

### shadcn/ui: base, estilo y dónde vive

- **Primitivas: Base UI** (`base: "base"`, paquete `@base-ui/react`). Se elige frente a Radix por estos motivos:
  - es la base por defecto del CLI (`init --defaults` usa `base-nova`) y la de la documentación actual de shadcn, que además publica una guía de migración de Radix a Base UI: el proyecto empieza donde va shadcn, sin migrar después;
  - un solo paquete con importaciones por componente (`@base-ui/react/menu`), en vez de un paquete por primitiva;
  - trae su propio toast: no hace falta `sonner` cuando llegue el primero (`motor-reglas`);
  - trae un proveedor para el `nonce` de la CSP, que usará `migracion-convivencia-lectura`;
  - compone con `render` (y `nativeButton={false}` cuando no es un `button`), que encaja con los enlaces de TanStack Router;
  - sigue los patrones de WAI-ARIA (menú, tooltip, foco que vuelve al disparador) y funciona con React 19;
  - tiene todo lo que pide esta feature (`button`, `field`, `input`, `native-select`, `input-group`, `badge`, `card`, `alert`, `avatar`, `dropdown-menu`, `tooltip`, `separator`, `spinner`) y lo que piden las siguientes (`dialog`, `toast`, `tabs`, `toggle-group`, `switch`, `checkbox`, `table`, `skeleton`, `empty`).

  Riesgos que se aceptan: menos ejemplos de la comunidad que Radix; su `Select` pide `items` (aquí se usa `native-select`, mejor en celular); los menús y tooltips usan posicionamiento flotante, que hay que comprobar en happy-dom (ver «Riesgos»).
- **Estilo: `maia`** (controles de 40 px o más, radios de 12 px o más, espacio generoso): es el más cercano al prototipo y a visual-direction. Igual se adapta todo a los tokens (alturas de 44 px, radios de tracker), así que el estilo solo es el punto de partida. `luma` se descarta porque se apoya en sombras.
- **Cómo se agrega un componente:** `pnpm exec shadcn add <componente>` desde `web/`, con el CLI `shadcn` fijado como dependencia de desarrollo con versión exacta. Nunca `npx`, nunca `@latest`, nunca un registro que no sea el oficial, nunca `shadcn mcp init`, nunca `--overwrite` sin revisar el diff. Para actualizar, primero `--diff` (reglas de `docs/stack.md` §5, que escribió el leader).
- **`web/components.json`:**

  | Campo | Valor | Motivo |
  |---|---|---|
  | `base` / `style` | Base UI, `maia` (como lo escriba la versión fijada del CLI: `base` y `style`, o `style: "base-maia"`) | arriba |
  | `rsc` | `false` | Vite, sin componentes de servidor |
  | `tsx` | `true` | |
  | `tailwind.css` | `src/styles.css` | el CLI escribe ahí sus variables; el implementer las pasa a `tokens.css` como alias (abajo) |
  | `tailwind.cssVariables` | `true` | el tema se hace con variables |
  | `iconLibrary` | `lucide` | visual-direction §3 |
  | `aliases.components` | `@/lib/ui` | |
  | `aliases.ui` | `@/lib/ui/shadcn` | separa lo que copia el CLI de los componentes de tracker |
  | `aliases.utils` | `@/lib/utils` | `cn()` |
  | `aliases.lib` / `aliases.hooks` | `@/lib` / `@/lib/hooks` | |
  | `registries` | sin declarar | solo el registro oficial (R37) |

- **Alias `@/`:** el CLI escribe las importaciones con el alias de `components.json`. Se agrega `@/*` → `./src/*` en `paths` de `web/tsconfig.json` (sin `baseUrl`) y en `resolve.alias` de `web/vite.config.ts` (Vitest lo hereda). El código de tracker puede seguir con importaciones relativas; no se reescriben las que ya existen.
- **Nombres y lugar de los archivos** (pedido del leader: `docs/conventions.md` l. 64 dice `web/src/lib/ui/<NombreEnPascal>.tsx`, y el CLI genera `button.tsx` y exporta `Button`):
  - **los que genera el CLI** viven en `web/src/lib/ui/shadcn/` y **conservan el nombre y las exportaciones del CLI** (`button.tsx`, `dropdown-menu.tsx`; `Button`, `DropdownMenu`, `buttonVariants`). Así `pnpm exec shadcn add` y `--diff` siguen encontrando cada archivo y se pueden comparar con la versión nueva;
  - **los de tracker** siguen la convención: `web/src/lib/ui/<NombreEnPascal>.tsx`, con propiedades en español, y son lo único que importan las pantallas;
  - solo `lib/ui` importa de `lib/ui/shadcn/` (R37). Sin archivo índice (barril): cada componente se importa por su ruta;
  - el leader actualiza `docs/conventions.md` con esta regla (entregable de [[requirements]]).
- **Qué se adapta en cada archivo generado** (es código del proyecto: pasa oxfmt, oxlint, typecheck, las pruebas y R4):
  - las clases semánticas de shadcn (`bg-primary`, `text-muted-foreground`…) pueden quedarse, porque apuntan a los alias; los estados del dominio usan tokens de tracker;
  - radios, tamaños de texto, pesos y sombras pasan a los de tracker (`rounded-lg` → `rounded-campo`, `text-sm` → `text-cuerpo-chico`, `shadow-md` → `shadow-flotante`), porque las escalas por defecto están reiniciadas y no generan CSS;
  - alturas: ninguna variante de tamaño mide menos de 44 px (`h-8`, `h-9`, `h-10` → `min-h-11`; `size-8`, `size-9` → `size-11`); se quitan las variantes chicas (`xs`, `sm`, `icon-sm`) si no se pueden llevar a 44 px;
  - el foco: `outline-none` + `ring-*` de shadcn se reemplazan por `focus-visible:foco`. Dentro de un menú, el elemento resaltado lleva `bg-control` y el contorno hacia dentro;
  - se quitan las opacidades sobre colores (`bg-primary/90`, `ring-ring/50`), las variantes `dark:`, las animaciones de `tw-animate-css` (`animate-in`, `fade-in-0`, `zoom-in-95`, `slide-in-from-*`) y los `shadow-xs` de los campos;
  - las transiciones de menús y tooltips usan los atributos de Base UI (`data-[starting-style]:opacity-0`, `data-[ending-style]:opacity-0`) con `transition-opacity motion-reduce:transition-none`;
  - lo que el implementer cambia queda anotado en un comentario corto al principio de cada archivo («Adaptado a tracker: alturas 44 px, foco, radios»), para revisarlo al hacer `--diff`.
- **Lo que no se instala:** `sonner` (Base UI trae `toast`), `tw-animate-css` (las animaciones de entrada con zoom y desplazamiento no van con visual-direction §3 «Movimiento»), el `Sidebar` de shadcn (abajo), `chart`, `form` (react-hook-form). Si `shadcn init` agrega alguna de estas importaciones, un bloque `.dark` o variables que no están en la tabla de alias, el implementer las quita y lo anota.

### Tokens (R1–R3)

- **Un solo archivo de valores:** `web/src/styles/tokens.css`.
  - Tiene el `@theme` con los reinicios y los tokens, el `@theme inline` con los alias de shadcn, las reasignaciones de celular (`@media (width < 48rem)`) y las utilidades (`@utility foco`, `@utility relleno-barra-inferior`).
  - `styles.css` importa Tailwind y luego `tokens.css`. En su capa `base` solo usa `var(--…)`:
    - `html` con `color-scheme: light`;
    - `body` con `fondo`, `texto` y `text-cuerpo`;
    - `b, strong` con `--font-weight-semibold`. El preflight les pone `bolder`, que con Inter variable daría 700;
    - `.lucide` con `stroke-width: 1.75`. La propiedad de CSS gana al atributo `stroke-width="2"` que pone `lucide-react`, así que no hay que pasarlo en cada ícono.
- **Reinicios de Tailwind:** `--color-*`, `--font-*`, `--font-weight-*`, `--text-*`, `--radius-*`, `--shadow-*`, `--inset-shadow-*`, `--drop-shadow-*` y `--text-shadow-*`. Se conservan los breakpoints (`md` 48rem, `lg` 64rem, `xl` 80rem, los de visual-direction §4), `--spacing`, `--ease-*`, `--animate-*` (solo `spin`), `--tracking-*` y `--container-*`. `--font-*: initial` puede borrar también `--font-weight-*`; se declaran los dos reinicios y luego los tres pesos.
- **Color:** los 26 tokens de la tabla de visual-direction §3, tal cual. Cambios contra la versión anterior de esta spec:
  - sin `fondo-app`: la página es `fondo` (blanco), sin marco;
  - `marco` y `chip` pasan a `fondo` (eran `#FFFFFF` los dos);
  - sin `riesgo-punto`, `ok-punto` ni `retraso-punto`: los dos primeros no pasan 3:1 sobre blanco (2.35 y 2.62:1, también con un ícono blanco encima) y el de retraso (4.83:1) se quita con ellos para que todos los estados sigan una sola regla; los marcadores y leyendas usan el tono oscuro;
  - `blanco` ya está en la tabla.
- **Alias de shadcn (`@theme inline`):** los de la tabla «Alias de shadcn/ui» de visual-direction §3, cada uno `var(--color-<token>)`. `inline` hace que Tailwind escriba en la clase el valor del token y no la variable intermedia. `--radius: var(--radius-campo)` va fuera del `@theme` (en `:root`), porque shadcn lo lee directo en algunos componentes.
- **Política de clases (R37):**
  - **fuera de `lib/ui/shadcn/` solo nombres de tracker** (`bg-acento`, `text-texto-tenue`, `border-borde-control`). Así una pantalla no mezcla `bg-primary` con `bg-acento`, que son lo mismo;
  - **dentro de `lib/ui/shadcn/`** pueden quedarse los nombres semánticos que escribe el CLI, para que `--diff` muestre poco ruido; los estados del dominio son tokens de tracker;
  - **ningún valor repetido:** los alias no tienen valor propio (R1), así que cambiar un token cambia también el componente de shadcn;
  - `accent` de shadcn no es el `acento` de tracker: es el gris del hover y del elemento resaltado (visual-direction lo advierte en la tabla de alias).
- **Tipografía (R2):** la tabla de visual-direction §3, con el valor «desde 768 px» en `@theme` y el de celular reasignando la misma variable en `@media (width < 48rem)`. Así `text-titulo-pagina` mide 40 px en escritorio y 30 px en celular sin `clamp` ni clases por breakpoint.
  - Tamaños en rem. `html` queda en 16 px.
  - Interlineado, tracking y peso como `--text-<rol>--line-height`, `--text-<rol>--letter-spacing` y `--text-<rol>--font-weight`.
  - MAYÚSCULAS de la etiqueta con `uppercase` al usarla, no en el token: el chip reutiliza el tamaño con `normal-case tracking-normal`.
  - Cambia contra la versión anterior: el cuerpo sube de 14 a 16 px y el texto chico de 13 a 14 px (el prototipo usa 15–17 y 13–14), los títulos grandes van en 500 con tracking negativo (el prototipo usa 480–510 y −0.035 a −0.055em), la etiqueta baja a 500 y sube a 12 px en escritorio.
  - **Familia:** `--font-sans` con la familia del paquete de Inter («Inter Variable»), seguida de `ui-sans-serif, system-ui, sans-serif`.
- **Espaciado (R3):**
  - `--spacing: 0.25rem`: las clases 1, 2, 3, 4, 5, 6 y 8 son la escala de visual-direction.
  - Espaciados con nombre para el marco, que no están en la escala porque son medidas de layout: `--spacing-riel: 5rem` (80 px) y `--spacing-barra-inferior: 4rem` (64 px). Dan `w-riel`, `md:pl-riel` y `h-barra-inferior`. R4 los permite en `p-`/`m-` porque `tokens.css` los define.
  - `@utility relleno-barra-inferior`: `padding-bottom: calc(var(--spacing-barra-inferior) + env(safe-area-inset-bottom))`, para el `main` en celular; la barra suma `env(safe-area-inset-bottom)` a su propio alto con otra utilidad (`@utility barra-segura`).
  - Los tamaños de caja (`w-`, `h-`, `min-h-`, `size-`) usan cualquier múltiplo: 44 px es `11`, el indicador de 3 px es `0.75`. R4 no los restringe.
- **Radios (R3):** `tarjeta` 24px, `modal` 24px, `chip` 14px, `campo` 12px, `icono` 12px y `pildora` 999px. Sin `marco`.
- **Sombras (R3):** `flotante`, `modal` y `toast`, con los valores de visual-direction §3. En esta feature solo usan sombra el menú de la cuenta, el menú «Más» y el tooltip (`flotante`).
- **Ancho de página:** `--container-pagina: 110rem` da `max-w-pagina`, para no escribir `max-w-[1770px]` como el prototipo.
- **Movimiento (R3, R28):** `--default-transition-duration: 150ms` y `--default-transition-timing-function` con la curva `ease-out` de Tailwind; `duration-200` permitido.
- **Foco (R3, R8):** utilidad `foco`: `outline` sólido de 2 px en `var(--color-acento)` con `outline-offset` de 2 px; con `focus-visible:foco`, nunca con `:focus`. En los elementos de un menú, `outline-offset: -2px` (variante `foco-dentro`, otra utilidad), porque el menú recorta lo que sale de él.
- **Regla de superficies:** el texto y los controles van sobre `fondo`, `tarjeta`, `tarjeta-acento`, `control`, `acento-suave` o un `*-bg` (visual-direction §3). Sin `fondo-app`, la regla de la versión anterior («nada sobre `fondo-app`») ya no hace falta.

### Prueba de valores sueltos (R4)

- **Una prueba de Vitest,** `web/src/styles/valores-sueltos.test.ts`, con la función pura en `web/src/styles/valores-sueltos.ts`. Corre con `pnpm test`, así que la corren `./init.sh` y el CI.
- **Qué busca**, línea por línea:
  - literales de color: `#` con 3, 4, 6 u 8 hexadecimales, y `rgb(a)`, `hsl(a)`, `hwb`, `lab`, `lch`, `oklab`, `oklch` y `color-mix`;
  - valores arbitrarios (`<utilidad>-[…]`) y propiedades arbitrarias (`[propiedad:valor]`). Las variantes arbitrarias sí se permiten (`[&>svg]:`, `aria-[…]:`, `data-[…]:`, `data-[starting-style]:`), porque no ponen valores;
  - nombres de la paleta de Tailwind (`slate` … `rose`, `white`, `black`) detrás de una utilidad de color;
  - las escalas reiniciadas: radios (`rounded`, `rounded-full`, `rounded-(xs|sm|md|lg|xl|2xl|3xl|4xl)`, también por lado), tamaños de texto (`text-(xs|sm|base|lg|xl|2xl…9xl)`), pesos (`font-(thin|extralight|light|bold|extrabold|black)`), familias (`font-(serif|mono)`) y sombras (`shadow`, `shadow-(2xs|xs|sm|md|lg|xl|2xl)`, `inset-shadow-*`, `drop-shadow-*`);
  - opacidad sobre un color: `<utilidad de color>-<nombre>/<n>`;
  - la variante `dark:`;
  - espaciado fuera de la escala en `p`, `px`, `py`, `pt`, `pr`, `pb`, `pl`, `ps`, `pe`, `m`, `mx`, `my`, `mt`, `mr`, `mb`, `ml`, `ms`, `me`, `gap`, `gap-x`, `gap-y`, `space-x` y `space-y`, también con `-` delante: solo 0, 1, 2, 3, 4, 5, 6 y 8, `auto` en márgenes y los espaciados con nombre de `tokens.css`;
  - `var(--color-…)`, `var(--font-…)`, `var(--text-…)`, `var(--radius-…)` y `var(--shadow-…)` con un nombre que `tokens.css` no define (los alias de shadcn cuentan como definidos);
  - `style` en línea con `color`, `background`, `border`, `borderRadius`, `fontFamily`, `fontSize`, `fontWeight` o `boxShadow`. Un `width` o un `transform` calculados sí se permiten;
  - `C2F649` en cualquier archivo de `web/src`, `web/public` o los `.html` de `web/`, salvo `web/public/marca/tracker.svg`. Esta parte recorre también `web/public` (`.svg`, `.css`, `.html`, `.json`).
- **Alcance:** `web/src` completo, **incluido `lib/ui/shadcn/`**, y los `.html` de `web/`. El logo vive en `web/public/marca/` y no lo recorre la búsqueda de literales (sus colores son parte de la marca), solo la del lima.
- **Exclusiones:** `styles/tokens.css`; las pruebas (`entrar.test.tsx` comprueba `#5B41F2` a propósito); `lib/auth/prueba/`; `routeTree.gen.ts`.
- **La prueba se prueba a sí misma** con una tabla de ejemplos prohibidos (`bg-[#fff]`, `rounded-lg`, `text-sm`, `bg-primary/90`, `dark:bg-tarjeta`, `p-7`, `shadow-md`, `var(--color-marco)`, un `C2F649` en un `.tsx`) y permitidos parecidos (`text-acento`, `rounded-pildora`, `gap-5`, `min-h-11`, `w-0.75`, `md:pl-riel`, `[&>svg]:size-5`, `data-[starting-style]:opacity-0`, `bg-tarjeta-acento`, `text-left`).
- **Límite conocido:** una clase de token mal escrita (`bg-acnto`) no genera CSS y esta prueba no la ve. La descubren la muestra y la revisión.

### Límites de shadcn (R37) y `cn()` (R38)

- **`web/src/lib/ui/limites-shadcn.test.ts`:**
  - lee `web/components.json` y comprueba base, `iconLibrary`, `rsc`, los alias `ui` y `utils` y que no haya `registries`;
  - recorre `web/src` fuera de `lib/ui/shadcn/` (sin las pruebas) y falla si encuentra una utilidad de color seguida de un nombre semántico de shadcn: `(bg|text|border|outline|ring|fill|stroke|divide|placeholder|caret|decoration|from|via|to|shadow)-(primary|secondary|muted|accent|destructive|background|foreground|card|popover|border|input|ring)(-foreground)?`. `text-left` o `bg-tarjeta` no coinciden porque la lista es cerrada;
  - falla si un archivo fuera de `web/src/lib/ui/` importa `@/lib/ui/shadcn/…` o una ruta relativa que llegue a `lib/ui/shadcn/`.
- **`cn()`** en `web/src/lib/utils.ts` (lo pide el alias `utils` del CLI):
  - `twMerge` no conoce los nombres de tracker: sin configurar, toma `text-cuerpo` (tamaño) y `text-texto-tenue` (color) como dos colores y borra uno (la documentación de shadcn lo advierte para escalas de texto propias);
  - se crea con `extendTailwindMerge` y una configuración que declara los tamaños de texto (`font-size`), los colores (`theme.color`), los radios (`theme.radius`) y las sombras (`theme.shadow`) de tracker, más los alias de shadcn como colores;
  - la lista vive en `web/src/lib/ui/nombres-de-tokens.ts`, escrita a mano (la app no puede leer `tokens.css` en tiempo de ejecución sin cargarlo en el bundle principal), y la prueba de R38 la compara con los nombres que define `tokens.css`, así que no puede quedar vieja.

### Inter (R5, R6)

- **Paquete `@fontsource-variable/inter`,** con versión exacta y el hash en `pnpm-lock.yaml`. La fuente tiene licencia OFL-1.1 y el CSS del paquete, MIT.
  - Se importa una vez desde `web/src/main.tsx`, y desde el `main` de la muestra, con el CSS del eje de peso (`wght`).
  - Vite copia los `.woff2` a `dist/assets/` con hash y reescribe las URL al mismo origen.
  - El CSS del paquete trae `font-display: swap` y `unicode-range` por subconjunto.
- **Licencia en la salida (R6):** `web/public/licencias/inter-OFL.txt`, copia del archivo de licencia del paquete instalado; la prueba de la salida comprueba que es idéntico.
- **Desde el propio binario:** la fuente queda dentro de `web/dist`, que servirá el binario de Axum desde `migracion-convivencia-lectura` (`font-src 'self'`).

### Íconos: Lucide

- **`lucide-react`** (licencia ISC), versión exacta. Trazo 1.75 por CSS (ver «Tokens»).
- **Importación nombrada** desde `lucide-react` (`import { Search } from "lucide-react"`), que es lo que escribe el CLI de shadcn. Cambia la regla de la versión anterior (un ícono por módulo): con el CLI generando importaciones nombradas, mezclar las dos formas confunde, y Rolldown reduce el barril en el build. Si `pnpm dev` o Vitest se vuelven lentos por el barril, se mide y se vuelve a la spec.
- **Los íconos de esta feature:** `LoaderCircle` (lo trae el `spinner`), `Search`, `CircleAlert`, `Info`, `CircleCheck`, `ChevronLeft`, `UserRound`, `LogOut`, `Ellipsis`, los de los destinos (`LayoutGrid`) y los de la tabla de estados de visual-direction §6 para la muestra (`Check`, `TriangleAlert`, `Clock3`, `WifiOff`, `Warehouse`, `CalendarDays`, `CircleCheck`, `Ban`). Los nombres se confirman con la versión instalada; si uno cambió de nombre, se usa el equivalente y se anota en visual-direction.

### Componentes (R7–R25, R39–R43)

Un archivo por componente de tracker en `web/src/lib/ui/<NombreEnPascal>.tsx`, con su prueba al lado. Propiedades en español. Cada componente exporta su mapa de variantes o tonos a clases (`VARIANTES_BOTON`, `TONOS_CHIP`, `TONOS_TARJETA`, `TONOS_AVISO`), del que sale la prueba de contraste. Los ids salen de `useId`.

| Componente de tracker | Base de shadcn (`lib/ui/shadcn/`) | Requisitos |
|---|---|---|
| `Boton` | `button` (`Button`, `buttonVariants`), `spinner` | R7–R11, R28 |
| `EnlaceBoton` | `buttonVariants` sobre un enlace de TanStack Router | R12 |
| `Campo` | `field` (`Field`, `FieldLabel`, `FieldDescription`, `FieldError`), `input`, `native-select`, `input-group` | R13–R18 |
| `ChipEstado` | `badge` | R19, R20 |
| `Tarjeta` | `card` | R21 |
| `EncabezadoPagina` | — (usa `EnlaceBoton`) | R22 |
| `Aviso` | `alert` | R23 |
| `Avatar` | `avatar` (`Avatar`, `AvatarFallback`) | R42 |
| `Logo` | — | R43 |
| `MarcoApp` | `tooltip`, `dropdown-menu`, `separator`, `badge` (contador) | R24, R39–R41 |
| `MenuCuenta` (interno de `MarcoApp`) | `dropdown-menu`, `avatar` | R41 |
| `PantallaDePaso` | — | R24 |

- **`Boton` (R7–R11, R28):**
  - Propiedades: `variante` (`principal`, `negro`, `borde`, `texto`, `enlace` o `destructivo`; principal por defecto), `cargando`, `disabled`, `icono` y `etiqueta`, más los atributos nativos de `button`.
  - Tipo: o lleva texto (`children`), o lleva `icono` y entonces `etiqueta` es obligatoria (unión de tipos).
  - Las variantes de `buttonVariants` se reescriben: `default` → principal, `outline` → borde, `ghost` → texto, `link` → enlace, `destructive` → destructivo, y se agrega `negro`; se quita `secondary`. Tamaños: `default` (`min-h-11 px-5`) e `icon` (`size-11`).
  - Forma: `rounded-pildora`, `text-cuerpo-chico font-semibold`, `inline-flex items-center justify-center gap-2`, `touch-manipulation`, `transition-colors motion-reduce:transition-none`, `focus-visible:foco`.
  - Deshabilitado: el `disabled` nativo; `disabled:bg-control disabled:text-texto-tenue` sin hover y sin `opacity-50` (lo que trae shadcn).
  - Cargando: `aria-disabled` y `aria-busy`, no `disabled`; el manejador ignora clic, Enter y Espacio; el `Spinner` (con `aria-hidden`, sin el `role="status"` que trae shadcn, porque el botón ya dice `aria-busy`) ocupa el lugar del ícono o va antes del texto con ancho reservado; gira con `animate-spin motion-reduce:animate-none`.
- **`EnlaceBoton` (R12):** `createLink` de TanStack Router sobre un `<a>` con las clases de `buttonVariants`. No usa el `Button` de Base UI con `render`, para no pasar `nativeButton={false}` en cada uso: un enlace es un enlace.
- **`Campo` (R13–R18):**
  - Propiedades: `tipo` (`texto`, `fecha`, `hora`, `seleccion` o `busqueda`), `etiqueta` (obligatoria), `ayuda`, `error`, `obligatorio`, `etiquetaOculta` (solo en búsqueda) y `disabled`. Los atributos nativos (`name`, `value`, `onChange`, `onBlur`…) pasan al control: es lo que da un campo de TanStack Form.
  - Estructura: `Field` (con `data-invalid` y `data-disabled`) > `FieldLabel` > `FieldDescription` > control > `FieldError`. Orden visual: etiqueta, ayuda, control y error.
  - `aria-describedby` con el id de la ayuda y luego el del error. Hay error solo si el texto no está vacío. «(obligatorio)» dentro del `<label>`, con `required` en el control.
  - Control: `min-h-11 rounded-campo border border-borde-control bg-fondo text-cuerpo text-texto placeholder:text-texto-tenue focus-visible:foco`; con error, `aria-invalid:border-retraso`.
  - Búsqueda: `InputGroup` en píldora, `bg-control`, lupa a la izquierda (`InputGroupAddon`), `type="search"`; su etiqueta puede ser `sr-only`. Es la única excepción a «etiqueta visible», porque un buscador no es un formulario.
  - Selección: `NativeSelect` (el `select` del navegador), mejor en celular que un menú propio.
  - Fecha y hora: `input` nativos separados, como en Planificar. La conversión a `America/Mexico_City` la hace quien los usa (`web/src/lib/dominio/fechas.ts`).
- **`ChipEstado` (R19, R20):**
  - Propiedades: `tono` (`ok`, `riesgo`, `retraso`, `neutro` o `programado`), `icono` (un componente de Lucide, obligatorio) y `children: string`.
  - `inline-flex items-center gap-1 rounded-pildora px-2 py-1 text-etiqueta font-semibold normal-case tracking-normal`, fondo y texto del tono; ícono `size-3.5` con `aria-hidden`.
  - El ícono es obligatorio en el tipo porque visual-direction §8 pide «texto + ícono de Lucide, uno distinto por estado». Qué ícono va con qué estado lo dice la tabla de visual-direction §6; el mapa de estado del dominio a texto, tono e ícono lo hacen las pantallas (fuera de alcance).
- **`Tarjeta` (R21):** `tono` (`normal`, `acento` o `hoja`) y `como` (`section`, `article` o `div`). `rounded-tarjeta p-4 lg:p-6`, sin sombra; hoja con `bg-fondo border border-borde`. El `Card` de shadcn trae `shadow-sm`, `py-6` y `gap-6`: se quitan.
- **`EncabezadoPagina` (R22):** `titulo`, `miga`, `descripcion`, `volver` (`{ a, etiqueta }`) y `herramientas` (`ReactNode`). Fila con `flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between`; las herramientas en `flex flex-wrap gap-3`. La miga es opcional (`generic-tells.md`: nada de etiqueta encima de cada título por defecto).
- **`Aviso` (R23):** `tono` (`error`, `info` o `exito`), `titulo` y `children`; acciones como `ReactNode`. En error, `role="alert"` en el contenedor del texto; en éxito, `role="status"`. Radio `chip`. El `Alert` de shadcn trae `role="alert"` siempre: se quita del componente generado y lo pone `Aviso` según el tono.
- **`Avatar` (R42):** `nombre`, `tamano` (`32` o `36`) y `decorativo`. Solo `AvatarFallback` (sin `AvatarImage`: no hay fotos). Las iniciales salen de una función pura, `iniciales(nombre)` en `web/src/lib/ui/iniciales.ts`, con su prueba (espacios repetidos, acentos, una sola palabra, vacío).
- **`Logo` (R43):** `<img src="/marca/tracker.svg" alt="TrackerMex" width={44} height={44}>`. El archivo se copia tal cual de `docs/referencia/prototipo/web/assets/tracker.svg` (239 bytes), con una prueba que compara los dos. `index.html` lo declara como favicon.
- **`PantallaDePaso` (R24):** `min-h-dvh bg-fondo`, el `Logo` arriba y el contenido en `max-w-prose mx-auto`, con `px-4 py-8`.
- **`MarcoApp` (R24, R39–R41):**
  - Propiedades: `usuario` (`{ nombre }`), `destinos` (`Destino[][]`: grupos de destinos), `alAbrirMiCuenta`, `alCerrarSesion` y `children`. `Destino` es `{ nombre, a, icono, contador? }`, con `contador` como `{ valor, texto }`.
  - **Un solo `nav`** para el riel y la barra inferior: `fixed inset-x-0 bottom-0 h-barra-inferior barra-segura border-t border-borde bg-fondo` y, desde `md:`, `md:inset-y-0 md:left-0 md:right-auto md:w-riel md:h-auto md:border-t-0 md:border-r md:bg-tarjeta md:flex-col`. Con dos `nav` (uno por tamaño) cada enlace saldría dos veces en el DOM y las pruebas, el lector de pantalla y `getByRole` verían duplicados.
  - El `main` (`id="contenido"`, `tabIndex={-1}` para recibir el foco del salto) lleva `md:pl-riel` y `relleno-barra-inferior md:pb-0`; dentro, el contenido con `mx-auto max-w-pagina px-4 py-5 md:px-6 md:py-6 xl:px-8`.
  - «Ir al contenido»: `sr-only focus:not-sr-only` con el foco visible, primer elemento del marco.
  - Logo: en el riel, un `Link` al primer destino con `aria-label="TrackerMex"` y el `Logo` decorativo dentro (propiedad `decorativo`: `alt=""`, para no repetir el nombre); `max-md:hidden`.
  - **Destinos:** `Link` de TanStack Router con `size-11 rounded-icono focus-visible:foco`, ícono `size-5` con `aria-hidden` y el nombre como `aria-label` (con el contador: «Incidencias, 9 sin cerrar»). Activo: `aria-current="page"` (TanStack Router lo pone en el enlace activo; si la versión instalada no lo hace, se pone con `activeProps`), `bg-fondo text-acento` y un indicador `before:` de `w-0.75` (riel) o `h-0.75` (barra) en `bg-acento`. Inactivo: `text-texto-2`, hover `bg-control`.
  - **Tooltip:** `Tooltip` de Base UI, solo desde `md:` (en celular no hay ratón y el tooltip taparía la barra), con `bg-negro text-blanco text-cuerpo-chico rounded-campo shadow-flotante`, a la derecha del destino. Base UI lo abre con el ratón y con el foco; el nombre accesible no depende de él.
  - **Separador** entre grupos: `Separator` (`role="separator"`), horizontal en el riel y vertical en la barra.
  - **Contador:** `Badge` en `bg-retraso text-blanco text-etiqueta font-semibold rounded-pildora`, posición absoluta arriba a la derecha del ícono, con `aria-hidden` (el número ya está en el nombre del enlace). Muestra «99+» desde 100.
  - **«Más» (R40):** se decide en el render, sin JavaScript de medidas: si hay más de 5 destinos, del quinto en adelante llevan `max-md:hidden`, y el botón «Más» (`md:hidden`, ícono `Ellipsis`) abre un `DropdownMenu` con esos destinos como elementos que navegan (`DropdownMenuItem` con `render` de un `Link`). happy-dom no calcula media queries: la prueba comprueba las clases y el contenido del menú; el resultado en pantalla se ve a mano en la muestra.
  - **`MenuCuenta` (R41):** `DropdownMenu` de Base UI. Disparador: botón `size-11 rounded-pildora focus-visible:foco` con `aria-label="Menú de la cuenta"` y el `Avatar` decorativo. Contenido: `bg-fondo border border-borde rounded-chip shadow-flotante p-1`, con el nombre del usuario en un `DropdownMenuLabel` (`text-cuerpo-chico font-semibold`, se parte si es largo) y dos `DropdownMenuItem` de `min-h-11` («Mi cuenta» con `UserRound`, «Cerrar sesión» con `LogOut`), resaltado con `data-highlighted:bg-control data-highlighted:foco-dentro`. Base UI se encarga de flechas, Esc y devolver el foco.
  - **Sin el `Sidebar` de shadcn:** está pensado para un menú lateral con texto que se pliega, trae sus propias variables (`--sidebar-*`), un proveedor y una hoja deslizante en celular. El riel del prototipo son íconos fijos y una barra inferior: con `nav`, `Link`, `Tooltip` y `DropdownMenu` queda más chico y sin variables nuevas.
  - **Ayuda y Ajustes** no se dibujan (no tienen destino). Cuando una feature les dé destino, entran como un grupo más al pie del riel.
- **Contenido largo (R25):** `wrap-break-word` y `min-w-0` en los hijos de un flex; ningún `truncate`, `line-clamp-*` ni `whitespace-nowrap` en textos del dominio (los componentes de shadcn traen `truncate` en algunos elementos de menú y en `Badge`: se quita). La muestra lleva un nombre de cliente largo («Transportes y Logística del Bajío Norte, S.A. de C.V.») y un nombre de usuario largo, sin datos de operación.

### Contraste (R26)

`web/src/styles/contraste.test.ts` lee `tokens.css` con `leerTokens` (`lib/ui/tokens.ts`), resuelve los alias de shadcn a su token y calcula la razón WCAG 2.x. Los valores esperados están en visual-direction §3.

**Pares de texto (4.5:1 como mínimo):**

| Texto | Fondos |
|---|---|
| `texto` | `fondo`, `tarjeta`, `tarjeta-acento`, `control`, `acento-suave`, `retraso-bg`, `ok-bg`, `riesgo-bg`, `neutro-bg` |
| `texto-2` | `fondo`, `tarjeta`, `tarjeta-acento`, `control` |
| `texto-tenue` | `fondo`, `tarjeta`, `tarjeta-acento`, `control` |
| `blanco` | `acento`, `acento-hover`, `negro`, `texto-2`, `retraso` |
| `acento` | `fondo`, `tarjeta`, `acento-suave` |
| `acento-hover` | `fondo`, `tarjeta`, `control` |
| `retraso` | `fondo`, `tarjeta`, `retraso-bg` |
| `ok`, `riesgo`, `neutro`, `delta-positiva` | su `*-bg` |

**Pares no textuales (3:1 como mínimo):**

| Elemento | Fondos |
|---|---|
| `borde-control` | `fondo`, `tarjeta`, `tarjeta-acento`, `control` |
| foco (`acento`) | `fondo`, `tarjeta`, `tarjeta-acento`, `control`, `acento-suave` |
| indicador del destino activo (`acento`) | `tarjeta`, `fondo` |
| borde con error y del botón destructivo (`retraso`) | `fondo` |

Los pares de los componentes salen de sus mapas (`VARIANTES_BOTON`, `TONOS_CHIP`…) y de los `cva` de `lib/ui/shadcn/` (resolviendo los alias). Si un componente usa un par que no está aquí, la prueba lo mide igual.

### Teclado, objetivos y movimiento (R27, R28)

- Los controles de tracker son elementos nativos (`button`, `a`, `input`, `select`); los de Base UI (disparador de menú, elementos de menú) siguen el patrón de WAI-ARIA. Sin `tabindex` positivo.
- La prueba de R27 monta la muestra y recorre el foco con `user.tab()` (`@testing-library/user-event`, desarrollo, MIT). Comprueba el orden del documento, que vuelve al principio, y `min-h-11`/`size-11` en cada control. Abre el menú de la cuenta con el teclado, recorre sus elementos con las flechas, lo cierra con Esc y comprueba que el foco vuelve al disparador.
- happy-dom no calcula CSS: el hover, el foco visible, los breakpoints y el movimiento se prueban por clase (`hover:bg-acento-hover`, `focus-visible:foco`, `max-md:hidden`, `motion-reduce:…`) y se ven a mano en la muestra (entregable C11).
- **Movimiento:** `transition-colors` en controles; `transition-opacity` en menús y tooltips con los atributos de Base UI; todo con `motion-reduce:transition-none`. Sin `tw-animate-css`.

### Clerk: apariencia (R29)

- **Lectura de tokens:** `web/src/lib/ui/tokens.ts` exporta `leerTokens(css)` y `valorDeToken(nombre)`. Lee `tokens.css` con `?raw`. `valorDeToken` lanza un error si el token no existe. Solo lo importan el módulo de Clerk y las pruebas: el texto de `tokens.css` viaja en el chunk de Clerk.
- **Variables de Clerk:**

  | Variable de Clerk | Token |
  |---|---|
  | `colorPrimary` | `--color-acento` |
  | `colorPrimaryForeground` | `--color-blanco` |
  | `colorDanger` | `--color-retraso` |
  | `colorSuccess` | `--color-ok` |
  | `colorWarning` | `--color-riesgo` |
  | `colorForeground` | `--color-texto` |
  | `colorMutedForeground` | `--color-texto-tenue` |
  | `colorMuted` | `--color-control` |
  | `colorBackground` | `--color-fondo` |
  | `colorInput` | `--color-fondo` |
  | `colorInputForeground` | `--color-texto` |
  | `colorRing` | `--color-acento` |
  | `colorNeutral` | `--color-texto` |
  | `borderRadius` | `--radius-campo` |

- **Por qué más que el acento:** el rojo por defecto de Clerk (`#EF4444`) da 3.76:1 sobre blanco; con `colorDanger` en `retraso` (6.57:1) sus errores llegan a AA. Las demás variables dejan el formulario dentro de la paleta.
- **`fontFamily` no se pasa:** Clerk hereda Inter de la página.
- **`COLOR_ACENTO` deja de existir como literal.** Si se conserva, se calcula con `valorDeToken`.

### Carga aparte de Clerk (R30, R31)

Sin cambios contra la versión anterior de esta spec:

- **`web/src/lib/auth/con-clerk.tsx` (nuevo):** `ClerkProvider`, `ConSesion` (sale de `aplicacion.tsx` sin cambios de lógica), `esMX` y la apariencia. Es el único módulo de la app que importa `@clerk/react` y `@clerk/localizations`, además de `entrar.tsx` (que ya va en su chunk por `autoCodeSplitting`).
- **`aplicacion.tsx`:** conserva sus exportaciones y usa `cargarClerk()`, que hace `import("./con-clerk")` una sola vez y guarda el módulo resuelto. Si ya está en memoria, renderiza en el mismo paso; si no, `CargandoSesion` mientras llega, `FallaDeClerk` si falla, y sin clave no lo llama.
- **Inyección para pruebas:** `PropsDeAplicacion` gana `cargarClerk?`.
- **El límite de 10 s:** arranca al montar `Aplicacion` y se apaga con `isLoaded`; `ConSesion` recibe el instante de montaje, sin un segundo plazo.
- **Montaje común de las pruebas (R34):** `usarEntornoDePrueba()` precarga el módulo con `beforeAll(() => cargarClerk())`.

### Presupuesto del bundle principal (R32), Inter en la salida (R5, R6) y la muestra fuera (R36)

- **`web/src/salida-del-build.test.ts`**, en el entorno `node`, hace un `vite build` en un `beforeAll` hacia una carpeta temporal y comprueba:
  - **R32:** el chunk de entrada de `index.html` más los que importa de forma estática no pasan de 500 000 bytes ni tienen módulos `/@clerk/`; algún otro chunk tiene `@clerk/react`; el mensaje dice el tamaño y los módulos;
  - **R5:** los `@font-face` de Inter, sus `.woff2`, `font-display`, el rango de pesos y `--font-sans`;
  - **R6:** `licencias/inter-OFL.txt` igual al del paquete;
  - **R36:** sin `muestra.html` ni chunks con módulos de `src/muestra/`;
  - **R43:** `marca/tracker.svg` en la salida e `index.html` con su `<link rel="icon">`.
- **Por qué 500 000 bytes:** el criterio y el aviso de Vite (`chunkSizeWarningLimit`), sobre el código minificado.
- **Si el bundle principal pasa del límite con Base UI:** primero se mide qué pesa (el reporte de Rolldown); los menús y tooltips de Base UI importan por componente. Si aun así no cabe, se para y se vuelve a la spec; no se sube el límite.
- **Choques:** si esta prueba y la de R35 de migracion-auth-roles chocan en paralelo, se marcan para correr en serie y se anota la causa (`systematic-debugging`).

### La muestra (R35, R36)

- **Archivos:** `web/muestra.html` (`lang="es-MX"`) carga `web/src/muestra/main.tsx`, que importa `styles.css` y la fuente y monta `Muestra.tsx`.
- **Con un router en memoria** (`createMemoryHistory`) definido en `src/muestra/`, porque `EnlaceBoton` y `MarcoApp` usan enlaces de TanStack Router. Sin Clerk ni API.
- **`MarcoApp` de ejemplo** con siete destinos en dos grupos (los de monitoreo de visual-direction §4), uno activo y uno con contador, para ver el riel, la barra inferior con «Más», el tooltip y el menú de la cuenta con un nombre largo.
- **Fuera de producción:** `vite build` solo construye `index.html`; `pnpm dev` sirve `http://localhost:5173/muestra.html`.
- **`Muestra.test.tsx`:** comprueba que cada variante y estado aparecen, por rol y por nombre (R35), y sostiene R27.

### Pantallas que ya existen (R33, R34)

| Pantalla | Antes | Después |
|---|---|---|
| `CargandoSesion` | `div` con `aria-busy` y `min-h-dvh` | igual, sobre `bg-fondo`, sin logo; sin botones, enlaces ni títulos |
| `FallaDeClerk`, `FallaDeSesion` | `main` con un `p role="alert"` y un botón | `PantallaDePaso` con `Aviso` de error y `Boton` «Reintentar» (principal) |
| `AvisoDeGrupo` | `main` con texto y un `Link` subrayado | `PantallaDePaso` con `Aviso` informativo y `EnlaceBoton` («Ir a Mis viajes» o «Ir a Inicio», principal) |
| `/entrar` | `main` centrado, aviso suelto y `SignIn` | `PantallaDePaso`, con el aviso de sesión vencida como `Aviso` de error encima de `SignIn` |
| `/sin-acceso` | título, texto y botón | `PantallaDePaso`, `h1` en `titulo-pagina`, el texto y `Boton` «Cerrar sesión» (principal); el logo no es enlace |
| `/doble-factor` | título, texto y dos botones | igual, con «Activar doble factor» (principal) y «Volver a entrar» (borde) |
| Layouts (`MarcoDeUsuario`) | `header` con nombre y dos botones | `MarcoApp` con un destino («Inicio» o «Mis viajes», `LayoutGrid`) y el menú de la cuenta (nombre, «Mi cuenta», «Cerrar sesión») |
| `/inicio`, `/mis-viajes` | `h1` y «En preparación.» | `EncabezadoPagina` con el mismo título y el mismo texto |

- **`MarcoDeUsuario`** pasa a ser la parte de `lib/auth` que lee el usuario de la sesión, arma los destinos del grupo y le pasa a `MarcoApp` las acciones `auth.abrirMiCuenta()` y `auth.cerrarSesion()`. Los destinos de cada grupo viven en `web/src/lib/navegacion.ts` (lista de destinos de monitoreo y de cliente), que cada feature amplía al agregar su pantalla.
- **Lo que no cambia:** textos, roles (`alert`, `link`, `button`, `heading`), nombres accesibles y comportamiento. El nombre del usuario, «Mi cuenta» y «Cerrar sesión» pasan al menú de la cuenta, con el rol `menuitem`: es el único cambio que ven las pruebas (R34).
- **`cerrar-sesion.test.tsx`:** antes de `getByText("Ana Pérez")` y antes de cada clic abre el menú con `getByRole("button", { name: "Menú de la cuenta" })`; luego usa `getByRole("menuitem", { name: … })`. Las demás líneas quedan igual. migracion-auth-roles R34 («los layouts muestran el nombre, “Mi cuenta” y “Cerrar sesión”») se sigue cumpliendo: están en el layout, dentro del menú.
- **La prueba de R33,** `web/src/lib/auth/pantallas-existentes.test.tsx`, monta cada pantalla y, para cada `button` y cada `a`, comprueba `focus-visible:foco` y `min-h-11` o `size-11`.

### Cómo se prueba

- **Vitest + Testing Library** en happy-dom (`// @vitest-environment happy-dom`), con `@testing-library/user-event` para teclado y menús.
- **Una prueba por componente y por estado,** con el R-id en el nombre: `describe("R10: Boton cargando", …)`.
- **Lo que se comprueba:** atributos y roles (`disabled`, `aria-busy`, `aria-disabled`, `aria-invalid`, `aria-describedby`, `aria-current`, `required`, `role`), textos visibles, que la acción se llame o no con clic, Enter y Espacio, y las clases de los tokens de cada variante.
- **Las pruebas sin DOM** (`tokens`, `valores-sueltos`, `limites-shadcn`, `utils`, `contraste`, `iniciales` y `salida-del-build`) corren en el entorno `node`.
- **Pruebas de migracion-auth-roles:** solo cambia `cerrar-sesion.test.tsx` como dice R34. Si otra necesitara un cambio, se para y se vuelve a la spec.

### Dependencias nuevas de `web/`

Todas con versión exacta, la estable más reciente el día de instalarlas, verificada en el registro de npm (el implementer pone el número; esta spec no lo inventa). Se agregan con `pnpm --dir web add --save-exact` y se anotan en `docs/stack.md` §5. `bash scripts/stack-check` y `pnpm audit` deben pasar.

| Paquete | Tipo | Licencia | Para qué |
|---|---|---|---|
| `shadcn` | desarrollo | MIT | el CLI (`pnpm exec shadcn add`) |
| `@base-ui/react` | dependencia | MIT | primitivas de los componentes de shadcn (el nombre exacto lo confirma lo que instale el CLI) |
| `class-variance-authority` | dependencia | Apache-2.0 | variantes de los componentes generados |
| `clsx` | dependencia | MIT | `cn()` |
| `tailwind-merge` | dependencia | MIT | `cn()` |
| `lucide-react` | dependencia | ISC | íconos |
| `@fontsource-variable/inter` | dependencia | OFL-1.1 (fuente) · MIT (CSS) | Inter desde la salida (R5, R6) |
| `@testing-library/user-event` | desarrollo | MIT | teclado y menús en las pruebas |

Si el CLI agrega otra dependencia al instalar un componente (`tw-animate-css`, `sonner`, `@radix-ui/*`), se quita y se anota: no entra sin pasar por esta spec. Las licencias se confirman al instalar.

### Coordinación con `migracion-lectura-viajes`

- Esa feature se hace en paralelo. Agrega `openapi-typescript` y `openapi-fetch` a `web/` y genera `web/src/lib/api/`.
- Esta feature no toca `web/src/lib/api/`, `api/`, `db/`, `compose*.yml` ni Docker.
- Las dos cambian `web/package.json` y `pnpm-lock.yaml`; esta además `web/tsconfig.json` y `web/vite.config.ts` (alias `@/`). La segunda en integrarse resuelve a mano y regenera el lockfile con `pnpm install`.

### Seguridad (C8)

- No hay entradas externas nuevas.
- **El CLI de shadcn descarga código** del registro oficial al correr `add`: solo en desarrollo, con versión fijada, y lo que descarga se revisa como cualquier cambio (diff en el PR, pruebas de R4 y R37). No se configuran registros de terceros ni el servidor MCP de shadcn. R37 detecta un `registries` en `components.json`.
- Inter deja de depender de un CDN (`font-src 'self'` en la CSP de `migracion-convivencia-lectura`). Base UI trae un proveedor para el `nonce` de sus estilos en línea, que esa CSP podrá usar.
- Las dependencias nuevas quedan fijadas en el lockfile y las audita `pnpm audit` en cada `./init.sh`.

### Riesgos

- **Base UI en happy-dom:** los menús y tooltips usan posicionamiento flotante (`ResizeObserver`, medidas del DOM). Si happy-dom no alcanza, primero se diagnostica (`systematic-debugging`) y se agrega lo mínimo al montaje de las pruebas de `lib/ui` (por ejemplo, un `ResizeObserver` vacío). No se cambia de base sin volver a la spec.
- **El CLI cambia entre versiones** (nombres de estilos, qué escribe en `components.json` y en el CSS). Por eso va fijado y R37 acepta las dos formas de declarar la base.
- **`shadcn init` toca el CSS global:** escribe variables con valores (`oklch(…)`) y quizá importaciones. El implementer las reemplaza por los alias de `tokens.css`; R1 y R4 lo comprueban.
- **La flecha «→» (U+2192)** de «Origen → Destino» puede no estar en el subconjunto latin de Inter: lo deciden las pantallas (ícono `ArrowRight` con texto para el lector de pantalla).
- **happy-dom no calcula estilos ni media queries:** riel contra barra, «Más», hover y foco se prueban por clase y se ven a mano en la muestra hasta que llegue Playwright.
- **El lockfile compartido** con `migracion-lectura-viajes`.

### Para las features siguientes

- **Un color, tamaño, radio o sombra nuevo** se agrega primero en visual-direction §3 y luego en `tokens.css` (R1), y su par entra a la prueba de contraste. El velo de los diálogos (`motor-reglas`) es el primero previsto.
- **Un componente de shadcn nuevo** se agrega con el CLI a `lib/ui/shadcn/`, se adapta como dice «Qué se adapta» y se envuelve en un componente de tracker.
- **`pantalla-inicio`:** el buscador con ⌘K / Ctrl K, la fila de KPIs, la tarjeta de viaje destacado (con `tracto.webp`, `alt=""`, copiado a `web/public/`), el panel de reglas, Playwright y las capturas.
- **Cada pantalla nueva** agrega su destino a `web/src/lib/navegacion.ts`.
- **Las pantallas que muestran el estado de un viaje** ponen en `web/src/lib/dominio/` el mapa de estado a texto, tono e ícono, con la tabla de visual-direction §6.

## Archivos afectados

Web (presentación y sesión). Ninguno de `api/`, `db/` ni Docker.

- `web/components.json` (nuevo): configuración del CLI (R37).
- `web/tsconfig.json` y `web/vite.config.ts`: alias `@/`.
- `web/src/styles/tokens.css`: tokens, alias de shadcn, reinicios, valores de celular y utilidades (R1–R3).
- `web/src/styles.css`: capa base (`color-scheme`, `body`, `b`/`strong`, `.lucide`).
- `web/src/styles/valores-sueltos.ts` y `valores-sueltos.test.ts` (R4); `tokens.test.ts` (R1–R3); `contraste.test.ts` (R26).
- `web/src/lib/utils.ts` y `utils.test.ts` (R38); `web/src/lib/ui/nombres-de-tokens.ts`.
- `web/src/lib/ui/tokens.ts` (lectura de tokens, R29) y `limites-shadcn.test.ts` (R37).
- `web/src/lib/ui/shadcn/`: `button.tsx`, `spinner.tsx`, `field.tsx`, `input.tsx`, `native-select.tsx`, `input-group.tsx`, `badge.tsx`, `card.tsx`, `alert.tsx`, `avatar.tsx`, `dropdown-menu.tsx`, `tooltip.tsx`, `separator.tsx` (y lo que el CLI agregue como dependencia de estos, por ejemplo `label.tsx`), adaptados.
- `web/src/lib/ui/`: `Boton.tsx`, `EnlaceBoton.tsx`, `Campo.tsx`, `ChipEstado.tsx`, `Tarjeta.tsx`, `EncabezadoPagina.tsx`, `Aviso.tsx`, `Avatar.tsx`, `iniciales.ts`, `Logo.tsx`, `MarcoApp.tsx`, `MenuCuenta.tsx` y `PantallaDePaso.tsx`, cada uno con su prueba (R7–R25, R28, R39–R43).
- `web/src/lib/navegacion.ts` (nuevo): destinos de cada grupo.
- `web/src/lib/auth/aplicacion.tsx` y `con-clerk.tsx` (nuevo): carga aparte y apariencia (R29–R31).
- `web/src/lib/auth/pantallas.tsx`, `marco.tsx` y `guardas.tsx`: revestidos (R33).
- `web/src/lib/auth/prueba/entorno.tsx` (precarga de Clerk) y `cerrar-sesion.test.tsx` (abre el menú de la cuenta) (R34).
- `web/src/lib/auth/carga-de-clerk.test.tsx` (R30, R31), `apariencia-de-clerk.test.tsx` (R29) y `pantallas-existentes.test.tsx` (R33).
- `web/src/routes/entrar.tsx`, `sin-acceso.tsx`, `doble-factor.tsx`, `_monitoreo.tsx`, `_cliente.tsx`, `_monitoreo/inicio.tsx` y `_cliente/mis-viajes.tsx`: revestidas (R33).
- `web/src/main.tsx`: importa la fuente (R5).
- `web/index.html`: favicon (R43).
- `web/public/marca/tracker.svg` (R43) y `web/public/licencias/inter-OFL.txt` (R6).
- `web/src/salida-del-build.test.ts`: R5, R6, R32, R36 y R43.
- `web/muestra.html`, `web/src/muestra/main.tsx`, `Muestra.tsx` y `Muestra.test.tsx`: R27, R35.
- `web/.oxlintrc.json`: plugin `jsx-a11y`.
- `web/package.json` y `pnpm-lock.yaml`: las dependencias.
- Documentos: `docs/stack.md` (versiones), `docs/architecture.md`, `docs/conventions.md`, `docs/security.md` y `AGENTS.md` §9.4 (ver los entregables de [[requirements]]).

## Alternativas descartadas

- **Radix como primitivas:** más ejemplos y años de uso, pero la documentación y el CLI de shadcn ya van hacia Base UI (base por defecto y guía de migración de Radix a Base UI), pide un paquete por primitiva y `sonner` para el toast. Empezar en Radix sería empezar con una migración pendiente.
- **React Aria (`aria`) o UI SDK (`ui-sdk`) como primitivas:** React Aria es muy accesible, pero es la base menos usada en la documentación de shadcn y cambia la forma de componer (sus propios componentes en vez de `render`); UI SDK es la más nueva y su documentación vive en otro sitio. Ninguna gana en lo que pide esta feature.
- **Seguir sin shadcn (componentes propios):** el humano eligió shadcn/ui el 2026-12-15. Además, menús, tooltips y diálogos accesibles a mano son lo que más se equivoca.
- **Solo las clases semánticas de shadcn en todo el código:** los estados del dominio (`ok`, `riesgo`, `programado`…) no tienen nombre en shadcn, y `accent` choca con `acento`. Se mezclarían dos vocabularios en cada pantalla.
- **Solo las clases de tracker, reescribiendo cada archivo generado:** `shadcn --diff` mostraría cada clase como cambio y actualizar un componente sería reescribirlo. Con los alias, lo generado puede conservar sus nombres sin repetir valores.
- **Las dos familias con valores propios:** dos fuentes de verdad para el mismo color; cambiar un token dejaría desalineado el componente de shadcn.
- **Renombrar lo generado a PascalCase (`lib/ui/Button.tsx`):** el CLI ya no encontraría el archivo al hacer `add` o `--diff`, y se duplicaría al reinstalar.
- **Componentes de shadcn sueltos en `lib/ui/` junto a los de tracker:** `button.tsx` y `Boton.tsx` en la misma carpeta confunden qué importa una pantalla, y la prueba de R37 no podría separar los dos mundos por carpeta.
- **El `Sidebar` de shadcn para el riel:** ver «`MarcoApp`».
- **Dos `nav` (riel y barra inferior) que se ocultan según el ancho:** cada destino estaría dos veces en el DOM; las pruebas tendrían que elegir uno y un lector de pantalla con CSS raro los leería dos veces.
- **`tw-animate-css`:** sus animaciones de entrada (zoom, desplazamiento) no van con visual-direction §3; las transiciones de opacidad de Base UI alcanzan.
- **`sonner`:** Base UI trae `toast`; una dependencia menos.
- **Estilo `luma` o `nova`:** `luma` usa sombras en tarjetas; `nova` es más compacto (controles de 32–36 px) y habría que agrandar todo.
- **Una regla de lint en vez de pruebas (R4, R37):** los plugins de JavaScript de oxlint siguen siendo experimentales y `eslint-plugin-better-tailwindcss` pide ESLint. Una prueba de Vitest no agrega dependencias y corre en `./init.sh`.
- **Compilar con Tailwind en la prueba** para detectar clases que no generan CSS: usa una API interna que cambia entre versiones.
- **Reiniciar todo el tema (`--*: initial`):** obliga a redefinir breakpoints, contenedores y curvas sin ganar nada.
- **Tamaños de texto fluidos (`clamp`) como en el prototipo:** visual-direction pide una escala fija; dos valores por rol (escritorio y celular) cubren 390 y 1440 px.
- **Permitir opacidades sobre colores:** crean colores fuera de la tabla, sin contraste comprobable (shadcn las usa mucho: se quitan al adaptar).
- **Inter desde un CDN o los `.woff2` de la release de rsms/inter:** visual-direction lo prohíbe, y versionarlos a mano no pasa por el lockfile.
- **`colorPrimary: "var(--color-acento)"` para Clerk:** Clerk calcula sus tonos a partir del valor y no documenta variables CSS.
- **`manualChunks` para Clerk sin `import()`:** el chunk se seguiría descargando al abrir la web.
- **La muestra como ruta del router:** la expondría en producción y necesitaría Clerk y la API.
- **Storybook o Ladle:** dependencias pesadas para trece componentes.
- **Playwright en esta feature:** llega con `pantalla-inicio`.
- **Otras familias de íconos:** Lucide es la de visual-direction y la que usa el CLI.
- **Puntos de color de estado (`*-punto`):** los de riesgo y ok no pasan 3:1 sobre blanco; el tono oscuro de cada estado sí, y una sola regla para todos los estados es más fácil de revisar.
- **El mapa de estado a texto, tono e ícono dentro de `lib/ui`:** es del dominio y depende de los datos de `migracion-lectura-viajes`.
