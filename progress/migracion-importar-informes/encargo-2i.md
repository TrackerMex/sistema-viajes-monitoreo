# Encargo: versión obligatoria, descarga en la web y paridad de informes (16, tracker-oc3)

Mismas reglas. Prueba roja primero, con su R-id. La 2d quedó muy bien.

1. **`If-Match` obligatorio al descargar el periodo (R26).** Sin él, 400 `datos_invalidos`, como en guardar y reemplazar: si no, la persona puede bajar un archivo distinto de lo que ve. Decláralo en OpenAPI.
2. **La web lo usa (R33, R34).** En `web/src/lib/api/importaciones.ts`, `consultarPeriodo` y `descargarPeriodo` dejan el cast y usan los tipos generados: misma `vista_informe`, filtros consultados (no los que se están editando), `formato` e `If-Match` con la versión consultada. Un 409 dice que los datos cambiaron y ofrece volver a consultar; 422, 413, 429 y 503 muestran su mensaje junto al botón. Los KPI no ofrecen CSV. Actualiza unitarias y e2e (`E2E_PUERTO=4186`).
3. **Plaza de archivo.** La parte 1 aún no publica su pieza de concurrencia. Si al terminar ya existe en el árbol, deja una sola para Excel y PDF; si no, anótalo.
4. **Paridad de informes (R40, `encargo-4.md`).** `api/tests/informes_paridad.rs` con `r40_paridad_informes_y_cálculos` y `r40_sheet_descargar_no_existe`, con las fotografías de `informe-4.md` y valores calculados a mano desde el JavaScript de Bitácora. Incluye los reales nativos e históricos sin doble conteo. Cada diferencia con el PHP se documenta por id en `docs/api-v2.md`, con su motivo.

No toques `informes_guardados*`, `guardados.rs` ni la 0017 (tracker-oc2), ni la importación (parte 1). Tres mutaciones de la 2d y tres de esta vuelta, con la prueba que las nota. Informe: sección «2i» en `informe-2.md` y, al terminar, `listo-2i.md` con una línea.
