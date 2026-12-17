# Encargo: topes finales de memoria (16, tracker-oc3)

Buen trabajo con la suma y con los peores casos. Una corrección: mediste una vez 319 136 KiB (312 MiB) con un solo hijo y sin explicación. Con el tope en 256 MiB, esa lectura de un libro válido se habría rechazado.

1. Tope del lector: **384 MiB**. Contenedor `servidor`: **1g** (37 + 52 + 2 × 384 + 25 = 882 MiB). Ya está en `design.md` §4; no lo edites.
2. Cambia la constante y su prueba, `compose.produccion.yml`, `scripts/prueba-imagen` (las dos comprobaciones), `docs/despliegue.md`, `docs/security.md` y `docs/stack.md`. Que ningún documento vivo diga 256 o 512 para el lector, ni 256m o 768m para el servidor.
3. En `informe-memoria.md`, deja una sola conclusión al principio con los topes finales y el motivo.
4. `importaciones_archivo` completa y `bash scripts/prueba-imagen` en verde.

Nada más. Sin commit. Deja `listo-memoria-3.md`.
