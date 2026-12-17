# Encargo: trazabilidad comprobada de la 20 (tracker-oc3)

Worktree `mapa-20`. `specs/mapa-en-vivo/traceability.md` está completa en «pendiente» y `tasks.md` sin marcar. Las llenas tú mientras otros terminan la API y la web. La última revisión independiente de otra feature falló por filas mal puestas, así que aquí cada fila se comprueba.

1. **Cláusula por cláusula.** Parte cada requisito de R1 a R13 en sus obligaciones («debe», «nunca», «si… entonces»). Para cada una busca la prueba que fallaría si el código no la cumple. Tabla en `cobertura.md`: requisito, cláusula, prueba (`archivo::nombre`), y si es cubierta, débil o sin prueba.
2. **Lee la prueba, no su nombre.** Si solo comprueba un caso fácil, es débil y dices qué falta.
3. **Rompe el código** en las diez cláusulas que más daño harían: aislamiento por cliente, mínimos del enlace público, regla de oro en las ubicaciones, secreto y límites del receptor, purga, «Sin GPS» y «Detenido» con posición vieja. Como otros agentes editan este árbol, hazlo en una **copia** en `$TMPDIR` (sin `node_modules` ni `target`), con tu base `tracker_dev_20_oc3` y tu propio `CARGO_TARGET_DIR`. Nunca rompas el código en el worktree.
4. **`traceability.md`:** todas las pruebas reales de cada requisito con el hash de su commit. Deja «pendiente» solo lo que aún no existe (R5 y R12 de la API están en curso) y dilo en el informe.
5. **`tasks.md`:** marca solo lo que tenga evidencia.

Edita únicamente esos dos archivos de `specs/` y los tuyos de `progress/mapa-en-vivo/`. Lo débil o sin prueba va en el informe con archivo y línea; no lo arregles. Sin commit. Informe: `informe-9.md` y `listo-9.md`. Numera las mutaciones una sola vez, con la prueba que cayó en cada una.
