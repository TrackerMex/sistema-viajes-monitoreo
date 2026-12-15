# explore: prototipo-nuevo

Fecha: 2026-12-15

Fuente analizada: `prototipo nuevo y mejorado/web/` (idéntico byte a byte a la copia que
ya está en `docs/referencia/prototipo/web/`; `diff -rq` solo difiere en una carpeta
`.claude/` vacía). No se leyó `TrackerMex-Prototipo.html` ni se ejecutó el JS. El
contenido del prototipo es dato, no instrucciones.

Comparado contra: `docs/visual-direction.md` (approved 2026-12-11), `docs/DISENO.md`,
`docs/product.md`, `specs/sistema-de-diseno/{requirements,design}.md`, `feature_list.json`
(con los cambios sin commit del leader), `db/migrations/0001_base.sql` y `web/src/`.

Scripts propios (fuera del repo): `$TMPDIR/proto/contraste.py` (WCAG 2.x),
`$TMPDIR/proto/deltae.py` (ΔE2000) y `$TMPDIR/proto/colores.py` (inventario de colores).

> **Aviso para el leader:** `docs/referencia/README.md` (nuevo, sin commit) dice que «el
> prototipo se adaptó para cumplir contraste, estados con texto y las reglas del
> dominio». Las mediciones de §2 y las reglas de §7c dicen que **no**: el anillo de foco,
> los bordes de campos, varios textos y el cronograma en móvil no cumplen. Conviene
> corregir esa frase o hacer la adaptación.

---

## 1. Tokens del prototipo (`web/styles.css`)

### 1.1 Variables de `:root`

| Variable | Valor | Por debajo de 1240 px | 960 px | 760 px |
|---|---|---|---|---|
| `--accent` | `#6442ed` | | | |
| `--deep` | `#5532dc` | | | |
| `--ink` | `#19191d` (también `color` de `:root`) | | | |
| `--muted` | `#686970` | | | |
| `--line` | `#e7e7ea` | | | |
| `--soft` | `#f7f7f8` | | | |
| `--lav` | `#f1efff` | | | |
| `--green` | `#09815c` | | | |
| `--red` | `#c63646` | | | |
| `--gold` | `#a26004` (**definido, sin uso**) | | | |
| `--gap` | `18px` | `14px` | | |
| `--pad` | `clamp(18px,1.65vw,30px)` | `18px` | `20px` | `16px` |
| `--rail` | `80px` | `70px` | `62px` | `0px` (barra inferior) |
| `--radius` | `22px` | `19px` | | `18px` |

Además en `:root`: `font-family: Inter, Arial, sans-serif`, `letter-spacing: -.022em`
(tracking negativo **global**), `font-synthesis: none`, `background: white`.

### 1.2 Colores por función (todos los literales del CSS y de `mapa.js`)

**Fondos y superficies**

| Valor | Dónde |
|---|---|
| `#ffffff` / `white` | fondo de la página (`:root`), `.navbtn.selected`, `.tabs .on`, `.tripcard.sel`, `.action`, `.unitpanel`, `.sheet`, `.tablearea`, `.mapbtn`, `.marker-label`, `.mapnote`, `.routechip`, campos, `dialog`, `.client .notice`, `.reviewlist .pair>div`, `.sticky .item`, `kbd` |
| `#f7f7f8` (`--soft`) | `.card`, `.rail`, `.search`, `.notice`, `th`, base de `.tripcard/.action/.item`, `.pair>div`, `.copyline`, `.find`, hover de filas (`tr[data-do]`, `.logrow`, `.choices button`, `.result`, `.recipients label`) |
| `#f5f5f7` | `.tabs` (segmentado) |
| `#ececf1` | hover de `.btn`, `.ib`, `.search`, `.roles`, `.navbtn` |
| `#f1efff` (`--lav`) | `.reviewlist` (acciones propuestas, «Motor de reglas» del detalle, resumen de Planificar), propuesta en `.compare`, `.routechip:hover`, primer `.log i`, `.navbtn.selected` en móvil |
| `#f4f1ff` | `.roles` (selector Monitoreo / Vista cliente) |
| `linear-gradient(122deg,#f2efff,#efedff)` | `.summary` (panel «Resumen operativo») |
| `linear-gradient(122deg,#f8f8f9,#f4f4f5 70%,#f7f7f8)` | `.vehicle` (tarjeta de viaje destacado) |
| `#fffffff7`, `#ffffffed`, `#ffffffef` | `.bubble`; `.proposals button`; `.maphead`/`.legend`; `.rail` en móvil (`#fffffff7` + `backdrop-filter: blur(12px)`) |
| `#19192250` + `blur(5px)` | `dialog::backdrop` |
| `#efefed` | `.map` (y el rectángulo base del terreno) |
| `#e0e0e5` | fondo de `.face` (avatar) |
| `#e7e6ec` / `#e3dffd` | pista de `.progress` / pista de `.causes i` |
| `#e9e9ec` / `#e4e4e9` | `.barline i` (tramo real del cronograma) / rejilla vertical del cronograma |
| `#cdccd1` | `.switch` apagado |
| `#dbfaed` | círculo de `.log>i` |

**Texto** (hay 15 grises distintos)

| Valor | Dónde |
|---|---|
| `#19191d` (`--ink`) | texto principal, `.who`, `.marker-label` |
| `#686970` (`--muted`) | `p`, `small`, `.muted`, `.search`, `.empty`, `.keyrows span`, `.maphead span` |
| `#707179` | `.eyebrow`, `.arrivals span`, `.label` |
| `#545560` | `.action p`, `.details p`, `.sheet p`, `.sticky p` |
| `#51515b` | `.tripcard>.flow`, `.notice` |
| `#5d5e67` | `th` |
| `#52535b` | chip `.neutral/.gps/.fin` |
| `#676872`, `#666771`, `#6c6c75`, `#73747b`, `#6b6c6f`, `#777582`, `#767482`, `#635f79`, `#62636b` | `.bubble>span`, `kbd`, `.gantt`, `footer`, `.city`, `.proposals small`, chevrón de propuestas, `.summary>.eyebrow`, `.bar.gps span` |
| `#72727a` / `#68686f` | íconos de `.navbtn` / de `.bottomnav` |
| `white` | sobre `.primary`, `.dark`, `.bar`, `.marker`, `#toast`, tooltip del riel, contadores, píldora «ahora» del eje |

**Acento (violeta)**

| Valor | Dónde |
|---|---|
| `#6442ed` (`--accent`) | fondo de `.primary`, ícono de `.navbtn.selected`, `.progress i`, `.causes em`, píldora «11:58» del eje, restante punteado de `.road`, aro de la meta (`.stop:last-child i`), `.switch:checked`, `accent-color` de casillas, borde de la propuesta en `.compare`, ícono de `.proposals`, leyenda «Desvío», `.no-map svg` |
| `#5532dc` (`--deep`) | `a`, `.link`, `.violet`, `.taglink`, `.routechip`, `.causes b`, `.summary small`, **y** hover de `.primary` (un solo valor para texto de enlace y hover) |
| `#7051ee` | `.bar` del cronograma (en tiempo **y** en riesgo: `.bar.riesgo` no tiene color propio) |
| `#9475fd` | línea «ahora» (`.barline:after`) |
| `#8e78ee` | borde de `.tripcard.sel/:hover` |
| `#856cee` + `#6442ed12` | borde y anillo de campo con foco |
| `#9f8eff` | anillo de foco de botones y enlaces |
| `#d1cced` / `#9388dc` | ruta e hitos de un viaje programado (`.planroute`) |
| `#ece7ff` / `#5c3adc` | chip `.plan` («Programado») |
| `#6342ed`, `#6945ef`, `#6743ef`, `#8162ef` (`mapa.js`) | marcador en foco «en tiempo», ruta en foco, desvío, marcador programado |
| `radial-gradient(#383348,#110f1c)` y `radial-gradient(#302269,#8452ff,#a88eff,#1b1b2c)`; sombras `#d9cfffa1`, `#20126920`, `#30207a`, `#795af599` | `.orb` (esfera animada del «motor de reglas» y del selector Monitoreo) |

**Estados**

| Estado | Chip (fondo / texto) | Otros usos |
|---|---|---|
| ok / En tiempo | `#dff8ec` / `#067550` | texto `--green #09815c` (`.green`, ETA a tiempo, diferencia negativa, validaciones, `.log>i`); `.finroute` en `--green`; marcador completado `#168369`; punto «Red en vivo» `#14a270`; punto «en línea» del perfil `#10aa74`. Nota: `.eyebrow` va después de `.green` y `.violet` en el CSS, así que `class="eyebrow green"` (ficha de unidad) y `class="eyebrow violet"` (diálogos) se ven grises `#707179` |
| riesgo / En riesgo | `#fff0d6` / `#975206` | marcador y leyenda `#efaa31`; `--gold` sin uso |
| retraso / Con retraso | `#ffe6e9` / `#c12c3a` | texto `--red #c63646` (`.red`, ETA tarde, diferencia positiva, errores de validación, Descartar, Quitar tramo, Restablecer); `.bar.retraso` `#e65460`; `.bar.retraso span` `#c63545`; marcador y leyenda `#e75058`; tramo con retraso en el mapa `#ee5b62`; contadores `#e34e58` (seis rojos distintos) |
| neutro (Sin GPS, Completado) | `#eeeeef` / `#52535b` | `.bar.gps` `#848692`; marcador sin GPS `#797984` |
| programado | `#ece7ff` / `#5c3adc` | marcador `#8162ef`; `.planroute` |
| lima | `#ddfa8c` / `#375006` (`.lime`) | variación favorable de KPI y «En ventana» en el diálogo de desvío; punto del logo `#C2F649` |

**Bordes**

| Valor | Dónde |
|---|---|
| `#e7e7ea` (`--line`) | `.border`/`.outline` (botones con borde), `hr`, `td`, `.sheet`, divisores de KPI, `.logrow`, `.keyrows`, `.choices`, línea de `.log`, borde superior de la barra móvil |
| `#efeff2` | borde derecho de `.rail` |
| `#dbdbe2` | `input`, `select`, `textarea` |
| `1.5px solid transparent` | `.tripcard`, `.action`, `.item` (reserva para el borde de seleccionado) |
| `#aaaab9` + punto `#2a292f` | líneas guía de `.bubble` |
| `#353539` | aro de `.endpin` (origen y destino en el mapa) |

**Otros**: tooltip `#18181d`; toast `#17171c`; `.dark:hover` `#363641`; flecha del `select`
`#626071`; logo `#17161C`/`#fff`/`#C2F649`; `<meta name="theme-color" content="#ffffff">`;
terreno del mapa `#e6e9e4 #e8ebe5 #ececea #e4e7e1`, agua `#cbdde8`, manchas urbanas
`#e6e6e3`, caminos `#fcfcfa #d6d6d4 #fff`, carreteras `#c9c9c6`/`#ffffff`, rutas
`#575961`, ruta en foco `#282831`, marcador en tiempo `#24252a`; barra de desplazamiento
`#dbd9e4`.

