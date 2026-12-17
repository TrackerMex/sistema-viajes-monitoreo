# Encargo: documentos de la 16 (tracker-oc3)

Solo documentos; nada de `api/` ni `web/`. Antes de escribir, comprueba cada dato en el código o en `Cargo.toml`.

1. **`docs/security.md`:** qué entra de fuera (el libro XLSX), los controles que ya existen (tipo y tamaño, límites de expansión, sin vínculos externos, macros ni fórmulas, proceso aparte con tope de tiempo y memoria, una sola plaza por persona, fórmulas neutralizadas en el CSV, textos como texto en el PDF) y un **riesgo aceptado con fecha de revisión**: el proceso que lee el libro no tiene aislamiento de red ni usuario propio del sistema operativo (`informe-1d.md`, H8). Sigue el formato de los riesgos que ya están.
2. **`docs/stack.md`:** las dependencias nuevas con versión, motivo y alternativa descartada (calamine, krilla, skrifa y cualquier otra que haya entrado en esta rama: compárala con `main`).
3. **`docs/conventions.md` y `docs/despliegue.md`:** solo si hay variables de entorno, límites de cuerpo, memoria del contenedor o pasos nuevos. Si no hay, dilo en el informe y no agregues nada. `.env.example` solo si hay variable nueva.
4. **`AGENTS.md` §9.3:** si la estructura ya no coincide (proceso lector, `pdf.rs`, `excel/`), una línea por pieza.
5. **`docs/api-legacy.md`:** marca los endpoints del PHP que esta feature ya porta y los que se retiran, como lo hicieron las anteriores.
6. **`specs/.../traceability.md`, `tasks.md` y `progress/impl_*.md`:** ponlos al día con los commits desde `d916a6c` (arreglos de Informes e Importar, nombres rotos, topes del PDF, barreras). R10–R16 y la paridad siguen abiertas.

Español llano y corto. Sin commit. Informe: `informe-docs.md` y `listo-docs.md`.
