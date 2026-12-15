---
feature: "sistema-de-diseno"
status: approved # draft | approved
tags: [harness, spec]
---

# Requisitos — [[sistema-de-diseno]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§5 y §7),
> los tokens, componentes, estados y prohibiciones de
> [[../../docs/visual-direction|visual-direction]] (§3, §5, §6, §8 y §9) y el
> detalle de [[../../docs/DISENO|DISENO]].
> Contexto: `feature_list.json` (id 6), incluido el criterio que se añadió al
> cerrar `migracion-auth-roles` (el acento de Clerk sale del token y Clerk va en
> un chunk aparte si el bundle principal pasa de 500 kB; hoy pesa 505 328 bytes,
> ver [[design]]), y [[../migracion-auth-roles/requirements|migracion-auth-roles]]
> R26–R35, cuyas pantallas esta feature reviste.

Esta feature es **solo web**: no toca `api/`, `db/`, Docker ni
`web/src/lib/api/` (que es de `migracion-lectura-viajes`, que se hace en
paralelo). Pone los tokens de visual-direction en código, sirve Inter desde la
salida del build, crea los componentes base en `web/src/lib/ui/`, carga Clerk
aparte y reviste con esos componentes las pantallas que ya existen, sin cambiar
su comportamiento.

## Términos

- **Token:** variable CSS de `web/src/styles/tokens.css`, dentro de `@theme` (Tailwind 4), que guarda un valor de visual-direction §3. Tailwind genera con ella sus clases: `--color-acento` da `bg-acento`, `text-acento`, etc.
- **Valor suelto:** un color, fuente, tamaño de texto, peso, radio, sombra o espaciado escrito fuera de `tokens.css`. Por ejemplo:
  - un literal (`#5B41F2`, `rgb(…)`, `hsl(…)`, `oklch(…)`);
  - un valor arbitrario de Tailwind (`bg-[#fff]`, `rounded-[10px]`, `text-[13px]`, `p-[13px]`, `[color:red]`);
  - una clase de la paleta o de las escalas por defecto de Tailwind (`bg-red-500`, `text-white`, `rounded-lg`, `rounded-full`, `text-sm`, `font-bold`, `shadow-md`);
  - una opacidad sobre un color (`bg-acento/10`);
  - un `style` en línea con color, fondo, borde, radio, fuente, tamaño de texto o sombra.
- **Bundle principal:** el JavaScript que el navegador descarga al abrir la web antes de cualquier `import()`: el chunk de entrada de `index.html` más los chunks que este importa de forma estática.
- **Foco visible:** contorno sólido de 2 px en `--color-acento`, separado 2 px del control, que aparece con `:focus-visible` (utilidad `foco` de `tokens.css`).
- **Muestra:** página interna de desarrollo, `/muestra.html` en `pnpm dev`, con cada componente en cada variante y estado. No llega a producción.

## Requisitos funcionales

### Tokens (`web/src/styles/tokens.css`)

- **R1**: THE SYSTEM SHALL definir en `tokens.css`, dentro de `@theme`, exactamente los tokens de la tabla «Color» de visual-direction §3, con sus valores, y reiniciar los colores de Tailwind con `--color-*: initial;`. Una prueba lee esa tabla del documento y `tokens.css`, y falla en estos casos:
  - a `tokens.css` le falta un token de la tabla;
  - un valor difiere (sin distinguir mayúsculas);
  - `tokens.css` define un color que la tabla no tiene.
- **R2**: THE SYSTEM SHALL definir la tipografía solo con tokens. `tokens.css` reinicia `--font-*`, `--font-weight-*` y `--text-*`, así que clases como `font-bold`, `font-serif` o `text-sm` no generan CSS. Define:
  - `--font-sans` con la familia variable de Inter que declara el paquete de la fuente («Inter Variable»), seguida solo de familias genéricas;
  - los pesos `--font-weight-normal` (400), `--font-weight-medium` (500) y `--font-weight-semibold` (600);
  - un tamaño por cada rol de visual-direction §3: `titulo-pagina`, `kpi`, `hora`, `titulo-tarjeta`, `seccion`, `cuerpo`, `cuerpo-chico` y `etiqueta`, con el interlineado, el tracking y el peso de la tabla de [[design]].
