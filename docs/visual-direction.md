---
harness: visual-direction # marca del harness: no la quites (init.sh solo lee este documento si la tiene)
status: approved      # pending | proposed | approved | skipped (el humano decidió no definirla) | not-applicable (sin interfaz)
direction: centro-de-control-claro
updated: 2026-12-15
---

# Dirección visual — tracker

> Documenta la dirección «Centro de control claro» con la **estructura del prototipo
> nuevo** (`docs/referencia/`: prototipo navegable y capturas en `docs/referencia/capturas/`),
> que el humano adoptó el 2026-12-15, y con **shadcn/ui** como base de los componentes.
> Del prototipo se toma la estructura; los valores de los tokens son los aprobados el
> 2026-12-11 (el prototipo los cambia en menos de ΔE 2.8, `progress/explorer_prototipo-nuevo.md`
> §7a) y las reglas de accesibilidad no bajan. Si el prototipo y este documento no
> coinciden, manda este documento. `docs/DISENO.md` tiene el detalle de cada componente;
> aquí van los tokens, las reglas y lo que el reviewer comprueba (C11).

## 1. Concepto

- **En una frase:** un centro de control claro y tranquilo: página blanca, un riel de íconos a la izquierda, tarjetas grandes y redondeadas en gris suave, y el color reservado para decir qué viaje está bien, en riesgo o con retraso.
- **Elemento memorable:** la **línea de avance por hitos**: el recorrido real en `texto`, lo que falta del programado punteado en `acento`, la unidad como círculo `negro` con su ícono en `blanco`, y un tramo con retraso en `retraso` siempre acompañado de su texto («+55 min»). Aparece en la tarjeta de viaje destacado, en el detalle y en el enlace público.

## 2. Direcciones consideradas

| Dirección | Idea | Decisión |
|---|---|---|
| Centro de control claro | Menú de íconos, tarjetas grandes, un solo acento, panel de acciones propuestas, con las reglas de color-estado de los `PRODUCT.md` legacy | **elegida** por el equipo en el kit (`docs/DISENO.md`), aprobada el 2026-12-11 |
| Estructura del prototipo nuevo | Sin marco: página blanca, riel fijo de 80 px con logo, barra inferior en celular, encabezado con miga, título y herramientas, fila de KPIs que filtra, Despacho en tres columnas, Seguimiento con modos Mapa · Mixta · Lista | **adoptada** por el humano el 2026-12-15, con los tokens y las reglas de este documento |
| Estilo actual de los legacy (Tailwind CDN, tablas densas) | Conservar el aspecto actual | descartada en el kit: es el que se quiere reemplazar |

## 3. Tokens

- **Archivo de tokens:** `web/src/styles/tokens.css`, dentro del `@theme` de Tailwind 4. Es el único lugar donde se escriben valores; el reviewer lo excluye al buscar valores sueltos.
- **Valores por defecto del framework:** desactivados con `--color-*: initial;` dentro de `@theme`, y lo mismo con `--font-*`, `--font-weight-*`, `--text-*`, `--radius-*`, `--shadow-*`, `--inset-shadow-*`, `--drop-shadow-*` y `--text-shadow-*`, para que no exista ningún color, fuente, tamaño, radio ni sombra fuera del sistema. Se conservan los breakpoints, `--spacing`, las curvas y los contenedores de Tailwind.
- **Nombres:** `--color-<token>` genera `bg-<token>`, `text-<token>`, `border-<token>`… (`--color-acento` → `bg-acento`).
- **Un token nuevo** se agrega primero aquí y después en `tokens.css`: una prueba de `sistema-de-diseno` exige que la tabla y el archivo coincidan.

### Color

