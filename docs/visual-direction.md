---
harness: visual-direction # marca del harness: no la quites (init.sh solo lee este documento si la tiene)
status: approved      # pending | proposed | approved | skipped (el humano decidió no definirla) | not-applicable (sin interfaz)
direction: centro-de-control-claro
updated: 2026-12-11
---

# Dirección visual — tracker

> Documenta la dirección que el equipo ya eligió en `docs/DISENO.md` («Centro de
> control claro»), con las referencias de `docs/referencia/video/` y el prototipo
> de `docs/referencia/prototipo/`. No se propusieron alternativas: el harness
> permite documentar una dirección existente en vez de inventar otra.
> `docs/DISENO.md` sigue siendo el detalle de cada componente; aquí van los tokens,
> las reglas y lo que el reviewer comprueba (C11).

## 1. Concepto

- **En una frase:** un centro de control claro y tranquilo: superficies grises suaves, tarjetas grandes y redondeadas, y el color reservado para decir qué viaje está bien, en riesgo o con retraso.
- **Elemento memorable:** la **línea de avance por hitos**: el tramo recorrido en negro, el retraso en rojo, lo que falta punteado en el acento y la unidad como círculo negro. Aparece en la tarjeta de viaje destacado, en el detalle y en el mapa.

## 2. Direcciones consideradas

| Dirección | Idea | Decisión |
|---|---|---|
| Centro de control claro | Estructura del video de referencia (menú de íconos, tarjetas grandes, un solo acento, panel de acciones propuestas) con las reglas de color-estado de los `PRODUCT.md` legacy | **elegida** por el equipo en el kit (`docs/DISENO.md`) |
| Estilo actual de los legacy (Tailwind CDN, tablas densas) | Conservar el aspecto actual | descartada en el kit: es el que se quiere reemplazar |

## 3. Tokens

- **Archivo de tokens:** `web/src/styles/tokens.css`, dentro del `@theme` de Tailwind 4. Es el único lugar donde se escriben valores; el reviewer lo excluye al buscar valores sueltos.
- **Valores por defecto del framework:** desactivados con `--color-*: initial;` (y lo mismo con `--radius-*` y `--font-*`) dentro de `@theme`, para que no exista ningún color fuera del sistema.
- Nombres: los de `docs/DISENO.md` con el prefijo de Tailwind (`--fondo-app` → `--color-fondo-app`, que genera `bg-fondo-app`).

### Color

| Token | Valor | Uso |
|---|---|---|
| `--color-fondo-app` | `#E9EAEE` | detrás del marco |
| `--color-marco` | `#FFFFFF` | contenedor principal |
| `--color-tarjeta` | `#F5F5F7` | tarjetas grandes |
| `--color-tarjeta-acento` | `#F1EEFE` | panel de reglas y acciones propuestas |
| `--color-chip` | `#FFFFFF` | datos dentro de tarjetas |
| `--color-control` | `#F2F2F5` | buscador, filtros inactivos, segmentados |
| `--color-borde` | `#E4E4E8` | bordes de tarjetas (decorativo) |
| `--color-borde-control` | `#878A92` | **nuevo:** borde de campos de formulario y controles (3:1 sobre marco, tarjeta y control) |
| `--color-separador` | `#ECECEF` | separadores |
| `--color-texto` | `#141417` | texto principal |
| `--color-texto-2` | `#3C3F45` | texto secundario |
| `--color-texto-tenue` | `#686B73` | etiquetas y contexto |
| `--color-acento` | `#5B41F2` | acción principal, selección, «ahora», restante programado |
| `--color-acento-hover` | `#4330D0` | hover del acento |
| `--color-acento-suave` | `#EEEAFE` | fondo de ítem activo |
| `--color-acento-borde` | `#CFC6FB` | borde de ítem activo |
| `--color-negro` | `#141417` | botones «Aprobar», «Ver viaje» |
| `--color-riesgo-bg` / `--color-riesgo` / `--color-riesgo-punto` | `#FEF0C7` / `#B54708` / `#F79009` | en riesgo |
| `--color-retraso-bg` / `--color-retraso` / `--color-retraso-punto` | `#FDECEA` / `#B42318` / `#D92D20` | retraso, error, acción destructiva |
| `--color-ok-bg` / `--color-ok` / `--color-ok-punto` | `#DCFAE6` / `#067647` / `#12B76A` | en tiempo, completado |
| `--color-delta-positiva-bg` / `--color-delta-positiva` | `#D9F99D` / `#365314` | variación favorable en KPIs |
| `--color-neutro-bg` / `--color-neutro` | `#F2F2F5` / `#55585F` | sin GPS, en patio, sin dato |