- **R3**: THE SYSTEM SHALL definir en `tokens.css` el espaciado, los radios, las sombras, el movimiento y el foco, y reiniciar `--radius-*`, `--shadow-*`, `--inset-shadow-*`, `--drop-shadow-*` y `--text-shadow-*`:
  - espaciado: `--spacing: 0.25rem`, de modo que las clases 1, 2, 3, 4, 5, 6 y 8 dan la escala de 4, 8, 12, 16, 20, 24 y 32 px;
  - radios: `--radius-marco` (28px), `--radius-tarjeta` (24px), `--radius-modal` (24px), `--radius-chip` (14px), `--radius-campo` (12px), `--radius-icono` (12px) y `--radius-pildora` (999px);
  - sombras: `--shadow-modal` y `--shadow-toast`, con los valores de [[design]];
  - movimiento: transición por defecto de 150 ms con curva `ease-out`;
  - foco: la utilidad `foco`, con el contorno descrito en «Términos».
- **R4**: IF un archivo de la web tiene un valor suelto THEN THE SYSTEM SHALL hacer fallar `pnpm test` con el archivo, la línea y el valor. La prueba recorre `web/src` y los `.html` de `web/`, salvo `styles/tokens.css`, las pruebas (`*.test.ts`, `*.test.tsx`), `lib/auth/prueba/` y `routeTree.gen.ts`. También falla en estos casos:
  - un espaciado fuera de la escala en `p-`, `m-`, `gap-` y `space-`: solo valen 0, 1, 2, 3, 4, 5, 6 y 8, y `auto` en márgenes;
  - un `var(--…)` de color, fuente, texto, radio o sombra que `tokens.css` no define.

  La prueba se comprueba a sí misma con un ejemplo de cada caso prohibido, que detecta, y uno de cada caso permitido, que deja pasar.

### Inter servida desde la salida del build

- **R5**: WHEN se construye la web THE SYSTEM SHALL servir Inter desde la propia salida del build:
  - los `@font-face` de la familia de Inter del CSS construido apuntan solo a archivos `.woff2` que están en `dist/assets/`, con rutas del mismo origen;
  - cada uno lleva `font-display: swap` y un rango de pesos que cubre de 400 a 600;
  - ningún archivo de la salida menciona otro origen de fuentes: ni `fonts.googleapis.com`, ni `fonts.gstatic.com`, ni otra URL `http(s)://` dentro de un `@font-face`;
  - `--font-sans` del CSS construido empieza por la familia de Inter.
- **R6**: WHEN se construye la web THE SYSTEM SHALL incluir `dist/licencias/inter-OFL.txt` con la licencia SIL Open Font License 1.1 de Inter, idéntica al archivo de licencia del paquete instalado.

### Componentes base (`web/src/lib/ui/`)

- **R7**: THE SYSTEM SHALL ofrecer `Boton` con las variantes de visual-direction §5:

  | Variante | Fondo | Texto | Borde | Al pasar el ratón |
  |---|---|---|---|---|
  | principal | `acento` | `blanco` | — | fondo `acento-hover` |
  | negro | `negro` | `blanco` | — | fondo `texto-2` |
  | borde | `marco` | `texto` | `borde-control` | fondo `control` |
  | texto | — | `texto-2` | — | fondo `control` |
  | destructivo | — | `retraso` | — | fondo `retraso-bg` |

  Todas van en píldora (`rounded-pildora`), con 44 px de alto como mínimo, texto `cuerpo-chico` en semibold y `type="button"` por defecto. Se activan con clic, Enter y Espacio.
- **R8**: WHEN un `Boton` o un `EnlaceBoton` recibe el foco con el teclado THE SYSTEM SHALL mostrar el foco visible en todas las variantes. Ningún componente de `lib/ui` quita el contorno (`outline-none`) sin poner el foco visible.
- **R9**: WHILE un `Boton` está deshabilitado THE SYSTEM SHALL:
  - usar el atributo `disabled`;
  - pintar fondo `control` y texto `texto-tenue` en todas las variantes, sin cambio al pasar el ratón;
  - no llamar a su acción con clic, Enter ni Espacio.
