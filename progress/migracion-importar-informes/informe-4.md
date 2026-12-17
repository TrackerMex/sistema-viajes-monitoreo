# Informe 4 (parcial) — fotografías de escrituras y libro de prueba (16, parte 4)

2026-12-16. Alcance de esta vuelta, según lo encargado: **solo las fotografías PHP de las escrituras y el libro `.xlsx` con su generador**. La paridad contra la API nueva (`importaciones_paridad.rs`, `informes_paridad.rs`, contrato en `docs/api-v2.md`/`docs/security.md` y decisión de PDF en `docs/stack.md`) queda para cuando la parte 1 publique `contrato-listo.md` y las rutas — a la hora de cerrar este informe ese archivo aún no existe en esta carpeta — y se hará en la siguiente vuelta de la parte 4. Sin commits. No se tocó código de la API ni de la web (los archivos de las partes 2 y 3 que aparecen en `git status` son de las otras personas, que trabajan a la vez en este worktree).

## Fotografías de escrituras grabadas (R40, la mitad que no espera a la API)

Nuevas entradas en `api/tests/fixtures/paridad/casos.json` → `escrituras` (de 35 a 39 endpoints; 76 casos en total según `--validar`), grabadas con `scripts/grabar-fixtures --escrituras` contra `compose.fixtures.yml` (solo esos contenedores; se comprobó antes con `pgrep -fa 'playwright test'` que no había ninguna corrida de Playwright en el equipo, y el script apaga lo que levanta al terminar):

| Endpoint PHP | Caso | Usuario | Respuesta | Efectos |
|---|---|---|---|---|
| `POST importar_viajes.php?action=plantilla_guardar` | `admin` | admin | 200 «Plantilla guardada» | `import_plantillas_excel` |
| `POST importar_viajes.php?action=commit` | `admin` | admin | 200 «Importacion aplicada correctamente» | `import_lotes`, `import_lote_errores`, `tramos_catalogo`, `unidades`, `viaje_tramos`, `viajes` |
| `POST informe/guardar_informe.php` | `admin-inserta` | admin | 200 «Informe guardado correctamente» | `informes_guardados` |
| `POST informe/guardar_informe.php` | `admin-actualiza` | admin | 200 «Informe actualizado correctamente» | `informes_guardados` |
| `POST informe/guardar_informe.php` | `editor-inserta` | editor-un-cliente | 200 «Informe guardado correctamente» | `informes_guardados` |
| `POST informe/eliminar_informe.php` | `admin-elimina` | admin | 200 «Informe eliminado correctamente» | `informes_guardados` |
| `POST informe/eliminar_informe.php` | `lector-elimina-propio` | lector-un-cliente | 200 «Informe eliminado correctamente» | `informes_guardados` |

Las fotos viven en `api/tests/fixtures/escrituras/bitacora/src/importaciones/importar_viajes/POST_action-{plantilla_guardar,commit}/` y `.../src/informe/{guardar_informe,eliminar_informe}/POST/`, con `antes`/`despues` por tabla y huellas del escenario, como las demás escrituras de la 13. El cuerpo del `commit` es exactamente el de la fotografía vigente de `preview` (mismas seis filas, mismo `cliente_id` 2), para que la paridad compare preview y commit sobre los mismos datos. `guardar_informe` trae caso de alta y caso de actualización (mismo cliente/fecha/creador sembrado en el escenario, id 2) porque el PHP hace upsert por esa llave; `eliminar_informe` trae el borrado de admin y el del lector sobre su propio informe sembrado (id 3, `created_by` del lector).

Verificación de la grabación: `scripts/grabar-fixtures --verificar --escrituras --solo "...action=commit"` regraba en carpeta temporal y sale «todas las fotografías son iguales» (exit 0). `--validar --escrituras` sobre el `casos.json` completo: «Selección válida: 0 lecturas, 76 escrituras».

**Lo que le falta al mecanismo (avisado, sin editarlo):** `grabar-fixtures` exige para cada caso de escritura una lista `tablas` no vacía y sin repetir (R43), así que los casos **sin efectos** — el 403 de un `cliente_editor` en `plantilla_guardar`/`commit`, porque `importar_viajes.php` exige rol admin (`require_admin_user`) — no se pueden fotografiar como escritura. Se probaron y se quitaron; esos 403 quedan para escribirlos directo en la prueba de paridad contra v2 cuando exista la API, no hace falta tocar el script para esta feature.

