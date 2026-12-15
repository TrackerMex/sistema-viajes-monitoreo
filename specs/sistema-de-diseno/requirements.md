---
feature: "sistema-de-diseno"
status: approved # draft | approved
tags: [harness, spec]
---

# Requisitos — [[sistema-de-diseno]]

> **Revisada el 2026-12-15: prototipo nuevo y shadcn/ui (decisiones del humano en el chat).**
> La versión aprobada por delegación esa misma mañana queda reemplazada: la casilla de
> «Aprobación» vuelve a estar sin marcar. Resumen de cambios en
> `progress/spec_sistema-de-diseno-v2.md`.

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§5 y §7),
> los tokens, componentes, estados y prohibiciones de
> [[../../docs/visual-direction|visual-direction]] (§3 a §9, actualizada el 2026-12-15) y el
> detalle de [[../../docs/DISENO|DISENO]]. Referencia visual: `docs/referencia/capturas/`
> y el prototipo de `docs/referencia/prototipo/` (no es código para copiar).
> Contexto: `feature_list.json` (id 6), incluido el criterio que se añadió al
> cerrar `migracion-auth-roles` (el acento de Clerk sale del token y Clerk va en
> un chunk aparte si el bundle principal pasa de 500 kB; hoy pesa 505 328 bytes,
> ver [[design]]), y [[../migracion-auth-roles/requirements|migracion-auth-roles]]
> R26–R35, cuyas pantallas esta feature reviste.

Esta feature es **solo web**: no toca `api/`, `db/`, Docker ni
`web/src/lib/api/` (que es de `migracion-lectura-viajes`, que se hace en
paralelo). Pone los tokens de visual-direction en código, mapea a ellos el tema
de **shadcn/ui**, sirve Inter desde la salida del build, crea los componentes base
en `web/src/lib/ui/` sobre los de shadcn (primitivas de Base UI), crea el marco de
la app con la estructura del prototipo nuevo (riel, barra inferior en celular,
encabezado y menú de la cuenta), carga Clerk aparte y reviste con todo eso las
pantallas que ya existen, sin cambiar su comportamiento.

## Términos

- **Token:** variable CSS de `web/src/styles/tokens.css`, dentro de `@theme` (Tailwind 4), que guarda un valor de visual-direction §3. Tailwind genera con ella sus clases: `--color-acento` da `bg-acento`, `text-acento`, etc.
- **Alias de shadcn:** variable semántica de shadcn/ui (`--color-primary`, `--color-muted-foreground`, `--radius`…) declarada en `tokens.css` como `var(--…)` de un token de tracker, según la tabla «Alias de shadcn/ui» de visual-direction §3. No lleva valor propio.
- **Componente de shadcn:** archivo que copia el CLI de shadcn a `web/src/lib/ui/shadcn/` (`button.tsx`, `dropdown-menu.tsx`…), adaptado a los tokens. Es código del proyecto.
- **Componente de tracker:** archivo `web/src/lib/ui/<NombreEnPascal>.tsx` con propiedades en español (`Boton`, `Campo`, `MarcoApp`…). Es lo único de `lib/ui` que usan las pantallas.
- **Valor suelto:** un color, fuente, tamaño de texto, peso, radio, sombra o espaciado escrito fuera de `tokens.css`. Por ejemplo:
  - un literal (`#5B41F2`, `rgb(…)`, `hsl(…)`, `oklch(…)`);
  - un valor arbitrario de Tailwind (`bg-[#fff]`, `rounded-[10px]`, `text-[13px]`, `p-[13px]`, `max-w-[1770px]`, `[color:red]`);
  - una clase de la paleta o de las escalas por defecto de Tailwind (`bg-red-500`, `text-white`, `rounded-lg`, `rounded-full`, `text-sm`, `font-bold`, `shadow-md`);
  - una opacidad sobre un color (`bg-acento/10`, `ring-ring/50`);
  - una variante `dark:`;
  - un `style` en línea con color, fondo, borde, radio, fuente, tamaño de texto o sombra.
- **Bundle principal:** el JavaScript que el navegador descarga al abrir la web antes de cualquier `import()`: el chunk de entrada de `index.html` más los chunks que este importa de forma estática.
- **Foco visible:** contorno sólido de 2 px en `--color-acento`, separado 2 px del control, que aparece con `:focus-visible` (utilidad `foco` de `tokens.css`).
- **Destino:** cada enlace de la navegación principal de un grupo (monitoreo o cliente), con nombre, ruta, ícono de Lucide y, opcionalmente, un contador.
- **Muestra:** página interna de desarrollo, `/muestra.html` en `pnpm dev`, con cada componente en cada variante y estado. No llega a producción.

## Requisitos funcionales

### Tokens y tema (`web/src/styles/tokens.css`)