- **R10**: WHILE un `Boton` está cargando THE SYSTEM SHALL:
  - conservar su texto y su ancho, sin saltos de layout;
  - mostrar un indicador giratorio oculto al lector de pantalla (`aria-hidden`);
  - marcar `aria-busy="true"` y `aria-disabled="true"`;
  - seguir siendo enfocable;
  - no llamar a su acción con clic, Enter ni Espacio.
- **R11**: WHERE un `Boton` solo lleva ícono THE SYSTEM SHALL:
  - exigir su nombre accesible: la propiedad `etiqueta` es obligatoria en el tipo y se pone en `aria-label`;
  - medir 44 × 44 px;
  - dibujar el ícono de Lucide de 20 px con `aria-hidden`.
- **R12**: THE SYSTEM SHALL ofrecer `EnlaceBoton` para las acciones que navegan («Ir a Inicio» y, más adelante, «Ver viaje»). Es un enlace de TanStack Router (`<a href>`, rol `link`) con las mismas variantes, tamaño y foco visible que `Boton`.
- **R13**: THE SYSTEM SHALL ofrecer `Campo` con los tipos texto, fecha, hora, selección y búsqueda (`input` `text`, `date` y `time`, `select`, e `input` `search`). Cada uno tiene:
  - una etiqueta visible asociada al control, que lo encuentra por su texto (`getByLabelText`);
  - 44 px de alto como mínimo;
  - radio `campo` (píldora en búsqueda);
  - borde `borde-control`;
  - fondo `marco` (`control` en búsqueda);
  - texto `cuerpo` en `texto`;
  - placeholder en `texto-tenue`, que nunca sustituye a la etiqueta;
  - el foco visible.
- **R14**: WHERE un `Campo` tiene ayuda THE SYSTEM SHALL mostrarla bajo la etiqueta en `texto-tenue` y enlazarla al control con `aria-describedby`.
- **R15**: IF un `Campo` tiene error THEN THE SYSTEM SHALL:
  - mostrar el texto del error debajo del control, en `retraso` y precedido de un ícono con `aria-hidden`;
  - poner el borde del control en `retraso` y `aria-invalid="true"`;
  - añadir el id del error a `aria-describedby`, después del de la ayuda.

  Sin texto de error no hay estado de error: el color nunca va solo.
- **R16**: WHERE un `Campo` es obligatorio THE SYSTEM SHALL poner el atributo `required` en el control y mostrar «(obligatorio)» en la etiqueta, en `texto-tenue`.
- **R17**: WHERE un `Campo` es de búsqueda THE SYSTEM SHALL dibujar la lupa de Lucide con `aria-hidden` dentro del control. Su etiqueta puede quedar solo para el lector de pantalla (`sr-only`): el control conserva su nombre accesible y el rol `searchbox`.
- **R18**: WHILE un `Campo` está deshabilitado THE SYSTEM SHALL usar el atributo `disabled`, fondo `control` y texto `texto-tenue`.
- **R19**: THE SYSTEM SHALL ofrecer `ChipEstado` con los tonos `ok`, `riesgo`, `retraso` y `neutro`. Cada tono usa:
  - el fondo `*-bg` de su estado y el texto en su variante oscura (`ok`, `riesgo`, `retraso`, `neutro`);
  - forma de píldora y texto de 11 px en semibold, sin mayúsculas.

  La muestra enseña los cinco estados de visual-direction §5 con su tono: «En tiempo» (`ok`), «En riesgo» (`riesgo`), «Retraso» (`retraso`), «Sin GPS» y «En patio» (`neutro`).
