# Sistema visual — «Centro de control claro»

Detalle de cada componente. Los tokens, las reglas y lo prohibido están en `docs/visual-direction.md`; si este documento y aquel no coinciden, manda aquel.

Toma la **estructura del prototipo nuevo** (decisión del humano del 2026-12-15: página blanca, riel de íconos, encabezado con herramientas, tarjetas grandes y redondeadas, un solo acento, panel de acciones propuestas) con los valores de tokens aprobados y las reglas de siempre: el color comunica estado, nunca adorna, y todo estado lleva texto e ícono.

Referencias: las capturas de `docs/referencia/capturas/` (escritorio a 1440 px y celular a 390 px) y el prototipo navegable de `docs/referencia/prototipo/` (HTML sin framework: referencia visual, no código para copiar). Guía de qué captura mirar en cada feature: `docs/referencia/README.md`.

## Cómo se construye

- **shadcn/ui con Base UI.** El CLI (`pnpm exec shadcn add <componente>` desde `web/`, solo el registro oficial) copia cada componente a `web/src/lib/ui/shadcn/`, con el nombre de archivo del CLI (`button.tsx`, `dropdown-menu.tsx`). Ahí se adapta: alturas de 44 px, radios, tipografía y sombras de tracker, foco de 2 px en `acento`, sin opacidades sobre colores, sin `dark:`.
- **Componentes de tracker.** Las pantallas usan solo `web/src/lib/ui/<NombreEnPascal>.tsx` (`Boton`, `Campo`, `ChipEstado`…), que envuelven a los de shadcn con propiedades en español y las reglas que no se pueden olvidar (nombre accesible obligatorio, ícono de estado, «(obligatorio)»). Ninguna pantalla importa de `lib/ui/shadcn/`.
- **Compuestos del dominio** (fila de KPIs, tarjeta de viaje destacado, línea de avance…) llegan con la pantalla que los usa, en `lib/ui/` si los comparten varias pantallas, hechos con los componentes de tracker.
- **Formularios:** `Campo` sobre `Field` de shadcn, con TanStack Form + Zod (no react-hook-form; el componente `form` de shadcn no se instala).

## Base (los construye `sistema-de-diseno`)

### Marco de la app (`MarcoApp`) — capturas `01-inicio`, `16-movil-inicio`, `18-movil-cliente`

- Página `fondo`, sin marco. Un solo `nav` («Navegación principal») que es el riel desde 768 px y la barra inferior debajo, para no duplicar enlaces.
- **Riel:** fijo a la izquierda, 80 px, `tarjeta`, borde derecho `borde`. Logo de 44 × 44 arriba (enlace al inicio del grupo, nombre «TrackerMex»); destinos en botones de 44 × 44 con ícono de 20 px en `texto-2`, radio `icono`; un separador (`separator`) entre grupos; abajo Ayuda y Ajustes solo si tienen destino, y el avatar con el menú de la cuenta.
- **Destino activo:** fondo `fondo`, ícono `acento`, indicador de 3 px en `acento` pegado al borde izquierdo del riel (arriba en la barra inferior) y `aria-current="page"`. Sin sombra (el prototipo usa una; aquí el indicador la reemplaza).
- **Tooltip** (`tooltip`): el nombre del destino al pasar el ratón y con el foco, en `negro` y `blanco`, radio `campo`, sombra `flotante`. El nombre accesible del enlace no depende del tooltip.
- **Contador** (`badge`): número en `blanco` sobre `retraso`, píldora, `etiqueta` en 600, arriba a la derecha del ícono; «99+» desde 100; el nombre accesible del destino lo incluye («Incidencias, 9 sin cerrar»).
- **Barra inferior:** fija abajo, `fondo`, borde superior `borde`, sin desenfoque, con el área segura del teléfono. Hasta 5 destinos y el avatar; con más, los 4 primeros y «Más» (menú con el resto). Sin logo.
- **Ir al contenido:** primer elemento enfocable; visible solo con el foco.
- **Menú de la cuenta** (`dropdown-menu` + `avatar`): el disparador es el avatar (44 × 44) con nombre accesible «Menú de la cuenta»; el menú muestra el nombre del usuario, «Mi cuenta» (la cuenta de Clerk) y «Cerrar sesión». Elementos de 44 px, `cuerpo-chico`, resaltado con fondo `control` y el contorno de foco hacia dentro; `fondo`, borde `borde`, radio `chip`, sombra `flotante`. Esc cierra y devuelve el foco al avatar.