| Token | Valor | Uso |
|---|---|---|
| `--color-fondo` | `#FFFFFF` | fondo de la página, la tarjeta «hoja», los campos, el botón con borde, menús, diálogos y los datos blancos dentro de una tarjeta (antes `marco` y `chip`) |
| `--color-tarjeta` | `#F5F5F7` | tarjetas grandes, el riel, el encabezado de una tabla |
| `--color-tarjeta-acento` | `#F1EEFE` | panel del motor de reglas, acciones propuestas, resumen de Planificar |
| `--color-control` | `#F2F2F5` | buscador, segmentados, avatar, hover de botones borde y texto y de filas, elemento resaltado de un menú, deshabilitado |
| `--color-borde` | `#E4E4E8` | bordes **decorativos**: hoja, tabla, riel, menús |
| `--color-borde-control` | `#878A92` | borde de campos, botón con borde, buscador, interruptor apagado y casillas (3:1 sobre `fondo`, `tarjeta`, `tarjeta-acento` y `control`) |
| `--color-separador` | `#ECECEF` | separadores (entre KPIs, filas, grupos del riel) |
| `--color-texto` | `#141417` | texto principal |
| `--color-texto-2` | `#3C3F45` | texto secundario, íconos del riel |
| `--color-texto-tenue` | `#686B73` | etiquetas, miga y contexto |
| `--color-acento` | `#5B41F2` | acción principal, foco, destino activo, lo **programado** (chip, restante de la línea de avance, marcador), «ahora» |
| `--color-acento-hover` | `#4330D0` | hover del acento; texto de la variante «enlace» |
| `--color-acento-suave` | `#EEEAFE` | fondo del chip «Programado» |
| `--color-acento-borde` | `#CFC6FB` | borde al pasar el ratón sobre una tarjeta elegible (decorativo: la tarjeta **elegida** usa `acento`) |
| `--color-negro` | `#141417` | botón negro («Revisar», «Ver viaje»), filtro activo, tooltip, toast |
| `--color-blanco` | `#FFFFFF` | texto e íconos sobre `acento`, `acento-hover`, `negro`, `retraso` (contador) y los marcadores del mapa |
| `--color-riesgo-bg` / `--color-riesgo` | `#FEF0C7` / `#B54708` | en riesgo |
| `--color-retraso-bg` / `--color-retraso` | `#FDECEA` / `#B42318` | con retraso, error, acción destructiva, contador |
| `--color-ok-bg` / `--color-ok` | `#DCFAE6` / `#067647` | en tiempo, completado, éxito |
| `--color-delta-positiva-bg` / `--color-delta-positiva` | `#D9F99D` / `#365314` | variación favorable de un KPI, solo con histórico real |
| `--color-neutro-bg` / `--color-neutro` | `#F2F2F5` / `#55585F` | sin GPS, en patio, cancelado, sin dato |
| `--color-velo` | `rgb(20 20 23 / 0.45)` | fondo detrás de diálogos modales |

**Cambios del 2026-12-15** (ningún valor cambió):

- se quitan `--color-fondo-app` (ya no hay marco sobre fondo gris) y `--color-marco`, que pasa a llamarse `--color-fondo`;
- `--color-chip` se une a `--color-fondo` (los dos eran `#FFFFFF` y blancos sobre tarjeta);
- se quitan `--color-riesgo-punto` (`#F79009`), `--color-ok-punto` (`#12B76A`) y `--color-retraso-punto` (`#D92D20`): sobre blanco, los de riesgo y ok daban 2.35 y 2.62:1 (por debajo de 3:1, también con un ícono blanco encima); el de retraso pasaba (4.83:1), pero se quita con los otros para que todos los estados sigan una sola regla y haya un solo rojo. Marcadores, leyendas, contadores y barras del cronograma usan el tono oscuro de cada estado, que pasa 3:1 sobre la página y deja el ícono blanco por encima de 4.5:1;
- se agrega `--color-blanco` (el blanco que ya se usaba sobre `acento` y `negro`, con nombre);
- el tono **programado** del chip usa colores que ya existían: `acento-suave` de fondo y `acento` de texto.

El verde lima `#C2F649` **solo vive en el logo** (§3 «Imágenes»): nunca es un token, un color de estado ni un color de interfaz.

Contraste comprobado (WCAG 2.x, luminancia relativa; medido con un script propio el 2026-12-15):