- **R1**: THE SYSTEM SHALL definir en `tokens.css`, dentro de `@theme`, exactamente los tokens de la tabla «Color» de visual-direction §3, con sus valores, y reiniciar los colores de Tailwind con `--color-*: initial;`; y, dentro de `@theme inline`, exactamente los alias de color de la tabla «Alias de shadcn/ui», cada uno como `var(--color-<token>)` del token que dice la tabla, más `--radius` como `var(--radius-campo)` en `:root`. Una prueba lee las dos tablas del documento y `tokens.css`, y falla en estos casos:
  - a `tokens.css` le falta un token o un alias de las tablas;
  - un valor difiere (sin distinguir mayúsculas);
  - `tokens.css` define un color que ninguna tabla tiene;
  - un alias tiene un valor literal o apunta a un token que no está en la tabla «Color»;
  - `tokens.css` o `styles.css` tienen un bloque `.dark` o una variante `dark` personalizada.
- **R2**: THE SYSTEM SHALL definir la tipografía solo con tokens. `tokens.css` reinicia `--font-*`, `--font-weight-*` y `--text-*`, así que clases como `font-bold`, `font-serif` o `text-sm` no generan CSS. Define:
  - `--font-sans` con la familia variable de Inter que declara el paquete de la fuente («Inter Variable»), seguida solo de familias genéricas;
  - los pesos `--font-weight-normal` (400), `--font-weight-medium` (500) y `--font-weight-semibold` (600), y ningún otro;
  - un tamaño por cada rol de la tabla «Tipografía» de visual-direction §3 (`titulo-pagina`, `kpi`, `hora`, `titulo-tarjeta`, `seccion`, `cuerpo`, `cuerpo-chico` y `etiqueta`), con el tamaño «desde 768 px», el interlineado, el tracking y el peso de la tabla;
  - para cada rol cuyo tamaño de celular es distinto, la reasignación de la misma variable dentro de `@media (width < 48rem)`, con el valor de la tabla.

  Una prueba compara `tokens.css` con la tabla y falla si un valor difiere, si falta un rol o si algún tamaño usa `clamp(`, `vw` o `vh`.
- **R3**: THE SYSTEM SHALL definir en `tokens.css` el espaciado, los radios, las sombras, el ancho de la página, el movimiento, el foco y el trazo de los íconos, y reiniciar `--radius-*`, `--shadow-*`, `--inset-shadow-*`, `--drop-shadow-*` y `--text-shadow-*`:
  - espaciado: `--spacing: 0.25rem`, de modo que las clases 1, 2, 3, 4, 5, 6 y 8 dan la escala de 4, 8, 12, 16, 20, 24 y 32 px;
  - radios: exactamente los de la tabla de radios de visual-direction §3 (`tarjeta`, `modal`, `chip`, `campo`, `icono` y `pildora`), con sus valores;
  - sombras: exactamente `--shadow-flotante`, `--shadow-modal` y `--shadow-toast`, con los valores de visual-direction §3;
  - `--container-pagina: 110rem`;
  - medidas del marco como espaciados con nombre: `--spacing-riel: 5rem` (ancho del riel) y `--spacing-barra-inferior: 4rem` (alto de la barra inferior sin el área segura), y las utilidades que suman el área segura del teléfono (`env(safe-area-inset-bottom)`);
  - movimiento: transición por defecto de 150 ms con curva `ease-out`;
  - foco: la utilidad `foco`, con el contorno descrito en «Términos»;
  - íconos: trazo de 1.75 en todos los íconos de Lucide.
- **R4**: IF un archivo de la web tiene un valor suelto THEN THE SYSTEM SHALL hacer fallar `pnpm test` con el archivo, la línea y el valor. La prueba recorre `web/src` (incluido `lib/ui/shadcn/`) y los `.html` de `web/`, salvo `styles/tokens.css`, las pruebas (`*.test.ts`, `*.test.tsx`), `lib/auth/prueba/` y `routeTree.gen.ts`. También falla en estos casos:
  - un espaciado fuera de la escala en `p-`, `m-`, `gap-` y `space-`: solo valen 0, 1, 2, 3, 4, 5, 6 y 8, `auto` en márgenes y los espaciados con nombre que define `tokens.css` (`riel`, `barra-inferior`);
  - un `var(--…)` de color, fuente, texto, radio o sombra que `tokens.css` no define;
  - el verde lima del logo (`C2F649`, sin distinguir mayúsculas) en `web/src`, `web/public` o los `.html` de `web/`, salvo en `web/public/marca/tracker.svg`.

  La prueba se comprueba a sí misma con un ejemplo de cada caso prohibido, que detecta, y uno de cada caso permitido, que deja pasar.
