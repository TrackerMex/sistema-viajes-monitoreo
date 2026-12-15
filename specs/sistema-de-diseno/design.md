---
feature: "sistema-de-diseno"
status: draft # draft | approved
tags: [harness, spec]
---

# Diseño — [[sistema-de-diseno]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Fuentes: [[../../docs/visual-direction|visual-direction]] (tokens, §5, §6, §8
> y §9), [[../../docs/DISENO|DISENO]] (componentes), las capturas de
> `docs/referencia/video/` y los prototipos de `docs/referencia/prototipo/`
> (referencia visual, no código), y las skills `frontend-design`,
> `web-design-guidelines`, `vercel-react-best-practices` y `vitest`.

## Lo que hay hoy (medido el 2026-12-15)

- **`web/src/styles/tokens.css`** tiene un solo token: `--text-titulo-pagina` (40 px, tracking −0.02em). `styles.css` importa Tailwind y luego `tokens.css`. No hay reinicio de la paleta por defecto.
- **Las pantallas de `migracion-auth-roles`** usan clases sueltas: `rounded-full border px-4 min-h-11`, `underline` y el borde por defecto, que con Tailwind 4 es `currentColor`. Sus comentarios ya dicen que esta feature las reviste. Son estas:
  - `pantallas.tsx` (`CargandoSesion`, `FallaDeClerk` y `FallaDeSesion`);
  - `marco.tsx` (`MarcoDeUsuario`);
  - `guardas.tsx` (`AvisoDeGrupo`);
  - las rutas `entrar`, `sin-acceso`, `doble-factor`, `inicio` y `mis-viajes`.
- **`COLOR_ACENTO = "#5B41F2"`** está repetido en `web/src/lib/auth/aplicacion.tsx`. Ninguna prueba lo importa. `entrar.test.tsx` comprueba el valor literal `#5B41F2` con `toMatchObject`, que sigue pasando si el valor sale del token.
- **Bundle principal:** `web/dist/assets/index-DMK6_DQy.js` pesa 505 328 bytes minificado (148 004 con gzip). Se construyó hoy a las 10:02, después del último cambio de `web/src`. Pasa de los 500 kB del criterio, así que la carga aparte de Clerk es obligatoria (R30–R32), no condicional.
  - En ese chunk están `ClerkProvider`, los hooks de `@clerk/react` y `@clerk/shared`, y `esMX` de `@clerk/localizations` (85 kB sin minificar).
  - La interfaz de Clerk (clerk-js) no va en el bundle: `@clerk/react` la descarga del Frontend API de Clerk al montar.
- **Las pruebas de `migracion-auth-roles`** reemplazan `@clerk/react` con `vi.mock` y montan la app con `prueba/entorno.tsx`.
  - Varias comprueban de forma síncrona justo después de montar. Por ejemplo, «si el script de Clerk falla avisa sin esperar» y la de los 10 s con temporizadores falsos.
  - Por eso la carga aparte debe poder renderizar de forma síncrona cuando el módulo ya está en memoria (ver «Carga aparte de Clerk»).
- **`variables.test.ts` (R35 de migracion-auth-roles)** ya construye la web con `vite build` dentro de Vitest. Es el precedente de la prueba de la salida del build de esta feature.

## Decisiones técnicas

### Tokens (R1–R3)

- **Un solo archivo de valores:** `web/src/styles/tokens.css`, como dice visual-direction §3.
  - Tiene el `@theme` con los reinicios y los tokens, y la utilidad `foco` (`@utility`).
  - `styles.css` sigue importando Tailwind y luego `tokens.css`. En su capa `base` solo usa `var(--…)`:
    - `html` con `color-scheme: light`;
    - `body` con `fondo-app`, `texto` y `text-cuerpo`;
    - `b, strong` con `--font-weight-semibold`. El preflight de Tailwind les pone `bolder`, que con Inter variable daría 700, un peso fuera de los tokens.
- **Reinicios de Tailwind:**
  - se reinician `--color-*`, `--font-*`, `--font-weight-*`, `--text-*`, `--radius-*`, `--shadow-*`, `--inset-shadow-*`, `--drop-shadow-*` y `--text-shadow-*`, y luego se definen los tokens. Así `bg-red-500`, `text-white`, `rounded-lg`, `text-sm`, `font-bold` o `shadow-md` no generan CSS;
  - se conservan los valores por defecto de los breakpoints: `lg` es 64rem (1024 px), el punto en que visual-direction §4 apila las columnas. También se conservan `--spacing`, que se declara igual (0.25rem) para que quede escrito, `--ease-*`, `--animate-*` y `--tracking-*`;
  - `--font-*: initial` puede borrar también `--font-weight-*`, porque comparten prefijo. Se declaran los dos reinicios y luego los tres pesos, así que el resultado no depende de eso.
- **Color:** los 30 tokens de la tabla de visual-direction §3, más uno nuevo:
  - **`--color-blanco: #FFFFFF`**: texto e íconos sobre `acento` y `negro`, y más adelante el borde blanco de la unidad en la línea de avance (DISENO);
  - su contraste ya está en la tabla aprobada («blanco / acento» 6.03:1, «blanco / negro» 18.39:1). No cambia ningún valor: le da nombre a uno que ya se usa;
  - se agrega a la tabla de visual-direction antes que a `tokens.css`, porque la prueba de R1 lee la tabla.
