# Sistema visual — «Centro de control claro»

Toma del video la estructura (menú de íconos, tarjetas grandes y redondeadas, un solo color de acento, paneles de acciones propuestas) y la aterriza en el dominio de Tracker con las reglas que ya tenían en `PRODUCT.md` y `DESIGN.md`: el color comunica estado, nunca adorna, y todo estado lleva texto.

Referencias: `docs/referencia/video/*.jpg` (el video) y `docs/referencia/prototipo/*.dc.html` (el prototipo con estos tokens aplicados).

## Tokens

```css
:root {
  /* superficies */
  --fondo-app: #E9EAEE;        /* detrás del marco */
  --marco: #FFFFFF;            /* contenedor principal, radio 28px */
  --tarjeta: #F5F5F7;          /* tarjetas grandes, radio 24px */
  --tarjeta-acento: #F1EEFE;   /* panel de reglas / acciones propuestas */
  --chip: #FFFFFF;             /* datos dentro de tarjetas, radio 14px */
  --control: #F2F2F5;          /* buscador, filtros inactivos, segmentados */
  --borde: #E4E4E8;
  --separador: #ECECEF;

  /* texto */
  --texto: #141417;
  --texto-2: #3C3F45;
  --texto-tenue: #686B73;      /* pasa 4.5:1 sobre --tarjeta y --tarjeta-acento */

  /* acento (uno solo) */
  --acento: #5B41F2;
  --acento-hover: #4330D0;
  --acento-suave: #EEEAFE;
  --acento-borde: #CFC6FB;

  /* estados: fondo suave / texto */
  --riesgo-bg: #FEF0C7;  --riesgo: #B54708;  --riesgo-punto: #F79009;
  --retraso-bg: #FDECEA; --retraso: #B42318; --retraso-punto: #D92D20;
  --ok-bg: #DCFAE6;      --ok: #067647;      --ok-punto: #12B76A;
  --delta-positiva-bg: #D9F99D; --delta-positiva: #365314;
  --neutro-bg: #F2F2F5;  --neutro: #55585F;

  /* acción principal secundaria */
  --negro: #141417;            /* botones «Aprobar», «Ver viaje» */
}
```

Radios: marco 28 · tarjeta 24 · modal 24 · chip de dato 14 · botón y filtro 999 (píldora) · íconos de menú 12.
Espaciado: 4 / 8 / 12 / 16 / 20 / 24 / 32. Entre tarjetas: 20.

## Tipografía

Inter (400, 500, 600, 700).

| Uso | Tamaño | Peso | Notas |
|---|---|---|---|
| Título de página («Buenos días, Andrea», «Despacho») | 40px | 400 | tracking −0.02em |
| Número KPI | 34px | 400 | tracking −0.02em |
| Título de tarjeta / ruta | 22–24px | 400 | |
| Horas grandes (cita, ETA) | 26px | 400 | color según estado |
| Encabezado de sección | 16px | 600 | |
| Cuerpo | 13–14px | 400/500 | |
| Etiqueta | 11px | 500–600 | MAYÚSCULAS, tracking 0.07em, `--texto-tenue` |

Los títulos grandes van en peso regular, no en negrita: es lo que da el aire del video.

## Componentes

- **Menú lateral** de 72px con íconos de 20px en botones de 44×44. El activo lleva fondo `--acento-suave` e ícono `--acento`. Badge rojo para conteos (incidencias).
- **Barra superior**: migas en etiqueta, título 40px, a la derecha buscador píldora con ⌘K, chip «Monitoreando N · M por aprobar», botón principal en `--acento` y campana.
- **Fila de KPIs**: seis columnas separadas por una línea de 1px, sin tarjetas. Número, chip de variación y una línea de contexto («desde las 9:00»).
- **Tarjeta de viaje destacado**: chip de la regla que lo marcó, ruta «Origen → Destino», chip de estado, tres horas a la derecha (cita · ETA · último GPS), ilustración de la unidad al centro con chips blancos a los lados y la línea de avance por hitos abajo.
- **Línea de avance**: tramo recorrido en negro, tramo con retraso en rojo, restante programado punteado en `--acento`, y la unidad como círculo negro con borde blanco.
- **Panel de reglas** (`--tarjeta-acento`): titular en una frase, «Por qué · causas» con barras, «Propuesto · requiere tu aprobación» con filas blancas clicables y botón «Revisar propuestas».
- **Acción propuesta**: número, título, explicación de una o dos líneas, chip de dato y botones Aprobar (negro) / Revisar (borde) / Descartar (texto). Al resolverse se cambia por «✓ Aprobado · registrado en la bitácora».
- **Modal de confirmación**: comparación lado a lado (actual vs. propuesto), lista de efectos (destinatario, canal, incidencia, monitorista) y nota de auditoría. Botones: Rechazar (texto rojo) · Editar · Aprobar (negro).
- **Línea de tiempo por operador**: horas 06:00–18:00, marcador de «ahora» en `--acento`, barra real sólida, proyección punteada y etiqueta de estado al final.
- **Mapa**: base gris clara, carreteras en gris, recorrido en negro, retraso en rojo, restante punteado en `--acento`. Marcadores: negro = en tiempo, naranja = en riesgo, rojo = retraso, gris = sin GPS, blanco con borde = en patio. Leyenda siempre visible.
- **Toast**: negro, abajo al centro, con check verde; confirma y dice dónde quedó registrado.

## Reglas

1. Un solo acento. Rojo, naranja y verde solo para estados.
2. Ningún estado depende solo del color: siempre lleva texto («En riesgo», «+55 min»).
3. Contraste AA: texto tenue `#686B73` como mínimo; el rojo de texto es `#C4271B`/`#B42318`, no `#D92D20`.
4. Movimiento solo para comunicar (modal, toast, marcador seleccionado); respetar `prefers-reduced-motion`.
5. En celular el menú lateral pasa arriba y las columnas se apilan.
6. Nada de logos, nombres ni fotos de la app del video: se toma el estilo, no la marca.
