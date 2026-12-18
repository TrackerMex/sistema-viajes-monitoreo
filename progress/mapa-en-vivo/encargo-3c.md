# Encargo: acabado del mapa (20, parte 3, tracker-agy)

Mismas reglas. Prueba roja primero. El cambio fue enorme y la pantalla ya se parece a la referencia; quedan estos puntos.

1. **Paradas (R5, R9).** `paradas` solo cuenta para encuadrar: origen, destino y paradas no se dibujan. Píntalas como en la captura 04 (círculo pequeño de borde `texto` y relleno `fondo`), con su etiqueta visible y nombre accesible, y que no tapen a las unidades.
2. **Leyenda.** A 390 px el texto se sale de su caja; a 1440 en Mixta toca la atribución. Nunca se enciman ni se desbordan. Pruébalo midiendo las cajas en 1440, 1024, 768 y 390.
3. **Mismo ícono para el mismo estado.** `ChipEstado` de la ficha, la lista y la tabla usan triángulo para «Con retraso»; el mapa y `dominio/estados.ts` usan reloj. Manda `estados.ts`: `Clock3` retraso, `Check` en tiempo, `WifiOff` sin GPS; y `PauseCircle` detenido y `TriangleAlert` en riesgo, como la leyenda. Un solo lugar los define.
4. **Estado compartido.** Cambia `estadoDeUnidad` por `web/src/lib/dominio/estadoEnVivo.ts` (de tracker-oc) y los kilómetros por `dominio/kilometros.ts`. No dupliques el umbral de 30 minutos.
5. **Grises del estilo (R8).** El estilo es vectorial: `raster-saturation` solo toca el relieve. Pasa a gris los colores con tinte de las capas `fill`, `line` y `symbol` (por ejemplo `#495e91`) sin cambiar su claridad, y sin tocar las rutas propias.
6. **Buscador.** «Buscar unidad, folio u operador…» se corta contra «Ctrl K». Texto visible más corto («Buscar unidad o folio…») y nombre accesible completo; en celular no se muestra el atajo.
7. **Modo Lista.** La tarjeta queda 16 px más angosta que el encabezado: sin ficha no hay columna vacía.
8. **Ficha.** «Ver viaje» y «Compartir seguimiento» en una fila cuando caben; si no, los dos a todo el ancho.
9. **Prop opcional `sinEstadoSinGps`**, que quita ese renglón de la leyenda. La usa el enlace público; la parte 4 la espera.

**Comprobación con el mapa real, una sola vez y fuera de la suite:** abre `/seguimiento` con datos sintéticos y el estilo verdadero de OpenFreeMap, en 1440 y 390. Guarda `seguimiento-real-1440.png` y `seguimiento-real-390.png` y míralas: calles en gris, marcadores en su lugar, textos legibles y sin errores en la consola. No lo dejes en la suite ni con datos reales.

`tracker-oc` trabaja en este worktree: turnen Playwright (`pgrep -fa 'playwright test'`). Borra `/tmp/pw-4188.config.ts` si es tuyo y ya no lo usas. Informe: sección «Vuelta 3c» en `informe-3b.md` y, al terminar, `listo-3c.md` con una línea.