## Libro `.xlsx` de prueba y su generador (R8/R9)

- `api/tests/fixtures/importaciones/filas.json` (nuevo, versionado): las filas sintéticas de la que salen el libro y el caso `commit` — son, campo a campo, las seis filas del cuerpo de la foto vigente de `preview` (todas las columnas que aparecen, en orden de primera aparición: `source_row`, `folio`, `unidad`, `fecha_inicio`, `tramo_numero`, `ruta`, `origen`, `lugar_carga`, `destino`, `salida_patio`, `cita_carga`, `descarga_programada`, `requiere_regreso_origen`, `regreso_origen_programado`), con su `cliente_id`, `archivo_nombre` y `hoja_nombre`.
- **`scripts/generar-libro-preview`** (nuevo): bash con Python 3 de la biblioteca estándar (sin servicios externos ni dependencias nuevas); escribe un XLSX mínimo válido (hoja del nombre versionado, cadenas compartidas, números como número) con zip determinista (fechas fijas, orden de entradas fijo, mismo nivel de compresión). Uso: `scripts/generar-libro-preview [salida.xlsx]`; por omisión escribe `api/tests/fixtures/importaciones/preview-rows.xlsx`.
- `api/tests/fixtures/importaciones/preview-rows.xlsx` (nuevo, versionado): generado desde `filas.json`. Determinismo comprobado en esta vuelta: dos corridas producen el mismo SHA-256 (`43917ada…d79f`), byte a byte, y el mismo contenido por entrada del zip.

Cuando llegue la paridad, la prueba R40 alimenta el `preview`/`commit` de v2 con este libro real (no con las filas JSON) para ejercer el lector de la parte 1, como pide el encargo (C16-11).

## R-id → prueba (estado de esta vuelta)

| R-id | Prueba | Estado |
|---|---|---|
| R40 (fotos de escritura) | Las 7 fotografías nuevas de arriba, grabadas y verificadas (`--verificar` en `commit`: iguales) | Hecho en esta vuelta |
| R8/R9 (generador) | `scripts/generar-libro-preview` + determinismo por SHA-256 (dos corridas idénticas, contenido por hoja idéntico) | Hecho en esta vuelta; la aserción durable dentro de la paridad llega con R40 |
| R40 (paridad v2) | `importaciones_paridad.rs::r40_paridad_plantillas_preview_y_commit`, `informes_paridad.rs::r40_paridad_informes_y_cálculos` (con P6 de la 17) | Pendiente: espera `contrato-listo.md` y las rutas de las partes 1–2 |
| R40 (retiro) | `informes_paridad.rs::r40_sheet_descargar_no_existe` | Pendiente, junto con la paridad |
| R41 | `importaciones_paridad.rs::r41_contrato_coincide_con_lo_publicado` y el contrato en `docs/api-v2.md`/`docs/security.md` + decisión de PDF en `docs/stack.md` | Pendiente, junto con la paridad |

## Resultados reales

- `bash scripts/grabar-fixtures --validar --escrituras`: «Selección válida: 0 lecturas, 76 escrituras».
- Grabación: `plantilla_guardar` 1 archivo, `guardar_informe` 3, `eliminar_informe` 2, `commit` 1 — todos 200 con los efectos de la tabla de arriba. `--verificar` sobre `commit`: exit 0, «todas las fotografías son iguales». Los contenedores de `compose.fixtures.yml` quedaron apagados al terminar cada grabación (el script los baja); durante la verificación de `commit` ya había una corrida de Playwright ajena en el equipo, pero para entonces la grabación ya había terminado y no se volvió a crear ni borrar ningún contenedor.
- `./scripts/generar-libro-preview`: produce `preview-rows.xlsx` (6 filas, 14 columnas); segunda corrida a otro destino con el **mismo SHA-256**.
- `bash scripts/format` sobre `casos.json`, `filas.json` y el generador: aplicado.

## Dudas

- El caso 403 de las acciones de importación para roles no admin no tiene foto posible como escritura (R43 exige tablas con efectos); si el revisor prefiere fotografiarlo como lectura de error, habría que abrir ese hueco en `grabar-fixtures`, que el encargo pide no tocar salvo aviso — queda avisado arriba.
- El orden de columnas del libro sale de la primera aparición en las filas JSON de la foto de `preview`; si la parte 1 fija otro orden de columnas en su lector, el libro se regenera desde `filas.json` sin cambiar las filas.