- **Tipografía (R2):**

  | Token | Tamaño | Interlineado | Tracking | Peso |
  |---|---|---|---|---|
  | `--text-titulo-pagina` | 2.5rem (40 px) | 1.1 | −0.02em | 400 |
  | `--text-kpi` | 2.125rem (34 px) | 1.1 | −0.02em | 400 |
  | `--text-hora` | 1.625rem (26 px) | 1.2 | — | 400 |
  | `--text-titulo-tarjeta` | 1.375rem (22 px) | 1.25 | — | 400 |
  | `--text-seccion` | 1rem (16 px) | 1.4 | — | 600 |
  | `--text-cuerpo` | 0.875rem (14 px) | 1.45 | — | 400 |
  | `--text-cuerpo-chico` | 0.8125rem (13 px) | 1.4 | — | 400 |
  | `--text-etiqueta` | 0.6875rem (11 px) | 1.3 | 0.07em | 600 |

  - Tamaños en rem, para respetar el tamaño de letra que elija el usuario. `html` queda en 16 px.
  - El interlineado, el tracking y el peso van como `--text-<rol>--line-height`, `--letter-spacing` y `--font-weight`.
  - Las MAYÚSCULAS de la etiqueta van con la clase `uppercase` al usarla, no en el token: así el chip reutiliza el tamaño sin mayúsculas ni tracking (`normal-case tracking-normal`).
  - visual-direction da 22–24 px al título de tarjeta. Se toma 22 px, el valor más usado en el prototipo. Si una pantalla pide 24 px, primero se agrega su token en visual-direction.
  - 12 px se usa mucho en el prototipo, pero no está en la escala aprobada: las líneas de contexto usan `cuerpo-chico`.
- **Familia:** `--font-sans` con la familia variable del paquete de Inter (ver «Inter»), seguida de `ui-sans-serif, system-ui, sans-serif`.
  - El preflight de Tailwind toma `--font-sans` para `html`, así que no hace falta clase.
  - Pesos: 400, 500 y 600 (los roles de visual-direction no usan 700, que DISENO lista sin uso).
- **Espaciado (R3):**
  - `--spacing: 0.25rem`. La escala de visual-direction son las clases 1, 2, 3, 4, 5, 6 y 8. Entre tarjetas, `gap-5` (20 px).
  - Los tamaños de caja (`w-`, `h-`, `min-h-`, `size-`) usan cualquier múltiplo: 44 px es `11` y el menú de 72 px será `18`. Son medidas de layout, no espaciado, y la prueba de R4 no las restringe.
- **Radios (R3):** `marco` 28px, `tarjeta` 24px, `modal` 24px, `chip` 14px, `icono` 12px y `pildora` 999px, más uno nuevo:
  - **`--radius-campo: 12px`**: el radio del campo de texto del prototipo (`.fld` de `Cliente-Planificar.dc.html`);
  - visual-direction no nombra el de los campos, y usar `icono` para un campo sería confuso. Se agrega a visual-direction como «nuevo».
- **Sombras (R3):** solo modal y toast (visual-direction §3), con los valores del prototipo:
  - `--shadow-modal: 0 24px 60px rgb(20 20 23 / 0.25)`;
  - `--shadow-toast: 0 12px 30px rgb(20 20 23 / 0.25)`.

  Ningún componente de esta feature las usa: quedan listas para `motor-reglas`.
- **Movimiento (R3, R28):**
  - `--default-transition-duration: 150ms` y `--default-transition-timing-function` con la curva `ease-out` de Tailwind (`cubic-bezier(0, 0, 0.2, 1)`);
  - `--ease-in` y `--ease-out` se conservan para las salidas;
  - `duration-200` está permitido: 150–200 ms en visual-direction.
- **Foco (R3, R8):** utilidad `foco`: `outline` sólido de 2 px en `var(--color-acento)` con `outline-offset` de 2 px. Es el foco de los prototipos (`outline: 2px solid #5B41F2; outline-offset: 2px`).
  - Cada control interactivo la usa con `focus-visible:foco`, y nunca con `:focus`, para no pintarla al hacer clic.
  - El contorno queda sobre la superficie que rodea al control, no sobre el control. Por eso su contraste se mide contra las superficies (R26).
- **Regla de superficies (salida de R26):** no se usa texto `texto-tenue` ni controles con `borde-control` directamente sobre `fondo-app`.
  - `texto-tenue` sobre `fondo-app` da 4.43:1, por debajo de 4.5.
  - `borde-control` sobre `fondo-app` da 2.87:1, por debajo de 3.
  - Todo lo que tiene texto secundario o controles va dentro del `marco` o de una `tarjeta`. `fondo-app` solo lleva el marco y el espacio reservado de carga.
  - La regla se anota en visual-direction §3.

### Prueba de valores sueltos (R4)