- **R37**: THE SYSTEM SHALL mantener los componentes de shadcn dentro de sus límites. Una prueba falla, con el archivo y la línea, en estos casos:
  - `web/components.json` no existe, no declara Base UI como biblioteca de primitivas (el campo `base` en `base`, o un `style` que empieza por `base-`, según lo que escriba la versión fijada del CLI), su `iconLibrary` no es `lucide`, `rsc` no es `false`, el alias `ui` no es `@/lib/ui/shadcn`, el de `utils` no es `@/lib/utils`, o declara algún registro en `registries` (solo vale el oficial, que no se declara);
  - una clase de color semántica de shadcn (`primary`, `primary-foreground`, `secondary`, `secondary-foreground`, `muted`, `muted-foreground`, `accent`, `accent-foreground`, `destructive`, `background`, `foreground`, `card`, `card-foreground`, `popover`, `popover-foreground`, `border`, `input` o `ring` detrás de una utilidad de color) aparece fuera de `web/src/lib/ui/shadcn/`;
  - un archivo fuera de `web/src/lib/ui/` importa de `lib/ui/shadcn/`.
- **R38**: THE SYSTEM SHALL ofrecer `cn()` en `web/src/lib/utils.ts`, que une clases con `clsx` y resuelve choques con `tailwind-merge` configurado con los tokens de tracker:
  - `cn("text-cuerpo", "text-texto-tenue")` conserva las dos clases (tamaño y color no chocan);
  - `cn("text-cuerpo", "text-etiqueta")` deja `text-etiqueta`;
  - `cn("bg-control", "bg-acento")` deja `bg-acento`;
  - `cn("rounded-campo", "rounded-pildora")` deja `rounded-pildora`;
  - `cn("shadow-flotante", "shadow-modal")` deja `shadow-modal`.

  Una prueba comprueba esos casos y que los nombres de tamaños de texto, colores, radios y sombras que conoce la configuración son exactamente los que define `tokens.css`.

### Inter servida desde la salida del build

- **R5**: WHEN se construye la web THE SYSTEM SHALL servir Inter desde la propia salida del build:
  - los `@font-face` de la familia de Inter del CSS construido apuntan solo a archivos `.woff2` que están en `dist/assets/`, con rutas del mismo origen;
  - cada uno lleva `font-display: swap` y un rango de pesos que cubre de 400 a 600;
  - ningún archivo de la salida menciona otro origen de fuentes: ni `fonts.googleapis.com`, ni `fonts.gstatic.com`, ni otra URL `http(s)://` dentro de un `@font-face`;
  - `--font-sans` del CSS construido empieza por la familia de Inter.
- **R6**: WHEN se construye la web THE SYSTEM SHALL incluir `dist/licencias/inter-OFL.txt` con la licencia SIL Open Font License 1.1 de Inter, idéntica al archivo de licencia del paquete instalado.

### Componentes base (`web/src/lib/ui/`)

- **R7**: THE SYSTEM SHALL ofrecer `Boton`, sobre el `button` de shadcn, con las variantes de visual-direction §5:

  | Variante | Fondo | Texto | Borde | Al pasar el ratón |
  |---|---|---|---|---|
  | principal | `acento` | `blanco` | — | fondo `acento-hover` |
  | negro | `negro` | `blanco` | — | fondo `texto-2` |
  | borde | `fondo` | `texto` | `borde-control` | fondo `control` |
  | texto | — | `texto-2` | — | fondo `control` |
  | enlace | — | `acento-hover` | — | subrayado |
  | destructivo | `fondo` | `retraso` | `retraso` | fondo `retraso-bg` |

  Todas van en píldora (`rounded-pildora`), con 44 px de alto como mínimo, texto `cuerpo-chico` en semibold y `type="button"` por defecto. Se activan con clic, Enter y Espacio. Ninguna variante de tamaño que exporta `lib/ui/shadcn/button.tsx` mide menos de 44 px.
- **R8**: WHEN un `Boton` o un `EnlaceBoton` recibe el foco con el teclado THE SYSTEM SHALL mostrar el foco visible en todas las variantes. Ningún componente de `lib/ui` (incluido `lib/ui/shadcn/`) quita el contorno (`outline-none`) sin poner el foco visible.
- **R9**: WHILE un `Boton` está deshabilitado THE SYSTEM SHALL:
  - usar el atributo `disabled`;
  - pintar fondo `control` y texto `texto-tenue` en todas las variantes, sin cambio al pasar el ratón y sin bajar la opacidad;
  - no llamar a su acción con clic, Enter ni Espacio.
- **R10**: WHILE un `Boton` está cargando THE SYSTEM SHALL:
  - conservar su texto y su ancho, sin saltos de layout;
  - mostrar el indicador giratorio (`spinner` de shadcn) oculto al lector de pantalla (`aria-hidden`);
  - marcar `aria-busy="true"` y `aria-disabled="true"`;
  - seguir siendo enfocable;
  - no llamar a su acción con clic, Enter ni Espacio.
