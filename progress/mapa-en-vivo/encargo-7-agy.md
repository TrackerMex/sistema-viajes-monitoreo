# Encargo: política de contenido para el mapa (20, tracker-agy)

La cabecera CSP de la API (`api/src/routes/cabeceras.rs`) bloquea hoy el mapa real: MapLibre no puede pedir el estilo, los mosaicos, las letras ni su worker.

1. Permite solo `https://tiles.openfreemap.org` y solo en las directivas que hagan falta. Nada de `*`, `https:` general ni `unsafe-eval`. Mira qué pide de verdad MapLibre en `web/src/lib/ui/MapaTracker.tsx` (estilo, mosaicos, letras, imágenes y worker) y justifica cada directiva.
2. Que el enlace público `/s/{token}` conserve sus reglas propias: sin referente, sin indexar y sin que el token salga hacia OpenFreeMap.
3. Pruebas de la cabecera exacta en páginas con y sin mapa, y de que un origen parecido (`tiles.openfreemap.org.ejemplo.com`) no entra.
4. Compruébalo en un navegador con el build servido por la API local, no con Vite: el mapa dibuja y la consola queda sin errores de CSP. Guarda `csp-real-1440.png`. Son mosaicos públicos, con datos sintéticos. Usa un puerto libre, que no sea 5174, 5175, 8181 ni 8182, y apaga solo lo tuyo.
5. Nota en `docs/security.md`: qué se comparte con OpenFreeMap (IP y zona que se mira), qué no (folio, unidad, token) y por qué se acepta.

Otros agentes trabajan en este árbol: toca solo `cabeceras.rs`, sus pruebas y `docs/security.md` (relee antes; tracker-oc3 agrega ahí el receptor GPS). Base `tracker_dev_20_agy` en `127.0.0.1:5437`, `CARGO_TARGET_DIR=api/target/agy`, `CARGO_BUILD_JOBS=3`. Sin commit. Informe: `informe-7-agy.md`.
