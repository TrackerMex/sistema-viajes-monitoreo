# Encargo: auditoría previa a la revisión independiente (16, tracker-oc)

Solo lectura del código; sin compilar ni correr pruebas. Haz lo que hará quien revise, para que no nos devuelva la feature por algo evitable.

1. Por cada requisito R1 a R41 de `specs/migracion-importar-informes/requirements.md` (con sus enmiendas), parte el texto en **cada cosa que promete** y busca la prueba que la cuida. Lee la prueba: que exista con ese nombre, que afirme eso y que fallaría si se rompiera. Que nombre el R-id no basta.
2. Compara con `traceability.md` y `tasks.md`: pruebas que no existen, archivos con otro nombre, filas pendientes, casillas sin marcar que sí están hechas y casillas marcadas que no lo están.
3. Compara `design.md` con el código: rutas, códigos de respuesta, topes (25 MiB, 10 000 y 2 000 filas, 384 MiB, 500 páginas), columnas, políticas y nombres.
4. `docs/`: variables, comandos y rutas nuevas documentadas (`docs/conventions.md`, `docs/architecture.md`, `docs/security.md`, `docs/api-v2.md` si aplica, `AGENTS.md` §9.3).
5. Restos: `TODO`, `console.log`, `dbg!`, `unwrap()` en rutas, código sin usar, comentarios que ya no son ciertos.

R10 a R16 los está terminando otro agente: audítalos al final y sepáralos, con lo que veas en ese momento.

Escribe `auditoria-previa.md`: una tabla con requisito, promesa sin prueba o dato equivocado, archivo y línea, y qué falta; ordenada por gravedad. Lo que esté bien, en una línea por requisito. No edites nada más. Sin commit. Deja `listo-auditoria.md`.
