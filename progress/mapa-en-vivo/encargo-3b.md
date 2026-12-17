# Encargo: que el mapa funcione en un navegador real (20, parte 3)

Mismas reglas. Prueba roja primero, con su R-id. La estructura está bien; esto es lo que falta, por prioridad.

## No funciona hoy

1. **Dirección del mapa (R8).** `styles/positron/{z}/{x}/{y}.png` responde 404: OpenFreeMap solo sirve mosaicos vectoriales. El estilo es `https://tiles.openfreemap.org/styles/positron` (JSON, comprobado: 200). Pásalo a grises: al cargar el estilo, o con un estilo propio en el repositorio que use su fuente vectorial.
2. **Altura cero (R8).** `seguimiento.tsx` pasa `altura="520px"` y `MapaTracker` la usa como clase de CSS: no existe y el mapa mide 0. Elige una sola forma de pasarla y pruébalo midiendo la caja en el navegador.
3. **Atribución.** `attributionControl: false` quita el crédito a OpenStreetMap y OpenFreeMap, que su licencia exige. Debe verse, en español y legible, en todo mapa.
4. **Un mosaico que falla apaga el mapa (R9).** Cualquier `error` de MapLibre pasa a la lista para siempre. Solo debe pasar si no hay WebGL o si el estilo no carga, con «Reintentar».
5. **El mapa se mueve solo cada 30 s (R7).** `encuadrar` corre con cada consulta y con cada selección: quien se acercó a una unidad pierde su vista. Encuadra solo la primera vez y con «Centrar mapa». Al elegir desde la lista, acerca a esa unidad sin cambiar el resto.
6. **Los marcadores se destruyen en cada consulta (R8, R13).** Se pierde el foco del teclado. Actualízalos por id: mover, cambiar tono y nombre, quitar los que ya no están.
7. **Posición vieja presentada como viva (R4, N40).** `estadoDeUnidad` solo dice «Sin GPS» si no hay posición. Con más de 30 minutos sin reporte también es «Sin GPS», aunque la pantalla siga abierta sin consultas nuevas.
8. **Una consulta fallida borra la pantalla.** Si ya había datos, se conservan con un aviso y «Reintentar»; la hora del último dato queda a la vista.

## No sigue la referencia (capturas 04 y 05, `docs/DISENO.md` líneas 78, 94 y 97)

9. **Modos.** «Mapa · Mixta · Lista» usa `Segmentado`, no `Filtros`. Si hace falta, amplía `Segmentado` sin cambiar lo que ya hace en el detalle del viaje.
10. **Lista lateral en Mapa y Mixta (R11).** Tarjetas con operador, velocidad, unidad y folio, chip de estado, avance con su porcentaje y barra; la elegida con borde `acento`. La tabla es solo del modo Lista. Con «Unidades N» arriba.
11. **Encabezado.** Buscador con el atajo ⌘K / Ctrl K, los modos y «Compartir seguimiento» cuando hay una unidad con viaje elegida.
12. **Leyenda** flotando dentro del mapa, abajo a la izquierda, con ícono y texto, sin tapar la atribución ni los botones.
13. **Ficha.** Folio y último GPS con su antigüedad («11:51, hace 4 min»), ruta, imagen grande y barra con porcentaje. En modo Mapa flota a la derecha y los botones del mapa pasan a la izquierda. Si el diálogo de compartir está abierto, Esc cierra solo el diálogo.
14. **Colores.** Las líneas usan los tokens (`texto`, `retraso`, `acento` punteada), leídos del CSS. Hoy son tres colores escritos a mano y el retraso sale ámbar. Los marcadores llevan anillo `blanco` de 2 px.
15. **Textos sin partir.** Unidad, folio y chip en una sola línea.

## Pruebas que lo demuestren

- El e2e intercepta el estilo con uno mínimo local (versión 8, fuentes vacías y un fondo), de modo que MapLibre **sí dibuje** en Chromium. Afirma que el lienzo tiene tamaño, que los marcadores están dentro y que la leyenda y la atribución se ven.
- Comprueba en otra prueba que la dirección pedida es la del estilo real.
- Las capturas `seguimiento-1440.png` y `seguimiento-390.png` se toman con el mapa dibujado, los marcadores a la vista y una unidad elegida; más una de Lista. Míralas antes de entregar y compáralas con la 04 y la 05.
- Ningún mosaico real en las pruebas.

La política de seguridad del servidor (`connect-src`) la cambia quien lleva la API. Mantén estables las props de `mapa-listo.md`; si cambias alguna, anótalo ahí primero: la parte 4 ya las usa. Informe: `informe-3b.md`.