| Par | Contraste |
|---|---|
| texto / fondo · tarjeta · tarjeta-acento · control · acento-suave | 18.39 · 16.89 · 16.11 · 16.46 · 15.62:1 |
| texto / riesgo-bg · retraso-bg · ok-bg · neutro-bg | 16.20 · 16.08 · 16.51 · 16.46:1 |
| texto-2 / fondo · tarjeta · tarjeta-acento · control | 10.56 · 9.70 · 9.25 · 9.45:1 |
| texto-tenue / fondo · tarjeta · tarjeta-acento · control · acento-suave | 5.33 · 4.90 · 4.67 · 4.77 · 4.53:1 |
| blanco / acento · acento-hover · negro · texto-2 · retraso | 6.03 · 8.16 · 18.39 · 10.56 · 6.57:1 |
| acento / fondo · tarjeta · tarjeta-acento · acento-suave (chip programado) | 6.03 · 5.54 · 5.28 · 5.12:1 |
| acento-hover / fondo · tarjeta · tarjeta-acento · control (enlace) | 8.16 · 7.50 · 7.15 · 7.31:1 |
| retraso / fondo · tarjeta · tarjeta-acento · retraso-bg | 6.57 · 6.04 · 5.76 · 5.75:1 |
| ok / fondo · tarjeta · tarjeta-acento · ok-bg | 5.69 · 5.23 · 4.99 · 5.11:1 |
| riesgo / fondo · tarjeta · riesgo-bg | 5.43 · 4.98 · 4.78:1 |
| neutro / fondo · neutro-bg | 7.12 · 6.38:1 |
| delta-positiva / delta-positiva-bg | 7.48:1 |
| **No textuales (3:1)** | |
| borde-control / fondo · tarjeta · tarjeta-acento · control | 3.45 · 3.17 · 3.03 · 3.09:1 |
| acento (foco e indicador de activo) / fondo · tarjeta · tarjeta-acento · control · acento-suave | 6.03 · 5.54 · 5.28 · 5.40 · 5.12:1 |
| retraso (borde de error y del botón destructivo) / fondo | 6.57:1 |
| marcadores ok · riesgo · retraso · neutro · acento · negro / fondo | 5.69 · 5.43 · 6.57 · 7.12 · 6.03 · 18.39:1 |
| blanco (ícono del marcador) / ok · riesgo · retraso · neutro · acento · negro | 5.69 · 5.43 · 6.57 · 7.12 · 6.03 · 18.39:1 |
| borde / fondo · tarjeta; separador / fondo; acento-borde / fondo | 1.27 · 1.16; 1.18; 1.60:1: **solo decorativos**, nunca el único límite de un control ni la única señal de un estado |
| tarjeta · control · acento-suave / fondo | 1.09 · 1.12 · 1.18:1: un cambio de fondo **no basta** para marcar un estado (activo, elegido, pestaña): va con un indicador de 3:1 |

**Superficies:** el texto y los controles van sobre `fondo`, `tarjeta`, `tarjeta-acento`, `control`, `acento-suave` o un `*-bg`. Un par de texto y fondo que no esté en esta tabla se mide antes de usarlo.

### Alias de shadcn/ui

Los componentes que genera el CLI de shadcn usan sus variables semánticas. En `tokens.css` cada una es un **alias** de un token de tracker (`var(--…)`, nunca un valor): los colores dentro de `@theme inline` y `--radius` en `:root`:

| Variable de shadcn | Token de tracker | Nota |
|---|---|---|
| `--color-background` | `--color-fondo` | |
| `--color-foreground` | `--color-texto` | |
| `--color-card` / `--color-card-foreground` | `--color-tarjeta` / `--color-texto` | |
| `--color-popover` / `--color-popover-foreground` | `--color-fondo` / `--color-texto` | menús, tooltips claros, selects |
| `--color-primary` / `--color-primary-foreground` | `--color-acento` / `--color-blanco` | |
| `--color-secondary` / `--color-secondary-foreground` | `--color-control` / `--color-texto` | |
| `--color-muted` / `--color-muted-foreground` | `--color-control` / `--color-texto-tenue` | |
| `--color-accent` / `--color-accent-foreground` | `--color-control` / `--color-texto` | **`accent` de shadcn no es el `acento` de tracker**: es el gris del hover y del elemento resaltado de un menú |
| `--color-destructive` | `--color-retraso` | |
| `--color-border` | `--color-borde` | |
| `--color-input` | `--color-borde-control` | |
| `--color-ring` | `--color-acento` | |
| `--radius` | `--radius-campo` | radio base que algunos componentes leen directo |

Sin `--sidebar-*` ni `--chart-*`: no se usan el `Sidebar` ni el `Chart` de shadcn. Sin bloque `.dark`. Las clases semánticas de shadcn (`bg-primary`, `text-muted-foreground`, `border-input`…) **solo** aparecen en los archivos que genera el CLI (`web/src/lib/ui/shadcn/`); el resto del código usa los nombres de tracker. Los estados del dominio (`ok`, `riesgo`, `retraso`, `neutro`, programado) no tienen alias: son tokens de tracker también dentro de `lib/ui/shadcn/`.