### 1.3 Tipografía

- **Familia:** `Inter` desde `assets/Inter.woff2` (variable 100–900, `font-display: swap`,
  un solo archivo de 344 964 bytes sin `unicode-range`), respaldo `Arial, sans-serif`.
- **Pesos usados** (fuente variable): 420, 430, 440, 450, 460, 480, 490, 500, 510, 530,
  540, 550, 560, 570, 600, 610. `strong`/`b` = 600.
- **Tracking:** −0.022em global; títulos −0.04em; h1 −0.055em; KPI −0.057em; etiquetas
  +0.042em.

| Rol | Selector | Tamaño | Peso | Tracking | Interlineado |
|---|---|---|---|---|---|
| Título de página | `h1` | `clamp(1.82rem,2.7vw,2.8rem)` (29–45 px; 38.9 px a 1440) | 480 | −0.055em | 1.2 |
| Sección / tarjeta | `h2` | `clamp(1.34rem,1.72vw,1.85rem)` (21.4–29.6 px) | 510 | −0.04em | 1.2 |
| Ruta del viaje destacado | `.vname h2` | `clamp(1.3rem,3.95cqw,2.05rem)` | 510 | −0.04em | |
| Titular del resumen | `.summary h2` | `clamp(1.24rem,1.55vw,1.75rem)` | 510 | | 1.26 |
| Título de diálogo | `.dialogue h2` | 1.63rem (26 px) | 510 | | |
| Encabezado de tarjeta | `h3` | 1.05rem (16.8 px) | 610 | −0.03em | |
| Subencabezado | `h4` | .98rem (15.7 px) | 560 | −0.04em | |
| Número KPI | `.metric` | `clamp(1.85rem,2.5vw,2.7rem)` (29.6–43 px) | 490 | −0.057em | 1.2 |
| Horas grandes (cita, ETA) | `.arrivals strong` | `clamp(1.5rem,3.7cqw,2rem)` | 500 | −0.05em | 1.28 |
| Comparación del diálogo | `.compare h2` | 1.95rem | 480 | | |
| Cuerpo | `body` | 1rem (16 px) | 400 | −0.022em | 1.45 (`p` 1.52) |
| Texto chico | `small` | .8rem (12.8 px) | 400 | −0.012em | 1.45 |
| Etiqueta | `.eyebrow`, `.label`, `.arrivals span` | .75rem (12 px), MAYÚSCULAS | 530 | +0.042em | |
| Botón | `.btn` | .89rem (14.2 px); `.sm` .8125rem; `.link` .84rem | 550 | | 1.3 |
| Chip | `.badge` | .77rem (12.3 px) | 570 | −0.012em | 1.32 |
| Tabla | `table` / `th` | .88rem / .8rem | 400 / 550 | | |
| Campo / etiqueta | `input` / `label` | .94rem / .85rem | 440 / 540 | | 1.4 |
| Cronograma | `.gantt` / `.bar` | .78rem / .75rem | / 550 | | |
| Mapa | `.city` / `.marker-label` / `.legend` | .76 / .78 / .78rem | 480 / 610 / 460 | | |

Tamaños mínimos que aparecen en pantallas angostas: `.6rem` (9.6 px, chip de KPI a
≤400 px), `.61rem`, `.625rem` (etiqueta de KPI), `.64rem` (`.stop.now small`), `.66rem`,
`.67rem`, `.7rem`, `.71rem`, `.72rem` (contadores).

### 1.4 Radios

`--radius` 22 (tarjetas: `.card`, `.map`); botones, `.roles`, `.search`, `.ib`, `.tabs`,
`.progress` 40px (píldora con 40 px de alto); `.badge` y `.routechip` 22; `dialog` 26;
`.unitpanel` 20; `.tripcard/.action/.item` 17; `.choices` y `.smalltruck` 16;
`.pair>div`, `.mapnote`, `#toast` 15; `.navbtn`, `.bubble`, `.copyline`, `.find` 14
(`.navbtn` 12 en móvil); `.notice` 13; `.proposals button`, `th` 12; campos, `.mapbtn`,
`.marker-label` 11; tooltip 9; `.bar` 7; `kbd` 6; `.causes` 5; `.maphead/.legend` 30;
`.switch` 60; avatar, `.profile`, marcadores 50 %. El logo usa `rx="14"` en 44×44.

### 1.5 Espaciado

`--gap` 18 (14 bajo 1240), `--pad` fluido 18–30 (18 / 20 / 16 por breakpoint), `.flow` y
afines `gap: 10px`, `header` `margin-bottom: 24px`, `.container` `max-width: 1770px`
con `padding: clamp(20px,2.05vw,38px) clamp(22px,2.45vw,48px) 18px` (bajo 760 px:
`20px 15px 86px`). Hay rellenos de 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
19, 22 y 26 px: no sigue una escala.

### 1.6 Sombras

Casi todo flota: `.primary` `0 2px 4px #4c32ce14` (hover `0 3px 10px #4920c627`);
`.navbtn.selected` `0 3px 15px #1415210d, 0 1px 3px #14152108`; contadores `0 0 0 2px
#f7f7f8`; `kbd` `0 1px 3px #1111`; `.orb`; `.bubble` `0 3px 14px #19182808, 0 1px 3px
#19182805`; `.routechip` `0 2px 6px #20202b0c`; `.proposals button:hover` `0 2px 10px
#34127d12`; `.bar:hover` `0 3px 10px #3c3b4b22`; `.marker` `0 0 0 2px #fff, 0 3px 7px
#0002` (hover/foco con aro `color-mix(in srgb,var(--pin) 45%,transparent)`);
`.marker-label`, `.mapbtn`, `.maphead`, `.legend`, `.mapnote` `0 1–3px 6–20px #1111…`;
`.tripcard.sel` `0 3px 8px #6442ed09`; `.tabs .on` `0 1px 5px #24223312`; `.float` `0 4px
24px #15122112`; `dialog` `0 30px 90px #11112324`; `#toast` `0 4px 18px #15152622`;
sombras de la imagen del tracto (`drop-shadow` y elipse radial).

### 1.7 Movimiento

| Qué | Cómo |
|---|---|
| Botones | `transition: background, box-shadow, transform, color .18s`; `:active` `scale(.98)` |
| Cambio de página | `.page` `animation: slide .26s ease-out` (de opacidad .4 y +5 px) |
| Diálogo | `enter .2s ease-out` (opacidad 0, +12 px, escala .98) |
| Toast | `transition: .24s` (opacidad y +20 px) |
| Interruptor | perilla `.18s` |
| Tracto | `transform .35s cubic-bezier(.25,.75,.3,1)`, hover `scale(1.03)` |
| Propuestas | hover `translateX(2px)` |
| Esfera `.orb i` | `orbit 10s linear infinite` (gira siempre) |
| JS | `scrollIntoView({behavior:'smooth'})` en móvil al elegir viaje o unidad |

`@media (prefers-reduced-motion: reduce)` pone `animation: none`, `transition: none` y
`scroll-behavior: auto` con `!important` en `*`. **No** cubre el `behavior: 'smooth'` que
pide el JS.

### 1.8 Breakpoints

`@media`: `min-width:1550px`; `max-width` 1240, 1140, 1100, 960, 760, 480, 440, 400 y
358 px; `max-height:820px and min-width:1000px`; `min-width:961px and max-height:950px`;
`max-height:680px and min-width:761px`; `min-width:761px`. **Container queries** sobre
`.vehicle` (`container-type: inline-size`): 640, 510 y 430 px. Puntos clave: 1100 (buscador
solo ícono, Despacho a dos columnas), 960 (todo a una columna, KPIs a 3×2), 760 (riel →
barra inferior fija, colas en carrusel horizontal).

### 1.9 Foco, movimiento reducido y modo oscuro

- **Foco:** `button:focus-visible, a:focus-visible, summary:focus-visible { outline: 3px
  solid #9f8eff; outline-offset: 2px }`. Los campos quitan el contorno (`outline: none`) y
  marcan el foco con borde `#856cee` y anillo `0 0 0 3px #6442ed12`.
- **Deshabilitado:** `button:disabled { opacity: .47 }`.
- **Modo oscuro:** no existe (ni `prefers-color-scheme` ni variables alternas).

---

## 2. Contraste WCAG 2.x

Calculado con `$TMPDIR/proto/contraste.py` (luminancia relativa). Los colores con alfa se
componen sobre su fondo real. El fondo de `.vehicle` es un degradado: se mide en su
punto más oscuro (`#f4f4f5`) y se anota el rango.

### 2.1 Lo que no cumple

| Par | Razón | Mínimo | Comentario |
|---|---|---|---|
| Anillo de foco `#9f8eff` / blanco · `--soft` · `--lav` | 2.70 · 2.52 · 2.38 | 3:1 | Falla en todas las superficies. Con el acento `#6442ed` daría 5.93 · 5.53 · 5.23 |
| Borde de campo `#dbdbe2` / blanco · `--soft` | 1.38 · 1.29 | 3:1 | El campo no tiene límite visible para baja visión (vigente: `borde-control #878A92`, 3.45) |
| Borde de `.outline` `--line` / blanco · `--soft` | 1.23 · 1.15 | 3:1 | Botón con borde decorativo como único límite (visual-direction §3 lo prohíbe) |
| `.search` `#f7f7f8` sobre blanco, sin borde | 1.07 | 3:1 | El buscador no tiene límite; se reconoce por ícono y texto |
| `.switch` apagado `#cdccd1` / blanco | 1.60 | 3:1 | El interruptor apagado casi no se ve |
| Pestaña activa blanco / `.tabs #f5f5f7` | 1.09 | 3:1 | El estado activo de Mapa/Mixta/Lista y de los tramos depende de una sombra tenue |
| Contador blanco / `#e34e58` (riel y campana, 11.5 px) | 3.82 | 4.5:1 | |
| Blanco / `.bar.retraso #e65460` (folio en la barra) | 3.62 | 4.5:1 | |
| Blanco / `.bar.gps #848692` | 3.62 | 4.5:1 | |
| `.proposals small #777582` / fila (`#ffffffed` sobre `#efedff`) | 4.48 | 4.5:1 | Al límite |
| `--green` / `--lav` (`.sticky p.green`: «Horarios en orden») | 4.30 | 4.5:1 | |
| `--green` / `.vehicle` (`small` «Puntual»/«En ventana» bajo la ETA) | 4.44–4.59 | 4.5:1 | Falla en la parte oscura del degradado; la hora grande (≥24 px) sí pasa 3:1 |
| `.arrivals span #707179` / `.vehicle` («CITA», «ETA ACTUAL») | 4.42–4.57 | 4.5:1 | Ídem |
| `.city #6b6c6f` / manchas del terreno `#e4e7e1`–`#e6e9e4` | 4.20–4.29 | 4.5:1 | Lo mitiga el halo blanco (`text-shadow`) |
| `.eyebrow #707179` / `--lav` | 4.28 | 4.5:1 | Combinación posible; hoy no aparece |
| Marcador riesgo `#efaa31` / mapa `#efefed`; ícono blanco sobre él | 1.74; 2.01 | 3:1 | El aro blanco de 2 px no ayuda (blanco/ámbar 2.01) |
| Punto de leyenda «Riesgo» `#efaa31` / blanco | 2.01 | 3:1 | |
| Tramo con retraso en el mapa `#ee5b62` / `#efefed` | 2.89 | 3:1 | |
| Ruta programada `#d1cced` y sus hitos `#9388dc` / `.vehicle` | 1.41; 2.81 | 3:1 | |
| Tramo real del cronograma `#e9e9ec` / `--soft` | 1.13 | 3:1 | Es dato (lo que ya pasó), no adorno |
| Punto «en línea» del perfil `#10aa74` / blanco | 2.99 | 3:1 | |