Contraste comprobado (WCAG 2.x):

| Par | Contraste |
|---|---|
| texto / marco · tarjeta | 18.39:1 · 16.89:1 |
| texto-2 / tarjeta | 9.70:1 |
| texto-tenue / marco · tarjeta · tarjeta-acento | 5.33:1 · 4.90:1 · 4.67:1 |
| acento / marco; blanco / acento | 6.03:1 |
| acento / acento-suave | 5.12:1 |
| blanco / negro | 18.39:1 |
| riesgo / riesgo-bg | 4.78:1 |
| retraso / retraso-bg | 5.75:1 |
| ok / ok-bg | 5.11:1 |
| delta-positiva / delta-positiva-bg | 7.48:1 |
| neutro / neutro-bg | 6.38:1 |
| borde-control / marco · tarjeta · control | 3.45:1 · 3.17:1 · 3.09:1 |
| borde / marco | 1.27:1: **solo decorativo**, nunca como único límite de un control |

Los `*-punto` son marcadores (círculos y pines), no texto: el texto de estado usa la variante oscura.

### Tipografía

| Rol | Familia | Pesos | Tamaños |
|---|---|---|---|
| Título de página | Inter | 400 | 40px, tracking −0.02em |
| Número KPI | Inter | 400 | 34px, tracking −0.02em |
| Título de tarjeta / ruta | Inter | 400 | 22–24px |
| Horas grandes (cita, ETA) | Inter | 400 | 26px, color según estado |
| Encabezado de sección | Inter | 600 | 16px |
| Cuerpo | Inter | 400/500 | 13–14px |
| Etiqueta | Inter | 500–600 | 11px, MAYÚSCULAS, tracking 0.07em, `texto-tenue` |

Inter, licencia SIL Open Font License, servida desde el propio binario (sin CDN). Los títulos grandes van en peso regular, no en negrita.

### Espaciado, forma y profundidad

- **Escala de espaciado:** 4, 8, 12, 16, 20, 24, 32 px. Entre tarjetas: 20.
- **Radios:** marco 28 · tarjeta 24 · modal 24 · chip de dato 14 · ícono de menú 12 · botón y filtro 999 (píldora).
- **Bordes y sombras:** superficies planas separadas por tono; sombra solo en modal y toast.

### Movimiento

- **Duraciones y curvas:** 150–200 ms, `ease-out` al entrar y `ease-in` al salir.
- **Qué se anima:** modal, toast, marcador seleccionado en el mapa y la entrada de una acción resuelta («✓ Aprobado · registrado en la bitácora»).
- Se respeta `prefers-reduced-motion`: sin desplazamientos, solo cambio de opacidad.

### Iconos, imágenes y modo oscuro

- **Iconos:** una sola familia de trazo de 20px en botones de 44×44. **(supuesto: Lucide, licencia ISC; confirmar en `sistema-de-diseno`)**
- **Imágenes e ilustración:** solo las ilustraciones propias del prototipo (`mapa-bajio.svg`, `tracto-caja.svg`); nada de stock.
- **Modo oscuro:** solo claro por ahora.

## 4. Layout y responsive

