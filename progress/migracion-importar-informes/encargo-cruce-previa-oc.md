# Encargo: revisión cruzada de la vista previa y la confirmación (16, tracker-oc)

Solo lectura en el worktree; compila y rompe en una copia de `6338bbd` (`git archive`) en `/home/pakotako/.cache/tracker-copias/oc-16/`, con la base `tracker_dev_16g` en 5433. Corre solo `importaciones_vista_previa` e `importaciones_confirmar`, y no a la vez que otra corrida de las mismas pruebas.

Lee `casos/importaciones/` (`analisis.rs`, `vista_previa.rs`, `confirmar.rs`, `resultado.rs`, `aplicar.rs`), `db/importaciones.rs`, el cambio de `db/programacion.rs` y `routes/importaciones.rs`, contra R10–R16 y el diseño. Busca, en este orden:

1. **Datos mal guardados:** un tramo, fecha, unidad u operador que se importe distinto de lo que mostró la vista; cruce de medianoche, filas en desorden, folios con espacios o mayúsculas, celdas numéricas leídas como texto, fechas 1900/1904.
2. **Duplicados o pérdidas:** dos personas a la vez, reintento tras perder la respuesta, vista vieja, viaje en la papelera, viaje ya iniciado por monitoreo, unidad dada de baja.
3. **La regla de oro:** que ninguna columna real, de GPS o de monitoreo se pueda escribir por el mapeo, aunque el nombre venga disfrazado.
4. **Contrato contra la web:** campos, nulos y errores que espera `web/src/lib/ui/ImportarExcel.tsx`, uno por uno.
5. **Regresión:** qué cambia `db/programacion.rs` para Planificar (15) y Despacho (13).

Cada hallazgo: archivo y línea, cómo se reproduce (con prueba ejecutada si se puede), gravedad y qué dice la spec. Cinco roturas propias en la copia, con su resultado. Sin estilo. Informe: `cruce-previa.md` y `listo-cruce-previa.md`.