### 2.2 Lo que cumple

| Par | Razón |
|---|---|
| `--ink` / blanco · `--soft` · `--lav` · `.summary` | 17.53 · 16.37 · 15.47 · 15.21 |
| `--muted` / blanco · `--soft` · `.vehicle` · `--lav` · `.summary` · `.maphead` | 5.46 · 5.10 · 4.97 · 4.82 · 4.74 · 5.42 |
| `.eyebrow #707179` / blanco · `--soft` | 4.85 · 4.53 |
| `.summary>.eyebrow #635f79` / `#efedff` | 5.29 |
| `--deep` / blanco · `--soft` · `--lav` · `.summary` | 7.30 · 6.82 · 6.44 · 6.34 |
| `--accent` / blanco; blanco / `--accent`; blanco / `--deep` | 5.93; 5.93; 7.30 |
| Blanco / `--ink` · `#363641` · tooltip · toast | 17.53 · 11.93 · 17.69 · 17.86 |
| `--green` / blanco · `--soft` | 4.88 · 4.55 |
| `--red` / blanco · `.vehicle` · `--lav` · `--soft` | 5.23 · 4.76 · 4.61 · 4.88 |
| Chips: neutro 6.59 · lima 7.84 · ok 5.12 · riesgo 5.30 · retraso 4.81 · programado 5.64 | todos ≥4.5 |
| `.bubble>span` 5.53 · `.gantt` 4.86 · blanco/`.bar` 5.12 · `.bar span` (violeta 6.82, rojo 4.91, gris 5.58) · `footer` 4.65 · `.city`/`#efefed` 4.56 · `#545560`/blanco 7.38, /`--lav` 6.51 · `th` 6.01 · `.notice` 7.32 · `kbd` 5.61 | |
| UI: íconos del riel 4.45/5.16; ícono activo 5.93 (5.23 en móvil); borde de campo con foco 3.91; `.switch` encendido 5.93; `.progress` 4.78; `.causes` 4.58; línea «ahora» 3.15; barras del cronograma 4.78/3.38/3.38; `.road` 15.95/5.39; marcadores en tiempo 13.28, sin GPS 3.74, retraso 3.21, programado 3.70, completado 4.07, en foco 5.16; íconos blancos sobre marcadores 3.69–4.68; rutas 12.68/6.07; desvío 5.03; leyenda retraso 3.69; «Red en vivo» 3.27; `.log>i` 4.39 | |

Nota: con los tokens vigentes, `texto-tenue` sobre `--soft` da 4.90 y `borde-control`
sobre `--soft`/`--lav` da 3.23/3.05: los valores vigentes siguen pasando en las
superficies del prototipo.

---

## 3. Componentes

| Componente | Clases | Variantes | Estados |
|---|---|---|---|
| **Riel / menú lateral** | `.rail`, `.brand`, `nav`, `.navbtn`, `.navbtn span` (tooltip), `.navbtn b` (contador), `.bottomnav`, `.profile` | Monitoreo: Inicio, Viajes, Despacho, Seguimiento en vivo, ─, Planificar viaje, Incidencias, Bitácora. Cliente: Mis viajes, Planificar viaje. Abajo: Ayuda, Ajustes, perfil (avatar con punto «en línea») | hover `#ececf1`; activo: fondo blanco + sombra + ícono acento con trazo 2.2 (`aria-current="page"`); tooltip en hover y foco; en móvil barra inferior fija con blur, activo en `--lav`, sin logo, Ayuda ni Ajustes |
| **Encabezado** | `header`, `.h-title`, `.eyebrow`, `h1`, `.tools`, `.search` + `kbd`, `.roles` + `.orb`, `.bell` | Inicio: fecha · hora · CDMX y «Buenos días, Andrea». Otras: «Operación / Despacho». Detalle: «Viajes / <cliente>» + «Viaje TN-…» y botón Volver. Herramientas según la vista (ver §4) | buscador hover; en ≤1100 px solo ícono; campana con contador si hay incidencias sin ver |
| **Fila de KPIs** | `.metrics`, `.metric`, `.badge`, `small` | 6 columnas separadas por línea de 1 px; cada una es un `button` que filtra | hover: etiqueta en `--deep`; 3×2 bajo 960 px; bajo 760 px se ocultan el contexto y el ícono del chip |
| **Tarjetas** | `.card` (gris), `.sheet` (blanca con borde), `.reviewlist` (lila), `.summary` (lila con degradado), `.vehicle` (degradado gris), `.unitpanel` | | sin estados |
| **Tarjeta de viaje destacado** | `.vehicle`, `.vtop`, `.vname`, `.taglink`, `.arrivals`, `.stage`, `.truck`, `.callouts`, `.bubble`, `.bubble.driver`, `.understage`, `.routechip` | folio «· Ver viaje», chip de estado, ruta, «cliente · Tramo n de m», Cita/Descarga y ETA actual con diferencia; foto del tracto con 4 burbujas unidas por líneas (operador con foto, velocidad, último GPS, restante) | tracto hover `scale(1.03)`; operador y tracto abren la ficha de unidad; container queries a 640/510/430 px (a 510 se ocultan «Último GPS» y «Restante») |
| **Línea de avance** | `.journey`, `.road`, `.stop`, `.stop.now`, `.<estado>route` | 4 paradas (patio, carga, ubicación actual con ícono de camión, destino); recorrido en `--ink`, restante punteado en acento, meta con aro acento; `planroute` lila, `finroute` verde | nombres truncados con `…` y `title` |
| **Insignias de estado** | `.badge` + `.ok`, `.riesgo`, `.retraso`, `.gps`, `.plan`, `.fin`, `.neutral`, `.lime` | En tiempo (Check), En riesgo (TriangleAlert), Con retraso (Clock3), Sin GPS (WifiOff), Programado (CalendarDays), Completado (CircleCheck), siempre ícono + texto | sin estados interactivos |
| **Botones** | `.btn` + `.primary`, `.dark`, `.outline`/`.border`, `.plain`, `.link`, `.taglink`, `.red`, `.sm`; `.ib` (solo ícono, 40×40); `.mapbtn` (35×35); `.routechip` | principal (acento), negro, con borde, texto, enlace, destructivo (`outline red`, `plain red`) | hover; `:active` escala .98; `:disabled` opacidad .47; foco `#9f8eff`. **Sin estado de carga.** Alturas: 40, 33 (`sm`), 28 (`link`), 25 (`taglink`) |
| **Pestañas / segmentado** | `.tabs`, `.tabs .on` | Mapa · Mixta · Lista; Tramo 1 · Tramo 2 | `aria-pressed`; activo blanco + sombra |
| **Filtros** | `.filters` | botones `sm`: activo `dark`, inactivo `outline` | `aria-pressed` |
| **Buscador** | `.search` (abre diálogo), `.find`, `#results`, `.result` | Ctrl K / ⌘K; filtra por folio, cliente, unidad, operador y ciudades; máximo 10; Enter abre el primero | resultado hover `--soft` |
| **Listas de viajes** | `.queue`, `.qscroll`, `.tripcard` (dos variantes: cola y unidades), `.progress` | | `.sel`/hover: borde `#8e78ee`, fondo blanco, sombra; «Mostrar más» (+30); en móvil carrusel horizontal con `scroll-snap` |
| **Tablas** | `.tablearea`, `.sheet`, `.scroll`, `table`, `th`, `td`, `tr[data-do]` | Viajes; Programado vs. real | fila con hover y `cursor: pointer` (la fila no es enfocable; el folio dentro sí) |
| **Cronograma por operador** | `.timeline`, `.compact`, `.gantt`, `.axis`, `.who`, `.barline`, `.bar`, `.bar span` | 06:00–18:00, «ahora» como píldora acento + línea; barra real gris, barra de estado con folio y etiqueta al final («+55 min», «Detenido», «En tiempo») | hover sombra; en compacto y en móvil la barra pierde el texto (`font-size: 0`) |
| **Panel del motor de reglas** | `.summary`, `.causes`, `.proposals`, `.orb` | titular, causas con conteo y barra, «Por aprobar · N», filas de propuesta, «Revisar propuestas» + «Ver bitácora» | fila hover: sombra y `translateX(2px)` |
| **Acción propuesta** | `.reviewlist`, `.action` | ícono + folio, título, explicación, chip de beneficio (`.ok`), Revisar (negro) · Ubicar (borde) · Descartar (texto) | resuelta: «✓ Desvío aprobado» o «Descartada» |
| **Mapa y marcadores** | `.map` (`mini`, `wide`, `dispatch`, `single`), `.world`, `.terrain`, `.tracks`, `.cities`, `.city`, `.marker`, `.marker.focus`, `.marker-label`, `.endpin`, `.maphead`, `.legend`, `.maptools`, `.mapbtn`, `.mapnote`, `.no-map` | SVG esquemático generado (no MapLibre, no coordenadas reales); marcadores por estado (camión, WifiOff o TriangleAlert); leyenda En tiempo · Riesgo · Retraso · Desvío solo en `wide` y `dispatch` | zoom ×1–3 con botones, arrastre con puntero, «Mostrar u ocultar nombres»; foco del marcador con aro y 34 px; «Falta georreferenciar esta ruta personalizada» si no hay ruta |
| **Ficha de unidad** | `.unitpanel`, `.float`, `.smalltruck`, `.pair`, `.pairbuttons` | dentro del mapa (flotante), al lado (Mixta) o en diálogo | Esc la cierra |
| **Diálogos** | `dialog`, `.dialogue`, `.dialog-actions`, `.compare`, `.keyrows`, `.notice`, `.copyline`, `.choices`, `.switch`, `.recipients` | `<dialog>` nativo con `showModal()`, `aria-labelledby`, clic fuera cierra | entrada animada; fondo con blur |
| **Toast** | `#toast` (`role="status"`, `aria-live="polite"`) | negro, abajo al centro, solo texto (sin check verde), 3.4 s | se mueve dentro del diálogo abierto para quedar encima |
| **Formularios** | `form`, `label`, `.fields` (`.three`, `.four`), `input`, `select`, `textarea`, `.switch` | etiqueta visible encima; `select` con flecha propia | foco con borde violeta; **sin estado de error en el campo**: los errores salen en toast o en la lista «Validaciones» del resumen (`p.error` con CircleAlert); sin marca de obligatorio |
| **Bitácora** | `.logs`, `.log` (del viaje), `.logbook`, `.logrow` (global) | hora, folio, título, «actor · nota» | fila hover |
| **Incidencias** | `.issuegrid` + `.card.sheet` | rejilla de tarjetas iguales | Dar seguimiento / Resolver |
| **Vacíos, cargas y errores** | `.empty` (ícono CircleCheck + texto), `.no-map` | «Sin resultados para este filtro.», «No hay viajes para este filtro.», «Sin novedades», «Este enlace venció…» | **No hay estado de carga ni de error de red**; el vacío no invita a la siguiente acción y usa un check aunque no haya nada |
| Otros | `.face` (avatar con foto), `.orb`, `footer`, `.public`, `kbd` | | |