- **Es una prueba de Vitest,** `web/src/styles/valores-sueltos.test.ts`. La función que revisa un texto vive en `web/src/styles/valores-sueltos.ts`: es pura y no la importa la app. Corre con `pnpm test`, así que la corren `./init.sh` y el CI en cada PR.
- **Qué busca**, línea por línea:
  - literales de color: `#` con 3, 4, 6 u 8 hexadecimales, y las funciones `rgb(a)`, `hsl(a)`, `hwb`, `lab`, `lch`, `oklab`, `oklch` y `color-mix`;
  - valores arbitrarios de Tailwind (`<utilidad>-[…]`) y propiedades arbitrarias (`[propiedad:valor]`). Las variantes arbitrarias sí se permiten (`[&>svg]:`, `aria-[…]:`, `data-[…]:`), porque no ponen valores;
  - nombres de la paleta de Tailwind (`slate` … `rose`, `white`, `black`) detrás de una utilidad de color: `bg-`, `text-`, `border-`, `outline-`, `ring-`, `fill-`, `stroke-`, `decoration-`, `divide-`, `placeholder-`, `accent-`, `caret-`, `from-`, `via-`, `to-` y `shadow-`;
  - las escalas por defecto que se reiniciaron:
    - radios: `rounded`, `rounded-full` y `rounded-(xs|sm|md|lg|xl|2xl|3xl|4xl)`, también por lado;
    - tamaños de texto: `text-(xs|sm|base|lg|xl|2xl…9xl)`;
    - pesos: `font-(thin|extralight|light|bold|extrabold|black)`;
    - familias: `font-(serif|mono)`;
    - sombras: `shadow`, `shadow-(2xs|xs|sm|md|lg|xl|2xl)`, `inset-shadow-*` y `drop-shadow-*`;
  - opacidad sobre un color: `<utilidad de color>-<token>/<n>`. Crea colores que no están en la tabla y cuyo contraste no se puede comprobar;
  - espaciado fuera de la escala en `p`, `px`, `py`, `pt`, `pr`, `pb`, `pl`, `ps`, `pe`, `m`, `mx`, `my`, `mt`, `mr`, `mb`, `ml`, `ms`, `me`, `gap`, `gap-x`, `gap-y`, `space-x` y `space-y`, también con `-` delante: solo 0, 1, 2, 3, 4, 5, 6 y 8, y `auto` en márgenes;
  - `var(--color-…)`, `var(--font-…)`, `var(--text-…)`, `var(--radius-…)` y `var(--shadow-…)` con un nombre que `tokens.css` no define;
  - `style` en línea con `color`, `background`, `border`, `borderRadius`, `fontFamily`, `fontSize`, `fontWeight` o `boxShadow`. Un `width` o un `transform` calculados, como el avance en porcentaje de una barra, sí se permiten.
- **Exclusiones:**
  - `styles/tokens.css`, el único lugar con valores;
  - las pruebas: `entrar.test.tsx` comprueba el literal `#5B41F2` a propósito;
  - `lib/auth/prueba/`, `routeTree.gen.ts` (generado) y lo que hay fuera de `web/src` y de los `.html` de `web/`.
- **La prueba se prueba a sí misma** con una tabla de ejemplos: cada caso prohibido con su línea, que se detecta, y casos permitidos parecidos que pasan (`text-acento`, `rounded-pildora`, `gap-5`, `min-h-11`, `[&>svg]:size-5`, `bg-tarjeta-acento`, `text-left`).
- **Límite conocido:** una clase de token mal escrita (`bg-acnto`) no genera CSS y esta prueba no la ve. La descubren la muestra y la revisión. Para detectarla habría que compilar con la API interna de Tailwind (ver «Alternativas descartadas»).

### Inter (R5, R6)

- **Paquete `@fontsource-variable/inter`,** con versión exacta en `web/package.json` y el hash en `pnpm-lock.yaml`:
  - la fuente tiene licencia OFL-1.1 y el CSS del paquete, MIT;
  - se importa una vez desde `web/src/main.tsx`, y desde el `main` de la muestra, con el CSS del eje de peso (`wght`) que exporta el paquete;
  - Vite copia los `.woff2` a `dist/assets/` con hash y reescribe las URL al mismo origen;
  - el CSS del paquete ya trae `font-display: swap` y `unicode-range` por subconjunto: el navegador solo descarga los que usa el texto (latin, y latin-ext si aparece un nombre con caracteres de Europa del Este);
  - el `font-family` exacto lo declara el paquete («Inter Variable»), y la implementación lo confirma.
- **Licencia en la salida (R6):** `web/public/licencias/inter-OFL.txt` es una copia del archivo de licencia del paquete instalado. Vite copia `public/` a la raíz de `dist/`, y la prueba de la salida del build comprueba que el archivo es idéntico al del paquete, para que no quede viejo al actualizarlo.
- **«Desde el propio binario»:** la fuente queda dentro de `web/dist`, que es lo que servirá el binario de Axum desde `migracion-convivencia-lectura`. Ahí la CSP podrá tener `font-src 'self'`.

### Íconos: Lucide

- **`lucide-react`** (licencia ISC), versión exacta. Confirma el supuesto de visual-direction §3: una sola familia de trazo, de 20 px en botones de 44 × 44.
- **Se importa un ícono por módulo,** desde la ruta por ícono que exporta el paquete, en vez del barril. Lo dice la regla `bundle-barrel-imports` de `vercel-react-best-practices`: el barril carga más de mil módulos en Vitest y en `pnpm dev`. Si la versión instalada no exporta rutas por ícono, se usa la importación nombrada (Rolldown la reduce en el build) y se anota.
- **Los íconos de esta feature:** el indicador de cargando (`LoaderCircle`), la lupa (`Search`) y el de error o aviso (`CircleAlert`). Todos con `aria-hidden`: el texto o la etiqueta dicen lo mismo.

### Componentes (R7–R25)

Un archivo por componente en `web/src/lib/ui/`, con nombre en PascalCase y su prueba al lado (`docs/conventions.md`). Las propiedades llevan nombres en español. Cada componente exporta su mapa de variantes o tonos a clases de tokens (por ejemplo `VARIANTES_BOTON` y `TONOS_CHIP`), del que salen los pares que comprueba la prueba de contraste. Los ids de etiqueta, ayuda y error salen de `useId`.

