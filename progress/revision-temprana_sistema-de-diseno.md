# Revisión temprana — `sistema-de-diseno` (feature 6)

> Revisión de solo lectura del worktree
> `.claude/worktrees/agent-aed3332a928241dbd/` (rama `feat/sistema-de-diseno`),
> sobre el commit `53d848a` («Clerk en un chunk aparte… (R30, R31, R32)»),
> 26 commits sobre `main`. El HEAD se movió durante la revisión
> (`e6f35c0` → `53d848a`); el informe cubre `53d848a`. Quedaban cambios sin
> cometer en el worktree (pruebas de R33/R34) que no se revisan aquí.
> Método: `git log` / `git diff main...HEAD` / lectura de archivos. No corrí
> `pnpm test`, `pnpm build`, formateadores, Docker ni `./init.sh`, así que
> ningún «debe pasar» de abajo está ejecutado: son lecturas estáticas contra
> `specs/sistema-de-diseno/` (requirements + design), `docs/visual-direction.md`,
> `docs/DISENO.md`, el parche tracker de `.claude/skills/shadcn/SKILL.md`
> (primer bloque), `CHECKPOINTS.md` (C10, C11) y `progress/pantallas-componentes.md`.

## En resumen

Lo entregado está, en lo esencial, bien hecho: los tokens coinciden con la
tabla, los límites de shadcn se prueban, ninguna pantalla importa de
`lib/ui/shadcn/`, las dependencias instaladas son exactamente las de la tabla
de design (nada de `sonner`, Radix ni `tw-animate-css`), y cada prueba
entregada nombra su R-id. Los problemas son de tres clases: (1) la
trazabilidad no se actualizó tras los primeros commits, (2) tres detalles
visuales/de contrato que conviene corregir ahora que 7–10 van a construir
sobre estos componentes (indicador de destino activo, carga de `Boton` sin
ícono, prop `aviso` de `MarcoApp` que pide la 11), y (3) tamaños de ícono
fuera de la regla de visual-direction. R33/R34 y los entregables documentales
todavía no están: no son defectos de lo entregado, pero bloquean el cierre.

## Hallazgos