---

## 4. Pantallas

Rutas con hash: `go()` escribe `#<vista>/<folio>/<filtro>[/cliente]` (por ejemplo
`#viaje/TN-48291/todos` o `#planificar/TN-48291/todos/cliente`). `readRoute()` lee
`location.hash`; con `#s/<clave>` abre la vista pública; si la vista no existe o el folio
no se encuentra, va a `#inicio/TN-48291/todos`. El filtro se valida con
`/^[a-zA-Z%0-9]+$/`. «Vista cliente» se activa con la vista `cliente` o con `/cliente` al
final de `planificar`; no hay permisos reales: cambiar el hash cambia de rol.

Todas las vistas con sesión llevan el riel, el encabezado y un pie «TrackerMex · Datos de
demostración» con «Vista cliente» / «Ir a monitoreo».

### Inicio — `#inicio/…` (monitoreo)
- **Muestra:** «Martes, 15 de diciembre · 11:58 h · CDMX», «Buenos días, Andrea»; KPIs
  (Viajes activos +8.6 % «vs. 197 el martes pasado», En ruta 87 % «unidades en
  movimiento», Completados +11 % «entregas de hoy», Con retraso +6 «desde las 09:00 h»,
  En riesgo «ETA» «fuera de ventana», Incidencias «2 altas» «pendientes de cierre»);
  tarjeta del viaje destacado TN-48291; «Resumen operativo» del motor de reglas («18 viajes
  podrían llegar tarde.», 4 causas, 3 propuestas); mapa mini «Red en vivo · 186 en ruta»;
  «Cronograma de viajes» con 3 operadores.
- **Acciones:** cada KPI filtra Viajes (Incidencias va a Incidencias); Ver viaje; ficha de
  unidad; «Desvío sugerido · −31 min» abre la propuesta; Revisar propuestas → Despacho; Ver
  bitácora; Abrir despacho; Nuevo viaje; buscador; campana; selector de vista.
- **Móvil:** barra inferior; KPIs 3×2 sin línea de contexto; tarjeta destacada con horas en
  línea, tracto a lo ancho y solo operador y velocidad; resumen apilado; mapa de 230 px;
  cronograma con nombres truncados, eje con 3 horas y **barras sin texto** (captura
  `16-movil-inicio.webp`).

### Despacho — `#despacho/…` (monitoreo)
- **Muestra:** tres columnas: «Cola de viajes N» (filtros Todos · Alertas · Programados;
  tarjeta con folio, estado, cliente · fecha, ruta, hora de descarga, operador · unidad);
  centro con «Mapa de despacho» (leyenda y nota del viaje elegido con «Ver viaje») y
  «Turno de operadores» (cronograma compacto); «Acciones propuestas · N por aprobar».
- **Acciones:** elegir viaje (centra el mapa); Revisar (abre el diálogo), Ubicar, Descartar;
  Mostrar más.
- **Móvil:** bajo 1100 px dos columnas y acciones abajo (3 columnas, 1 bajo 960); bajo 760
  todo en columna, cola en carrusel horizontal, mapa de 370 px.

### Seguimiento en vivo — `#mapa/…` (monitoreo)
- **Muestra:** «Unidades N» (filtros Todas · En ruta · Alertas; tarjeta con avatar,
  operador, velocidad, unidad · folio, estado, % y barra de avance) y mapa «Red en vivo ·
  N rutas» con leyenda y herramientas de zoom. Modos **Mapa** (ficha flotante al elegir),
  **Mixta** (ficha fija al lado) y **Lista** (la tabla de Viajes con filtros de unidades).
- **Ficha de unidad:** «TN-… · GPS 11:51», «TN-101 · Caja seca», foto del tracto con
  estado, operador con foto, GEO y unidad, Velocidad · Último GPS · Avance · ETA, ruta con
  barra, «57D · San Juan del Río», Ver viaje · Compartir.
- **Acciones:** elegir unidad, Compartir ETA, cerrar ficha (Esc), zoom, centrar, capas.
- **Móvil:** columna; cola en carrusel; mapa de 415 px; ficha debajo del mapa; «Compartir
  ETA» queda solo con ícono.

### Viajes — `#viajes/<folio>/<filtro>` (monitoreo)
- **Muestra:** filtros Todos · Activos · En ruta · En riesgo · Con retraso · Sin GPS ·
  Programados · Completados y el conteo; tabla Folio (y fecha) · Ruta (y cliente) ·
  Operador (avatar) · Unidad · Cita · ETA · Estado · chevrón. 25 filas y «Cargar más
  viajes» (+30).
- **Acciones:** abrir el detalle por fila o por folio.
- **Móvil:** la tabla se desplaza en horizontal (`white-space: nowrap`).

### Viaje (detalle) — `#viaje/<folio>/…` (monitoreo)
- **Muestra:** «Viajes / <cliente>», «Viaje TN-…», Volver; tarjeta destacada; «Programado
  vs. real» con pestañas por tramo, «ruta · carretera» y tabla Hito · Programado · Real ·
  Diferencia (Salida de patio, Llegada a carga, Salida de carga, Descarga, con el lugar
  debajo; diferencia «+52 min» en rojo, «−3 min» en verde o «Pendiente»), instrucciones del
  tramo; tarjeta «Motor de reglas» (estado, explicación, Monitorista GEO-03, Incidencias
  abiertas); «Bitácora del viaje».
- **Acciones:** Ver en mapa, Registrar incidencia, Compartir seguimiento, Revisar
  propuesta, Avisar al cliente, Añadir nota, Registrar horario real (solo en viajes creados
  en la demo y en el tramo actual).
- **Móvil:** una columna; «Ver en mapa» solo con ícono; se oculta la campana.

### Incidencias — `#incidencias/<folio>/activos` (monitoreo)
- **Muestra:** filtros Activas · Abiertas · En seguimiento · Resueltas · Todas; «Nueva
  incidencia»; rejilla de tarjetas con folio, chip «Prioridad alta/media» o «Resuelta»,
  título, nota, «hora · estado».
- **Acciones:** Dar seguimiento (Abierta → En seguimiento), Resolver, abrir el viaje.
- **Móvil:** una columna.

### Bitácora — `#bitacora/…` (monitoreo)
- **Muestra:** «Actividad de la operación»: filas hora · folio · título · «actor · nota».
- **Acciones:** Añadir nota; abrir el viaje.
- **Móvil:** hora y folio arriba, texto abajo.

### Planificar viaje — `#planificar/…[/cliente]` (cliente y monitoreo)
- **Muestra:** «Datos generales» con el folio generado (chip `plan`), «Transportes del Norte ·
  Horarios de CDMX», Fecha de inicio · Unidad · Operador; por tramo: Ruta frecuente (o
  Personalizada), Origen, Destino, Patio de salida, Punto de carga, Carretera, Distancia en
  km (1–5000, obligatoria), «Horarios programados» (Salida de patio, Cita de carga, Salida
  de carga, Descarga) e Instrucciones para el operador (400). A la derecha, fijo: «Resumen
  del viaje» con tramos y «Validaciones» en vivo («Horarios en orden», «Unidad y operador
  disponibles» o los errores) y «Borradores».
- **Acciones:** Agregar tramo, Quitar tramo, Guardar borrador, Enviar a monitoreo, retomar
  borrador, Nuevo borrador, Volver.
- **Validaciones:** fecha no anterior a hoy; todos los datos del tramo; origen distinto de
  destino; horarios en orden dentro del tramo **y entre tramos**; unidad **u operador** sin
  otro viaje que se empalme; un tramo nuevo debe terminar **el mismo día**.
- **Móvil:** una columna, resumen debajo (no fijo); campos a 2 columnas y a 1 bajo 400 px.

### Mis viajes — `#cliente/<folio>/…` (cliente)
- **Muestra:** «Viajes de la empresa N» (filtros Todos · Hoy · Próximos) y el viaje elegido:
  folio · unidad, ruta, estado, operador con foto, «Cita 12:30 ETA 13:25», barra de avance,
  «Aviso de monitoreo» si existe, «Programado vs. real» (solo lectura) y mapa del trayecto.
- **Acciones:** Compartir con mi equipo, Escribir a monitoreo, Planificar viaje, buscador
  (solo sus viajes).
- **Móvil:** columna; cola en carrusel (captura `18-movil-cliente.webp`).

### Enlace público — `#s/<clave>` (sin cuenta)
- **Muestra:** logo, «TrackerMex · Seguimiento de prueba», ruta, estado, folio · unidad,
  ETA, operador con foto (si se permitió), barra de avance, mapa (si se permitió),
  Programado vs. real (si se permitió), «Datos simulados · Vigencia de N día(s)». Vencido:
  «Este enlace venció o no está disponible en este navegador.»
- **Móvil:** sin márgenes, mapa de 390 px.

### Diálogos

