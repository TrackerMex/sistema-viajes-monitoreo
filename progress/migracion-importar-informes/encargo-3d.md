# Encargo: últimos detalles de la web de la 16 (tracker-oc)

Mismas reglas que `encargo-3c.md`. Prueba roja primero, con su R-id.

1. **Otro archivo hereda el mapeo del anterior (R29).** `ImportarExcel.tsx`, `alElegirArchivo`: `{ ...mapeoAutomaticoHoja(primera), ...actual }` deja columnas que el archivo nuevo quizá no tiene. Al cambiar de archivo, igual que al cambiar de hoja, las correspondencias se proponen desde cero.
2. **Encabezado repetido (R29).** Hoy siempre se manda la primera columna con ese nombre, y la persona no puede elegir otra ni se entera. En la lista, los encabezados repetidos se distinguen por su letra de columna («Cita de carga (columna F)») y se manda la elegida en `columnas`.
3. **Descargar diagnósticos sin manejo de error (R34).** `descargarDiagnosticos` no captura el fallo: la persona no ve nada. Muestra el mensaje y permite repetir. Revisa lo mismo en las descargas de informes.
4. **Fila de «Cliente, archivo y hoja» (R39).** En `importar-1440.png` la etiqueta del archivo queda 69 px más arriba que «Cliente» y «Hoja». Alinea las tres arriba y compruébalo con una medida en el e2e, a 1440 y 1024.
5. **Estado de cada fila en singular (R30).** La tabla dice «Programados» para un tramo: es «Programado», «Cancelado». Los indicadores siguen en plural.
6. **Folio sin partir (R37).** A 390 px «TN-48340» sale en dos líneas. El folio y las fechas no se parten: la tabla ya se desplaza dentro de su contenedor.

Corre las unitarias y el e2e de la 16 con `E2E_PUERTO=4186`, `pnpm typecheck` y `pnpm lint`. Agrega tu sección a `informe-3c.md` con el título «Vuelta 3d».