- **`Boton.tsx` (R7–R11, R28):**
  - Propiedades: `variante` (`principal`, `negro`, `borde`, `texto` o `destructivo`; principal por defecto), `cargando`, `disabled`, `icono` y `etiqueta`, además de los atributos nativos de `button`.
  - Tipo: o lleva texto (`children`), o lleva `icono` y entonces `etiqueta` es obligatoria (unión de tipos).
  - Forma: `min-h-11`, `px-5`, `rounded-pildora`, `text-cuerpo-chico font-semibold`, `inline-flex items-center justify-center gap-2`, `touch-action: manipulation` (`touch-manipulation`) y `transition-colors motion-reduce:transition-none`. Con solo ícono: `size-11` y el ícono de 20 px.
  - Deshabilitado: el `disabled` nativo, que lo saca del orden de tabulación, como es normal en la web; `bg-control text-texto-tenue`, sin hover.
  - Cargando:
    - `aria-disabled` y `aria-busy`, y no `disabled`, para no sacar el foco de un control que el usuario acaba de activar;
    - el manejador ignora el clic, Enter y Espacio;
    - el indicador ocupa el lugar del ícono, o va antes del texto con un ancho reservado: el texto no se mueve ni cambia el ancho;
    - el indicador gira con `animate-spin motion-reduce:animate-none`.
- **`EnlaceBoton.tsx` (R12):** `createLink` de TanStack Router sobre un `<a>` con las mismas clases de `VARIANTES_BOTON`. Es para navegar; `Boton` es para actuar. Lo usa `AvisoDeGrupo` («Ir a Mis viajes» e «Ir a Inicio»).
- **`Campo.tsx` (R13–R18):**
  - Propiedades: `tipo` (`texto`, `fecha`, `hora`, `seleccion` o `busqueda`), `etiqueta` (obligatoria), `ayuda`, `error`, `obligatorio`, `etiquetaOculta` (solo en búsqueda) y `disabled`. Los atributos nativos (`value`, `onChange`, `name`…) pasan al control, para usarlo con TanStack Form más adelante. En `seleccion`, las opciones llegan como `children` (`<option>`).
  - Orden visual: etiqueta, ayuda, control y error.
  - `aria-describedby` lleva el id de la ayuda y luego el del error, si existen.
  - Hay estado de error solo si el texto de error no está vacío.
  - «(obligatorio)» va dentro del `<label>`, en `texto-tenue`, con el atributo `required` en el control. Es la voz de product.md §7: directa y sin asterisco sin explicar.
  - Placeholder con `placeholder:text-texto-tenue` (5.33:1). El color por defecto del preflight es `currentcolor` al 50 %, y no llega a 4.5:1.
  - Fecha y hora son `input` nativos separados, como en el prototipo de Planificar. La conversión a `America/Mexico_City` la hace quien los usa, con `web/src/lib/dominio/fechas.ts`.
  - La búsqueda va en píldora sobre `control`, con borde `borde-control` (3.09:1 sobre `control`) y la lupa a la izquierda. Su etiqueta puede ser `sr-only`: la lupa y el placeholder dicen qué es, como en la barra superior del prototipo. Es la única excepción a «etiqueta visible» de visual-direction §8, porque un buscador no es un formulario.
- **`ChipEstado.tsx` (R19, R20):**
  - Propiedades: `tono` (`ok`, `riesgo`, `retraso` o `neutro`) y `children: string`.
  - `inline-flex rounded-pildora px-2 py-1 text-etiqueta normal-case tracking-normal`, con fondo `*-bg` y texto oscuro: el chip del prototipo, de 11 px y 600.
  - Sin punto de color: el prototipo no lo usa y el texto ya dice el estado. Los `*-punto` quedan para los marcadores del mapa.
  - El tono `acento` (para «Programado» en el portal del cliente) y el de variación de KPI (`delta-positiva`) se agregan cuando una pantalla los pida, con sus pares en la prueba de contraste.
- **`Tarjeta.tsx` (R21):**
  - Propiedades: `tono` (`normal` o `acento`), `como` (`section`, `article` o `div`) y los atributos ARIA.
  - `rounded-tarjeta p-5`, sin sombra: visual-direction §3 dice «superficies planas separadas por tono».
- **`EncabezadoPagina.tsx` (R22):**
  - Propiedades: `titulo`, `etiqueta`, `descripcion` y `acciones` (`ReactNode`).
  - Las acciones van en un contenedor con `flex-wrap`: a la derecha con `lg:` y debajo del título en pantallas más angostas.
  - La etiqueta de migas o de fecha es opcional y no va encima de cada título por defecto (`generic-tells.md`): la pone la pantalla que la necesita, como en las capturas.
- **`Aviso.tsx` (R23):**
  - Propiedades: `tono` (`error` o `info`), `titulo` y `children`. El texto va en `texto`; las acciones son `ReactNode`.
  - En error, `role="alert"` va en el contenedor del texto, para que se anuncie el mensaje, y el ícono va en `retraso`.
- **`MarcoApp.tsx` y `PantallaDePaso.tsx` (R24):**
  - `MarcoApp`: `min-h-dvh bg-fondo-app p-5` y, dentro, el marco `bg-marco rounded-marco`. Recibe `barra` (la barra superior) e `children`. Cada ruta pone su `<main>`, como hoy.
  - El menú lateral de `pantalla-inicio` entrará como otra ranura de `MarcoApp`.
  - `PantallaDePaso`: `min-h-dvh bg-fondo-app`, con el contenido centrado en un marco `max-w-prose`.
- **Contenido largo (R25):**
  - Títulos, textos de botón y de chip, etiquetas y el nombre del usuario se parten con `wrap-break-word`, y los hijos de un flex llevan `min-w-0`.
  - Ningún componente usa `whitespace-nowrap` en un texto del dominio.
  - La muestra lleva un nombre de cliente largo y real en su forma («Transportes y Logística del Bajío Norte, S.A. de C.V.»), sin datos de operación.

### Contraste (R26)

La prueba `web/src/styles/contraste.test.ts` lee los valores de `tokens.css` con la función de `lib/ui/tokens.ts`, calcula la razón WCAG 2.x (luminancia relativa) y recorre estos pares.