- **R11**: WHERE un `Boton` solo lleva ícono THE SYSTEM SHALL:
  - exigir su nombre accesible: la propiedad `etiqueta` es obligatoria en el tipo y se pone en `aria-label`;
  - medir 44 × 44 px;
  - dibujar el ícono de Lucide de 20 px con `aria-hidden`.
- **R12**: THE SYSTEM SHALL ofrecer `EnlaceBoton` para las acciones que navegan («Ir a Inicio» y, más adelante, «Ver viaje»). Es un enlace de TanStack Router (`<a href>`, rol `link`) con las mismas variantes, tamaño y foco visible que `Boton`.
- **R13**: THE SYSTEM SHALL ofrecer `Campo`, sobre el `Field` de shadcn, con los tipos texto, fecha, hora, selección y búsqueda (`input` `text`, `date` y `time`, `select` nativo, e `input` `search`). Cada uno tiene:
  - una etiqueta visible asociada al control, que lo encuentra por su texto (`getByLabelText`);
  - 44 px de alto como mínimo;
  - radio `campo` (píldora en búsqueda);
  - borde `borde-control`;
  - fondo `fondo` (`control` en búsqueda);
  - texto `cuerpo` en `texto`;
  - placeholder en `texto-tenue`, que nunca sustituye a la etiqueta;
  - el foco visible.
- **R14**: WHERE un `Campo` tiene ayuda THE SYSTEM SHALL mostrarla bajo la etiqueta en `texto-tenue` y enlazarla al control con `aria-describedby`.
- **R15**: IF un `Campo` tiene error THEN THE SYSTEM SHALL:
  - mostrar el texto del error debajo del control, en `retraso` y precedido del ícono `CircleAlert` con `aria-hidden`;
  - poner el borde del control en `retraso`, `aria-invalid="true"` en el control y `data-invalid` en el `Field`;
  - añadir el id del error a `aria-describedby`, después del de la ayuda.

  Sin texto de error no hay estado de error: el color nunca va solo.
- **R16**: WHERE un `Campo` es obligatorio THE SYSTEM SHALL poner el atributo `required` en el control y mostrar «(obligatorio)» en la etiqueta, en `texto-tenue`.
- **R17**: WHERE un `Campo` es de búsqueda THE SYSTEM SHALL dibujar la lupa de Lucide con `aria-hidden` dentro del control (`input-group` de shadcn). Su etiqueta puede quedar solo para el lector de pantalla (`sr-only`): el control conserva su nombre accesible y el rol `searchbox`.
- **R18**: WHILE un `Campo` está deshabilitado THE SYSTEM SHALL usar el atributo `disabled` en el control y `data-disabled` en el `Field`, con fondo `control` y texto `texto-tenue`.
- **R19**: THE SYSTEM SHALL ofrecer `ChipEstado`, sobre el `badge` de shadcn, con los tonos `ok`, `riesgo`, `retraso`, `neutro` y `programado`. Cada chip:
  - usa el fondo `*-bg` de su tono y el texto en su variante oscura (`programado`: fondo `acento-suave` y texto `acento`);
  - exige un ícono de Lucide (la propiedad `icono` es obligatoria en el tipo), de 14 px y con `aria-hidden`, antes del texto;
  - va en píldora, con texto `etiqueta` en semibold, sin mayúsculas ni tracking.

  La muestra enseña los ocho estados de la tabla de visual-direction §6 con su tono y su ícono: «En tiempo», «En riesgo», «Con retraso», «Sin GPS», «En patio», «Programado», «Completado» y «Cancelado».
- **R20**: IF el texto de un `ChipEstado` está vacío o solo tiene espacios THEN THE SYSTEM SHALL no dibujar el chip, para que ningún estado se comunique solo con color.
- **R21**: THE SYSTEM SHALL ofrecer `Tarjeta`, sobre el `card` de shadcn, con los tonos normal (fondo `tarjeta`), acento (fondo `tarjeta-acento`) y hoja (fondo `fondo` con borde `borde`), radio `tarjeta`, relleno de 16 px y de 24 px desde 1024 px, y sin sombra. Se dibuja como `section`, `article` o `div`, con el nombre accesible que reciba.
- **R22**: THE SYSTEM SHALL ofrecer `EncabezadoPagina` con estas partes:
  - el título en un `h1`, con `titulo-pagina` en peso 500, nunca en semibold ni en negrita;
  - una miga opcional encima (`etiqueta`, en mayúsculas por CSS, en `texto-tenue`);
  - una descripción opcional debajo (`cuerpo`, en `texto-tenue`);
  - un «Volver» opcional antes del título: un `EnlaceBoton` solo con ícono (`ChevronLeft`), variante borde, con el nombre accesible que reciba («Volver a Viajes»);
  - un espacio para herramientas, a la derecha desde 1024 px y debajo del título en pantallas más angostas, en filas si no caben.