- **Breakpoints:** referencia de diseño a 1440px. Se apila en columna por debajo de 1024px y queda en una sola columna a 390px.
- **Ancho máximo y rejilla:** marco a todo el ancho con margen de 20px; las tarjetas en rejilla de 12 columnas con separación de 20px.
- **Alineación:** a la izquierda; las horas y números se alinean a la derecha en tablas.
- **Navegación:**
  - **Monitoreo:** menú lateral de 72px con Inicio, Despacho, Seguimiento, Incidencias, KPIs, Informes, Importar, Papelera y Administración (T1, T2, T5).
  - **Cliente:** Mis viajes, Planificar, Unidades, Contactos e Informes (T3, T4).
  - En celular el menú pasa arriba.

## 5. Componentes base

Componentes propios en `web/src/lib/ui/`, sin librería de componentes externa; el detalle de cada uno está en `docs/DISENO.md` §Componentes.

| Componente | Variantes | Reglas |
|---|---|---|
| Botón | principal (acento), negro, borde, texto, destructivo (texto `retraso`) | píldora; nombra la acción («Aprobar», «Guardar seguimiento») |
| Campo de formulario | texto, fecha y hora, selección, búsqueda | etiqueta visible; borde `borde-control`; error debajo del campo, en `retraso` y con texto |
| Chip de estado | en tiempo, en riesgo, retraso, sin GPS, en patio | siempre con texto; color de fondo `*-bg` y texto oscuro |
| Menú lateral, barra superior, fila de KPIs, tarjeta de viaje destacado, línea de avance, panel de reglas, acción propuesta, modal de confirmación, línea de tiempo por operador, mapa, toast | ver `docs/DISENO.md` | — |

## 6. Estados que cubre toda pantalla

- **Vacío:** invita a la primera acción.
- **Cargando:** sin saltos de layout; esqueleto o reserva de espacio.
- **Error:** qué pasó y cómo seguir, junto a donde ocurrió.
- **Éxito:** confirma con el mismo nombre que la acción y dice dónde quedó registrado (toast negro con check verde).
- **Sin permiso** (un cliente intentando ver o hacer algo de monitoreo) y **contenido largo** (rutas largas, muchos tramos, nombres raros).
- **Sin GPS o dato desactualizado:** el último reporte con su antigüedad («hace 42 min») en `neutro`, nunca un hueco.

## 7. Textos de la interfaz

Siguen la voz de `docs/product.md` §7. Los botones nombran la acción y una acción se llama igual en todo el flujo. Los errores no se disculpan y dicen cómo seguir. Nada de lorem ipsum ni métricas inventadas: los datos del prototipo son de ejemplo y no pasan al código.

## 8. Accesibilidad (mínimo obligatorio)

Contraste AA, foco visible, todo usable con teclado, objetivos de 44×44 px como mínimo, etiquetas visibles en los formularios, `alt` en las imágenes, `prefers-reduced-motion` y ningún estado comunicado solo con color. El mapa tiene leyenda siempre visible y una lista equivalente de unidades para teclado y lector de pantalla.

## 9. Prohibido en este proyecto

- Logos, nombres o fotos de la app del video de referencia: se toma el estilo, no la marca.
- Más de un color de acento; rojo, naranja y verde fuera de estados.
- Gradientes decorativos, dashboards neón, métricas infladas sin contexto y rejillas de tarjetas idénticas (anti-referencias de los `PRODUCT.md` legacy).
- Títulos grandes en negrita.
- Mezclar campos programados y reales sin decir cuál es cuál.
- Los patrones de `.claude/skills/harness-product-design/generic-tells.md`.

## 10. Aprobación

- [x] Aprobado por humano (fecha: 2026-12-11) ← aprobado por Francisco en el chat de Claude Code («aprobado, sigue con las skills y la implementación»); la casilla la marcó el leader a su pedido

Para no definirla, el humano cambia `status` a `skipped`; si el proyecto no
tiene interfaz, a `not-applicable`. En los dos casos marca la casilla con la
fecha y anota aquí el motivo. Ningún agente marca esta casilla.
