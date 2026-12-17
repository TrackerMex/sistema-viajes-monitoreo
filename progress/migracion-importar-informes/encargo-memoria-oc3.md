# Encargo: la 16 en el contenedor de producción (tracker-oc3)

En `informe-docs.md` dices que el despliegue no cambia. Sí cambia: `compose.produccion.yml` da **256 MiB** a `servidor`, y el lector puede usar **512 MiB** por libro, con dos trabajos a la vez, además de los 26 MiB de cada envío y de los PDF. Un libro válido y grande moriría por memoria solo en producción.

1. **Mide, no supongas.** Con el binario `--release`, el pico de memoria (API y lector por separado, `VmHWM`) con: el libro permitido más pesado que puedas armar (25 MiB, cerca de 100 MiB descomprimidos, 2 000 filas), dos a la vez, un PDF cercano a las 500 páginas y un CSV de 10 000 filas. Escribe cómo armaste cada uno.
2. **Reproduce el problema** con el límite actual, sin Docker: `systemd-run --user --scope -p MemoryMax=256M -p MemorySwapMax=0`. Di qué recibe la persona y si la API sobrevive.
3. **Propón el límite** con margen sobre lo medido. Si el pico real del lector queda muy por debajo de 512 MiB, baja también su tope: es mejor que un contenedor enorme. Cambia `compose.produccion.yml` (solo `servidor`; `refresco` no lee libros), `docs/despliegue.md` y la fila de memoria de `docs/stack.md`. Si hay que cambiar la constante del lector en `api/src/excel/`, hazlo con su prueba.
4. **Contenedor de solo lectura.** Con `read_only: true`, sin capacidades y sin `/tmp` escribible, ¿el lector y el PDF escriben algún archivo? ¿El hijo puede arrancar desde el binario de la imagen? Compruébalo leyendo el código y `scripts/prueba-imagen`; si ahí falta una prueba de importar un libro, agrégala, pero **no construyas la imagen**: eso lo corro yo.
5. **`docs/security.md`:** la fila nueva de descargas repite la que ya existía; deja una sola, completa. Las filas nuevas deben quedar pegadas a su tabla, sin renglón vacío en medio. En el riesgo aceptado, aprueba «el leader con la aprobación general del humano del 2026-12-16».

Trabaja en la copia `/home/pakotako/.cache/tracker-copias/`, con `CARGO_BUILD_JOBS=3`. No toques `casos/importaciones/` ni `routes/importaciones.rs`. Sin commit. Informe: `informe-memoria.md` y `listo-memoria.md`.