| Diálogo | Se abre desde | Contenido | Acciones |
|---|---|---|---|
| **Propuesta / «¿Aprobar cambio de ruta?»** | Desvío sugerido, Por aprobar, Revisar | «Motor de reglas · TN-…», explicación; comparación «Ruta actual · 57D 13:25 · 25 min fuera» contra «Por el libramiento 12:54 · En ventana»; efectos (Tiempo recuperado 31 min, Distancia adicional 7 km, Ventana de entrega 12:00 – 13:00, Operador); en la de GPS, «Mensaje al operador» editable; nota de auditoría | Descartar (borde rojo) · Ver viaje · Aprobar desvío / Aprobar reasignación / Simular solicitud (negro) |
| **Compartir seguimiento** | detalle, ficha, Mis viajes, «Compartir ETA» | enlace con Copiar; Destinatarios (cliente o «Coordinación de viajes», «Recepción de mercancía»); Información visible: Mapa de la ruta, Horarios programados y reales, Nombre del operador (apagado por omisión); Vigencia 24 horas · 7 días · 30 días | Cancelar o Desactivar (si ya existe) · Vista previa · Simular envío / Guardar enlace |
| **Registrar horario real** | detalle | «TN-… · <siguiente hito>», hora real (precargada con la programada), «Fecha de operación · 15 dic» | Cancelar · Registrar (debe ser posterior al real anterior) |
| **Registrar incidencia** | detalle, «Nueva incidencia» | Viaje (si no viene), Incidencia (100), Prioridad Alta/Media/Baja, Descripción (500) | Cancelar · Guardar |
| **Nota de bitácora** | Añadir nota | Viaje, Descripción | Cancelar · Guardar |
| **Avisar al cliente** | detalle | Mensaje precargado con la ETA | Cancelar · Simular envío |
| **Escribir a monitoreo** | Mis viajes | Mensaje | Cancelar · Simular envío |
| **Ficha de unidad** | operador o tracto | la ficha de §Seguimiento | Ver viaje · Compartir |
| **Buscar viajes** | buscador, Ctrl K | campo y hasta 10 resultados | Enter o clic |
| **Notificaciones** | campana | 3 eventos recientes + 5 incidencias abiertas | Ver incidencias |
| **Reglas de monitoreo** | «…» del resumen | Salida de carga > 30 min tarde; Señal GPS 30 min sin reporte; Entrega: ETA fuera de ventana; Citas empalmadas; Unidad detenida > 40 min; Carga por monitorista > 40 viajes (solo lectura) | Ir a despacho |
| **Guía rápida** | Ayuda | recorrido de la demo | Abrir despacho / Planificar viaje |
| **Cambiar vista** | perfil, selector | Monitoreo (Andrea Martínez) · Vista cliente (Rosa García) | |
| **Ajustes de la demo** y **¿Restablecer la demo?** | Ajustes | Cambiar vista, Restablecer datos de ejemplo | Restablecer |

---

## 5. Mapeo a features

### 5.1 Pantallas y diálogos del prototipo

| Prototipo | Feature | Nota |
|---|---|---|
| Riel, encabezado, pie | `sistema-de-diseno` (base y `MarcoApp`, R24) + `pantalla-inicio` (menú lateral y barra superior completa, según «Fuera de alcance» de la spec 6) | El riel cambia R24 (ver §7d) |
| Inicio | `pantalla-inicio` | KPIs de `migracion-lectura-viajes` R15; «En riesgo», «En ruta» y las variaciones necesitan `motor-reglas`, `mapa-en-vivo` e histórico (la spec 5 deja la comparación a `pantalla-inicio`) |
| Despacho | `pantalla-despacho` (solo lectura) | las acciones son de `motor-reglas`; el mapa de despacho, de `mapa-en-vivo` |
| Viajes (lista) | `pantalla-despacho` (como lo dejó el leader en `docs/referencia/README.md`) | Ninguna ruta de AGENTS §9.3 es la lista; `pantalla-despacho` pide «listado paginado con filtros en la URL» |
| Viaje (detalle) | `pantalla-detalle-viaje` | Registrar horario real, incidencia y nota: `migracion-escritura-monitoreo`; Compartir: `enlace-publico-seguimiento`; tarjeta «Motor de reglas»: `motor-reglas` |
| Seguimiento en vivo + ficha de unidad | `mapa-en-vivo` | El modo Lista es la «lista equivalente accesible» que pide la feature |
| Incidencias | `migracion-escritura-monitoreo` (escritura) + `migracion-lectura-viajes` (lectura) | No hay feature de pantalla; la ruta `_monitoreo/incidencias` sí está en AGENTS §9.3 |
| Bitácora | `migracion-escritura-monitoreo` (`bitacora_eventos`) | Sin feature de pantalla ni ruta en AGENTS §9.3, ni endpoint de lectura de eventos |
| Planificar viaje | `migracion-portal-cliente` | |
| Mis viajes | `pantalla-mis-viajes` | «Compartir con mi equipo» y «Escribir a monitoreo» no tienen feature |
| Enlace público | `enlace-publico-seguimiento` (`web/src/routes/s.$token.tsx`) | |
| Propuesta / desvío | `motor-reglas` | |
| Compartir seguimiento | `enlace-publico-seguimiento` | El envío a destinatarios no está en sus criterios |
| Registrar horario real, Registrar incidencia | `migracion-escritura-monitoreo` | |
| Nota de bitácora | `migracion-escritura-monitoreo` (implícito) | No está en sus criterios |
| Avisar al cliente | `motor-reglas` (regla «Cita en riesgo → avisar nueva ETA», PLAN §6) | El canal (correo, WhatsApp, en la app) no está decidido |
| Buscar viajes | `pantalla-inicio` (buscador con ⌘K, según la spec 6) + `q` de `migracion-lectura-viajes` | |
| Notificaciones | `migracion-notificaciones` | **Contenido distinto**: la spec (R13–R14) muestra lotes de «planificación registrada»; el prototipo, eventos e incidencias |
| Reglas de monitoreo | `motor-reglas` | La feature pide umbral editable por admin; el prototipo es solo lectura |
| Toast | `motor-reglas` (según la spec 6) | |
| Guía rápida, Cambiar vista, Ajustes y Restablecer | ninguna | Son de la demo |

### 5.2 Lo que el prototipo muestra y no tiene feature (posible hueco de alcance)

1. **Página de Bitácora global** («Actividad de la operación») y **notas manuales** («Añadir nota»).
2. **Estados de incidencia** (Abierta → En seguimiento → Resuelta) y la pantalla de
   incidencias: `viaje_incidencias` no tiene columna de estado.
3. **Mensajería**: «Avisar al cliente» con texto libre, «Escribir a monitoreo» (cliente),
   «Mensaje al operador» y el aviso visible en Mis viajes.
4. **Envío del enlace a destinatarios** (cliente, recepción de mercancía).
5. **Desvío sugerido** con ruta alternativa, distancia adicional y tiempo recuperado:
   necesita tráfico y un motor de rutas; no está en la tabla de reglas de PLAN §6.
6. **Borradores** de planificación.
7. **Variaciones de KPI contra la semana pasada** y contra las 09:00 h.
8. **Ficha de unidad** con tipo de caja («Caja seca») y foto: no hay esos datos.
9. **Nuevo viaje desde monitoreo** (Planificar en el riel de monitoreo).
10. **Compartir desde el portal del cliente.**
11. **Validación de empalme por operador** (no solo por unidad).
12. **Vista Mixta** del seguimiento y modo Lista dentro del mapa.
13. **Guía rápida / ayuda.**

### 5.3 Lo que una feature pide y el prototipo no muestra

- `migracion-escritura-monitoreo`: papelera, reapertura, cambio de estado, solicitudes de
  edición de tramo, GPS (`gps_estado`), `vacio_real`, `regreso_origen_real`; antes y después
  en la bitácora.
- `migracion-portal-cliente`: duplicar viaje; pantallas de unidades, operadores y contactos;
  `requiere_regreso_origen` y `regreso_origen_programado`.
- `migracion-importar-informes`: importar Excel con errores por fila, informes, PDF, KPIs.
- `migracion-administracion`: usuarios, clientes y su asignación.
- `migracion-notificaciones`: panel de lotes, «Marcar todas», avisos de escritorio.
- `migracion-convivencia-lectura`: «hora del último refresco» y el mensaje de solo lectura (503).
- `motor-reglas`: «Editar» una propuesta (product.md: «se aprueba, se edita o se descarta») y
  la edición de umbrales.
- `migracion-auth-roles` y `sistema-de-diseno` R33: `/entrar`, `/sin-acceso`,
  `/doble-factor`, «Mi cuenta» y «Cerrar sesión» no aparecen (el avatar abre el selector de vista).
- `cliente_lector`: la Vista cliente siempre puede planificar y compartir.
- visual-direction §6: estados de carga, error, sin permiso y «hace 42 min» en dato desactualizado.
- Estados «En patio» y «Cancelado».

---

## 6. Comportamientos de negocio que sugiere el prototipo

Solo se reportan; el prototipo no define reglas (README de referencia y AGENTS §9.1).