**Pares de texto (4.5:1 como mínimo):**

| Texto | Fondos |
|---|---|
| `texto` | `marco`, `tarjeta`, `tarjeta-acento`, `control`, `retraso-bg`, `fondo-app` |
| `texto-2` | `marco`, `tarjeta`, `control` |
| `texto-tenue` | `marco`, `tarjeta`, `tarjeta-acento`, `control` |
| `blanco` | `acento`, `acento-hover`, `negro`, `texto-2` |
| `acento` | `marco`, `acento-suave` |
| `retraso` | `marco`, `tarjeta`, `retraso-bg` |
| `ok`, `riesgo`, `neutro`, `delta-positiva` | su `*-bg` |

**Pares no textuales (3:1 como mínimo):**

| Elemento | Fondos |
|---|---|
| `borde-control` | `marco`, `tarjeta`, `tarjeta-acento`, `control` |
| foco (`acento`) | `marco`, `tarjeta`, `tarjeta-acento`, `control`, `fondo-app` |
| borde con error (`retraso`) | `marco` |

Los pares de los componentes salen de sus mapas (`VARIANTES_BOTON`, `TONOS_CHIP`…). Si un componente nuevo usa un par que no está aquí, la prueba lo mide igual.

Combinaciones que fallan y la regla de superficies prohíbe: `texto-tenue` sobre `fondo-app` (4.43:1) y `borde-control` sobre `fondo-app` (2.87:1). `borde` sobre `marco` (1.27:1) es decorativo, nunca el único límite de un control.

### Teclado, objetivos y movimiento (R27, R28)

- Todos los controles son elementos nativos (`button`, `a`, `input` y `select`), así que el orden de tabulación es el del documento y no hay `tabindex` positivo.
- La prueba de R27 monta la muestra y recorre el foco con `user.tab()` de `@testing-library/user-event`, que es una dependencia nueva de desarrollo (MIT). Comprueba que:
  - el foco visita los controles en el orden del documento y vuelve al principio;
  - cada control tiene `min-h-11` y, si es cuadrado o con ícono, `min-w-11` o `size-11`.
- happy-dom no calcula CSS. Por eso las pruebas de estados visuales (hover, foco visible y movimiento) comprueban las clases de los tokens: `hover:bg-acento-hover`, `focus-visible:foco`, `motion-reduce:…`. El resultado en pantalla se verifica a mano en la muestra (entregable C11).

### Clerk: apariencia (R29)

- **Lectura de tokens:**
  - `web/src/lib/ui/tokens.ts` exporta `leerTokens(css)`, que devuelve el mapa de nombre a valor de `@theme`, y `valorDeToken(nombre)`.
  - Lee `tokens.css` con `import … from "../../styles/tokens.css?raw"`, que Vite y Vitest resuelven al texto del archivo.
  - `valorDeToken` lanza un error si el token no existe. Así una prueba falla, en vez de que Clerk reciba un valor vacío.
  - Solo lo importan el módulo de Clerk y las pruebas: el texto de `tokens.css` (unos 4 kB) viaja en el chunk de Clerk, no en el bundle principal.
- **Variables de Clerk:**

  | Variable de Clerk (`@clerk/react` 6.22.1) | Token |
  |---|---|
  | `colorPrimary` | `--color-acento` |
  | `colorPrimaryForeground` | `--color-blanco` |
  | `colorDanger` | `--color-retraso` |
  | `colorSuccess` | `--color-ok` |
  | `colorWarning` | `--color-riesgo` |
  | `colorForeground` | `--color-texto` |
  | `colorMutedForeground` | `--color-texto-tenue` |
  | `colorMuted` | `--color-control` |
  | `colorBackground` | `--color-marco` |
  | `colorInput` | `--color-marco` |
  | `colorInputForeground` | `--color-texto` |
  | `colorRing` | `--color-acento` |
  | `colorNeutral` | `--color-texto` |
  | `borderRadius` | `--radius-campo` |

- **Por qué más que el acento:**
  - el rojo por defecto de Clerk (`#EF4444`) da 3.76:1 sobre blanco, y sus mensajes de error en `/entrar` no llegan a AA;
  - con `colorDanger` en `retraso` (6.57:1) sí llegan;
  - las demás variables dejan el formulario de Clerk dentro de la paleta: Clerk calcula sus tonos intermedios a partir de estas bases.
- **`fontFamily` no se pasa:** el valor por defecto de Clerk es `inherit` y hereda Inter de la página.
- **`COLOR_ACENTO` deja de existir como literal.** La constante, si se conserva, se calcula con `valorDeToken`. La prueba de R4 falla si vuelve a aparecer un hexadecimal fuera de `tokens.css`.

### Carga aparte de Clerk (R30, R31)

- **`web/src/lib/auth/con-clerk.tsx` (nuevo):** contiene `ClerkProvider`, `ConSesion` (que sale de `aplicacion.tsx` sin cambios de lógica), `esMX` y la apariencia de R29. Es el único módulo de la app que importa `@clerk/react` y `@clerk/localizations`, además de la ruta `entrar.tsx`.
  - El componente de `entrar.tsx` ya va en su propio chunk (`autoCodeSplitting` del plugin del router), así que su `SignIn` no entra al bundle principal.
  - La prueba de R32 lo vigila.
- **`aplicacion.tsx`:** conserva sus exportaciones (`Aplicacion`, `LIMITE_DE_CARGA_DE_CLERK` y `PropsDeAplicacion`) y deja de importar Clerk de forma estática.
  - Usa `cargarClerk()`, que hace `import("./con-clerk")` una sola vez (promesa memorizada en el módulo) y guarda el módulo resuelto en una variable del módulo.
  - Si al montar el módulo ya está en memoria, renderiza en el mismo paso, sin esperar un ciclo.
  - Si no:
    - muestra `CargandoSesion` mientras llega;
    - si la promesa falla, muestra `FallaDeClerk` en seguida;
    - si la clave publicable falta, no llama a `cargarClerk()`.
