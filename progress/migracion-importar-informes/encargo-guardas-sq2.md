# Encargo: lo que faltó de las guardas (16, tracker-sq2)

Las mutaciones 1 y 2 quedan aceptadas como están: son dos barreras iguales y basta con que una detenga el acceso. Faltan tres grupos de `encargo-huecos-api-sq2.md`; hazlos en `api/tests/importaciones_guardas.rs`:

- **Grupo 1 (R1–R3):** la matriz completa, con la lista de rutas tomada del contrato OpenAPI.
- **Grupo 2 (R3):** fase apagada entre la guarda y la escritura.
- **Grupo 5 (R6):** cabeceras repetidas o desconocidas, clave que no es UUID y misma clave con otro contenido.

Los grupos 3 y 4 los hace tracker-agy en `importaciones_rls.rs`. La vista previa y la confirmación ya funcionan en el árbol, así que entran en la matriz sin marcarlas pendientes.

Importante: sqlx nombra las bases temporales por la ruta de la prueba, así que dos corridas de **la misma** prueba en el mismo servidor se destruyen entre sí aunque usen otra base. Corre solo tus archivos, nunca `cargo test` completo en 5433. Sin commit. Informe: `informe-guardas.md` y `listo-guardas.md`.
