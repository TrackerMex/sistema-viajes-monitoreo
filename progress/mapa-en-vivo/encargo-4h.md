# Encargo: etiquetas completas y prueba de la coordenada (20, tracker-oc)

El ancla quedó bien: la línea ya termina en el círculo. Al mirar las capturas quedan tres cosas.

1. **Etiqueta cortada.** En `integracion-mis-viajes-390.png`, «Patio León» sale sin su primera letra: se volteó a la izquierda por el marcador y el borde del mapa la cortó. Tu informe dice que no se sale ninguna. Elige el lugar entre derecha, izquierda, abajo y arriba: el primero donde la etiqueta, **con su tamaño real medido** (no 180 px fijos), cabe entera en el lienzo y no toca el marcador, otra etiqueta, los controles, la leyenda ni la atribución. Si ninguno cumple, el que no se corte. Deja una sola función para crear y recolocar: hoy la regla está escrita dos veces. Recalcula también al cambiar el tamaño del mapa.
2. **La prueba no compara con la coordenada.** Mide el círculo contra su propio elemento, y pasaría con los dos corridos juntos. Pedí la coordenada. Sin exponer el mapa se puede así: pasa las coordenadas de origen, destino y unidad a Web Mercator; con origen y destino saca la escala por el eje X y por el eje Y, que deben ser iguales, y con ellas el píxel esperado de la unidad. Tolerancia de 2 px. Compruébala corriendo a propósito un marcador 12 px. Quita también `relative` del nodo: MapLibre ya lo posiciona, y si un día ganara esa clase movería las paradas.
3. **«hace 2363 min»** en el detalle del viaje. Ya existe la función correcta en `web/src/lib/dominio/fechas.ts:78` («hace 5 h», «hace 2 d»); ese texto no la usa. Haz que la use, y también cualquier otro lugar que arme «hace … min» por su cuenta. No cambies sus textos ni sus límites. Si cambia una captura de otra feature, restáurala con `git restore` y dilo.

Agrega a la e2e que **ninguna etiqueta se corta**: su caja entera dentro del lienzo, a 390, 768 y 1440, con nombre corto y de 80 caracteres.

Al final: suite web completa, `typecheck`, `lint`, `build` y todo Playwright con `E2E_PUERTO=4189`. El fallo intermitente de `enlace-dialogo` a 390: repítelo 5 veces, busca la causa y dime si es de la prueba o del diálogo. Mira cada captura antes de describirla. Sin commit. Informe: `informe-4h.md` y `listo-4h.md`.