- **Inyección para pruebas:** `PropsDeAplicacion` gana `cargarClerk?`, igual que ya tiene `recargar?`. Las pruebas de R30 y R31 pasan una promesa que no se resuelve, que falla o que se resuelve más tarde.
- **El límite de 10 s (R31 y migracion-auth-roles R33):**
  - el temporizador arranca al montar `Aplicacion` y se apaga cuando Clerk avisa que cargó (`isLoaded`);
  - `ConSesion` recibe el instante de montaje, o un aviso de vencido, en vez de arrancar su propio temporizador. Así el plazo incluye la descarga del chunk y no se suman dos plazos de 10 s.
- **Montaje común de las pruebas (R34):**
  - `usarEntornoDePrueba()` de `prueba/entorno.tsx` precarga el módulo con `beforeAll(() => cargarClerk())`;
  - con eso, las pruebas de migracion-auth-roles que comprueban de forma síncrona siguen pasando sin cambios;
  - el `vi.mock("@clerk/react", …)` de cada archivo también se aplica al `import()` de `con-clerk.tsx`, porque Vitest intercepta las importaciones dinámicas del mismo archivo de prueba.

### Presupuesto del bundle principal (R32), Inter en la salida (R5, R6) y la muestra fuera (R36)

- **Una prueba que construye:** `web/src/salida-del-build.test.ts`, en el entorno `node`, hace un solo `vite build` en un `beforeAll`, hacia una carpeta temporal, como `variables.test.ts`, y comprueba sobre la salida:
  - **R32:**
    - busca el chunk de entrada de `index.html` y suma los chunks que importa de forma estática, recursivamente: ese es el bundle principal;
    - falla si pasa de 500 000 bytes o si alguno de sus `moduleIds` contiene `/@clerk/`;
    - comprueba que algún chunk que no es del bundle principal contiene `@clerk/react`;
    - el mensaje dice el tamaño medido y los módulos de Clerk encontrados;
  - **R5:** lee el CSS de la salida y revisa sus `@font-face`, las URL de los `.woff2`, que esos archivos existan, `font-display`, el rango de `font-weight` y que `--font-sans` empiece por la familia de Inter;
  - **R6:** que `licencias/inter-OFL.txt` sea igual al archivo de licencia del paquete;
  - **R36:** que no haya `muestra.html` ni ningún chunk con módulos de `src/muestra/`.
- **Por qué 500 000 bytes:** es el número del criterio y el aviso de Vite (`chunkSizeWarningLimit`, 500 kB minificados), que se queda en su valor por defecto. Se mide sobre el código minificado, no comprimido, como lo mide Vite.
- **Choques:** si las dos pruebas que construyen (esta y la de R35 de migracion-auth-roles) chocan al correr en paralelo, por ejemplo al regenerar `routeTree.gen.ts`, se marcan para correr en serie dentro de su archivo o se agrupan. La causa se anota antes (`systematic-debugging`).

### La muestra (R35, R36)

- **Archivos:**
  - `web/muestra.html`, con `lang="es-MX"`, carga `web/src/muestra/main.tsx`;
  - `main.tsx` importa `styles.css` y la fuente, y monta `Muestra.tsx`;
  - `Muestra.tsx` agrupa cada componente con un `h2` y enseña sus variantes y estados, con un ejemplo largo de cada texto (R25).
- **Sin router, sin Clerk y sin API.** Usa `EnlaceBoton` con un router en memoria mínimo, solo dentro de la muestra.
- **Fuera de producción:**
  - `vite build` solo construye `index.html`, la entrada por defecto, y `vite.config.ts` no la cambia. `pnpm dev` sirve cualquier `.html` de la raíz de `web/`, así que la muestra se abre en `http://localhost:5173/muestra.html`;
  - el binario servirá `web/dist`, que no la tiene, y R36 lo comprueba;
  - no queda detrás de la sesión porque no existe en producción.
- **Para qué sirve:**
  - la verificación manual de C11 (foco, hover, contraste a ojo y movimiento);
  - la prueba de teclado de R27;
  - la referencia para las pantallas 7–10.
- **`Muestra.test.tsx`:** comprueba que cada variante y cada estado de cada componente aparecen, por rol y por nombre (R35), y sostiene R27.

### Pantallas que ya existen (R33, R34)

| Pantalla | Antes | Después |
|---|---|---|
| `CargandoSesion` | `div` con `aria-busy` y `min-h-dvh` | igual, sobre `bg-fondo-app`; sin botones, enlaces ni títulos (migracion-auth-roles R32) |
| `FallaDeClerk`, `FallaDeSesion` | `main` con un `p role="alert"` y un botón suelto | `PantallaDePaso` con `Aviso` de error y `Boton` «Reintentar» (principal) |
| `AvisoDeGrupo` | `main` con texto y un `Link` subrayado | `PantallaDePaso` con `Aviso` informativo y `EnlaceBoton` («Ir a Mis viajes» o «Ir a Inicio», principal) |
| `/entrar` | `main` centrado, aviso suelto y `SignIn` | `PantallaDePaso`, con el aviso de sesión vencida como `Aviso` de error encima de `SignIn` |
| `/sin-acceso` | título, texto y botón sueltos | `PantallaDePaso`, el `h1` en `titulo-pagina`, el texto y `Boton` «Cerrar sesión» (principal) |
| `/doble-factor` | título, texto y dos botones | igual que `/sin-acceso`, con «Activar doble factor» (principal) y «Volver a entrar» (borde) |
| Layouts (`MarcoDeUsuario`) | `header` con nombre y dos botones con borde | `MarcoApp` con la barra: nombre (`texto-2`), «Mi cuenta» (borde) y «Cerrar sesión» (texto) |
| `/inicio`, `/mis-viajes` | `h1` y «En preparación.» | `EncabezadoPagina` con el mismo título y el mismo texto |

