# Encargo: foco y revisión de la pantalla Importar (16, tracker-oc2)

Mismas reglas; prueba roja primero, con su R-id en el nombre.

1. **Foco (R39).** La trazabilidad dice que faltan dos aserciones en `web/e2e/importar-informes.spec.ts`: el foco visible de 2 px y el regreso del foco al cerrar cada diálogo de importar e informes (Esc, «Cancelar» y al terminar bien). Agrégalas. Si el botón que abrió el diálogo ya no existe, el foco va al encabezado de la sección, nunca a `body`.
2. **Revisión de Importar.** Compara R29–R34, R37 y R39 de requirements.md con las pantallas y componentes de importación y con las capturas de `docs/referencia/README.md` para esta feature. Esa parte la escribió otro agente: busca defectos reales (estado que sobra al cambiar de archivo, doble envío, error sin salida, resultado que no se anuncia, contadores que no cuadran). Corrige cada uno con su prueba.
3. **Tipos.** Que `importaciones.ts` use los tipos generados y no declare formas a mano donde el contrato ya las tiene.
4. **Trazabilidad.** Actualiza la fila de R39 y quita la nota cuando deje de ser cierta.

No toques la API: la vista previa, la confirmación, las plantillas y la paridad las llevan otros. `E2E_PUERTO=4186`. Al final corre `pnpm --dir web test`, `typecheck` y `lint`. Si Playwright reescribe capturas de otras features, restáuralas con `git restore` (solo `.png`). Sin commit. Informe: `informe-3e.md` y `listo-3e.md`.