- **R23**: THE SYSTEM SHALL ofrecer `Aviso`, sobre el `alert` de shadcn, con su texto en `texto` y un espacio para acciones, en tres tonos:
  - error: fondo `retraso-bg`, ícono `CircleAlert` en `retraso` con `aria-hidden` y `role="alert"`;
  - informativo: fondo `tarjeta`, ícono `Info` en `texto-2` con `aria-hidden` y sin rol de región viva;
  - éxito: fondo `ok-bg`, ícono `CircleCheck` en `ok` con `aria-hidden` y `role="status"`.
- **R42**: THE SYSTEM SHALL ofrecer `Avatar`, sobre el `avatar` de shadcn, que muestra las iniciales del nombre que recibe, sin foto:
  - la primera letra de cada una de las dos primeras palabras, en mayúsculas (`toLocaleUpperCase("es-MX")`), sin contar espacios repetidos: «Ana Pérez» da «AP», «ángel  óscar ruiz» da «ÁÓ» y «Rosa» da «R»;
  - texto `texto-2` en semibold sobre `control`, en círculo (`rounded-pildora`);
  - el nombre completo como nombre accesible (`role="img"` con `aria-label`), salvo que sea decorativo (`aria-hidden`) porque el nombre ya está escrito al lado.

  IF el nombre está vacío o solo tiene espacios THEN THE SYSTEM SHALL mostrar el ícono `UserRound` con `aria-hidden` en vez de iniciales.
- **R43**: THE SYSTEM SHALL servir el logo de TrackerMex desde `web/public/marca/tracker.svg`, idéntico a `docs/referencia/prototipo/web/assets/tracker.svg`:
  - `web/index.html` lo declara como ícono de la página (`<link rel="icon" type="image/svg+xml" href="/marca/tracker.svg">`);
  - el componente `Logo` lo dibuja como `img` de 44 × 44 con `alt="TrackerMex"`, o con `alt=""` cuando va dentro de un enlace que ya se llama «TrackerMex» (el del riel).

### Marco de la app y pantallas de paso

- **R24**: THE SYSTEM SHALL ofrecer `MarcoApp` para los layouts con sesión y `PantallaDePaso` para las pantallas de paso:
  - `MarcoApp`: página en `fondo`, sin marco; un solo `nav` con nombre accesible «Navegación principal», que desde 768 px es un riel fijo a la izquierda de 80 px en `tarjeta` con borde derecho `borde`, y por debajo de 768 px una barra fija abajo en `fondo` con borde superior `borde`;
  - en el riel, de arriba abajo: el `Logo` dentro de un enlace al primer destino con nombre accesible «TrackerMex», los destinos y el menú de la cuenta; en la barra inferior, sin logo;
  - el contenido en un `main` con `id="contenido"`, que el riel y la barra no tapan;
  - antes de la navegación, el enlace «Ir al contenido» (a `#contenido`), primer elemento enfocable, visible solo con el foco;
  - `PantallaDePaso`: página en `fondo`, el `Logo` arriba (imagen, sin enlace) y el contenido centrado en un ancho de lectura.
- **R39**: WHEN `MarcoApp` recibe sus destinos THE SYSTEM SHALL dibujar cada uno como un enlace de TanStack Router:
  - con el nombre del destino como nombre accesible y su ícono de Lucide de 20 px con `aria-hidden`;
  - de 44 × 44 px como mínimo, radio `icono` y foco visible;
  - con un separador (`role="separator"`) entre grupos de destinos;
  - en el riel, con un tooltip con el nombre del destino al pasar el ratón y al recibir el foco, en `negro` y `blanco`.

  WHEN la ruta actual es la de un destino THE SYSTEM SHALL marcarlo con `aria-current="page"`, fondo `fondo`, ícono `acento` y un indicador de 3 px en `acento`; los demás llevan ícono `texto-2` y ningún indicador.

  WHERE un destino tiene contador THE SYSTEM SHALL mostrar el número en `blanco` sobre `retraso`, en píldora («99+» desde 100), y nombrar el enlace «<nombre>, <texto del contador>» («Incidencias, 9 sin cerrar»).