| # | El prototipo sugiere | Choca con o falta en |
|---|---|---|
| 1 | Monitoreo planifica viajes («Nuevo viaje», Planificar en su riel) | product §6 y PLAN §2: Planificar es del portal del cliente; regla de oro «el cliente captura lo programado». ¿Monitoreo puede capturar programado (el importador de Excel ya lo hace)? **Decisión del humano** |
| 2 | El cliente genera enlaces públicos y elige qué se ve («Compartir con mi equipo») | product T5: lo comparte el monitorista. **Alcance: qué ven y hacen los clientes** |
| 3 | Mensajes libres: monitoreo → cliente, cliente → monitoreo, monitoreo → operador | product §3 solo habla de avisos propuestos por reglas; no hay entidad ni canal |
| 4 | Avisos de monitoreo visibles para el cliente en Mis viajes | `migracion-notificaciones` R13: el cliente no ve notificaciones |
| 5 | Incidencias con estado (Abierta, En seguimiento, Resuelta) y «Prioridad» | product §5: incidencia con tipo y **severidad** (alta, media, baja), sin estado |
| 6 | Cuatro hitos reales: Salida de patio, **Llegada a carga**, Salida de carga, Descarga; el siguiente hito solo después del anterior; al registrar la descarga el tramo se completa solo y pasa al siguiente | product §5: reales `*_real`, `vacio_real` y `regreso_origen_real` (faltan vacío y regreso); el real de la cita es `cita_carga_real`, no «llegada a carga»; el paso automático a completado no está en product |
| 7 | Estados En tiempo, En riesgo, Con retraso, Sin GPS, Programado, Completado | product §5: `planificado`, `en_curso`, `completado`, `cancelado` (falta Cancelado); visual-direction §5: «Retraso» (no «Con retraso») y «En patio» |
| 8 | Planificar con una sola fecha y horas sin fecha; «el nuevo tramo debe terminar el mismo día» | product §5: un viaje «puede abarcar varios días» (`viajes.fecha_fin`, horarios `timestamptz`) |
| 9 | Orden de horarios también entre tramos; empalme por **operador**; no se planifica en fechas pasadas | product §6 solo pide orden dentro del tramo y empalme por unidad |
| 10 | Campos Carretera, Distancia en km (obligatoria) y Patio de salida | No existen en `viaje_tramos` ni en `tramos_catalogo` (hay `ruta`, `origen`, `lugar_carga`, `destino`, `instrucciones`) |
| 11 | El folio lo genera la app (TN-48340…) | product §5 no dice quién asigna el folio |
| 12 | «Ventana de entrega 12:00 – 13:00» y «ETA fuera de ventana» | Solo hay `descarga_programada` (una hora); PLAN §6 habla de «ventana de descarga» sin dato que la guarde |
| 13 | Propuestas de cambio de ruta y de mensaje al operador; umbrales fijos (detenido 40 min) | PLAN §6: «Detenido > 20 min → llamar al operador»; «GPS sin reporte → llamar al operador»; umbral editable por admin |
| 14 | La esfera animada del «motor de reglas» y del selector Monitoreo | product §9: las decisiones no las toma un modelo de IA; la esfera es la metáfora de un asistente de IA |
| 15 | Ningún «Editar» en la propuesta | product §3 y PLAN §6: aprobar, **editar** o descartar |
| 16 | Bitácora con título y nota | product §6: quién, cuándo, **antes, después** y qué regla |
| 17 | Cambio libre entre Monitoreo y Vista cliente; sin distinción admin/monitorista ni editor/lector | product §1 y §6: el rol sale de PostgreSQL |
| 18 | Enlace con clave de 8 bytes, vencimiento en el navegador; muestra folio y unidad | `enlace-publico-seguimiento`: token de 32 bytes, sin IDs internos ni operador por omisión (el prototipo sí apaga el operador por omisión) |
| 19 | El cliente ve nombre y foto del operador, velocidad y ETA | product §10: datos personales de operadores con cuidado; no hay fotos en la base |
| 20 | Vocabulario: «Cita» = descarga en la tarjeta destacada y en la columna «Cita» de Viajes; «Punto de carga» | product §5: «cita» es `cita_carga`; «lugar de carga». También «Compartir ETA» y «Compartir seguimiento», «Nuevo viaje» y «Planificar viaje», «Nueva incidencia» y «Registrar incidencia» nombran la misma acción con dos nombres (visual-direction §7) |

---

## 7. Diferencias con lo vigente

### 7a. Token por token (visual-direction §3 y DISENO)

ΔE2000 con `$TMPDIR/proto/deltae.py`: menos de 2 casi no se nota; más de 5 se nota.

| Token vigente | Valor vigente | Prototipo | ΔE | Comentario |
|---|---|---|---|---|
| `--color-fondo-app` | `#E9EAEE` | — | | **Desaparece**: no hay marco sobre fondo; la página es blanca con el riel `#f7f7f8` |
| `--color-marco` | `#FFFFFF` | `#ffffff` (toda la página) | 0 | cambia de papel |
| `--color-tarjeta` | `#F5F5F7` | `--soft #f7f7f8` | 0.7 | |
| `--color-tarjeta-acento` | `#F1EEFE` | `--lav #f1efff` (+ degradado `#f2efff→#efedff`) | 0.5 | |
| `--color-chip` | `#FFFFFF` | blanco (`#fffffff7`, `#ffffffed` con alfa) | 0 | |
| `--color-control` | `#F2F2F5` | `.search #f7f7f8`, `.tabs #f5f5f7`, hover `#ececf1` | 0.8–1.4 | tres valores |
| `--color-borde` | `#E4E4E8` | `--line #e7e7ea` | 0.8 | |
| `--color-borde-control` | `#878A92` | campos `#dbdbe2`; botones `--line` | 22.7 | **regresión**: 3.45 → 1.38 |
| `--color-separador` | `#ECECEF` | `--line`, `#efeff2` | 1.1 | se funde con `borde` |
| `--color-texto` | `#141417` | `--ink #19191d` | 1.8 | |
| `--color-texto-2` | `#3C3F45` | `#545560`, `#51515b`, `#5d5e67` | 8.4 | más claro y en tres valores |
| `--color-texto-tenue` | `#686B73` | `--muted #686970`; etiqueta `#707179`; 9 grises más | 1.2 / 2.7 | |
| `--color-acento` | `#5B41F2` | `--accent #6442ed` | 1.2 | casi igual |
| `--color-acento-hover` | `#4330D0` | `--deep #5532dc` | 2.8 | además es el color de los enlaces |
| `--color-acento-suave` | `#EEEAFE` | `--lav #f1efff` (`.plan` `#ece7ff`) | 2.1 | |
| `--color-acento-borde` | `#CFC6FB` | `#8e78ee` (tarjeta elegida) | | más oscuro |
| `--color-negro` | `#141417` | `--ink #19191d`; hover `#363641` | 1.8 | vigente: hover `texto-2` |
| riesgo bg / texto / punto | `#FEF0C7` / `#B54708` / `#F79009` | `#fff0d6` / `#975206` / `#efaa31` | 4.9 / 9.4 / 9.4 | el punto pierde contraste (2.01 sobre blanco) |
| retraso bg / texto / punto | `#FDECEA` / `#B42318` / `#D92D20` | `#ffe6e9` / `#c12c3a` y `#c63646` / `#e75058`, `#e65460`, `#e34e58`, `#ee5b62` | 4.0 / 8.3–10.9 / 11.8 | seis rojos |
| ok bg / texto / punto | `#DCFAE6` / `#067647` / `#12B76A` | `#dff8ec` / `#067550` y `#09815c` / `#168369`, `#14a270`, `#10aa74` | 3.3 / 2.7–5.2 / 19.2 | |
| delta-positiva bg / texto | `#D9F99D` / `#365314` | `.lime #ddfa8c` / `#375006` | 3.1 / 2.3 | también se usa para «En ventana» |
| neutro bg / texto | `#F2F2F5` / `#55585F` | `#eeeeef` / `#52535b` | 1.4 / 2.2 | |
| — | | **nuevos:** chip programado `#ece7ff/#5c3adc`; foco `#9f8eff`; borde de campo con foco `#856cee`; barras del cronograma `#7051ee`, «ahora» `#9475fd`; tooltip `#18181d`; toast `#17171c`; `.dark:hover #363641`; pista `#e7e6ec`; interruptor `#cdccd1`; logo `#17161C` y lima `#C2F649`; paleta del mapa; `--gold` sin uso | | |

**Conclusión de 7a:** superficies, texto y acento cambian menos de ΔE 2.8, casi
imperceptible. Lo que cambia la cara del producto es la **estructura** (sin marco, riel de
80 px, tarjetas nuevas, fotos), no la paleta. Los cambios de color que sí se notan (los
rojos, el naranja, el verde del mapa) **empeoran** el contraste o multiplican valores.

**Tipografía:** título 40/400/−0.02em → fluido 29–45/480/−0.055em; KPI 34/400 → 30–43/490;
título de tarjeta 22–24/400 → 21–30/510; horas 26/400 → 24–32/500; sección 16/600 →
16.8/610; **cuerpo 13–14 → 16 px**; etiqueta 11/500–600/+0.07em → 12/530/+0.042em; nuevo
tracking global −0.022em; pesos 400/500/600 → 16 pesos entre 420 y 610.

**Forma:** marco 28 → desaparece; tarjeta 24 → 22 (19, 18); modal 24 → 26; chip de dato 14
→ 14/15/12; ícono de menú 12 → 14; botón 999 → 40 (píldora); campo 12 (nuevo en la spec 6)
→ 11. **Espaciado:** escala 4–32 y 20 entre tarjetas → 18 (14) entre tarjetas, relleno
fluido 18–30, sin escala. **Sombras:** solo modal y toast → unas 20. **Movimiento:**
150–200 ms → .18, .2, .24, .26, .35 s y una animación infinita. **Foco:** 2 px acento
(design de la spec 6) → 3 px `#9f8eff`. **Breakpoints:** referencia 1440, columna bajo 1024,
una columna a 390 → 10 cortes de ancho, 3 de alto y 3 container queries; apila a 960 y a
760. **Menú:** 72 px → 80 px; en celular «arriba» → **abajo**. **Imágenes:** ilustraciones
propias (`mapa-bajio.svg`, `tracto-caja.svg`) → foto del tracto, retratos y mapa SVG
generado por código.

### 7b. Componentes (visual-direction §5 y DISENO)

| Componente | Cambio |
|---|---|
| Marco (`fondo-app` + marco blanco de radio 28) | **Se quita.** Página blanca con riel fijo |
| Menú lateral | 80 px; activo blanco con sombra (vigente: `acento-suave`); tooltip; logo arriba; Ayuda, Ajustes y perfil abajo; barra **inferior** en celular; destinos distintos (ver §9 de este reporte) |
| Barra superior | El chip «Monitoreando N · M por aprobar» se cambia por el selector Monitoreo / Vista cliente con la esfera; Ctrl K además de ⌘K; herramientas distintas por pantalla; botón Volver |
| Fila de KPIs | Igual en idea; cada KPI es un botón que filtra; chip lima |
| Tarjeta de viaje destacado | Sin «chip de la regla que lo marcó» (lo reemplaza el chip «Desvío sugerido»); dos horas (Cita y ETA) en vez de tres (falta Último GPS, que pasa a burbuja); **foto** del tracto con burbujas y líneas guía; operador con foto |
| Línea de avance | Igual en idea; **no pinta el retraso en rojo**; agrega variantes programado y completado; la parada actual muestra «57D · 11:51» |
| Panel de reglas | Igual en estructura; agrega esfera animada y degradado; «Ver bitácora» |
| Acción propuesta | Sin «Aprobar» en la tarjeta (solo en el diálogo); agrega «Ubicar»; chip de beneficio en verde |
| Modal de confirmación | Sin «Editar»; «Rechazar» pasa a «Descartar» (botón con borde rojo); agrega «Ver viaje» y el campo «Mensaje al operador» |
| Línea de tiempo por operador | Sin proyección punteada; barra real gris; etiqueta con borde al final; variante compacta |
| Mapa | SVG esquemático (no MapLibre); marcadores con ícono; morado = programado, verde = completado; sin «blanco con borde = en patio»; leyenda solo en mapas grandes; zoom propio |
| Toast | Sin el check verde |
| Chip de estado | Ícono + texto, 12.3 px / 570 (vigente: 11 px / 600, sin punto); tonos nuevos `plan` y `lime`; «Con retraso» |
| Botón | 40 px de alto (vigente 44); variante «enlace» en `--deep`; destructivo con borde; sin estado de carga; deshabilitado por opacidad |
| Campo | Borde `#dbdbe2`, radio 11, sin estado de error ni «(obligatorio)»; buscador sin borde dentro de un diálogo |
| **Nuevos** | segmentado (`.tabs`), filtros, tarjeta de viaje en cola, cola, tabla, ficha de unidad, pares de dato (`.pair`), filas clave-valor (`.keyrows`), aviso (`.notice`), línea para copiar, lista de opciones, interruptor, destinatarios, buscador en diálogo, vacío, bitácora (dos formas), rejilla de incidencias, formulario de Planificar con resumen fijo y borradores, avatar con foto, esfera, chip de ruta, burbujas, nota del mapa, etiqueta de marcador, tooltip, contador, barra de avance, barras de causas, pie, página pública, `kbd` |

