# Encargo: las paradas están corridas (20, tracker-oc)

Muy bien la cuadrícula y la prueba de reparto. Falta el punto 9 de `encargo-4d.md`, que agregué después de que lo leyeras y no llegó a tu informe.

En `integracion-mis-viajes-390.png`, la línea punteada termina a unos 30 px del círculo de «Patio Querétaro». La línea está bien; la parada no: MapLibre centra el elemento completo, con la etiqueta incluida, así que el círculo queda corrido la mitad del ancho del texto. Con un nombre largo se corre más, y en el mapa real señala otro lugar.

1. El **centro del círculo** va exactamente en la coordenada y la etiqueta cuelga a un lado, sin contar para el ancla.
2. Si la etiqueta se sale del mapa por la derecha, cuelga a la izquierda. La etiqueta no tapa el marcador de la unidad cuando están cerca: mira «Patio León» en esa misma captura.
3. Prueba e2e: el centro del círculo contra `map.project(coordenada)`, con tolerancia de 2 px, con una etiqueta corta y otra de 80 caracteres, a 390 y 1440. La prueba de ahora solo pide que esté «dentro del lienzo», y por eso no lo notó.
4. Lo mismo para el marcador de la unidad: su centro, en la coordenada.

Al final: unitarias de los archivos tocados, `typecheck`, `lint` y los e2e de seguimiento, integración y enlace público con `E2E_PUERTO=4189`. Mira las capturas. Sin commit. Informe: `informe-4g.md` y `listo-4g.md`.