- **R40**: WHILE la pantalla mide menos de 768 px THE SYSTEM SHALL mostrar en la barra inferior todos los destinos si son 5 o menos; si son más, los 4 primeros y el botón «Más» (44 × 44, ícono `Ellipsis`), que abre un menú con los demás destinos; cada elemento del menú lleva al destino y mide 44 px de alto como mínimo. Desde 768 px no se ve «Más» y el riel muestra todos los destinos.
- **R41**: THE SYSTEM SHALL ofrecer el menú de la cuenta al pie del riel y al final de la barra inferior, sobre el `dropdown-menu` de shadcn:
  - el disparador es un botón de 44 × 44 con el `Avatar` del usuario (decorativo) y el nombre accesible «Menú de la cuenta»;
  - se abre con clic, Enter, Espacio y flecha abajo, y muestra el nombre del usuario (texto, no elemento de menú), «Mi cuenta» y «Cerrar sesión» como elementos del menú (`menuitem`) de 44 px de alto como mínimo;
  - el elemento resaltado lleva fondo `control` y el contorno de foco;
  - Esc lo cierra y devuelve el foco al disparador;
  - «Mi cuenta» y «Cerrar sesión» llaman a las acciones que recibe `MarcoApp`.
- **R25**: WHILE un texto no cabe en su espacio THE SYSTEM SHALL partirlo en líneas dentro de su contenedor, sin desbordarlo, truncarlo con «…» ni tapar otros elementos. Aplica al título y la miga, al texto de un botón, al de un chip, a la etiqueta de un campo, al nombre del usuario en el menú de la cuenta y al nombre de un destino en su tooltip y en el menú «Más». La muestra incluye un ejemplo largo de cada uno.

### Accesibilidad

- **R26**: THE SYSTEM SHALL cumplir contraste AA con los valores de `tokens.css`. Una prueba calcula la razón de contraste WCAG 2.x de cada par de la tabla de [[design]] (los alias de shadcn se resuelven a su token) y falla, nombrando el par, en estos casos:
  - un par de texto y fondo que usan los componentes baja de 4.5:1;
  - un par no textual baja de 3:1: el borde `borde-control` y el foco en `acento` sobre `fondo`, `tarjeta`, `tarjeta-acento` y `control`; el indicador del destino activo sobre `tarjeta` y `fondo`; el borde `retraso` sobre `fondo`.

  Los pares de cada componente salen de sus propios mapas de variantes y tonos (los de tracker y los `cva` de `lib/ui/shadcn/`), no de una lista aparte.
- **R27**: WHEN se recorre la muestra con el teclado THE SYSTEM SHALL llevar el foco por cada control interactivo en el orden del documento:
  - sin `tabindex` positivo;
  - sin que ningún componente atrape el foco (un menú abierto lo retiene hasta Esc, como manda su patrón, y lo devuelve al disparador);
  - con cada control interactivo de 44 × 44 px como mínimo.
- **R28**: WHILE el sistema operativo pide menos movimiento (`prefers-reduced-motion`) THE SYSTEM SHALL quitar las transiciones de los componentes y detener el giro del indicador de `Boton` cargando: el cambio de color es inmediato, menús y tooltips aparecen sin desplazamiento y el indicador queda fijo.

### Clerk

- **R29**: WHEN la web monta Clerk THE SYSTEM SHALL pasarle en `appearance.variables` los valores de `tokens.css` según la tabla de [[design]]. Entre ellos van `colorPrimary` (`--color-acento`, `#5B41F2`) y `colorDanger` (`--color-retraso`).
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
  - los layouts de monitoreo y de cliente: con `MarcoApp`, el destino que existe en cada grupo («Inicio», ícono `LayoutGrid`, en monitoreo; «Mis viajes», ícono `LayoutGrid`, en cliente) y el menú de la cuenta con el nombre del usuario, «Mi cuenta» y «Cerrar sesión»;
  - `/inicio` y `/mis-viajes`: con `EncabezadoPagina`, dentro del `main` de `MarcoApp`;
  - el espacio reservado de «Cargando tu sesión…»: sobre `fondo`, sin logo, títulos, enlaces ni botones.

  Una prueba monta cada pantalla y comprueba que cada botón y cada enlace tienen el foco visible y 44 px como mínimo.
- **R34**: THE SYSTEM SHALL pasar las pruebas de migracion-auth-roles (R26–R35) sin cambiar sus aserciones ni sus textos, con dos excepciones:
  - el montaje común de `web/src/lib/auth/prueba/entorno.tsx` puede cambiar, por ejemplo para precargar el chunk de Clerk;
  - `cerrar-sesion.test.tsx` abre el menú de la cuenta («Menú de la cuenta») antes de buscar el nombre del usuario y antes de cada clic, y busca «Mi cuenta» y «Cerrar sesión» con el rol `menuitem` (el menú del avatar es decisión del humano del 2026-12-15). Puede abrirlo con `user-event`. Lo que comprueba después de cada clic no cambia: la llamada a Clerk, la ruta `/entrar`, la caché vacía, que el nombre ya no se ve y que volver atrás no lo muestra.

  `entrar.test.tsx` no cambia: el acento de Clerk sigue siendo `#5B41F2`.