### Tipografía

Inter (licencia SIL Open Font License 1.1), variable, servida desde la salida del build (sin CDN), con `font-display: swap`. Pesos **400, 500 y 600**; nada de 700 ni de pesos intermedios. Escala **fija**: cada rol es un token con un valor por breakpoint, sin `clamp` ni tamaños fluidos por selector. El valor de celular (debajo de 768 px) se declara en `tokens.css` reasignando la misma variable; la clase no cambia.

| Token | Desde 768 px | Celular | Interlineado | Tracking | Peso | Uso |
|---|---|---|---|---|---|---|
| `--text-titulo-pagina` | 2.5rem (40 px) | 1.875rem (30 px) | 1.1 | −0.05em | 500 | título de la página (`h1`) |
| `--text-kpi` | 2.25rem (36 px) | 1.5rem (24 px) | 1.1 | −0.05em | 500 | número de un KPI |
| `--text-hora` | 1.75rem (28 px) | 1.25rem (20 px) | 1.15 | −0.04em | 500 | horas grandes (cita, ETA), color según estado |
| `--text-titulo-tarjeta` | 1.625rem (26 px) | 1.375rem (22 px) | 1.2 | −0.035em | 500 | título de tarjeta, ruta «Origen → Destino», titular del panel de reglas, título de diálogo |
| `--text-seccion` | 1.0625rem (17 px) | 1.0625rem | 1.35 | −0.02em | 600 | encabezado de sección o de tarjeta chica |
| `--text-cuerpo` | 1rem (16 px) | 1rem | 1.5 | −0.011em | 400 | cuerpo, campos |
| `--text-cuerpo-chico` | 0.875rem (14 px) | 0.875rem | 1.45 | −0.006em | 400 | tablas, botones, líneas de contexto, tooltip |
| `--text-etiqueta` | 0.75rem (12 px) | 0.6875rem (11 px) | 1.3 | 0.04em | 500 | etiqueta y miga en MAYÚSCULAS (`uppercase` al usarla), `texto-tenue`; el chip de estado reutiliza el tamaño sin mayúsculas ni tracking |

- **Títulos grandes sin negrita:** `titulo-pagina`, `kpi`, `hora` y `titulo-tarjeta` van en 500, nunca en 600 ni más. El prototipo usa 480–510; 500 es el token más cercano.
- **Tracking negativo** solo en títulos y números grandes; en cuerpo y texto chico es el que recomienda Inter para su tamaño.
- **Mínimo:** 11 px (la etiqueta en celular). Nada más chico, ni en pantallas angostas.
- Botones y chips: `cuerpo-chico` y `etiqueta` en 600. `b` y `strong` van en 600.
- Horas y números en tablas con cifras tabulares (`tabular-nums`).

### Espaciado, forma y profundidad

- **Escala de espaciado:** 4, 8, 12, 16, 20, 24, 32 px (clases 1, 2, 3, 4, 5, 6 y 8). Lo del prototipo se redondea a ella:
  - entre tarjetas: 20 px desde 1024 px y 16 px debajo (el prototipo usa 18 y 14);
  - relleno de tarjeta: 24 px desde 1024 px y 16 px debajo (el prototipo, 18–30 fluido);
  - márgenes de la página: 32 px desde 1280 px, 24 px desde 768 px y 16 px en celular.
- **Radios:**

  | Token | Valor | Uso |
  |---|---|---|
  | `--radius-tarjeta` | 24px | tarjetas (normal, acento y hoja), mapa, ficha de unidad |
  | `--radius-modal` | 24px | diálogos |
  | `--radius-chip` | 14px | datos dentro de tarjetas, tarjetas de la cola, avisos, menús, toast |
  | `--radius-campo` | 12px | campos de texto, fecha, hora y selección; tooltip |
  | `--radius-icono` | 12px | destinos del riel y de la barra inferior, botones del mapa |
  | `--radius-pildora` | 999px | botones, filtros, chips de estado, buscador, segmentados, avatar, contador, barras del cronograma |

  El radio del marco (28 px) se quita con el marco.