### 7c. Reglas de visual-direction §6–§9 que el prototipo incumple

**§6 Estados**
- Sin estado de **cargando** ni de **error** de red en ninguna pantalla.
- **Errores** en toast («Completa los campos con texto.», «La hora debe ser posterior a…»),
  no junto al campo.
- **Vacíos** que no invitan a la siguiente acción y llevan un check aunque no haya nada.
- **Sin permiso**: no existe.
- **Contenido largo**: trunca con `…` (`.stop`, `.who`, `.driver`) y usa `nowrap` en
  chips, botones y tablas. Vigente: partir líneas (spec 6 R25).
- **Sin GPS**: «—» y la hora del último GPS, sin antigüedad («hace 42 min»).
- **Éxito**: el toast no lleva check verde.

**§7 Textos**
- Una acción con dos nombres: «Compartir ETA» y «Compartir seguimiento»; «Nuevo viaje» y
  «Planificar viaje»; «Nueva incidencia» y «Registrar incidencia»; «Revisar», «Revisar
  propuesta» y «Revisar propuestas».
- Métricas inventadas («vs. 197 el martes pasado», «+6 desde las 09:00 h»).

**§8 Accesibilidad**
- Contraste: ver §2.1 (foco, bordes, contadores, barras, textos sobre el degradado).
- **Objetivos menores de 44×44:** `.btn` y `.ib` 40; `.btn.sm` y `.tabs .btn` 33 (31 en
  móvil); `.mapbtn` 35; `.btn.link` 28; `.taglink` 25; `.switch` 39×23; riel en móvil
  39×41 (35 y 32 de ancho en pantallas chicas); **marcadores 21–27 px**, debajo incluso del
  mínimo de 24 px de WCAG 2.2 (2.5.8).
- **Solo color:**
  - cronograma en móvil (`.bar { font-size: 0 }`, bajo 760 px), en el compacto bajo
    440 px y en Despacho entre 1101 y 1240 px;
  - `.bar.riesgo` usa el mismo violeta que «en tiempo»;
  - marcadores en tiempo, en riesgo, programado y completado comparten el ícono de camión
    y el `aria-label` «Localizar <unidad>» no dice el estado;
  - el marcador en foco «en tiempo» se pinta acento, que la leyenda no explica.
- **Leyenda** ausente en el mapa de Inicio, de Mis viajes y del enlace público; sin lista
  equivalente en Inicio.
- Filas de tabla con `cursor: pointer` que no son enfocables.
- Tamaños de texto de 9.6–10.6 px en pantallas angostas (vigente: etiqueta mínima 11 px).
- El `scrollIntoView` suave ignora `prefers-reduced-motion`.

**§9 Prohibido**
- **Fotos:** retratos de personas (`equipo.webp`) como avatares y una foto del tracto.
  Vigente §3: «solo las ilustraciones propias del prototipo; nada de stock».
- **Gradientes decorativos:** `.vehicle`, `.summary` y `.orb`.
- **Más de un acento:**
  - lima en el logo;
  - chip lima para un estado («En ventana»);
  - chip `plan` (acento) para el folio en Planificar, que no es un estado.
- **Rojo, naranja y verde fuera de estados:**
  - verde para el beneficio de una propuesta («GEO-05 a GEO-04», «Sin señal desde las
    11:20»);
  - punto verde «en línea» del perfil;
  - punto verde «Red en vivo»;
  - verde en cada entrada de la bitácora;
  - rojo y naranja para la **prioridad** de incidencias (y el KPI «+6»).
- **Sombras:** el prototipo pone sombras en botones, menú, burbujas, mapa, tarjetas
  elegidas y pestañas. Vigente §3: «sombra solo en modal y toast».
- **Rejilla de tarjetas idénticas** en Incidencias.
- **Mezclar programado y real sin decirlo:** la línea de avance muestra el real si existe y,
  si no, el programado, sin marcar cuál es (`l.real[n] || l.prog[n]`). La tarjeta de la
  cola y la tabla muestran la hora de descarga sin decir que es programada.
- **`generic-tells.md`:**
  - degradados morados;
  - blur sin motivo (fondo del diálogo y barra móvil);
  - etiqueta en MAYÚSCULAS encima de cada título;
  - animación de entrada en cada página;
  - tarjetas que se elevan o se mueven al pasar el ratón;
  - causas numeradas «07 / 05 / 04 / 02»;
  - metadatos unidos con «·» en todas partes;
  - la esfera de «IA»;
  - valores sueltos en cada selector (no hay tokens de tamaño, peso ni radio).

### 7d. Requisitos de `specs/sistema-de-diseno` que habría que cambiar

La spec está `spec_ready`, aprobada por delegación el 2026-12-15. Si se adopta el prototipo
**tal cual**, cambian estos requisitos. Si se adopta solo la estructura con los tokens
vigentes (ver §9), casi todos quedan igual.

| R-id | Qué dice hoy | Por qué cambiaría |
|---|---|---|
| R1 | Tokens = tabla de visual-direction §3 | No cambia el requisito, sí la tabla. Habría que quitar `fondo-app` (si no hay marco) y agregar el chip programado (`acento` ya estaba previsto en design) y, si se aceptan, foco, sombras de elementos flotantes y lima |
| R2 | Pesos 400/500/600; roles con tamaño fijo | El prototipo usa 16 pesos, tamaños fluidos (`clamp`), cuerpo de 16 px, etiqueta de 12 px y tracking global −0.022em |
| R3 | Escala 4–32; radios marco 28, tarjeta 24, modal 24, campo 12, ícono 12; sombras solo modal y toast; foco 2 px acento | Separación 18, radios 22/26/11/14, sombras en elementos flotantes; el foco del prototipo (`#9f8eff`) **falla** 3:1, así que conviene mantener el de R3 |
| R4 | Espaciado solo 0–8 de la escala | Los 18 px y los rellenos del prototipo no entran; habría que ampliar la escala o redondear |
| R7 | 5 variantes, 44 px, `cuerpo-chico` semibold | 40 px de alto; variante «enlace» en `acento-hover`; destructivo con borde |
| R11 | Botón de ícono 44×44 con ícono de 20 | `.ib` 40×40, ícono 19; riel 45 con ícono 21 |
| R13, R17 | Borde `borde-control`, radio `campo`; búsqueda en píldora con borde | El prototipo no tiene borde visible (1.38:1) y busca en un diálogo. Conviene **mantener** R13 |
| R19 | Tonos ok/riesgo/retraso/neutro, 11 px semibold, sin punto, muestra «Retraso» y «En patio» | El prototipo agrega ícono por estado, 12 px, tonos `plan` (Programado) y `lime`, y dice «Con retraso», «Programado» y «Completado». Sin «En patio» |
| R21 | Tarjeta normal y acento, relleno 20, sin sombra | Falta el tono «hoja» (blanca con borde, `.sheet`); relleno fluido |
| R22 | `titulo-pagina` en peso 400; acciones a la derecha desde 1024 | h1 en 480; el prototipo apila a 960; agrega botón Volver |
| R23 | Aviso error e informativo | Agrega un aviso de éxito (`.notice.green`) |
| R24 | `MarcoApp`: `fondo-app` + 20 px + marco radio 28 + barra superior | **Cambia de raíz:** riel fijo a la izquierda (barra inferior en celular), sin marco, página blanca. `PantallaDePaso` dejaría de ir sobre `fondo-app`. La «regla de superficies» de design (nada de `texto-tenue` ni `borde-control` sobre `fondo-app`) perdería su motivo |
| R25 | Partir líneas, nunca desbordar | El prototipo trunca: conviene **mantener** R25 |
| R26 | Pares de contraste de la tabla de design | Hay que agregar los pares nuevos (programado, lima, contador, barras del cronograma) y cambiar los valores si cambian los tokens |
| R29 + migracion-auth-roles R26 | Clerk toma `colorPrimary` de `--color-acento` | Si el acento pasa a `#6442ed`, **migracion-auth-roles R26** (aprobada y `done`) dice textual `#5B41F2`, y `entrar.test.tsx` comprueba ese literal. Choca con **R34** de esta spec («sin cambiar sus aserciones»). Habría que enmendar las dos o conservar `#5B41F2` |
| R33 | Reviste `/entrar`, `/sin-acceso`, `/doble-factor`, layouts con nombre, «Mi cuenta» y «Cerrar sesión» | El prototipo no tiene dónde van «Mi cuenta» y «Cerrar sesión»: el avatar del riel abre el selector de vista. Habría que decidir su lugar (por ejemplo, un menú en el avatar) |
| R35 | Muestra con cada componente | Sin cambio, salvo los componentes nuevos que se agreguen |
| «Fuera de alcance» | Ilustraciones `mapa-bajio.svg` y `tracto-caja.svg` | Esos archivos ya no están en el árbol de trabajo (borrados, sin commit). La referencia queda rota |

**`design.md` de la spec 6**, referencias que quedan rotas o desactualizadas:
- l. 12–13: fuentes `docs/referencia/video/` y `.dc.html`;
- l. 77: `--radius-campo` sale de `.fld` de `Cliente-Planificar.dc.html` (borrado; el campo
  nuevo mide 11 px);
- l. 88: «Es el foco de los prototipos (`outline: 2px solid #5B41F2`)» (el nuevo usa 3 px
  `#9f8eff`);
- l. 165: «Sin punto de color: el prototipo no lo usa» (el nuevo lleva ícono);
- l. 166: los tonos `acento` y `delta-positiva` «se agregan cuando una pantalla los pida»
  (el prototipo ya los pide);
- l. 359: el riesgo de la flecha «→» sigue vigente: el prototipo la usa en todas las rutas y
  su `Inter.woff2` completo la trae; los subconjuntos de Fontsource no;
- l. 367: menú lateral de 72 px con el activo en `acento-suave`;
- l. 424: referencia `01-inicio.jpg`.

**Otros documentos con referencias rotas:**
- `docs/DISENO.md` l. 5;
- `docs/visual-direction.md` l. 11–12 (`docs/referencia/video/`) y l. 111 (`mapa-bajio.svg`,
  `tracto-caja.svg`);
- `specs/sistema-de-diseno/requirements.md` l. 233.

