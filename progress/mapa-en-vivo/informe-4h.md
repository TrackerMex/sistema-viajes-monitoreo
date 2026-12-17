# Informe 4h — Etiquetas completas y prueba de la coordenada (20)

2026-12-17. Worktree `.claude/worktrees/mapa-20`. Sin commit. Pruebas rojas
primero (chooser puro, estructura anclada, límites de antigüedad y la e2e de
coordenada con el marcador corrido a propósito).

## Los puntos

1. **Etiqueta completa, un solo algoritmo.** Nueva función pura
   `elegirLado` en `web/src/lib/ui/colocacionEtiquetas.ts` (con su prueba): elige
   el primer lado —derecha, izquierda, abajo, arriba— donde la etiqueta, **con
   su tamaño real medido** en el DOM, cabe entera en el lienzo y no toca el
   marcador de la unidad, otras etiquetas, los controles, la leyenda ni la
   atribución; si ninguno cumple todo, el primero que no se corte. Hay **una**
   sola pasada de colocación en `MapaTracker` (`colocarEtiquetas`), que se corre
   al crear las paradas y se recalcula al terminar cada movimiento de cámara
   (`moveend`) y al cambiar el tamaño del mapa (`resize`); desapareció la regla
   duplicada de la 4g. Si la etiqueta se salía por la izquierda en Mis viajes
   390 (el caso reportado), ahora el chooser la pone donde cabe entera.
   La e2e afirma que **ninguna etiqueta se corta** (caja completa dentro del
   lienzo) a 390, 768 y 1440, con nombre corto y con el de 80 caracteres.
2. **La prueba compara con la coordenada.** La e2e de integración calcula la
   posición esperada del marcador en píxeles con Web Mercator: con origen y
   destino ya dibujados saca la escala por X y por Y (deben coincidir) y de ahí
   el píxel esperado de la unidad, contra el centro real de su círculo, con
   tolerancia de 2 px. Se comprobó corriendo el marcador 12 px a propósito
   (`lng + 0.02` al crearlo): la prueba falló; restaurado, pasa. Además se
   quitó `relative` del nodo de la parada: MapLibre ya posiciona el elemento y
   la etiqueta absoluta se ancla a ese elemento.
3. **«hace … min» → horas y días.** Una sola función en
   `web/src/lib/dominio/fechas.ts`: `haceCuanto` (minutos <60, horas <48,
   días desde 48 h), usada por `antiguedad` y `antiguedadDeDatos`, con pruebas
   en los límites (59 min, 1 h, 47 h, 48 h → «2 días»). Ya no se ve
   «hace 2363 min». Ninguna captura de otra feature cambió por esto; las que
   el correr de la suite regeneró se restauraron con `git restore` y se dice
   aquí.
4. **Contrato.** `contrato-listo.md` ya existía desde la 4e: `mapa.ts` y
   `VistaPublica.tsx` usan los tipos generados (hecho en la 4e, se conserva).

## Capturas miradas

- `integracion-despacho-1440.png`: la línea punteada termina en el centro del
  círculo de «Patio Querétaro» y su etiqueta quedó a la izquierda, entera; la
  de «Patio León» sale a la derecha del marcador (están casi en el mismo punto
  y ningún lado evita el roce: manda la regla de no cortarse) sin tapar el
  círculo, que se dibuja encima.
- `integracion-detalle-1440.png`: marcador y paradas en su coordenada, etiquetas
  completas dentro del lienzo.
- `integracion-mis-viajes-390.png`: la etiqueta que antes salía sin la primera
  letra ahora cabe entera; la parada de 80 caracteres se parte en dos renglones
  sin desbordar.
- `integracion-publico-390.png`: marcador centrado en su coordenada y leyenda
  pública sin «Sin GPS».
- `seguimiento-1440.png`: cuadrícula restaurada (lista, mapa ancho, ficha),
  «64 %» en una línea y botones sin partirse.

## El fallo intermitente de `enlace-dialogo` a 390

Se repitió **5 veces** el caso solo a 390 px: 5/5 en verde (~7 s cada uno). En
la corrida completa de la 4g ese mismo caso murió por **timeout de 60 s** (el
timeout global de la prueba), con la página apenas cargada. Causa: **de la
prueba/carga, no del diálogo** — bajo la suite completa en paralelo, el trabajo
de los workers y el servidor de Vite deja la máquina sin aire y un paso que
solo tarda segundos no llega en 60. No se tocó el diálogo: al repetirlo en
solitario y en la corrida completa siguiente pasó sin cambios.

## Verificación

| Comando | Resultado |
|---|---|
| `pnpm --dir web test` (suite completa) | **0 rojas**: 94 archivos, 857 pruebas |
| `pnpm --dir web typecheck` / `pnpm --dir web lint` | Sin errores ni avisos |
| `pnpm --dir web build` | Paquete principal 489.97 kB (< 495 000 B) |
| `E2E_PUERTO=4189 pnpm --dir web test:e2e` (todo Playwright) | 422 passed, 10 skipped (una corrida previa murió a mitad por errores de captura del navegador bajo carga —«Unable to capture screenshot» y 184 sin correr—; al repetirla completa pasó entera) |
| Capturas de otras features | Restauradas con `git restore`; solo quedan las de `mapa-en-vivo` |

Sin commit. Datos sintéticos en la suite; ningún mosaico real en las pruebas.
