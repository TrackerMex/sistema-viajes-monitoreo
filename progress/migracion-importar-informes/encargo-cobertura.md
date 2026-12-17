# Encargo: cobertura comprobada de la 16 (tracker-sq2 y tracker-agy)

En la 20 una revisión así encontró reglas sin prueba y un defecto real. Hazla con la 16, sobre lo que ya tiene commit. Dos partes independientes:

- **tracker-sq2:** R1–R13, R16–R28 → `cobertura-api.md`. R14 y R15 están en curso: no las cuentes.
- **tracker-agy:** R29–R41 → `cobertura-web.md`. Otro agente arregla ahora `TablaDeInforme`, `InformesPeriodo` e `ImportarExcel`: lee el commit, no el árbol.

1. Parte cada requisito en sus obligaciones («debe», «nunca», «si… entonces»). Para cada una: prueba (`archivo::nombre`) y si está cubierta, débil o sin prueba. **Lee el cuerpo de la prueba, no su nombre**: una que solo comprueba el caso fácil es débil, y dices qué falta.
2. Rompe el código en las diez obligaciones que más daño harían. sq2: aislamiento por cliente en informes guardados y copias, quién puede retirar, inmutabilidad del informe, cálculo de indicadores, fórmulas en el CSV, límites del PDF y alta del lote. agy: confirmar sin vista válida, doble envío, cambio de archivo tras validar, textos literales, foco, permisos por rol y paridad con el PHP.
3. Hazlo en una **copia** en `$TMPDIR`, sacada con `git archive HEAD | tar -x`, con tu base y tu `CARGO_TARGET_DIR`. Nunca rompas el código en el worktree.
4. Compara con `specs/migracion-importar-informes/traceability.md`: filas que citan pruebas que no existen, o que no prueban eso. No la edites; lístalo.

Para sq2: `tracker_dev_16_sq2` en 5433. Solo lectura en el worktree salvo tus archivos. Numera las mutaciones una vez, con la prueba que cayó. Termina con `listo-cobertura-api.md` o `listo-cobertura-web.md`.