### 7e. Código existente que tocan estos tokens (no se cambió nada)

| Archivo | Hoy | Qué cambiaría al implementar `sistema-de-diseno` con el prototipo |
|---|---|---|
| `web/src/styles/tokens.css` | Un token: `--text-titulo-pagina` 2.5rem, −0.02em | Si se toma el título del prototipo: tamaño fluido y −0.055em. Todo lo demás lo agrega la spec 6 igual |
| `web/src/lib/auth/aplicacion.tsx:21` | `COLOR_ACENTO = "#5B41F2"` | Ya debía salir del token (R29). Si el acento cambia, también `entrar.test.tsx:28,35` y el texto de migracion-auth-roles R26 |
| `web/src/lib/auth/marco.tsx` | `MarcoDeUsuario`: `header` con `border-b`, nombre, «Mi cuenta» y «Cerrar sesión» (`BOTON = "min-h-11 rounded-full border px-4"`) | Con el riel del prototipo, el nombre y los dos botones pasarían al pie del riel (menú del avatar) o a la barra superior. Lo usan `_monitoreo.tsx` y `_cliente.tsx` |
| `web/src/lib/auth/pantallas.tsx` | `CargandoSesion` (`min-h-dvh`), `FallaDeClerk` y `FallaDeSesion` (`max-w-prose p-6`, `BOTON`) | `PantallaDePaso` sobre blanco en vez de `fondo-app` (R24) |
| `web/src/lib/auth/guardas.tsx` | `AvisoDeGrupo` con `Link` subrayado | `EnlaceBoton` (sin cambio por el prototipo) |
| `web/src/routes/entrar.tsx` | `main` centrado con `SignIn` | `PantallaDePaso`; el prototipo no tiene pantalla de entrada (podría llevar el logo si se aprueba) |
| `web/src/routes/sin-acceso.tsx`, `doble-factor.tsx` | `h1 text-titulo-pagina font-normal`, botones `rounded-full border` | Sin cambio de fondo por el prototipo, salvo el título y los botones de 40/44 px |
| `web/src/routes/_monitoreo/inicio.tsx`, `_cliente/mis-viajes.tsx` | `h1` «Inicio» y «Mis viajes» | El prototipo titula Inicio «Buenos días, <nombre>» con fecha y hora: lo decide `pantalla-inicio` |

---

## 8. Recursos

| Archivo | Tamaño | Qué es | Licencia | ¿Copiar a `web/`? |
|---|---|---|---|---|
| `assets/Inter.woff2` | 344 964 B | Inter variable completa (100–900), un archivo sin subconjuntos | SIL OFL 1.1, «Copyright 2020 The Inter Project Authors» (`Inter-LICENSE.txt`, 93 líneas) | **No.** La spec 6 usa `@fontsource-variable/inter` (misma licencia, subconjuntos por `unicode-range`, hash en el lockfile) |
| `icons.js` | 23 034 B | ~130 íconos Lucide como cadenas SVG, trazo 1.8 | ISC «Copyright (c) 2026 Lucide Icons and Contributors» + **MIT** (Cole Bemis) para los derivados de Feather (`Lucide-LICENSE.txt`) | **No.** Usar `lucide-react` (spec 6). Ojo con el trazo: Lucide trae 2 por omisión y el prototipo usa 1.8 |
| `assets/tracker.svg` | 239 B | Logo de 44×44: cuadro redondeado `#17161C` (rx 14), una «T» blanca estilizada y un punto lima `#C2F649`. También es el favicon | Sin licencia ni procedencia | **Preguntar al humano** si es la marca de TRACKER MEXICO GPS. Si no lo es, no inventar marca |
| `assets/tracto.webp` | 127 896 B (1280×503, con alfa) | **Foto** realista de un tractocamión blanco convencional con caja seca y una marca violeta «//» en la caja; sin logos visibles; recuerda un Freightliner Cascadia. Original `originales/tracto.png` 2 017 191 B (1999×786) | Sin licencia ni procedencia (parece generada) | **Decisión del humano**: va contra «solo ilustraciones propias» (visual-direction §3) |
| `assets/equipo.webp` | 58 736 B (540×540) | **Sí, retratos de personas:** rejilla 3×3 de 9 retratos fotográficos de hombres y mujeres en patios de carga. Se usan como avatares de operadores, de la monitorista «Andrea» (n.º 6) y de la clienta «Rosa García» (n.º 7). Original `originales/equipo.png` 2 508 371 B (1254×1254) | Sin licencia ni procedencia (parecen generados) | **No.** No hay fotos en la base (`operadores`, `usuarios`), son datos personales y van contra §3 y §9. Usar iniciales o nada |
| `herramientas/exportar.py` | 1 773 B | Arma el HTML único en base64 | | No |
| `TrackerMex-Prototipo.html` | 1 013 285 B | Copia autónoma (no se leyó) | | No |

**Red, código dinámico y almacenamiento** (búsqueda en todos los `.js`, `.css` y `index.html`):
- **Sin llamadas de red:** no hay `fetch`, `XMLHttpRequest`, `WebSocket`, `EventSource`,
  `import()` ni CDN. La única URL es `http://www.w3.org/2000/svg`, dentro del SVG en línea
  de la flecha del `select`. La fuente y las imágenes son locales.
- **Sin `eval` ni `new Function`.**
- **`localStorage`** con la clave `tracker-mex-demo-v1` (`datos.js`: `loadData`, `save`) y un
  escucha del evento `storage` para sincronizar pestañas.
- **No conviene copiar:**
  - la interfaz completa se arma con plantillas de texto e `innerHTML`; `esc()` cubre parte,
    pero folios, unidades y días se interpolan sin escapar, y vienen de `localStorage`;
  - `history.pushState` con rutas en el hash;
  - claves de enlace de **8 bytes** (`crypto.getRandomValues`), con el vencimiento calculado
    en el navegador (`Date.now()`); la feature pide 32 bytes y control en el servidor;
  - `navigator.clipboard.writeText` con respaldo en `document.execCommand('copy')`, que está
    obsoleto;
  - `style` en línea con posiciones y anchos (permitidos por R4) y con la posición del
    avatar;
  - el mapa SVG generado con un aleatorio con semilla, sin coordenadas reales (el stack pide
    MapLibre con OpenFreeMap);
  - la carpeta `.claude/` vacía dentro de `prototipo nuevo y mejorado/` y de su `web/`.

---

## 9. Recomendación

### Adoptar tal cual (estructura e interacción)

- Arquitectura de pantallas: riel con tooltip y contador, encabezado con eyebrow y
  herramientas por pantalla, fila de KPIs que filtra, Despacho en tres columnas, Seguimiento
  con modos Mapa · Mixta · Lista (la Lista es la alternativa accesible que pide
  `mapa-en-vivo`), detalle con «Programado vs. real» por tramo y bitácora del viaje.
- Planificar con validaciones en vivo en un resumen fijo.
- Diálogo de compartir con permisos, vigencia y «Desactivar».
- Ficha de unidad.
- `<dialog>` nativo, toast con `role="status"`, `aria-current` y `aria-pressed`, nombres
  accesibles en botones de ícono.
- Chips con ícono + texto.
- Aviso «Falta georreferenciar esta ruta» para rutas sin coordenadas.
- Lucide e Inter (por paquete, no los archivos).

### Ajustar

- **Mantener los valores de los tokens vigentes.** El prototipo cambia superficies, texto y
  acento en menos de ΔE 2.8 (§7a): el cambio visual está en la estructura. Mantener los
  valores evita enmendar migracion-auth-roles R26 y `entrar.test.tsx`, y conserva los
  contrastes ya medidos.
- Agregar solo los tokens que el prototipo pide de verdad: el chip programado
  (`acento-suave` / `acento`, 5.64:1 en el prototipo) y, si se aprueba, una sombra para
  elementos que flotan sobre el mapa.
- Foco de 2 px en el acento (5.23–5.93 en todas las superficies) en vez de `#9f8eff`.
- `borde-control` en campos, botones con borde, buscador e interruptor apagado.
- Pestaña activa con un indicador de 3:1.
- Contadores, barras del cronograma y marcador de riesgo con los tonos oscuros de estado,
  más un ícono distinto por estado en el mapa y el estado en su `aria-label`.
- Texto en las barras del cronograma también en móvil.
- Leyenda en todos los mapas.
- 44×44 como mínimo.
- Etiqueta mínima de 11 px.
- Errores junto al campo.
- Estados de carga, error y sin permiso.
- «hace N min» para el GPS.
- Partir textos en vez de truncar.
- Un solo nombre por acción.
- Distinguir siempre programado y real en la línea de avance.
- Un solo rojo, un solo verde y un solo naranja de texto (los tokens).
- Prioridad de incidencias sin colores de estado, o decidir que la severidad sí es un estado.
- Decidir si el menú en celular va abajo, como en el prototipo, o arriba, como dice
  visual-direction §4.

### Dejar fuera

- Retratos (`equipo.webp`) y avatares con foto.
- Foto del tracto, salvo que el humano lo apruebe.
- Logo y lima sin confirmar la marca.
- La esfera «IA».
- Degradados decorativos.
- Sombras generales.
- Animación de entrada por página.
- Selector Monitoreo / Vista cliente, Ajustes, Restablecer y Guía de la demo.
- `localStorage`, `innerHTML` y el mapa SVG generado.
- KPIs comparativos hasta que haya histórico.

### Decisiones abiertas

**Para el humano** (negocio, alcance o lo que ven los clientes; no se aprueban por delegación):
1. ¿Monitoreo puede planificar viajes («Nuevo viaje»)?
2. ¿El cliente puede compartir enlaces públicos?
3. ¿Hay mensajería (avisar al cliente, escribir a monitoreo, mensaje al operador) y por qué
   canal?
4. ¿Las incidencias tienen estado (Abierta, En seguimiento, Resuelta)?
5. ¿Se agregan carretera, distancia y ventana de entrega al tramo?
6. ¿Se valida el empalme por operador y el orden entre tramos? ¿Un viaje puede cruzar días
   en Planificar?
7. ¿Entra el «desvío sugerido» (necesita tráfico y un motor de rutas)?
8. ¿Hay página de Bitácora global y notas manuales?
9. Logo, nombre «TrackerMex», foto del tracto y retratos.
10. Si se acepta cambiar la estructura de la spec 6 (R24 sin marco, R33 dónde van «Mi
    cuenta» y «Cerrar sesión»), ya aprobada por delegación.

**Técnicas** (el leader puede aprobarlas con la regla de §3):
1. Mantener los valores de los tokens y agregar solo el tono programado.
2. Foco en acento.
3. Escala de espaciado y radios redondeados a la vigente.
4. Pesos 400/500/600.
5. Ícono en `ChipEstado`.
6. Corregir las referencias rotas de §7d.