- **Lo que no cambia:** los textos, los roles (`alert`, `link`, `button` y `heading`), los nombres accesibles, el orden de los controles y el comportamiento.
- **La prueba de R33,** `web/src/lib/auth/pantallas-existentes.test.tsx`, monta cada pantalla con el entorno de prueba y, para cada `button` y cada `a`, comprueba `focus-visible:foco` y `min-h-11`.

### Cómo se prueba

- **Vitest + Testing Library** en happy-dom (`// @vitest-environment happy-dom` en cada archivo, como en `lib/auth`), con `@testing-library/user-event` para el teclado.
- **Una prueba por componente y por estado,** con el R-id en el nombre: `describe("R10: Boton cargando", …)`.
- **Lo que se comprueba:**
  - atributos y roles: `disabled`, `aria-busy`, `aria-disabled`, `aria-invalid`, `aria-describedby`, `required` y `role`;
  - textos visibles;
  - que la acción se llame o no con clic, Enter y Espacio;
  - las clases de los tokens de cada variante.
- **Las pruebas sin DOM** (`tokens`, `valores-sueltos`, `contraste` y `salida-del-build`) corren en el entorno `node` por defecto.
- **Pruebas de migracion-auth-roles:** no cambian sus aserciones (R34). Si alguna necesitara otro cambio, se detiene la feature y se vuelve a la spec.

### Dependencias nuevas de `web/`

Todas con versión exacta (`--save-exact`), la estable más reciente el día de instalarlas, verificada en el registro de npm. Se agregan con `pnpm --dir web add` y se anotan en `docs/stack.md` §5. `bash scripts/stack-check` y `pnpm audit` deben pasar.

| Paquete | Tipo | Licencia | Para qué |
|---|---|---|---|
| `@fontsource-variable/inter` | dependencia | OFL-1.1 (fuente) · MIT (CSS) | Inter desde la salida del build (R5, R6) |
| `lucide-react` | dependencia | ISC | íconos (R11, R15, R17, R23) |
| `@testing-library/user-event` | desarrollo | MIT | teclado en las pruebas (R7, R9, R10, R27) |

### Coordinación con `migracion-lectura-viajes`

- Esa feature se hace en paralelo, en otra rama y otro worktree. Agrega `openapi-typescript` y `openapi-fetch` a `web/` y genera `web/src/lib/api/`.
- Esta feature no toca `web/src/lib/api/`, `api/`, `db/`, `compose*.yml` ni Docker.
- Las dos cambian `web/package.json` y `pnpm-lock.yaml`. La segunda en integrarse resuelve `package.json` a mano y regenera el lockfile con `pnpm install`, sin editarlo a mano.

### Seguridad (C8)

- No hay entradas externas nuevas.
- Inter deja de depender de un CDN: una petición menos a terceros, y la CSP de `migracion-convivencia-lectura` podrá tener `font-src 'self'`.
- Las tres dependencias nuevas quedan fijadas en el lockfile y las audita `pnpm audit` en cada `./init.sh`.

### Riesgos

- **La flecha «→» (U+2192)** de las rutas «Origen → Destino» no está en el subconjunto latin de Inter que publica Fontsource: se vería con la fuente del sistema. Si la muestra lo confirma, las pantallas usan el ícono `ArrowRight` de Lucide con `aria-hidden` y el texto «a» para el lector de pantalla. Lo deciden las pantallas, no esta feature.
- **happy-dom no calcula estilos:** el hover y el foco se prueban por clase y se ven a mano en la muestra (entregable C11) hasta que llegue Playwright.
- **El lockfile compartido** con `migracion-lectura-viajes` (ver «Coordinación»).

### Para las features siguientes

- **Un color, tamaño o radio nuevo** se agrega primero en visual-direction §3 y luego en `tokens.css`: la prueba de R1 exige que la tabla y el archivo coincidan. Cada par nuevo de texto y fondo entra a la prueba de contraste.
- **`pantalla-inicio`:**
  - crea el menú lateral como ranura de `MarcoApp` (72 px, íconos de Lucide de 20 px en botones de 44 × 44 y el activo en `acento-suave`), con los destinos de cada grupo;
  - mueve ahí «Mi cuenta» y «Cerrar sesión» si lo pide la referencia;
  - trae Playwright y las capturas.
- **Las pantallas que muestran el estado de un viaje** ponen en `web/src/lib/dominio/` el mapa de estado a texto y tono de `ChipEstado`.

## Archivos afectados

Web (presentación y sesión). Ninguno de `api/`, `db/` ni Docker.