### Encabezado de página (`EncabezadoPagina`) — capturas `01-inicio`, `02-despacho`, `07-detalle-viaje`

- Izquierda: «Volver» opcional (botón de ícono con borde, `ChevronLeft`, nombre «Volver a <destino>»), la miga o la fecha en `etiqueta` mayúsculas `texto-tenue` («OPERACIÓN / DESPACHO», «MARTES, 15 DE DICIEMBRE · 11:58 H · CDMX») y el título `h1` en `titulo-pagina` 500.
- Derecha (desde 1024 px): las herramientas de la pantalla, en fila con 12 px entre ellas. Debajo de 1024 px, bajo el título y en varias filas si hace falta.
- Herramientas que llegan con su feature: buscador con ⌘K / Ctrl K (`pantalla-inicio`), acción principal, campana con contador (`migracion-notificaciones`).

### Botón (`Boton`, `EnlaceBoton`) — base `button`, `spinner`

| Variante | Fondo | Texto | Borde | Hover | Ejemplo |
|---|---|---|---|---|---|
| principal | `acento` | `blanco` | — | `acento-hover` | «Compartir seguimiento», «Enviar a monitoreo» |
| negro | `negro` | `blanco` | — | `texto-2` | «Revisar», «Ver viaje» |
| borde | `fondo` | `texto` | `borde-control` | `control` | «Registrar incidencia», «Ubicar» |
| texto | — | `texto-2` | — | `control` | «Cancelar» |
| enlace | — | `acento-hover` | — | subrayado | «Ver bitácora», «Abrir despacho», «Añadir nota» |
| destructivo | `fondo` | `retraso` | `retraso` | `retraso-bg` | «Descartar» |

Píldora, 44 px de alto como mínimo (el prototipo usa 40), `cuerpo-chico` en 600, ícono de 20 px a la izquierda. Solo ícono: 44 × 44 con nombre accesible obligatorio. Cargando: el indicador ocupa el lugar del ícono, el texto no se mueve, el botón conserva el foco (`aria-disabled`, `aria-busy`). Deshabilitado: `control` y `texto-tenue` (no la opacidad del prototipo). Sin escala al pulsar ni sombra. `EnlaceBoton` es el mismo aspecto sobre un enlace de TanStack Router, para lo que navega.

### Campo (`Campo`) — base `field`, `input`, `native-select`, `input-group` — capturas `14-cliente-planificar`, `09-registrar-incidencia`

- Etiqueta visible encima (`cuerpo-chico` 500), ayuda debajo de la etiqueta en `texto-tenue`, control, error debajo.
- Control: 44 px, radio `campo`, borde `borde-control` (el prototipo usa `#dbdbe2`, 1.38:1), `fondo`, texto `cuerpo`, placeholder `texto-tenue`.
- Tipos: texto, fecha, hora, selección (`select` nativo, mejor en celular) y búsqueda (píldora en `control` con borde `borde-control`, lupa a la izquierda, etiqueta que puede quedar solo para el lector de pantalla). Texto largo (`textarea`) llega con el primer formulario que lo pida.
- Error: texto en `retraso` con `CircleAlert`, borde en `retraso`, `aria-invalid`; nunca solo en un toast.
- Obligatorio: «(obligatorio)» en la etiqueta en `texto-tenue` y `required`.

### Chip de estado (`ChipEstado`) — base `badge` — capturas `06-viajes`, `02-despacho`

Píldora, `etiqueta` sin mayúsculas en 600, ícono de 14 px + texto. Tonos `ok`, `riesgo`, `retraso`, `neutro` (`*-bg` y texto oscuro) y `programado` (`acento-suave` y `acento`). El estado, su texto y su ícono salen de la tabla de visual-direction §6. Sin texto no se dibuja.

### Tarjeta (`Tarjeta`) — base `card`

