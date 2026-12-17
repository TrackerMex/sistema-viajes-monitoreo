# Encargo: segunda medición de memoria (16, tracker-oc3)

Reproducir la muerte por memoria fue clave. Antes de bajar el tope a 256 MiB faltan mediciones: si nos equivocamos, un libro válido se rechaza.

1. **Muchas celdas, no textos largos.** Tu libro tiene 100 000 celdas. El tope permite **un millón** (10 000 filas × 100 columnas, o repartidas en 20 hojas) y 1 024 entradas. Mide: un millón de números; un millón de textos cortos distintos; un millón de textos repetidos; una hoja enorme más la hoja que se elige. Órdenes `Hojas` y `Filas`.
2. **`Filas` con éxito**, con el mapeo completo y la respuesta cerca de los 16 MiB. La que mediste terminó en error antes de armar los valores.
3. **Los 319 136 KiB que no se repitieron.** `RUSAGE_CHILDREN` da el máximo de todos los hijos que ya terminaron, no el del último: di si en esa corrida hubo otro hijo (por ejemplo, la compilación). Si no lo hubo, sigue siendo un dato real y cuenta.
4. **Los topes deben sumar.** Con dos lectores a 256 MiB, la API y dos envíos de 26 MiB pasas de 600 MiB: más que los 512 que propones. Entonces el contenedor muere antes que el tope del código, al revés de lo que dice tu informe. Escoge con lo medido: tope del lector = pico real más margen; contenedor ≥ API + 2 × lector + 2 × envío + un PDF. Es un techo, no memoria reservada: no pasa nada si queda en 768m o 1g.
5. **Repite la muerte por memoria con el límite nuevo** y los dos peores libros a la vez: los dos terminan bien o reciben un error claro, y la API sigue viva.
6. **`scripts/prueba-imagen`:** buscar texto en el código no prueba que funcione en el contenedor. En la parte que sí usa la imagen, agrega una comprobación real: `tracker-api leer-libro` dentro del contenedor, con `--read-only`, sin capacidades y con el límite de memoria de producción, sobre un libro chico versionado, y que devuelva sus hojas. La corro yo al final; tú valida la sintaxis.

Los cambios que ya hiciste se quedan sin commit hasta entonces. Al terminar, corrige `informe-memoria.md` (no lo dupliques) y deja `listo-memoria-2.md`.
