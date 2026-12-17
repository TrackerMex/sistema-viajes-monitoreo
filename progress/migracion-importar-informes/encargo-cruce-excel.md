# Encargo: revisión cruzada del lector de Excel (16) — solo lectura

Worktree `importar-16`. No edites código ni hagas commit: otros dos agentes escriben la API aquí. Si ejecutas algo, usa tu propia base, `CARGO_TARGET_DIR=api/target/oc2` y `CARGO_BUILD_JOBS=3`. Los libros de prueba que fabriques van en `$TMPDIR`, no en el repo.

Es la entrada más peligrosa del proyecto: un archivo ajeno que el servidor abre. Compara R8, R9 y lo que pide `design.md` sobre límites y proceso hijo con `api/src/excel/`, `api/src/plaza.rs`, `api/src/routes/archivo.rs`, `api/src/casos/importaciones/inspeccion.rs` y `api/tests/importaciones_archivo.rs`.

1. **ZIP:** bomba de expansión, entradas repetidas o con rutas raras, tamaños declarados falsos, cientos de miles de entradas, archivo cortado, cifrado o que no es XLSX.
2. **XML:** entidades, DTD, anidamiento profundo, texto enorme, hojas sin dimensiones o con dimensiones falsas, cadenas compartidas gigantes, espacios de nombres inesperados.
3. **Contenido:** fórmulas en todas sus formas (compartidas, matriciales, en nombres definidos), vínculos externos, macros, celdas fuera de rango, fechas 1900 y 1904.
4. **Proceso hijo:** límite de memoria y de tiempo, qué pasa si muere o se cuelga, procesos huérfanos al cancelar la petición o apagar el servidor, entorno que hereda (no debe ver secretos) y qué sale en sus errores.
5. **Plaza única:** se suelta siempre, también con cancelación o pánico; no bloquea a quien descarga un PDF más de lo que dice el diseño.
6. **Carga:** tamaño real contra `Content-Length`, partes repetidas o faltantes del formulario, nombre de archivo malicioso.
7. **Pruebas que pasarían aunque el código estuviera mal.**

Intenta de verdad los puntos 1 a 4 con archivos fabricados. Entrega `cruce-excel.md`: por hallazgo, gravedad, archivo y línea, cómo se reproduce y qué dice la spec. Separa lo ejecutado de lo supuesto.