- `web/src/styles/tokens.css`: los tokens, los reinicios y la utilidad `foco` (R1–R3).
- `web/src/styles.css`: la capa base (`color-scheme`, `body` y `b`/`strong`).
- `web/src/styles/valores-sueltos.ts` y `valores-sueltos.test.ts`: R4.
- `web/src/styles/tokens.test.ts`: R1–R3.
- `web/src/styles/contraste.test.ts`: R26.
- `web/src/lib/ui/tokens.ts`: lectura de tokens (R29), y lo usan también las pruebas.
- `web/src/lib/ui/Boton.tsx`, `EnlaceBoton.tsx`, `Campo.tsx`, `ChipEstado.tsx`, `Tarjeta.tsx`, `EncabezadoPagina.tsx`, `Aviso.tsx`, `MarcoApp.tsx` y `PantallaDePaso.tsx`, cada uno con su `.test.tsx`: R7–R25 y R28.
- `web/src/lib/auth/aplicacion.tsx`: la carga aparte de Clerk y el plazo desde el montaje (R30, R31).
- `web/src/lib/auth/con-clerk.tsx` (nuevo): `ClerkProvider`, `ConSesion` y la apariencia (R29).
- `web/src/lib/auth/pantallas.tsx`, `marco.tsx` y `guardas.tsx`: revestidos (R33).
- `web/src/lib/auth/prueba/entorno.tsx`: precarga del módulo de Clerk (R34).
- `web/src/lib/auth/carga-de-clerk.test.tsx` (R30, R31), `apariencia-de-clerk.test.tsx` (R29) y `pantallas-existentes.test.tsx` (R33).
- `web/src/routes/entrar.tsx`, `sin-acceso.tsx`, `doble-factor.tsx`, `_monitoreo/inicio.tsx` y `_cliente/mis-viajes.tsx`: revestidas (R33).
- `web/src/main.tsx`: importa la fuente (R5).
- `web/src/salida-del-build.test.ts`: R5, R6, R32 y R36.
- `web/muestra.html`, `web/src/muestra/main.tsx`, `Muestra.tsx` y `Muestra.test.tsx`: R27, R35.
- `web/public/licencias/inter-OFL.txt`: R6.
- `web/.oxlintrc.json`: plugin `jsx-a11y`.
- `web/package.json` y `pnpm-lock.yaml`: las tres dependencias.
- Documentos: `docs/visual-direction.md`, `docs/stack.md`, `docs/architecture.md`, `docs/conventions.md`, `docs/security.md` y `AGENTS.md` §9.4 (ver los entregables de [[requirements]]).

## Alternativas descartadas

- **Una regla de lint en vez de una prueba (R4):**
  - los plugins de JavaScript de oxlint siguen siendo experimentales;
  - `eslint-plugin-better-tailwindcss` pide ESLint, que no está en el stack;
  - una prueba de Vitest no agrega dependencias, es determinista y ya corre en `./init.sh` y en el CI.
- **Compilar con Tailwind en la prueba para detectar clases que no generan CSS:**
  - la API que lo permite (`__unstable__loadDesignSystem`) es interna y cambia entre versiones;
  - sacar los nombres de clase de JSX, de plantillas y de mapas de variantes es poco fiable.
- **Reiniciar todo el tema (`--*: initial`):** obliga a redefinir breakpoints, contenedores, curvas y animaciones sin ganar nada: esas escalas no son color, fuente, radio ni sombra.
- **Restringir también los tamaños de caja a la escala:** 44 px (objetivo táctil) y 72 px (menú) están fuera de ella y son medidas de layout, no espaciado.
- **Permitir opacidades sobre colores (`bg-acento/10`):** crean colores que no están en la tabla y cuyo contraste no se puede comprobar.
- **Inter desde Google Fonts o otro CDN:** visual-direction lo prohíbe.
- **Versionar los `.woff2` de la release de rsms/inter:**
  - se actualizan a mano y el lockfile no los verifica;
  - el archivo variable completo pesa unos 350 kB y no tiene subconjuntos por `unicode-range`.
- **`colorPrimary: "var(--color-acento)"` para Clerk:**
  - los tipos de `@clerk/react` 6.22.1 no documentan variables CSS;
  - Clerk calcula sus tonos a partir del valor;
  - si no lo entiende, vuelve a su color por defecto sin avisar.
- **`define` en `vite.config.ts` para inyectar el color:** pone lógica en la configuración y obliga a declarar un global. `?raw` deja la lectura en el código, donde se prueba.
- **`manualChunks` para Clerk sin `import()`:** el chunk se seguiría descargando al abrir la web, y el criterio pide `import()`.
- **Un plugin de Vite que haga fallar `vite build` por el tamaño:** duplicaría la prueba. El CI corre las pruebas en cada PR, y la prueba de R35 de migracion-auth-roles ya es el precedente de comprobar la salida del build desde Vitest.
- **La muestra como ruta del router detrás de la sesión:** la expondría en producción, necesitaría Clerk y la API, y cambiaría `routeTree.gen.ts`, que está versionado.
- **Storybook o Ladle para la muestra:** dependencias pesadas para nueve componentes.
- **Playwright en esta feature:** llega con `pantalla-inicio`. Instalar sus navegadores en el CI no se justifica para una muestra.
- **Otras familias de íconos** (Heroicons, Tabler): Lucide es el supuesto de visual-direction, tiene licencia ISC, íconos de trazo en una rejilla de 24 que se ven bien a 20 px y un paquete de React que se reduce en el build.
- **El menú lateral en esta feature:** hoy cada grupo tiene un solo destino (`/inicio` o `/mis-viajes`), y un menú de un solo destino no ayuda a navegar. Lo crea `pantalla-inicio`, con la referencia `01-inicio.jpg`.
- **El chip con punto de color:** el prototipo no lo usa, y el punto no agrega información al texto.
- **El mapa de estado a texto y tono dentro de `lib/ui`:** es del dominio (`lib/dominio`) y depende de los datos de `migracion-lectura-viajes`. Qué texto ve el cliente («Sin GPS» o «Verificando ubicación») lo decide su pantalla.
- **Marcar los campos opcionales en vez de los obligatorios:** el criterio pide el estado «requerido», y en las pantallas 7–10 casi no hay formularios. `migracion-portal-cliente` puede revisarlo con Planificar.
