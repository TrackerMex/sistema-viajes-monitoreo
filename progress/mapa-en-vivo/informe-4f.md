# Informe 4f — La cuadrícula de Seguimiento (20)

2026-12-17. Worktree `.claude/worktrees/mapa-20`. Sin commit. Prueba roja
primero (la e2e nueva de reparto falló con el mapa aplastado antes del arreglo).

## Los cinco puntos

1. **Cuadrícula.** La causa: al pasar a 12 columnas en la 4e, el contenedor del
   mapa en Mixta quedó sin `col-span` y la columna automática lo aplastó a
   ~50 px. Se restauró la proporción original con flex y medidas con nombre:
   lista `--spacing-columna-unidades` (20 rem), ficha en Mixta
   `--spacing-columna-ficha` (22 rem), ficha en Lista
   `--spacing-columna-ficha-lista` (24 rem), mapa flexible en medio; anotadas
   en `docs/visual-direction.md`. Se revisaron Mapa, Mixta y Lista, con y sin
   ficha, a 390/768/1024/1440 (capturas y la prueba de reparto).
2. **Prueba que lo cuida.** Nueva en `e2e/seguimiento.spec.ts`: a 1440 el lienzo
   ocupa ≥40 % del ancho útil y lista→mapa→ficha llenan el renglón sin
   encimarse (mismo eje y, bordes contiguos); a 1024 el mapa nunca baja de
   320 px. Se rompió a propósito (contenedor del mapa fijo a 3 rem) y la prueba
   falló; restaurado, pasa.
3. **Lo que se partía mal.** «64 %» quedó en una línea número+unidad con
   espacio duro y reparto de flex (la ruta se parte, el porcentaje no).
   «Ver viaje» y «Compartir seguimiento» ya no se parten: el reparto de la fila
   de botones cambió a `shrink-0` con envoltura completa del botón (una fila
   por botón si no caben), sin la clase prohibida. El intento con espacio duro
   en el texto compartido se revirtió porque rompía los nombres accesibles que
   busca `DialogoCompartir.test` (28 pruebas); el reparto lo resuelve sin tocar
   ese componente. Folio, económico, operador y lugares sí se parten
   (`wrap-anywhere`).
4. **Mapa real.** Captura fuera de la suite (spec temporal, borrada tras
   correrla) con los mosaicos verdaderos de OpenFreeMap y la conversión a
   grises nueva: se ven calles y nombres de ciudades en gris, el marcador y la
   leyenda, sin errores de consola. Quedan `seguimiento-real-1440.png` y
   `seguimiento-real-390.png` (a 390 la captura completa parte el lienzo por la
   barra inferior fija, artefacto de `fullPage`, no de la pantalla).
5. **Repaso de capturas** (`progress/mapa-en-vivo/*.png` cambiadas desde la 4c):

| Captura | Qué se ve |
|---|---|
| `seguimiento-1440.png` | Lista, mapa ancho con tres marcadores y ficha a la derecha en el mismo renglón; «64 %» en una línea; botones de la ficha en dos renglones sin partirse. |
| `seguimiento-390.png` | Lista, mapa y ficha apilados; marcadores y leyenda visibles; sin desborde horizontal. |
| `seguimiento-lista-1440.png` | Tabla de 3 unidades a todo el ancho, ETA con fecha dinámica, acciones «Ver ficha» en una línea. |
| `seguimiento-real-1440.png` | Calles y rótulos de León en gris, marcador rojo, leyenda y atribución; la conversión a grises nueva no rompe el estilo real. |
| `seguimiento-real-390.png` | Lo mismo a 390 px (la costura de la barra inferior es del empalme `fullPage`). |
| `integracion-inicio-1440.png` | Destacado con «73 km/h · Detenido» ya no: velocidad 0 coherente con detenido; «Red en vivo» con marcador y cronograma con ETA/km. |
| `integracion-inicio-390.png` | KPIs, destacado y «Red en vivo» apilados; marcador visible; sin desborde. |
| `integracion-despacho-1440.png` | Mapa de despacho con marcador con retraso, parada «Patio Querétaro», tramo punteado y ETA dinámica de hoy. |
| `integracion-despacho-390.png` | Lo mismo apilado a 390 px, leyenda y atribución visibles. |
| `integracion-detalle-1440.png` | Mapa del trayecto con marcador y paradas; ETA con fecha completa porque el dato fijo quedó de otro día (correcto por la regla, no por el dato). |
| `integracion-detalle-390.png` | La tabla Programado vs. real se parte y el mapa queda arriba con su leyenda; sin desborde. |
| `integracion-mis-viajes-1440.png` | Mapa del trayecto con marcador, origen/destino y tramo punteado; ETA dinámica. |
| `integracion-mis-viajes-390.png` | Lo mismo apilado; la parada larga de la prueba de 4e (80 caracteres) se parte sin salirse. |
| `integracion-publico-1440.png` | Enlace con chip «En tiempo», marcador verde, parada destino, leyenda sin «Sin GPS»/«Detenido» (prop `sinEstadoSinGps`… ya sustituida por `estados` en la 4d) y ETA dinámica. |
| `integracion-publico-390.png` | Lo mismo a 390 px; la leyenda pública trae solo «En tiempo» y «Con retraso». |

## Verificación

| Comando | Resultado |
|---|---|
| `pnpm --dir web test` (suite completa) | **0 rojas**: 93 archivos, 849 pruebas |
| `pnpm --dir web typecheck` / `pnpm --dir web lint` | Sin errores (se quitó un spread de `signal` que lint marcaba en `mapa.ts`) |
| `pnpm --dir web build` | Paquete principal 489.97 kB (< 495 000 B), `maplibre-gl` en chunk aparte |
| `E2E_PUERTO=4189 pnpm --dir web test:e2e` (todo Playwright, sin corrida ajena en este worktree) | 422 passed, 10 skipped |
| Capturas de otras features | Restauradas con `git restore`; solo quedan las de `mapa-en-vivo` |

Sin commit. Datos sintéticos en la suite; los mosaicos reales solo en la
captura temporal de esta vuelta, ya borrada la spec.
