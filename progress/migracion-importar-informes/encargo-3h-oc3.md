# Encargo: Informes e Importar en el celular, y dos errores (16, tracker-oc3)

Son los hallazgos de tu `visual-16.md`, con lo que decidí. Otro agente edita en este worktree `Dialogo*.tsx`, `MarcoApp.tsx` y las pruebas que abren diálogos: no las toques. La API es de otros dos.

1. **Tabla del informe a menos de 768 px** (`TablaDeInforme.tsx`). Cada tramo como tarjeta, igual que «Informes guardados» en esa misma pantalla: folio y económico de título, el resto con su etiqueta. Desde 768 px sigue la tabla. El folio se lee completo, sin partir «Económico» ni dejar una letra por renglón. Revisa también 768 y 1024: si la tabla no cabe, se desplaza dentro de su marco, con foco de teclado.
2. **Color de «En curso»** (`InformesPeriodo.tsx`): deja el verde, que es de «A tiempo», y usa `bg-texto`, el negro con que la línea de tiempo marca dónde va el viaje. Corrige el comentario y anótalo en `docs/visual-direction.md` junto a los estados.
3. **Concordancia.** «1 tramo nuevo y 1 fila con errores», también con 0 y con 2, en todos los textos con contador de `ImportarExcel.tsx`. Una sola función, con sus pruebas.
4. **«Guardar informe» deshabilitado** sin explicación: di qué falta junto al campo («Escribe un título para guardar»), enlazado con `aria-describedby`.
5. **Capturas que faltan:** sin filas tras validar, sin informes guardados, cargando, error de red, sin permiso y la confirmación de importar. Espera a que terminen las transiciones antes de cada captura: hoy «Consultar» y un chip salen a medio color.

Prueba roja primero. Unitarias, `typecheck`, `lint` y `build`. Para Playwright usa `E2E_PUERTO=4186` y **espera a que termine la corrida del otro agente** en este worktree (`pgrep -fa 'playwright test'`): dos a la vez se bloquean. Restaura las capturas de otras features. Mira cada captura antes de describirla. Sin commit. Informe: `informe-3h.md` y `listo-3h.md`.