### Muestra

- **R35**: WHEN se abre `/muestra.html` con `pnpm dev` THE SYSTEM SHALL mostrar, sin sesión ni Clerk, cada componente de `lib/ui` en cada variante y estado: normal, deshabilitado, cargando, con ayuda, con error, obligatorio y con texto largo; y `MarcoApp` con siete destinos en dos grupos, uno activo y uno con contador, para ver el riel, la barra inferior con «Más» y el menú de la cuenta. Usa textos del dominio («Guardar seguimiento», «Ver viaje», «Folio», «Unidad», los nombres de destino de visual-direction §4) y ningún dato de operación inventado (folios, horas, KPIs); el único número es el del contador de ejemplo.
- **R36**: WHEN se construye la web THE SYSTEM SHALL dejar la muestra fuera de la salida: ni `muestra.html` ni ningún chunk con módulos de `src/muestra/`.

## Entregables sin requisito EARS (los revisa el reviewer)

- **`docs/visual-direction.md`:** ya actualizado el 2026-12-15 (tokens, alias de shadcn, tipografía, radios, sombras, layout, estados). Si al implementar hace falta un token más, se agrega primero ahí.
- **`docs/stack.md` §5:** en la fila «Componentes de interfaz» (la escribió el leader), las versiones exactas y las licencias de lo que se instale: `shadcn` (CLI, desarrollo), `@base-ui/react` (o el nombre que traiga el CLI), `class-variance-authority`, `clsx`, `tailwind-merge`, `lucide-react`, `@fontsource-variable/inter` y `@testing-library/user-event`.
- **`docs/architecture.md`:**
  - `web/src/lib/ui/` con sus dos capas: `shadcn/` (lo que copia el CLI, adaptado) y los componentes de tracker;
  - `web/src/lib/utils.ts` (`cn`) y `web/components.json`;
  - el módulo de Clerk que se carga aparte en `web/src/lib/auth/`;
  - la muestra (`web/muestra.html` y `web/src/muestra/`) y el logo (`web/public/marca/`).
- **`docs/conventions.md`:** una sección «Estilos de la web» con estas reglas:
  - solo tokens; qué detectan las pruebas de valores sueltos y de límites de shadcn, y dónde están;
  - un token nuevo se agrega primero en visual-direction y luego en `tokens.css`;
  - nombres de archivo: los componentes de shadcn conservan el nombre del CLI (`lib/ui/shadcn/button.tsx`) y los de tracker van en PascalCase (`lib/ui/Boton.tsx`); las pantallas solo importan los de tracker;
  - cómo se agrega o actualiza un componente de shadcn (`pnpm exec shadcn add …` desde `web/`, revisar el diff, adaptar, `--diff` antes de actualizar, nunca `--overwrite` sin revisar);
  - los íconos de Lucide se importan por nombre desde `lucide-react`.
- **`AGENTS.md` §9.4:** en la línea de `cd web && pnpm dev`, que la muestra está en `/muestra.html`.
- **`docs/security.md`:** en el pendiente de la CSP, que Inter ya se sirve del propio origen (`font-src 'self'`) y que Base UI trae un proveedor para el `nonce` de sus estilos en línea.
- **`web/.oxlintrc.json`:** activa el plugin `jsx-a11y` de oxlint, y `pnpm lint` sigue en verde (también sobre `lib/ui/shadcn/`).
- **Verificación manual (CHECKPOINTS C11):** en la muestra, a 1440, 1024, 768 y 390 px, se comprueba lo que happy-dom no calcula:
  - el foco visible al recorrerla con Tab, también dentro de los menús;
  - el cambio al pasar el ratón;
  - el riel desde 768 px y la barra inferior debajo, sin tapar el contenido y respetando el área segura;
  - el tooltip de los destinos con el ratón y con el foco;
  - que ningún texto se sale de su contenedor ni se trunca;
  - el indicador quieto y los menús sin desplazamiento con `prefers-reduced-motion`.

  El resultado va a `progress/impl_sistema-de-diseno.md`, con una comparación a ojo contra `docs/referencia/capturas/01-inicio.webp` y `16-movil-inicio.webp` del riel, la barra inferior y el encabezado.
- **Revisión con la skill `web-design-guidelines`** de `web/src/lib/ui/` (incluido `shadcn/`), la muestra y las pantallas revestidas: cada hallazgo queda resuelto o justificado en `progress/review_sistema-de-diseno.md`.

## Fuera de alcance