| Archivo:línea | Hallazgo | Requisito o regla | Severidad | Propuesta |
|---|---|---|---|---|
| `specs/sistema-de-diseno/traceability.md:17` (y tasks) | 36 filas en `pendiente` (R5–R28, R30–R36, R39–R43) pese a commits que entregan esos R-id (`35ca966` R7–R11, `67bceb5` R13–R18, `699893d` R24/R39–R41, `53d848a` R30–R32, etc.). Solo están marcados R1–R4, R29, R37 y R38 (commit `001c2af`, anterior a los componentes). En `tasks.md` solo esos 7 R tienen `[x]`. | Proceso SDD (actualizar trazabilidad tras cada commit); CHECKPOINTS C4/C5 | bloquea | Actualizar `traceability.md` y `tasks.md` con los hashes ya existentes en los mensajes de commit antes de seguir; es barato ahora y caro al cierre. |
| `web/src/lib/ui/MarcoApp.tsx:31` | `PropsDeMarcoApp` no tiene `aviso`. La 11 lo necesita: «`MarcoApp` gana la propiedad opcional `aviso?: ReactNode`, que pinta al principio del `main`, antes de los hijos» (`migracion-convivencia-lectura/design.md`; consume `useFase()` desde `MarcoDeUsuario`). Agregar la prop ahora es compatible hacia atrás; si no, la 11 tendrá que modificar un componente dueño de la 6. | `migracion-convivencia-lectura` R22–R24 y design §«EstadoDatos/MarcoApp»; reparto de piezas | importante | Agregar `aviso?: ReactNode` a `PropsDeMarcoApp` y pintarlo como primer hijo del contenedor del `main`, con una prueba en `MarcoApp.test.tsx`. |
| `web/src/lib/ui/MarcoApp.tsx:44` | El indicador del destino activo en escritorio va con `md:before:-left-4.5` (−18 px), pero en el riel el enlace va pegado al borde izquierdo: `nav` con `md:px-0`, `ul`/`li` sin centrar (`li` es `flex` en fila, el enlace `size-11` queda al inicio). El indicador caería fuera del riel, recortado por el viewport. La prueba (`MarcoApp.test.tsx:180`) solo comprueba que la clase existe. | R39; DISENO «Destino activo: indicador de 3 px pegado al borde izquierdo del riel»; visual-direction §4 | importante | Verificarlo en la muestra a 1440 px (C11) y corregir: centrar los destinos en el riel (`li` con `justify-center`) o poner el indicador en `before:left-0` del propio enlace. |
| `web/src/lib/ui/Boton.tsx:62` y `:85` | Cargando sin ícono: el `Spinner` va `absolute` (sin `inset-*`: su sitio estático en un flex centrado no está fijado) y el texto se pinta con `opacity-0`. Lo que pide la spec es que el indicador ocupe el lugar del ícono **o vaya antes del texto con ancho reservado**, conservando el texto visible. El lector de pantalla sí conserva el texto (la opacidad no lo oculta); a la vista, el botón en carga se lee como un botón vacío con un giro en un sitio impreciso. | R10; design «`Boton`: el `Spinner`… ocupa el lugar del ícono o va antes del texto con ancho reservado» | importante | Sin ícono: poner el `Spinner` en flujo antes del texto (sin `absolute` ni `opacity-0`), reservando su ancho; ajustar la prueba `R10` que hoy espera `absolute` (`Boton.test.tsx:169`). |
| `web/src/lib/ui/Campo.tsx:85` · `shadcn/native-select.tsx:24` · `shadcn/input-group.tsx:29` | Íconos de 20 px (`size-5`) en campos: la lupa de búsqueda y el chevron del `select`. La regla es 16 px en campos. | visual-direction §3 «Iconos» (20 botones/navegación, 16 campos/avisos/menús, 14 chips) | menor | `size-4` en la lupa y el chevron (y en el default del addon de `input-group`); afirmar el tamaño en las pruebas de R13/R17. |
| `web/src/lib/ui/Aviso.tsx:55` · `shadcn/alert.tsx:11` · `shadcn/dropdown-menu.tsx:70` | Íconos de 20 px en avisos y menús (`size-5` y `[&>svg]:size-5`): el ícono del `Aviso` y los de los elementos de menú (cuenta y «Más»). La regla es 16 px en avisos y menús. | visual-direction §3 «Iconos» | menor | `size-4` en `Aviso`/`alert` y en los ítems de menú; el disparador «Más» y los destinos del riel sí van a 20 px (son navegación/botón). |
| `web/src/styles/contraste.test.ts:108` | `paresDeLosComponentes` solo deriva pares de `Boton`, `ChipEstado`, `Tarjeta`, `Aviso`, el badge contador y el `button` de shadcn. R26 pide que los pares salgan de los mapas de **cada** componente (tracker y `cva` de shadcn): `Campo`/`Input`/`NativeSelect`/`FieldError`, `Avatar`, destinos, menú y tooltip no aportan mapa, así que un par malo nuevo en esas clases pasaría si tampoco está en la tabla de design. Hoy la tabla de design (47 pares) cubre los colores actuales, por eso no afirmo un contraste roto, solo una prueba incompleta. | R26 | importante | Exportar los mapas de clases de `Campo`/`Avatar` igual que `TONOS_*`, y derivar los pares de menú/tooltip/destinos de sus cadenas `cva`/constantes; o documentar en el design qué pares de la tabla cubren a cada componente sin mapa. |
| `web/src/lib/auth/marco.tsx:8` · `web/src/routes/_monitoreo/inicio.tsx` · `web/src/routes/_cliente/mis-viajes.tsx` | R33/R34 todavía no están entregados: los layouts siguen con el `header` propio (`MarcoDeUsuario` solo cambió `rounded-full` → `rounded-pildora`), las pantallas de paso siguen sin `PantallaDePaso`/`Aviso`/`Boton`, e `inicio`/`mis-viajes` conservan su propio `<main>`, que al envolverse en `MarcoApp` (cuyo `main#contenido` ya existe) anidaría un segundo `main`. No es un defecto de lo entregado (las tareas no están marcadas), pero hay que quitar ese `<main>` interno al revestir. | R33, R34 | importante | Al implementar R33: sustituir el `main` interno por `EncabezadoPagina` dentro del `main` de `MarcoApp`, como dice el design (tabla «Pantallas que ya existen»). |
| `web/.oxlintrc.json` (ausente) + documentos sin actualizar | Los entregables sin requisito EARS no están en el diff: faltan `web/.oxlintrc.json` con `jsx-a11y`, la fila de versiones/licencias en `docs/stack.md` §5, `docs/architecture.md`, la sección «Estilos de la web» en `docs/conventions.md`, la nota CSP en `docs/security.md`, `AGENTS.md` §9.4, y los archivos de verificación manual C11 (`progress/impl_…`, `progress/review_…`). | Requisitos, «Entregables sin requisito EARS»; CHECKPOINTS C10/C11 | importante | Hacerlos al cerrar R33/R34: son el cierre de la feature, no de cada componente. Sin correrlos aquí no puedo afirmar C10 (formato) ni C11 (verificación manual a 1440/1024/768/390): quedan como pendientes del implementer/reviewer. |
| `web/src/muestra/Muestra.test.tsx:175` · `web/src/lib/ui/texto-largo.test.tsx:55` | R27 mide el objetivo de 44 px buscando la clase (`min-h-11`/`size-11`) en el `className`, y R25 comprueba la presencia de `wrap-break-word` en un antecesor. happy-dom no calcula layout, así que ambas pruebas demuestran la intención, no la geometría: un control con la clase pero con `px-0` y sin texto visible, o una palabra larguísima sin espacios, pasarían. El propio design lo reconoce y lo pasa a verificación manual en la muestra. | R25, R27; CHECKPOINTS C11 | menor | Mantener las pruebas y cumplir la verificación manual de R35/C11 en la muestra a 390 y 1440 px (foco visible, riel/barra sin tapar, nada desborda), dejándola registrada en `progress/impl_sistema-de-diseno.md`. |
| `web/src/lib/ui/MarcoApp.tsx:96` | En el menú «Más», el nombre accesible del destino con contador se compone yuxtaponiendo elementos (`Incidencias` + `9 sin cerrar`), sin el separador que R39 exige en el riel («Incidencias, 9 sin cerrar»). La prueba lo consagra (`MarcoApp.test.tsx:255`: `"Incidencias9 sin cerrar"`). | R39 | menor | Darle al `DropdownMenuLinkItem` un `aria-label` con la misma forma que el enlace del riel, o un separador `aria-hidden` entre nombre y contador. |
| `web/src/lib/ui/Boton.tsx:81` · `web/src/lib/ui/EnlaceBoton.tsx:50` | Los íconos dentro de botón/enlace no llevan `data-icon="inline-start"`, que es la regla crítica del skill de shadcn para íconos en `Button`. Aquí el CSS propio (`gap-2` + `[&_svg]:size-5` en `buttonVariants`) resuelve tamaño y espacio, así que hoy no se ve nada roto; pero al actualizar un componente generado con `--diff` el CLI espera ese atributo. | `.claude/skills/shadcn/SKILL.md`, «Icons in `Button` use `data-icon`» | menor | Pasar `data-icon="inline-start"` al renderizar el ícono en `Boton` y `EnlaceBoton` (y al `Spinner` en carga). |
| `web/src/lib/ui/shadcn/dropdown-menu.tsx:42` · `shadcn/tooltip.tsx:43` | Quedan del material generado: `z-50` manual en los popups (el skill dice no poner `z-index` manual en overlays; el `Positioner` ya lleva `isolate z-50`) y tamaños de contenedor por defecto de Tailwind (`max-w-72`, `min-w-48`, `max-w-xs`, `max-w-prose` en `PantallaDePaso.tsx:11`) que no están en la tabla de tokens. El design conserva los contenedores de Tailwind a propósito, así que no lo cuento como valor suelto de color/radio/sombra; sí conviene dejar constancia. | Skill shadcn («No manual `z-index`»); R3 (contenedores conservados) | menor | Quitar el `z-50` duplicado de los popups; si `max-w-prose`/`max-w-xs` quedan, anotarlo como excepción del design en `docs/conventions.md` al cerrarlo. |
| `web/components.json:22` | Declara `menuColor`/`menuAccent` (y `baseColor: neutral`) que la spec no contempla; R37 no los comprueba. Hoy no afectan a nada generado salvo los menús futuros que copie el CLI, que podrían traer colorines (el design prohíbe agregar componentes sin adaptar). | R37; design «`web/components.json`» | menor | Dejarlos solo si el CLI los exige; si no, quitarlos del `components.json` versionado para que el próximo `shadcn add` no siembre colores fuera de los alias. |
| `web/src/lib/ui/Campo.tsx:53` | Los ids generados conservan los dos puntos de `useId` (`:r0:control`), válidos en HTML y en `aria-describedby`, pero incómodos para selectores CSS (`#…` necesita escape) en pruebas futuras de las pantallas 7–10. | R13–R15 (asociación por id); convención de ids del design | menor | Sanitizar el id (`useId().replace(/:/g, "")`) al componer `idControl/idAyuda/idError`. |

