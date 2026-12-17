# Encargo: cerrar los huecos de prueba de la API (16, tracker-sq2)

De tu `cobertura-api.md`. R10–R13 son de la vista previa: los prueba el agente que la escribe. R14 y R15, igual. Escribe en archivos nuevos: `api/tests/importaciones_guardas.rs` y `api/tests/informes_huecos.rs`. No toques `casos/importaciones/`, `db/importaciones*` ni `routes/importaciones.rs`, que se editan ahora.

1. **R1–R3, todas las rutas.** Una tabla con cada ruta de importación e informes y la matriz completa: sin sesión, sin doble factor, cada rol, cliente sin asignación, fase apagada y fase ilegible. Que el rechazo llegue **antes** que el 400 de un cuerpo inválido. La lista de rutas sale del contrato OpenAPI, para que una ruta nueva sin caso haga fallar la prueba. Las de vista previa y confirmación pueden estar a medias: si una responde 500 por eso, márcala pendiente con su R-id en la tabla, no la quites.
2. **R3, segunda comprobación:** fase apagada entre la guarda y la escritura en plantillas, guardar, reemplazar y retirar informe.
3. **R4, RLS sola:** como `tracker_app`, con `SELECT` directo, plantillas, lotes, diagnósticos, informes y sus copias de otro cliente o de otro autor. Una prueba por barrera para las mutaciones 1, 2 y 3 que sobrevivieron: política de `informes_guardados`, permiso de `tracker_informe_retirar` y versión de `tracker_informe_reemplazar`, llamándolas directo.
4. **R5:** si falla el evento, no queda la plantilla, ni el informe, ni el retiro.
5. **R6:** cabecera repetida o desconocida, clave que no es UUID, misma clave con otro contenido.
6. **R17 y R18:** semilla con tramos cancelados, completados cuyo viaje se canceló después y viaje sin `fecha_fin`; las cinco categorías suman y cada una tiene al menos uno.
7. **R25:** retiro por admin de un informe heredado y segunda petición sobre uno ya retirado.
8. **R26, topes:** más de 500 páginas, más de 25 MiB y tiempo agotado, sin tardar minutos: los límites entran como parámetro de la función y la prueba usa unos chicos. Comprueba también que los de producción son los de la spec. Nunca sale un archivo a medias.

Si una prueba sale roja es un defecto: corrígelo si está en `pdf.rs`, `casos/informes/`, `db/informes*` o `routes/informes.rs`; si está en otro lado, anótalo. La 0017 no se cambia sin avisarme. Compilación y copias en `/home/pakotako/.cache/tracker-copias/`, no en `/tmp`. Al final, `fmt`, `clippy --all-targets -- -D warnings` y `informes_*`. Repite las mutaciones 1, 2, 3 y 6: ahora deben caer. Sin commit. Informe: `informe-huecos-api.md` y `listo-huecos-api.md`.
