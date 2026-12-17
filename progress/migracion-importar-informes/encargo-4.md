# Encargo: paridad y contrato (16, parte 4)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Sin commit. Puedes empezar ya: las fotos PHP de escrituras y el libro de prueba no esperan a la API nueva; la comparación contra v2 llega con las partes 1 y 2.

## Qué entregas

- R40 y R41: paridad de las nueve acciones (20 fotografías vigentes más los casos de escritura sin foto), libro `.xlsx` de prueba versionado con su generador, y el contrato documentado en `docs/api-v2.md` y `docs/security.md` (con la decisión de PDF en `docs/stack.md`).
- El libro de prueba: `api/tests/fixtures/importaciones/preview-rows.xlsx`, generado por `scripts/generar-libro-preview` (lo creás en esta parte; debe producir el libro de forma determinista desde filas sintéticas versionadas, sin servicios externos).

## Piezas que reusás (ruta y rama verificadas)

- Las 20 fotografías vigentes, en `api/tests/fixtures/paridad/casos.json` y sus carpetas (`plantillas_listar`, `preview`, `obtener_informe_detalle`, `obtener_informes`) en `main`.
- El mecanismo de grabación `scripts/grabar-fixtures` y sus guardas en `api/tests/legacy_grabacion.rs` (en `main`). Solo lo editás si falta soporte de escritura: primero avisás en tu informe qué le falta y por qué.
- La grabación de escrituras y la comparación de filas finales de la 13, reutilizables según el diseño §11, y el arnés de paridad de `docs/verification.md` («Paridad con PHP»).
- El PHP que se porta, solo lectura: `legacy/bitacora/src/importaciones/importar_viajes.php` y `legacy/bitacora/src/informe/` (incluido `informe_auth.php`) en este árbol.
- El contrato publicado por la parte 1 (`contrato-listo.md` en esta carpeta) y los tipos generados; al integrar, la parte 3 regenera `tipos.ts` si tu paridad encuentra diferencias de forma.

## Pruebas por R-id (nombre y cómo falla si se rompe)

- **R40** `importaciones_paridad.rs::r40_paridad_plantillas_preview_y_commit`: las 20 fotos y los casos de escritura nuevos (plantilla_guardar, commit, guardar_informe, eliminar_informe) se comparan contra v2 sobre el mismo escenario y reloj ancla; la foto de `preview` trae filas JSON ya parseadas y tu libro `.xlsx` generado las reproduce como entrada real. Si un mapeo se rompe, la prueba nombra el id, el campo y la diferencia.
- **R40** `informes_paridad.rs::r40_paridad_informes_y_cálculos`: los cálculos de periodo y GPS se contrastan con los del frontend de Bitácora sobre el mismo escenario, y se prueba P6 de la 17 (reales nativos e históricos sin doble conteo: un tramo nativo, un seguimiento histórico coincidente y un despacho sin tramo).
- **R41** `importaciones_paridad.rs::r41_contrato_coincide_con_lo_publicado`: el OpenAPI de la CLI y el endpoint autenticado coinciden, con esquemas de archivo y errores nuevos (`limite_excedido`, `archivo_invalido`, 429 de la variante `Limite`); si el contrato publicado difiere del versionado, la prueba lo marca como diferencia en `docs/api-v2.md` en vez de ajustar el tipo a mano.
- **R8/R9 (generador)** `scripts/generar-libro-preview`: regenerar el libro produce el mismo archivo (o el mismo contenido por hoja) que el versionado; si el generador cambia el libro sin querer, la paridad de `preview` lo acusa.

- **R40 (retiro)** `informes_paridad.rs::r40_sheet_descargar_no_existe`: ninguna ruta v2 descarga desde Sheets/URL y cargar valores XLSX locales no genera peticiones salientes (tráfico registrado por el escenario de prueba en cero). Si quedara una ruta de descarga externa, este caso es el que cae.

## Trampas del código que ya explotaron

- La foto de `preview` manda `rows` JSON del navegador, no un libro: sin el `.xlsx` generado, la paridad no ejerce el lector real de la parte 1 y un defecto en calamine quedaría invisible (C16-11).
- Las escrituras sin foto de hoy se graban contra `compose.fixtures.yml` isolado; «no hay foto» no es un retiro aprobado: cada divergencia y retiro se documenta por id en `docs/api-v2.md` con su aprobación individual, nunca por aceptación general.
- Un cambio de archivo, método o selector del inventario invalida la evidencia afectada (R1 de la 17 lo exige en la candidata): si tocás una foto, la evidencia vieja no vale.
- Las restricciones nuevas de `bitacora_eventos` son aditivas y acotadas a su entidad/acciones: una restricción global romperá pruebas ajenas que insertan eventos fingidos (ya pasó al unirse la 14 con la 24); corre también `bitacora_global` y las de administración antes de declarar la paridad verde.

## Qué no tocar

- El código de la API y la web (es de las partes 1 a 3): si la paridad encuentra un defecto, lo dejás como diferencia documentada con su prueba roja y lo avisás en tu informe, sin corregirlo vos.
- `scripts/grabar-fixtures` salvo el caso avisado de arriba; `legacy/` nunca se edita.
- Los conteos de migraciones y de fotografías en los documentos: se escriben tal cual resulten de correr la prueba, sin cifras heredadas.

Informe: `informe-4.md`, con la tabla R-id → prueba, las fotos nuevas grabadas y la lista de diferencias documentadas.