- **Bordes y sombras:** superficies planas separadas por tono; ninguna tarjeta lleva sombra ni se eleva al pasar el ratón. Tres sombras, solo para lo que flota:

  | Token | Valor | Uso |
  |---|---|---|
  | `--shadow-flotante` | `0 4px 16px rgb(20 20 23 / 0.08), 0 1px 3px rgb(20 20 23 / 0.06)` | menús, tooltips, popovers y lo que flota sobre el mapa (burbujas, ficha flotante, leyenda, botones del mapa) |
  | `--shadow-modal` | `0 24px 60px rgb(20 20 23 / 0.25)` | diálogos |
  | `--shadow-toast` | `0 12px 30px rgb(20 20 23 / 0.25)` | toast |

- **Ancho máximo del contenido:** `--container-pagina` 110rem (1760 px).
- **Medidas del marco:** el riel mide 80 px de ancho (`--spacing-riel: 5rem`) y la barra inferior 64 px de alto (`--spacing-barra-inferior: 4rem`) más el área segura del teléfono. Son espaciados con nombre de `tokens.css`, no valores sueltos.
- **Medidas del mapa en vivo (20):** el mapa de seguimiento mide 520 px de alto (`--spacing-altura-mapa: 32.5rem`), su lista lateral 460 px (`--spacing-altura-lista: 28.75rem`), el buscador de unidades 220 px de ancho mínimo (`--spacing-ancho-buscador: 13.75rem`), la lista de unidades 20 rem (`--spacing-columna-unidades`), la ficha en Mixta 22 rem (`--spacing-columna-ficha`) y en Lista 24 rem (`--spacing-columna-ficha-lista`) y la leyenda flotante no pasa de `calc(100% - 16rem)` (`--container-leyenda-mapa`) para no tapar la atribución. Son medidas con nombre, no valores sueltos.
- **Foco:** contorno sólido de 2 px en `acento`, separado 2 px del control (utilidad `foco` de `tokens.css`, con `:focus-visible`). Dentro de un menú, el elemento resaltado lleva el mismo contorno hacia dentro. El anillo `#9f8eff` del prototipo no se usa (2.38–2.70:1).
- **Medidas con nombre de estructura** (utilidades de `tokens.css`, nunca valores arbitrarios en el componente): `rejilla-plantilla` (dos campos y el botón de la fila de plantilla al importar, `1fr 1fr auto` desde `lg`), `ancho-minimo-tabla` (34 rem: por debajo, la tabla de informe se desplaza dentro de su contenedor en vez de partir las celdas) y `ancho-minimo-dato` (8 rem en las columnas de folio y económico: un valor normal cabe en una línea y uno largo se parte sin truncar). Las fechas y horas de esas tablas unen fecha y hora con espacio duro (NBSP) para que no se partan entre sí.

### Movimiento

- **Duraciones y curvas:** 150 ms por defecto y 200 ms como máximo; `ease-out` al entrar y `ease-in` al salir.
- **Qué se anima:** el cambio de color de los controles; la aparición de menús y tooltips (solo opacidad); el diálogo y el toast (opacidad y 8 px de desplazamiento); el marcador elegido en el mapa; la entrada de una acción resuelta («Desvío aprobado · registrado en la bitácora»).
- **Qué no:** la entrada de cada página, tarjetas que se elevan o se mueven al pasar el ratón, botones que se encogen al pulsarlos, animaciones infinitas (salvo el indicador de cargando, que se detiene con `prefers-reduced-motion`).
- Se respeta `prefers-reduced-motion`: sin desplazamientos ni giros, solo cambio de opacidad. Un desplazamiento suave por JavaScript (`scrollIntoView`) también lo respeta.

### Iconos, imágenes y modo oscuro

