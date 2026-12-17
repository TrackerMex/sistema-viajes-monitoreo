# Encargo: revisión cruzada de la 16 (web, informes y PDF)

Rol: revisor. **No cambias código**: solo escribes `progress/migracion-importar-informes/cruce.md`. Otras personas trabajan a la vez en este worktree. Para romper el código a propósito usa una copia en tu carpeta temporal, con su propio `node_modules` (`pnpm install --frozen-lockfile --offline`) y su propio `target`.

Lee R1 a R39 en `specs/migracion-importar-informes/requirements.md`, `design.md`, `encargo-comun.md`, `encargo-2.md`, `encargo-3.md`, `encargo-3b.md` e `informe-3.md`. La API de importación (parte 1) todavía no existe: no la revises.

## Web (`ImportarExcel`, `InformesPeriodo`, `TablaDeInforme`, rutas y navegación)

1. **Confirmar lo que no se validó.** Cambiar cliente, archivo, hoja, correspondencias o fecha debe anular la vista previa; una respuesta vieja no puede revivirla. Prueba también elegir otro archivo con el mismo nombre.
2. **Importar dos veces.** Doble clic, reintento tras un resultado incierto, clave de idempotencia con otras opciones, cerrar el diálogo a medio envío.
3. **Permisos y privacidad.** Importar solo para admin; el cliente solo ve sus informes guardados, sin autor ni identificadores; nada del usuario anterior al cambiar de cuenta.
4. **Números que no cuadran.** Los indicadores, la gráfica, la tabla y los totales dicen lo mismo; con filtro activo no se guarda ni se descarga como si fuera el total.
5. **Fechas.** «Hoy» es el de Ciudad de México a cualquier hora, y el periodo incluye sus dos extremos.
6. **Uso y accesibilidad.** Compara las diez capturas de la carpeta con `docs/visual-direction.md` y di qué incomoda de verdad a quien importa 500 filas. Foco, 44 × 44, 390 px y textos en español de México.

## Informes y PDF (`api/src/domain/informes.rs`, `api/src/pdf.rs`)

7. Cumplimiento, retraso y agrupaciones frente al PHP de `legacy/`: límites exactos, división entre cero, viajes sin dato real, cancelados y papelera.
8. CSV: celdas que empiezan con `=`, `+`, `-`, `@`, tabulador o retorno, comillas, saltos de línea, acentos y BOM.
9. PDF: textos muy largos, caracteres fuera de la fuente, 2 000 filas (tiempo, memoria y tamaño), cero filas, y que el texto se pueda extraer.

## Pruebas

10. Rompe el código en 12 puntos (6 de web y 6 de Rust) y anota cuáles no detecta ninguna prueba.

Para cada hallazgo: gravedad (bloquea, medio o bajo), archivo y línea, cómo se reproduce y arreglo sugerido. Separa lo ejecutado de lo leído. Menos hallazgos y comprobados. `E2E_PUERTO=4183`. Cumple `AGENTS.md` §4, incluida la de secretos. Sin commit. Responde solo `done`.