- **R20**: IF el texto de un `ChipEstado` está vacío o solo tiene espacios THEN THE SYSTEM SHALL no dibujar el chip, para que ningún estado se comunique solo con color.
- **R21**: THE SYSTEM SHALL ofrecer `Tarjeta` con los tonos normal (fondo `tarjeta`) y acento (fondo `tarjeta-acento`), radio `tarjeta`, relleno de 20 px y sin sombra. Se dibuja como `section`, `article` o `div`, con el nombre accesible que reciba.
- **R22**: THE SYSTEM SHALL ofrecer `EncabezadoPagina` con estas partes:
  - el título en un `h1`, con `titulo-pagina` en peso 400, nunca en negrita;
  - una etiqueta opcional encima (`etiqueta`, en mayúsculas por CSS, en `texto-tenue`);
  - una descripción opcional debajo (`cuerpo`, en `texto-tenue`);
  - un espacio para acciones, a la derecha desde 1024 px y debajo del título en pantallas más angostas.
- **R23**: THE SYSTEM SHALL ofrecer `Aviso`, con su texto y un espacio para acciones, en dos tonos:
  - error: fondo `retraso-bg`, ícono en `retraso` con `aria-hidden` y `role="alert"`;
  - informativo: fondo `tarjeta`, sin rol de región viva.
- **R24**: THE SYSTEM SHALL ofrecer `MarcoApp` y `PantallaDePaso`:
  - `MarcoApp`, para los layouts: fondo `fondo-app` a toda la altura y, con 20 px de margen, el marco en `marco` con radio `marco`, una barra superior y el contenido;
  - `PantallaDePaso`, para las pantallas de paso: fondo `fondo-app` y el contenido centrado en un marco de ancho de lectura.
- **R25**: WHILE un texto no cabe en su espacio THE SYSTEM SHALL partirlo en líneas dentro de su contenedor, sin desbordarlo ni tapar otros elementos. Aplica al título, al texto de un botón, al de un chip, a la etiqueta de un campo y al nombre del usuario. La muestra incluye un ejemplo largo de cada uno.

### Accesibilidad

- **R26**: THE SYSTEM SHALL cumplir contraste AA con los valores de `tokens.css`. Una prueba calcula la razón de contraste WCAG 2.x de cada par de la tabla de [[design]] y falla, nombrando el par, en estos casos:
  - un par de texto y fondo que usan los componentes baja de 4.5:1;
  - un par no textual baja de 3:1 (el borde `borde-control` y el foco en `acento` sobre `marco`, `tarjeta`, `tarjeta-acento` y `control`, y el foco sobre `fondo-app`).

  Los pares de cada componente salen de sus propios mapas de variantes y tonos, no de una lista aparte.
- **R27**: WHEN se recorre la muestra con el teclado THE SYSTEM SHALL llevar el foco por cada control interactivo en el orden del documento:
  - sin `tabindex` positivo;
  - sin que ningún componente atrape el foco;
  - con cada control interactivo de 44 × 44 px como mínimo.
- **R28**: WHILE el sistema operativo pide menos movimiento (`prefers-reduced-motion`) THE SYSTEM SHALL quitar las transiciones de los componentes y detener el giro del indicador de `Boton` cargando: el cambio de color es inmediato y el indicador queda fijo.

### Clerk

- **R29**: WHEN la web monta Clerk THE SYSTEM SHALL pasarle en `appearance.variables` los valores de `tokens.css` según la tabla de [[design]]. Entre ellos van `colorPrimary` (`--color-acento`) y `colorDanger` (`--color-retraso`).
  - Los valores salen del texto de `tokens.css`, que Vite incluye al construir, sin repetir ninguno en el código.
  - `localization` sigue en `es-MX`.
  - Clerk hereda la fuente de la página (Inter).
- **R30**: WHEN se abre la web con `VITE_CLERK_PUBLISHABLE_KEY` THE SYSTEM SHALL cargar `@clerk/react` y `@clerk/localizations` con `import()`, en un chunk aparte del bundle principal.
  - Mientras ese chunk llega, se ve el espacio reservado con «Cargando tu sesión…» (migracion-auth-roles R32).
  - Sin la clave, la web avisa sin descargar ese chunk (migracion-auth-roles R33).