- **Iconos:** Lucide (`lucide-react`, licencia ISC), una sola familia de trazo, con trazo de 1.75 en todos (el prototipo usa 1.8). Tamaños: 20 px en botones y navegación (objetivo de 44 × 44), 16 px en campos, avisos y menús, 14 px en chips. Siempre `aria-hidden` cuando hay texto o nombre accesible al lado. Un ícono de estado (§6) no se usa para otra cosa.
- **Logo:** «TrackerMex» con el logo del prototipo (`docs/referencia/prototipo/web/assets/tracker.svg`, 44 × 44: cuadro redondeado `#17161C`, «T» blanca y punto lima `#C2F649`), decisión del humano del 2026-12-15. En la web es un solo archivo, `web/public/marca/tracker.svg`, que sirve también de favicon; sus colores viven solo en ese archivo. `alt="TrackerMex"` (o `alt=""` dentro de un enlace que ya se llama «TrackerMex»). Mínimo 24 px; sin deformarlo, recolorearlo ni ponerle sombra.
- **Tractocamión:** `docs/referencia/prototipo/web/assets/tracto.webp` (1280 × 503, WebP con transparencia). **Procedencia:** imagen generada con ChatGPT para el equipo de TrackerMex; el humano aprobó usarla el 2026-12-15. No es la foto de una unidad real, no lleva logos ni marcas y no se presenta como la unidad del viaje. **Dónde:** solo donde la pone el prototipo, la tarjeta de viaje destacado (Inicio y detalle del viaje). Es ilustrativa: `alt=""`, porque la unidad, el operador y las horas ya están en texto; si la imagen está dentro de un botón, el nombre va en el botón («Ver ficha de la unidad TN-101»). Sin sombras, degradados ni zoom añadidos por CSS. La copia en `web/` la hace la feature que la usa.
- **Personas:** sin fotos. Avatares con **iniciales** (§5). `equipo.webp` del prototipo no se usa.
- **Mapa:** MapLibre con OpenFreeMap. Los colores del estilo base (terreno, agua, carreteras) viven en el estilo del mapa de `mapa-en-vivo`, en grises, sin colores de estado; rutas y marcadores usan los tokens.
- **Modo oscuro:** solo claro por ahora.

## 4. Layout y responsive

- **Breakpoints** (los de Tailwind): referencia de diseño a 1440 y 390 px; se revisa también a 768 y 1024 px.
  - debajo de 768 px (`md`): sin riel, barra inferior fija;
  - debajo de 1024 px (`lg`): las columnas se apilan en una;
  - de 1024 a 1280 px (`xl`): las pantallas de tres columnas pasan a dos (Despacho: cola y centro arriba, acciones propuestas abajo);
  - KPIs: seis columnas desde 1024 px, 3 × 2 debajo.
- **Página:** blanca (`fondo`), sin marco. El contenido ocupa el ancho disponible hasta `--container-pagina`, con los márgenes de §3.
- **Riel** (desde 768 px): fijo a la izquierda, 80 px de ancho, `tarjeta` con borde derecho `borde`.
  - Arriba el logo (enlace al inicio del grupo).
  - En medio la navegación: un destino por ícono, en botones de 44 × 44, con el nombre en un tooltip al pasar el ratón y con el foco. Un separador entre grupos de destinos.
  - Abajo, Ayuda y Ajustes **solo cuando tengan destino**, y el avatar del usuario, que abre el **menú de la cuenta** (nombre, «Mi cuenta» y «Cerrar sesión»).
  - Destino activo: fondo `fondo`, ícono `acento` y un indicador de 3 px en `acento` (5.54:1 sobre `tarjeta`), con `aria-current="page"`.
  - Contador (por ejemplo, incidencias sin cerrar): número en `blanco` sobre `retraso`, en píldora, sumado al nombre accesible del destino.
- **Barra inferior** (debajo de 768 px): fija abajo, `fondo` con borde superior `borde`, sin desenfoque. Los mismos destinos (íconos de 44 × 44) y el avatar con el menú de la cuenta; sin logo. Caben 5 destinos y el avatar; si el grupo tiene más, los 4 primeros y «Más», un menú con los demás. El contenido no queda tapado por la barra y la barra respeta el área segura del teléfono.
- **Encabezado de página:** a la izquierda, botón «Volver» opcional, miga o fecha en `etiqueta` (opcional) y el título; a la derecha, las herramientas de la pantalla (buscador con ⌘K / Ctrl K, acción principal, campana). Debajo de 1024 px las herramientas pasan bajo el título y se acomodan en filas. Las herramientas llegan con su feature.
- **Alineación:** a la izquierda; horas y números a la derecha en tablas, con cifras tabulares.
- **Navegación por grupo** (cada destino aparece cuando su feature existe):
  - **Monitoreo:** Inicio (`LayoutGrid`), Viajes (`Package`), Despacho (`Send`), Seguimiento en vivo (`MapPinned`) | Incidencias (`OctagonAlert`), KPIs, Informes, Importar, Papelera y Administración. «Bitácora» (`BookOpen`) llega con `pantalla-bitacora`. Monitoreo no tiene «Planificar viaje» ni «Nuevo viaje»: no crea viajes (decisión del humano del 2026-12-15).
  - **Cliente:** Mis viajes (`LayoutGrid`), Planificar viaje (`CalendarPlus`) | Unidades, Contactos e Informes.