- **Componentes que todavía no usa ninguna pantalla.** Cada uno llega con la primera feature que lo necesita, sobre su componente de shadcn, con estos tokens y en `lib/ui`:
  - `pantalla-inicio`: el buscador con ⌘K / Ctrl K y su diálogo de resultados;
  - `pantalla-despacho`: los filtros, la tabla y la lista paginada;
  - `mapa-en-vivo`: el segmentado Mapa · Mixta · Lista;
  - `motor-reglas` y `enlace-publico-seguimiento`: el diálogo, el toast (de Base UI), el interruptor y la casilla;
  - `migracion-notificaciones`: la campana;
  - el esqueleto de carga, el vacío y el campo de texto largo, cuando una pantalla los pida.
- **Los compuestos del dominio** (fila de KPIs, tarjeta de viaje destacado con la imagen del tracto, línea de avance, panel de reglas, acción propuesta, cola de viajes, ficha de unidad, programado vs. real, cronograma por operador, mapa con marcadores y leyenda): llegan con su pantalla, según `docs/DISENO.md`.
- **Destinos que todavía no existen:** el riel recibe los destinos de cada grupo, pero esta feature solo tiene «Inicio» y «Mis viajes». Ayuda y Ajustes no se dibujan mientras no tengan destino. «Bitácora» llega con `pantalla-bitacora`. Monitoreo no tiene «Planificar viaje» ni «Nuevo viaje»: no crea viajes (decisión del humano del 2026-12-15).
- **Qué estado de un viaje o de un tramo lleva qué texto, tono e ícono** (`web/src/lib/dominio/`): lo deciden las pantallas, que conocen los datos de `migracion-lectura-viajes`, con la tabla de visual-direction §6. `ChipEstado` recibe el tono, el ícono y el texto.
- **TanStack Form y Zod:** llegan con el primer formulario (`migracion-portal-cliente` o `migracion-escritura-monitoreo`). `Campo` recibe lo que da un campo de TanStack Form (`name`, `value`, `onChange`, `onBlur` y el texto de error). No se instala react-hook-form ni el `form` de shadcn.
- **De shadcn no se instalan:** `sonner` (Base UI trae su toast), `tw-animate-css`, `Sidebar`, `Chart` ni `form`; ni registros de la comunidad ni `shadcn mcp init`.
- **Playwright,** las capturas a 1440 y 390 px y su comparación automática con `docs/referencia/capturas/`: llegan con `pantalla-inicio`, como dice `web/package.json`. Aquí, foco, hover y responsive se verifican a mano en la muestra (C11).
- **Servir `web/dist` desde el binario de Axum y la CSP:** llegan con `migracion-convivencia-lectura`. Esta feature deja Inter y el logo dentro de `web/dist`, que es lo que servirá el binario.
- **Precargar la fuente** (`<link rel="preload">`) y el modo oscuro (visual-direction: solo claro por ahora).
- **Cambiar el comportamiento de la sesión o de Clerk:** solo cambian su carga (aparte), sus colores y el lugar de «Mi cuenta» y «Cerrar sesión» (el menú de la cuenta).

## Preguntas para el humano

Ninguna nueva. La revisión aplica decisiones que el humano ya tomó en el chat el 2026-12-15:

- adoptar la estructura del prototipo nuevo (riel, barra inferior en celular, encabezado);
- shadcn/ui como base de los componentes;
- avatares con iniciales, sin fotos;
- el logo y el nombre «TrackerMex» (el lima solo en el logo);
- la imagen del tracto (no la usa esta feature: llega con la tarjeta de viaje destacado).

Las demás decisiones son técnicas y van con su motivo en [[design]]: los valores de los tokens no cambian (se quitan `fondo-app`, `marco`, `chip` y los `*-punto`, y se agrega la sombra `flotante`); la escala tipográfica fija con valor de celular; Base UI como primitivas; los alias de shadcn y sus límites; el menú de la cuenta en el avatar, que obliga a cambiar cómo `cerrar-sesion.test.tsx` llega a sus botones (R34). Ninguna cambia qué ve un cliente ni qué se migra: las pantallas que ya existen conservan sus textos y su comportamiento.

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-15) — aprobada por el leader con la aprobación general del humano del 2026-12-15 (AGENTS.md §3). Las decisiones de fondo las tomó el humano en el chat (prototipo nuevo, shadcn/ui, avatares con iniciales, imagen del tracto, logo TrackerMex); lo demás es técnico: Base UI con el estilo `maia`, alias de shadcn hacia los tokens, `lib/ui/shadcn/` con los nombres del CLI, R37–R43, y el cambio acotado de `cerrar-sesion.test.tsx` (R34). Las decisiones de negocio que sugiere el prototipo quedan fuera (STATUS.md). Se le avisó al humano

Aprobación anterior (2026-12-15, por el leader con la aprobación general del humano, AGENTS.md §3) reemplazada por esta revisión.

Al aprobar: marca la casilla con la fecha y cambia `status: draft` por `status: approved` en el frontmatter.
