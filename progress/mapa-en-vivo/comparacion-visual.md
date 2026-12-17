# Comparación visual — seguimiento en vivo (20) contra la referencia

Fecha: 2026-12-17 (encargo-11-oc3, tracker-oc3). Abrí las capturas de la
feature (`seguimiento-1440.png`, `seguimiento-390.png`,
`seguimiento-lista-1440.png`, `integracion-*.png` en
`progress/mapa-en-vivo/`) junto a las referencias
`docs/referencia/capturas/04-seguimiento-en-vivo.webp` (modo Mapa, sin
ficha) y `05-seguimiento-panel-unidad.webp` (con ficha). No se comparan
píxeles en la suite: esto es lectura visual de las imágenes commiteadas.

## Errores (defectos, no los pide ninguna regla)

1. **El mapa no dibuja los mosaicos en ninguna captura de la feature.**
   En `seguimiento-1440.png`, `seguimiento-390.png` e
   `integracion-publico-1440.png` el lienzo se ve gris vacío con los
   marcadores flotando; en la referencia se ven calles, rutas y lugares.
   Las pruebas pasan igual porque afirman presencia y cajas del canvas,
   nunca píxeles. Si en producción los mosaicos cargan, es un defecto del
   entorno de pruebas que las capturas no permiten distinguir de uno de
   la pantalla; tal cual están commiteadas, la pantalla se ve rota y
   ninguna prueba lo nota. (El commit `b46edaa` abrió la CSP a los
   mosaicos de OpenFreeMap, también en el worker, y aun así no cargan en
   estas capturas.)
2. **A 390 px la barra inferior tapa las acciones de la ficha.** En
   `seguimiento-390.png` la ficha ocupa el ancho completo y su parte
   baja queda bajo la navegación inferior: «Ver viaje» se corta a la
   mitad y «Compartir seguimiento» no se ve. Viola R13 (a 390 px los
   textos se parten sin truncar y la barra inferior no oculta acciones)
   y la dirección visual §4.
3. **La línea de ruta de la ficha parte fea.** «Tepotztlán → Querétaro ·
   118.0 km rest.» deja «rest.» solo en la segunda línea (1440) y a
   390 px el porcentaje «64 %» queda en una línea aparte alineado a la
   derecha. No se trunca nada (R13 cumple en eso), pero el corte deja un
   resto huérfano y el % desalineado del texto en móvil.

## Diferencias que sí pide la especificación (no son errores)

- **Sin botón de capas** y **sin la píldora «Red en vivo · 7 rutas»**:
  la referencia los trae, pero R9 solo pide Acercar, Alejar y Centrar
  mapa, y ninguna regla pide el contador de rutas.
- **Leyenda con los estados de hoy** (En tiempo, Con retraso, Detenido,
  Sin GPS) en vez de la del prototipo (En tiempo, Riesgo, Retraso,
  Desvío): «Riesgo» llega con la 18 (el código lo excluye por omisión) y
  el desvío está fuera de alcance (`docs/product.md` §9).
- **Avatares con iniciales** (JP, CR, ML) en vez de las fotos del
  prototipo: es el `Avatar` del sistema de diseño.
- **«Compartir seguimiento»** completo en vez de «Compartir ETA»
  (referencia 04) o «Compartir» (05): lo nombra R10.
- **Marcadores circulares con ícono según el tono** (palomita, reloj,
  pausa) en vez del camión del prototipo: es el «ícono de Lucide distinto
  por estado» de R9; el aro blanco de 2 px se aprecia en 1440.
- **El banner «Solo lectura. Datos de las 03:26»** en las capturas es el
  aviso de fase del entorno de pruebas (escritura apagada), no un
  elemento de la pantalla en producción.

## Lo que sí coincide

Miga y título, buscador con ⌘K, segmentado Mapa·Mixta·Lista, filtros
Todas/En ruta/Alertas, tarjetas de unidad con chip y barra de avance,
ficha con imagen `tracto.webp` (`alt=""`), chips Velocidad/Último GPS/
Avance/ETA y botones Ver viaje/Compartir; en modo Lista, la tabla propia
de unidades; y en el enlace público, el mapa con leyenda y la línea
«ETA 05:26 · 184.2 km restantes» sin operador visible.