## 5. Componentes base

Sobre **shadcn/ui** con primitivas de **Base UI** (`sistema-de-diseno`, design). El CLI copia cada componente a `web/src/lib/ui/shadcn/` y ahí se adapta a estos tokens y a §8; las pantallas usan los componentes de tracker de `web/src/lib/ui/`, que los envuelven con su API en español. El detalle de cada uno, con su base de shadcn, está en `docs/DISENO.md`.

| Componente | Base de shadcn | Variantes o tonos | Reglas |
|---|---|---|---|
| Botón | `button`, `spinner` | principal (`acento`), negro, borde, texto, enlace (`acento-hover`), destructivo (texto y borde `retraso`) | píldora, 44 px de alto como mínimo, `cuerpo-chico` en 600; nombra la acción; cargando sin perder el foco; deshabilitado con `control` y `texto-tenue`, nunca solo con opacidad |
| Botón de ícono | `button` (tamaño `icon`) | las mismas | 44 × 44, ícono de 20 px, nombre accesible obligatorio |
| Campo | `field`, `input`, `native-select`, `input-group` | texto, fecha, hora, selección, búsqueda | etiqueta visible; borde `borde-control`, radio `campo`, 44 px; error debajo del campo en `retraso`, con ícono y texto; «(obligatorio)» en la etiqueta |
| Chip de estado | `badge` | ok, riesgo, retraso, neutro, programado | siempre ícono de Lucide + texto; fondo `*-bg` y texto oscuro (programado: `acento-suave` y `acento`) |
| Tarjeta | `card` | normal (`tarjeta`), acento (`tarjeta-acento`), hoja (`fondo` con borde `borde`) | radio `tarjeta`, sin sombra |
| Aviso | `alert` | error, informativo, éxito | ícono + texto, junto a donde pasó |
| Avatar | `avatar` | — | iniciales en `texto-2` sobre `control`, sin foto |
| Menú | `dropdown-menu` | — | elementos de 44 px; elemento resaltado con fondo `control` y el contorno de foco |
| Tooltip | `tooltip` | — | `negro` y `blanco`; aparece con el ratón y con el foco; nunca es el único nombre de un control |
| Separador | `separator` | — | `separador` |
| Marco de la app, encabezado de página, pantalla de paso | componentes propios | — | §4 |
| Segmentado, filtros, interruptor, casilla, diálogo, toast, tabla, esqueleto de carga, vacío | `tabs` / `toggle-group`, `switch`, `checkbox`, `dialog`, `toast` (Base UI), `table`, `skeleton`, `empty` | ver `docs/DISENO.md` | llegan con la primera feature que los use |
| Fila de KPIs, tarjeta de viaje destacado, línea de avance, panel de reglas, acción propuesta, cola de viajes, ficha de unidad, programado vs. real, cronograma por operador, mapa y leyenda | compuestos del dominio | ver `docs/DISENO.md` | llegan con su pantalla |

## 6. Estados que cubre toda pantalla

- **Vacío:** dice qué falta e invita a la siguiente acción, sin ícono de éxito («No hay viajes programados para hoy. Cuando un cliente registre uno, aparecerá aquí.»).
- **Cargando:** sin saltos de layout; esqueleto o reserva de espacio.
- **Error:** qué pasó y cómo seguir, junto a donde ocurrió: en el campo, en la tarjeta o en la pantalla. Un error de formulario nunca va solo en un toast.
- **Éxito:** confirma con el mismo nombre que la acción y dice dónde quedó registrado (toast `negro` con ícono `CircleCheck`).
- **Sin permiso** (un cliente intentando ver o hacer algo de monitoreo): aviso con el camino de vuelta.
- **Contenido largo** (rutas largas, muchos tramos, nombres raros): el texto se parte en líneas; no se trunca con «…» ni se desborda.
- **Sin GPS o dato desactualizado:** el último reporte con su antigüedad («hace 42 min») en `neutro`, nunca un hueco.

**Estados de la operación.** Cada uno con texto, tono e ícono propios; la pantalla elige el estado y `ChipEstado` lo dibuja:

| Estado | Tono | Ícono (Lucide) |
|---|---|---|
| En tiempo | ok | `Check` |
| En riesgo | riesgo | `TriangleAlert` |
| Con retraso | retraso | `Clock3` |
| Sin GPS | neutro | `WifiOff` |
| En patio | neutro | `Warehouse` |
| Programado | programado | `CalendarDays` |
| Completado | ok | `CircleCheck` |
| Cancelado | neutro | `Ban` |

En los indicadores del informe, «En curso» va en `texto` (el negro con que la línea de tiempo marca dónde va el viaje), nunca en el verde `ok`: ese tono es solo de «A tiempo» (enmienda técnica del leader, 2026-12-17).

## 7. Textos de la interfaz

Siguen la voz de `docs/product.md` §7. Los botones nombran la acción y **una acción se llama igual en todo el flujo**: «Compartir seguimiento» (no también «Compartir ETA»), «Registrar incidencia» (no también «Nueva incidencia»), «Revisar propuesta» (y «Revisar propuestas» para la lista). Los errores no se disculpan y dicen cómo seguir. Nada de lorem ipsum ni métricas comparativas inventadas («vs. 197 el martes pasado»): una variación solo aparece cuando hay histórico real. Los datos del prototipo son de ejemplo y no pasan al código.

## 8. Accesibilidad (mínimo obligatorio)

- Contraste AA con los pares de §3; foco visible de 2 px en `acento` en todo control.
- Todo usable con teclado, sin trampas de foco; un enlace «Ir al contenido» antes de la navegación.
- Objetivos de **44 × 44 px** como mínimo, también en el riel, la barra inferior, los botones del mapa y los marcadores. Los componentes de shadcn traen alturas menores: se ajustan en sus variantes.
- `borde-control` en campos, botones con borde, buscador, interruptor apagado y casillas.
- Elemento activo o elegido (destino del riel, pestaña, segmentado, tarjeta de la cola) con un indicador de 3:1, no solo un cambio de fondo.
- Ningún estado solo con color: texto + ícono de Lucide (uno distinto por estado), también en los marcadores (ícono y estado en su nombre accesible) y en las barras del cronograma, **también en celular**.
- El mapa tiene leyenda siempre visible, en **todo** mapa, y una lista equivalente para teclado y lector de pantalla.
- Etiquetas visibles en los formularios y errores junto al campo; `alt` en las imágenes (`alt=""` si son decorativas).
- El texto se parte en vez de truncarse; tamaño mínimo de 11 px.
- Estados de carga, error, vacío y sin permiso en cada pantalla (§6).
- `prefers-reduced-motion` respetado (§3 «Movimiento»).

## 9. Prohibido en este proyecto

- Logos, nombres o fotos de la app del video de referencia: se toma el estilo, no la marca.
- Retratos o fotos de personas, incluso como avatares.
- Más de un color de acento; rojo, naranja y verde fuera de estados (tampoco para la prioridad de una incidencia, un punto «en línea» o una entrada de la bitácora); el lima fuera del logo.
- Gradientes decorativos, desenfoques (`backdrop-filter`) sin motivo, la esfera animada de «IA» del prototipo, dashboards neón, métricas infladas sin contexto y rejillas de tarjetas idénticas.
- Sombras fuera de las tres de §3 y tarjetas que se elevan al pasar el ratón; la animación de entrada por página.
- El selector Monitoreo / Vista cliente, los Ajustes y el Restablecer de la demo: el rol sale de PostgreSQL.
- Títulos grandes en negrita.
- Mezclar campos programados y reales sin decir cuál es cuál.
- Opacidades sobre un color (`bg-acento/10`) y clases semánticas de shadcn fuera de `web/src/lib/ui/shadcn/`.
- Los patrones de `.claude/skills/harness-product-design/generic-tells.md`.

## 10. Aprobación

- [x] Aprobado por humano (fecha: 2026-12-11) ← aprobado por Francisco en el chat de Claude Code («aprobado, sigue con las skills y la implementación»); la casilla la marcó el leader a su pedido

Actualizada el 2026-12-15 a pedido del humano: adopta la estructura del prototipo nuevo (docs/referencia/), shadcn/ui como base de componentes, avatares con iniciales, imagen del tracto y logo TrackerMex (respuestas del humano en el chat de Claude Code del 2026-12-15).

Para no definirla, el humano cambia `status` a `skipped`; si el proyecto no
tiene interfaz, a `not-applicable`. En los dos casos marca la casilla con la
fecha y anota aquí el motivo. Ningún agente marca esta casilla.
