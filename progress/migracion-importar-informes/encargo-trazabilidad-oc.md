# Encargo: cerrar los hallazgos de tu auditoría (16, tracker-oc)

Solo documentos. Edita por fila: otro agente cambia a la vez las filas R10 a R16 de `traceability.md` y `tasks.md`, que no te tocan.

1. `traceability.md`, filas R1 a R9 y R17 a R41: cita las pruebas que de verdad cuidan cada promesa, con archivo, nombre y commit (hallazgos 3, 5, 6 y 8). Suma `importaciones_guardas.rs`, `importaciones_rls.rs`, `importaciones_fase`, los archivos de huecos de la web y las de memoria (`c4d76f4`). Quita «débil» solo si leíste la prueba y cubre lo que faltaba; si no la cubre, deja qué falta.
2. `tasks.md`: marca la casilla de R3 y las demás que estén hechas, salvo R10 a R16.
3. `docs/architecture.md:94`: la ruta es `mis-informes.tsx`.
4. `design.md:135`: cuenta los casos de `casos.json` que son de importación e informes y escribe el número correcto, con lo que cuenta cada uno (caso o archivo por rol).
5. **R6, cabecera repetida en los envíos de archivo:** dime si `EnvioArchivo` usa el mismo extractor ya probado en la 15 o lee la cabecera por su cuenta, con archivo y línea. Si es el mismo, cítalo. Si no, escribe la prueba que falta en `auditoria-previa.md` y la encargo aparte.
6. Comprueba al final que **cada** prueba citada existe con ese nombre exacto (búscala con `grep`) y cada commit existe en la rama. Pon el comando y el resultado en el informe.

Sin commit. Escribe el resultado al final de `auditoria-previa.md` y deja `listo-trazabilidad.md`.
