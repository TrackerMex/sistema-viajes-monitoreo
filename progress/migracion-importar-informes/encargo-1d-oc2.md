# Encargo: cerrar los huecos del lector de Excel (16, tracker-oc2)

Son los hallazgos de tu `cruce-excel.md`, con lo que decidí de cada uno. Los cierras tú porque otro agente sigue con la vista previa y la confirmación.

**Antes de editar**, espera a que `api/src/excel/` tenga commit (`git log --oneline -- api/src/excel`). Mientras tanto escribe las pruebas en un archivo nuevo, `api/tests/importaciones_excel_huecos.rs`. Tus archivos: `api/src/excel/*`, ese archivo nuevo y `api/tests/importaciones_archivo.rs` solo en la prueba de H9. No toques `api/src/routes/`, `api/src/casos/` ni `api/src/plaza.rs`.

Prueba roja primero, una por hallazgo:

- **H1.** Un `definedName` que apunta a otro libro se rechaza con el mensaje de referencia externa. Una fórmula en un nombre definido se rechaza como fórmula. Los nombres que Excel crea solo (`_xlnm.Print_Area`, `_xlnm.Print_Titles`, `_xlnm._FilterDatabase`) y cualquier rango simple del propio libro **se aceptan**: están en archivos normales. Prueba las dos caras, también con nombres de hoja con espacios, comas, apóstrofos y corchetes.
- **H2.** Una cadena compartida de más de 4 000 caracteres se rechaza en la revisión previa, se use o no, sumando los tramos de texto enriquecido de un mismo `<si>` y sin guardar el texto en memoria.
- **H3.** `calculatedColumnFormula` se rechaza en cualquier tabla del paquete, enlazada o no.
- **H4.** Un gráfico que apunta a otro libro se rechaza; uno que usa rangos del propio libro se acepta.
- **H5.** El número de entradas se lee del cierre del directorio central antes de abrir el ZIP, también en ZIP64. Si ese número miente, el tope actual sigue valiendo.
- **H6.** Una parte XML con la raíz sin cerrar se rechaza como archivo dañado.
- **H8.** El hijo se vigila a sí mismo: un hilo propio lo termina si pasa su límite de tiempo más un margen corto, aunque el padre haya muerto. Sin `unsafe` y sin dependencias nuevas. Prueba con un hijo que no termina y cuyo padre ya no está. La falta de aislamiento de red y de usuario queda como límite aceptado: escríbelo en tu informe para que yo lo pase a `docs/security.md`.
- **H9.** La prueba de tiempo y memoria no depende de la carga de la máquina, sin subir el límite de producción. La de cancelación distingue «lo mataron» de «terminó solo». La del tamaño falso exige el rechazo exacto.

**H7 se queda como está:** si la plaza se tomara antes de leer la carga, una subida lenta la ocuparía y dejaría sin servicio a los demás. Solo entra un admin y el tope por carga es de 25 MiB.

Al final: las pruebas de `importaciones_archivo` y las tuyas, dos veces; `cargo fmt --check` y `cargo clippy --all-targets -- -D warnings` (si falla algo de otro agente, dilo y no lo arregles); y una mutación por hallazgo. Usa tu base y `CARGO_TARGET_DIR=api/target/oc2`. Sin commit. Informe: `informe-1d.md` y `listo-1d.md`.