Normal (`tarjeta`), acento (`tarjeta-acento`) y hoja (`fondo` con borde `borde`, la `.sheet` del prototipo: «Programado vs. real», bitácora del viaje, formulario de Planificar). Radio `tarjeta`, relleno de 16 px y de 24 px desde 1024 px, sin sombra ni elevación.

### Aviso (`Aviso`) — base `alert`

Error (`retraso-bg`, `CircleAlert` en `retraso`, `role="alert"`), informativo (`tarjeta`, `Info` en `texto-2`) y éxito (`ok-bg`, `CircleCheck` en `ok`, `role="status"`). Texto en `texto`, radio `chip`, acciones a la derecha o debajo.

### Avatar (`Avatar`) — base `avatar`

Iniciales (primera letra de las dos primeras palabras del nombre, en mayúsculas) en `texto-2` 600 sobre `control`, círculo. Sin foto. Tamaños 32 y 36 px; dentro de un botón, el botón mide 44 × 44.

### Pantalla de paso (`PantallaDePaso`)

Para `/entrar`, `/sin-acceso`, `/doble-factor` y los avisos de falla: página `fondo`, logo de 44 px arriba (imagen, no enlace) y el contenido centrado en ancho de lectura.

## Para las features siguientes (base de shadcn y reglas)

- **Segmentado** (`tabs` o `toggle-group`) — Mapa · Mixta · Lista (`04-seguimiento-en-vivo`), tramos (`07-detalle-viaje`): fondo `control`, píldora; la opción activa en `fondo` con un indicador de 3:1 (borde `acento` o subrayado de 3 px), no solo la sombra del prototipo; 44 px.
- **Filtros** (`toggle-group`) — Todos · Alertas · Programados: activo `negro` y `blanco`; inactivo variante borde; `aria-pressed`; 44 px.
- **Interruptor y casilla** (`switch`, `checkbox`) — diálogo de compartir (`08-compartir-seguimiento`): apagado con borde `borde-control`, encendido en `acento`; 44 × 44 de objetivo con su etiqueta.
- **Diálogo** (`dialog`, Base UI) — `03-propuesta-motor-reglas`, `08`, `09`: `fondo`, radio `modal`, sombra `modal`, título obligatorio; fondo detrás con un token de velo que agrega esa feature (primero en visual-direction), sin desenfoque. Las acciones con un solo nombre por acción.
- **Toast** (`toast` de Base UI, sin `sonner`): `negro`, abajo al centro (arriba de la barra inferior en celular), `CircleCheck`, `role="status"`; dice dónde quedó registrado.
- **Tabla** (`table`) — `06-viajes`, «Programado vs. real»: encabezado en `tarjeta` con `cuerpo-chico` 500 `texto-2`, filas separadas por `separador`, horas a la derecha con cifras tabulares; la fila no es el control: el folio es el enlace. En celular, desplazamiento horizontal dentro de la tabla.
- **Esqueleto** (`skeleton`) y **vacío** (`empty`): visual-direction §6.

## Compuestos del dominio (llegan con su pantalla)

