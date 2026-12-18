# Encargo: la cuadrícula de Seguimiento se rompió (20, tracker-oc)

`seguimiento-1440.png` de tu 4e: con una unidad elegida, **el mapa mide unos 50 px** de ancho y media pantalla queda vacía. Las 849 pruebas pasan, así que nada lo cuida. El informe dice que se miraron las capturas `integracion-*`; las de `seguimiento-*` también cambiaron.

1. **Arregla la cuadrícula.** En `seguimiento.tsx`, al pasar a 12 columnas, el contenedor del mapa (línea 474) quedó sin su `col-span`. La proporción de antes era buena: lista de 20 rem, mapa flexible y ficha de 22 rem. Si 12 columnas no la respetan, usa medidas con nombre en `tokens.css`. Revisa las tres vistas (Mapa, Mixta y Lista), con y sin ficha, a 390, 768, 1024 y 1440.
2. **Prueba que lo cuide.** En la e2e, a 1440 con ficha abierta, el mapa ocupa al menos el 40 % del ancho útil; lista, mapa y ficha no se enciman y llenan el renglón. A 1024, el mapa nunca baja de 320 px. Rómpela a propósito para comprobar que lo nota.
3. **Mira lo que se parte mal** al quitar `whitespace-nowrap`: «64 %» en dos renglones, «Ver viaje» en dos renglones, y el porcentaje y los botones de la ficha. Un número con su unidad y el texto de un botón no se parten; lo que se parte son folio, económico, operador y lugares. Se resuelve con el reparto del espacio o con espacio duro, no con la clase prohibida.
4. **Mapa real.** Con la conversión a grises nueva, abre Seguimiento con los mosaicos reales, como hiciste en la 3c, y guarda otra vez `seguimiento-real-1440.png` y `seguimiento-real-390.png`: se tienen que ver calles y nombres de ciudades, como en la captura de las 00:19.
5. **Repaso de capturas.** Abre y mira **todas** las `.png` de `progress/mapa-en-vivo/` que cambiaron desde la 4c. En el informe, una línea por captura con lo que se ve.

Al final, `pnpm --dir web test`, `typecheck`, `lint`, `build` y todo Playwright con `E2E_PUERTO=4189`. Restaura las capturas de otras features. Sin commit. Informe: `informe-4f.md` y `listo-4f.md`.
