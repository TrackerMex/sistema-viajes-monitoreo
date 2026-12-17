# Encargo: nombres rotos y la confirmación (16, tracker-oc2)

Los huecos del lector ya tienen commit. Dos partes:

**A. Nombres definidos que Excel deja rotos.** Un libro normal, con años de uso, trae nombres como `=#REF!`, `='Hoja vieja'!#REF!`, o los ocultos `_xlfn.*` con `#NAME?`. No son fórmulas ni vínculos: rechazarlos dejaría fuera archivos legítimos y la persona no sabría qué corregir, porque Excel ni los muestra. Acepta los valores de error solos o con su hoja. Un nombre con `[otro.xlsx]…#REF!` se sigue rechazando por vínculo externo, y una constante también se acepta: no calcula nada. Prueba las dos caras.

**B. Confirmar la importación (R15).** La escribes tú; la vista previa (R14) la escribe el otro agente, que publicará en `firma-previa.md` la función que analiza el archivo y devuelve la `Revision`. Mientras llega, lee R15, `design.md` §§5 y 6, `firma-aplicar.md`, `casos/importaciones/{aplicar,inspeccion}.rs`, `routes/archivo.rs` y `api/tests/importaciones_paridad.rs`, y escribe las pruebas rojas en `api/tests/importaciones_confirmar.rs`:

1. Vuelve a recibir el archivo y las opciones, con el mismo extractor, plaza y topes que la inspección; si el archivo o las opciones no son los de la vista, 409 y no escribe nada.
2. Revalida contra la base en la misma transacción que aplica. Si algo cambió desde la vista (un viaje, una unidad, un folio), 409 con qué cambió, sin datos de otros clientes.
3. Vista vencida, ajena, ya usada o inexistente: lo que diga la spec para cada una, sin revelar que existe la de otra persona.
4. Reintento con la misma clave: misma respuesta y ningún viaje de más. Dos confirmaciones a la vez: una gana y la otra recibe la respuesta de la spec.
5. Rol perdido y fase apagada a media petición. Cancelación a media lectura: suelta la plaza.
6. Filas con error: no se puede confirmar, o solo las válidas, según la spec.

Implementa en `casos/importaciones/confirmar.rs` cuando exista la firma. Si `importaciones_paridad.rs` sigue roja por R15, es tuya; no cambies lo que espera. Al final, seis mutaciones, `fmt`, `clippy --all-targets -- -D warnings` y todas las pruebas `importaciones_*`. Sin commit. Informe: `informe-1e.md` y `listo-1e.md`.