## Lo que sí cuadra (verificado por lectura)

- **Tokens (R1–R3):** `tokens.css` tiene exactamente los colores y alias de
  visual-direction §3, los ocho roles con su valor de celular en
  `@media (width < 48rem)`, los tres pesos y ningún otro, y los reinicios de
  paleta/escalas. La prueba lee las tablas del documento, no una copia.
- **Componentes de shadcn tematizados:** ningún archivo generado conserva
  clases semánticas (`bg-primary`, `ring-*`…), `dark:`, opacidades sobre
  colores, `shadow-sm` ni animaciones de entrada; todos traen su comentario
  «Adaptado a tracker» como pide el design. El coste es que `shadcn --diff`
  mostrará más ruido al actualizar: es la decisión documentada en cada
  cabecera, no un olvido.
- **Límites (R37/R4):** ninguna pantalla importa de `lib/ui/shadcn/` (solo
  `lib/ui/` lo hace, verificado por grep y por la prueba); `components.json`
  declara Base UI (`base-maia`), Lucide, `rsc: false`, alias correctos y sin
  registros. Sin valores sueltos en código no-test (solo quedan los nombres
  prohibidos escritos en comentarios de `tokens.css` y los ejemplos de las
  pruebas, que R4 excluye).
- **Dependencias:** exactamente la tabla del design (`shadcn` 4.24.1 en dev,
  `@base-ui/react`, `class-variance-authority`, `clsx`, `tailwind-merge`,
  `lucide-react`, `@fontsource-variable/inter`, `@testing-library/user-event`),
  todas fijadas y con el lockfile en el mismo cambio. Nada de `sonner`,
  `tw-animate-css`, Radix, `Sidebar`, `Chart` ni `form`.