- **R31**: IF el chunk de Clerk no se puede descargar THEN THE SYSTEM SHALL mostrar en seguida «No se pudo conectar con el servicio de inicio de sesión. Vuelve a intentarlo en unos minutos.» con el botón «Reintentar».
  - IF pasan 10 s desde que se monta la web sin que Clerk termine de cargar (el chunk y su script) THEN THE SYSTEM SHALL mostrar el mismo aviso.
  - El límite de migracion-auth-roles R33 cuenta desde el montaje e incluye la descarga del chunk.
- **R32**: WHEN se construye la web THE SYSTEM SHALL dejar el bundle principal en 500 000 bytes de JavaScript minificado como máximo, sin ningún módulo de `@clerk/`. Una prueba construye la web y falla en estos casos, con el tamaño medido y los módulos de Clerk que encuentre:
  - el bundle principal pasa del límite o tiene un módulo de Clerk;
  - la salida no tiene un chunk con `@clerk/react`.

### Pantallas que ya existen

- **R33**: THE SYSTEM SHALL construir con los componentes de `lib/ui` las pantallas que ya existen, con los mismos textos, roles y nombres accesibles:
  - `/entrar`, `/sin-acceso` y `/doble-factor`, y los avisos de falla de Clerk, de falla de la sesión y de grupo: con `PantallaDePaso`, `Aviso`, `Boton` y `EnlaceBoton`;
  - `/inicio` y `/mis-viajes`: con `EncabezadoPagina`;
  - los layouts de monitoreo y de cliente: con `MarcoApp`, el nombre del usuario, «Mi cuenta» (variante borde) y «Cerrar sesión» (variante texto);
  - el espacio reservado de «Cargando tu sesión…»: sobre `fondo-app`.

  Una prueba monta cada pantalla y comprueba que cada botón y cada enlace tienen el foco visible y 44 px como mínimo.
- **R34**: THE SYSTEM SHALL pasar las pruebas de migracion-auth-roles (R26–R35) sin cambiar sus aserciones ni sus textos. Solo puede cambiar el montaje común de `web/src/lib/auth/prueba/entorno.tsx`, por ejemplo para precargar el chunk de Clerk.

### Muestra

- **R35**: WHEN se abre `/muestra.html` con `pnpm dev` THE SYSTEM SHALL mostrar, sin sesión ni Clerk, cada componente de `lib/ui` en cada variante y estado: normal, deshabilitado, cargando, con ayuda, con error, obligatorio y con texto largo. Usa textos del dominio («Guardar seguimiento», «Ver viaje», «Folio», «Unidad») y ningún dato de operación inventado (folios, horas, conteos).
- **R36**: WHEN se construye la web THE SYSTEM SHALL dejar la muestra fuera de la salida: ni `muestra.html` ni ningún chunk con módulos de `src/muestra/`.

## Entregables sin requisito EARS (los revisa el reviewer)

- **`docs/visual-direction.md` §3**, para que diga lo mismo que `tokens.css`:
  - en la tabla «Color», la fila `--color-blanco` (`#FFFFFF`), marcada «nuevo», para el texto y los íconos sobre `acento` y `negro`. Su contraste ya está en la tabla («blanco / acento», «blanco / negro»);
  - los radios en una tabla con sus tokens, con `--radius-campo` (12px, del campo del prototipo) marcado «nuevo»;
  - la tipografía con los nombres de sus tokens;
  - las sombras, el foco y la transición por defecto;
  - los reinicios de Tailwind ampliados (`--font-weight-*`, `--text-*` y las sombras);
  - la regla de superficies de [[design]]: ni texto `texto-tenue` ni controles con `borde-control` directamente sobre `fondo-app`;
  - la familia de íconos confirmada (Lucide, ISC): se quita el «supuesto».
- **`docs/stack.md` §5:** una fila con las dependencias nuevas de `web/` (la fuente, los íconos y `@testing-library/user-event`), con versión exacta y licencia.
- **`docs/architecture.md`:**
  - los componentes de `web/src/lib/ui/`;
  - el módulo de Clerk que se carga aparte en `web/src/lib/auth/`;
  - la muestra (`web/muestra.html` y `web/src/muestra/`).