- **Fila de KPIs** (`pantalla-inicio`, `01-inicio`): seis columnas separadas por `separador` de 1 px, sin tarjetas; etiqueta, número en `kpi` y una línea de contexto. Cada KPI es un botón que filtra Viajes, con nombre que dice el filtro. Variación solo con histórico real, en `delta-positiva` o con texto; 3 × 2 debajo de 1024 px.
- **Tarjeta de viaje destacado** (`pantalla-inicio`, `pantalla-detalle-viaje`; `01-inicio`, `07-detalle-viaje`): tarjeta normal; arriba el folio («Ver viaje», enlace) y el chip de estado; ruta en `titulo-tarjeta`; cliente y tramo en `cuerpo-chico`; a la derecha Cita (programada, dicho así) y ETA actual en `hora` con la diferencia («+55 min» en `retraso`); al centro el tracto (`tracto.webp`, `alt=""`) con datos en chips blancos (`fondo`, radio `chip`, sombra `flotante`): operador con avatar de iniciales, velocidad, último GPS con su antigüedad, restante; abajo la línea de avance. En celular, horas en línea y solo operador y velocidad.
- **Línea de avance**: recorrido real en `texto`, programado restante punteado en `acento`, tramo con retraso en `retraso` con su texto, la unidad como círculo `negro` con ícono `blanco`, la meta con aro `acento`. Cada parada dice si su hora es real o programada; los nombres se parten, no se truncan.
- **Panel del motor de reglas** (`motor-reglas`, `01-inicio`): tarjeta acento sin degradado ni esfera; titular en `titulo-tarjeta`, causas con conteo y barra en `acento`, «Por aprobar · N» y filas blancas (`fondo`, radio `chip`) que abren la propuesta; «Revisar propuestas» (principal) y «Ver bitácora» (enlace).
- **Acción propuesta** (`motor-reglas`, `02-despacho`): folio con ícono, título, explicación, dato de la propuesta en chip `neutro` (el beneficio no se pinta de verde), «Revisar» (negro), «Ubicar» (borde), «Descartar» (destructivo); la aprobación y la edición en el diálogo. Resuelta: «Desvío aprobado · registrado en la bitácora».
- **Cola de viajes** (`pantalla-despacho`, `02-despacho`, `13-cliente-mis-viajes`): tarjetas `tarjeta` de radio `chip` con folio, chip de estado, cliente y fecha, ruta, hora (que diga si es programada o real) y operador con avatar. Elegida: fondo `fondo`, borde `acento` de 2 px, `aria-current`. En celular, carrusel horizontal que respeta `prefers-reduced-motion`.
- **Ficha de unidad** (`mapa-en-vivo`, `05-seguimiento-panel-unidad`): hoja flotante sobre el mapa (sombra `flotante`) o fija al lado en Mixta; unidad, operador con avatar, pares de dato (`fondo`, radio `chip`), barra de avance con su porcentaje en texto, «Ver viaje» (negro) y «Compartir seguimiento» (borde). Esc la cierra.
- **Programado vs. real** (`pantalla-detalle-viaje`, `07-detalle-viaje`): hoja con segmentado por tramo y tabla Hito · Programado · Real · Diferencia; la diferencia con signo y texto («+52 min» en `retraso`, «−3 min» en `ok`, «Pendiente» en `texto-tenue`).
- **Cronograma por operador** (`pantalla-inicio`, `pantalla-despacho`): eje 06:00–18:00 con «ahora» en píldora `acento` y línea `acento`; barra real en `control` con borde `borde-control`; barra de estado en el tono oscuro del estado (`acento` para en tiempo y programado, `riesgo`, `retraso`, `neutro`) con el folio en `blanco` y la etiqueta al final («+55 min», «Detenido», «En tiempo»). El texto se queda también en celular (como etiqueta debajo de la barra si no cabe dentro).
- **Mapa y marcadores** (`mapa-en-vivo`; `04-seguimiento-en-vivo`, `02-despacho`): MapLibre con OpenFreeMap. Marcadores de 44 × 44 de objetivo, círculo en el tono oscuro de su estado con aro `blanco` de 2 px y un ícono distinto por estado; su nombre accesible dice unidad y estado («TN-101, En riesgo»). Rutas: recorrido en `texto`, retraso en `retraso`, programado punteado en `acento`. Leyenda siempre visible en todo mapa (también Inicio, Mis viajes y el enlace público), con ícono y texto. Botones del mapa de 44 × 44 en `fondo` con sombra `flotante`. Lista equivalente (modo Lista). Sin coordenadas: «Falta georreferenciar esta ruta personalizada».
- **Bitácora del viaje** (`pantalla-detalle-viaje`): hoja con filas hora · título · «actor · nota»; ícono neutro, sin verde por fila; «Añadir nota» espera la decisión del humano sobre notas manuales.

## Reglas

1. Un solo acento. Rojo, naranja y verde solo para estados; el lima solo en el logo.
2. Ningún estado depende solo del color: siempre texto e ícono («En riesgo», «+55 min»).
3. Contraste AA con los pares de visual-direction §3; foco de 2 px en `acento`; 44 × 44 como mínimo.
4. Movimiento solo para comunicar; `prefers-reduced-motion` respetado.
5. En celular el riel pasa a barra inferior y las columnas se apilan.
6. Nada de logos, nombres ni fotos de la app del video, ni retratos de personas.