- **Estados y accesibilidad por lectura:** `ChipEstado` exige ícono y no se
  dibuja sin texto; `Boton` solo-ícono exige `etiqueta` en el tipo; `Campo`
  enlaza ayuda/error con `aria-describedby` en orden y sin error no hay
  `aria-invalid`; `Aviso` pone `role="alert"`/`status` solo en el texto;
  el foco visible está en el `buttonVariants` base y en los controles de
  `lib/ui` (con la excepción buscada de `input-group`, que pasa el foco al grupo).
- **Contrato para 7–10:** `ChipEstado` (`tono`/`icono`/`children`), `Tarjeta`
  (`tono` normal/acento/hoja, `como`) y `EncabezadoPagina` (miga, título,
  descripción, `volver {a, etiqueta}`, `herramientas`) coinciden con lo que
  las specs 7–10 ya piden; `MarcoApp` recibe `destinos: Destino[][]` con
  contador opcional. La única pieza que falta para ese contrato es `aviso` (arriba).
- **Muestra (R35/R36):** la muestra no inventa datos (la prueba cuenta los
  dígitos del cuerpo: solo el `9` del contador), enseña los ocho estados de
  visual-direction §6 y queda fuera del build; el presupuesto de bundle
  (R32) se mide sobre los chunks reales con sus módulos.