- **`docs/conventions.md`:** una sección «Estilos de la web» con estas reglas:
  - solo tokens;
  - qué detecta la prueba de valores sueltos y dónde está;
  - un token nuevo se agrega primero en visual-direction y luego en `tokens.css`;
  - los íconos de Lucide se importan uno por módulo.
- **`AGENTS.md` §9.4:** en la línea de `cd web && pnpm dev`, que la muestra está en `/muestra.html`.
- **`docs/security.md`:** en el pendiente de la CSP, que Inter ya se sirve del propio origen (`font-src 'self'`).
- **`web/.oxlintrc.json`:** activa el plugin `jsx-a11y` de oxlint, y `pnpm lint` sigue en verde.
- **Verificación manual (CHECKPOINTS C11):** en la muestra, a 1440 y a 390 px, se comprueba lo que happy-dom no calcula:
  - el foco visible al recorrerla con Tab;
  - el cambio al pasar el ratón;
  - que ningún texto se sale de su contenedor;
  - el indicador quieto con `prefers-reduced-motion`.

  El resultado va a `progress/impl_sistema-de-diseno.md`.
- **Revisión con la skill `web-design-guidelines`** de `web/src/lib/ui/`, la muestra y las pantallas revestidas: cada hallazgo queda resuelto o justificado en `progress/review_sistema-de-diseno.md`.

## Fuera de alcance

- **Componentes que todavía no usa ninguna pantalla.** Cada uno llega con la primera feature que lo necesita, con estos tokens y en `lib/ui`:
  - `pantalla-inicio`: el menú lateral (hoy cada grupo tiene un solo destino), la barra superior completa (buscador con ⌘K, chip «Monitoreando N · M por aprobar» y campana), la fila de KPIs, la tarjeta de viaje destacado y la línea de avance;
  - `pantalla-despacho`: los filtros y segmentados;
  - `motor-reglas`: el panel de reglas, la acción propuesta, el modal de confirmación y el toast;
  - `mapa-en-vivo`: el mapa y la línea de tiempo por operador;
  - la tabla y el esqueleto de carga, cuando una pantalla los pida.
- **Qué estado de un viaje o de un tramo lleva qué texto y qué tono** (`web/src/lib/dominio/`): lo deciden las pantallas, que conocen los datos de `migracion-lectura-viajes`. `ChipEstado` recibe el tono y el texto.
- **Playwright,** las capturas a 1440 y 390 px y su comparación con `docs/referencia/`: llegan con `pantalla-inicio`, como dice `web/package.json`. Aquí, foco y hover se verifican a mano en la muestra (C11).
- **Servir `web/dist` desde el binario de Axum y la CSP:** llegan con `migracion-convivencia-lectura`. Esta feature deja Inter dentro de `web/dist`, que es lo que servirá el binario.
- **Precargar la fuente** (`<link rel="preload">`) y el modo oscuro (visual-direction: solo claro por ahora).
- **Cambiar el comportamiento de la sesión o de Clerk:** solo cambian su carga (aparte) y sus colores.
- **Las ilustraciones del prototipo** (`mapa-bajio.svg`, `tracto-caja.svg`): llegan con las pantallas que las usan.

## Preguntas para el humano

Ninguna. Todas las decisiones de esta spec son técnicas y van con su motivo en [[design]]:

- la prueba que impide valores sueltos;
- cómo se sirve Inter;
- Lucide como familia de íconos, que confirma el supuesto de visual-direction §3;
- los dos tokens nuevos (`--color-blanco` y `--radius-campo`), que no cambian ningún valor aprobado;
- la carga aparte de Clerk y su presupuesto;
- la muestra solo en desarrollo.

Ninguna cambia qué ve un cliente ni qué se migra: las pantallas que ya existen conservan sus textos y su comportamiento.

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-15) — aprobada por el leader con la aprobación general del humano del 2026-12-15 (AGENTS.md §3): solo trae decisiones técnicas (Lucide, tokens nuevos `--color-blanco` y `--radius-campo` sin cambiar valores aprobados, colores de Clerk desde los tokens); se le avisó al humano

Al aprobar: marca la casilla con la fecha y cambia `status: draft` por `status: approved` en el frontmatter.
